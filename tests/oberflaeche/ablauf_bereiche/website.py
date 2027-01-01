"""Website: Aufbau, Themes, Kontaktformular (Texte und Datenschutz), Bilder, Beitragsschutz,
Veröffentlichung, Bibliothek.

Jeder Teil in TEILE läuft in eigenen Browserkontexten mit den Beispieldaten der Attrappe
(`?neu`) und lässt sich einzeln starten: `python3 tests/oberflaeche/ablauf.py --nur <teil>`.
Die übrigen Funktionen hier braucht der Hauptablauf (`hauptablauf.py`), sie setzen dessen Stand voraus.
"""
import json, re
from playwright.async_api import expect
from .gemeinsam import (angaben_oeffnen, TEXTKONTRAST_JS, ZIELE_JS, bereit, baustein_einfuegen, adresse, backend, fotopfad, krumen_sind, nav_leiste, ohne_waagrecht,
    png_schreiben, schritt, text_von, texte_ansicht, versionen_oeffnen, warte_auf, zustand)


async def zum_veroeffentlichen(p, basis):
    """Ab Etappe 1 (docs/VEREINFACHUNG.md) gibt es Website › Veröffentlichen nicht mehr: die Übersicht laden
    und das Fenster „Veröffentlichen“ oben rechts öffnen."""
    await p.goto(adresse(basis, "website"))
    await p.locator('[data-k="veroeff-knopf"]').click()
    await expect(p.locator('[data-k="vf"]')).to_be_visible()


async def bilder_ohne_bestaetigung(p, basis, foto, ohne_fehler):
    """Ab 0.9.0 (gemeinsamer Bestand) gehen Bilder aus Texten und von Seiten ohne eigene
    Bestätigung mit der Veröffentlichung öffentlich (bis 0.8.4 „Bilder bestätigen“). „Höfe, die
    kühlen“ zeigt ein Foto aus der Bibliothek; auf der Seite „Kontakt“ steht
    „Messstation_Innenstadt.jpg“ im Baustein „Kontaktformular“ (gesetzt in angaben())."""
    await p.evaluate("""() => {
      window.__PUBLISHER_ATTRAPPE__.testAendern(function (z) {
      const t = z.texte.find(x => x.id === 't-hofgruen');
      t.bloecke.push({ id: 'hg3', art: 'abbildung', text: 'Der Hof am Abend', daten: { medien: 'm-park' } });
      t.veroeffentlicht = true; t.ort = t.websiteOrt = 'beitrag'; t.veroeffentlichtAm = new Date().toISOString();
      });
    }""")
    await p.goto(adresse(basis, "website"))
    inhalt = p.locator(".pb-seiteninhalt")
    await expect(p.locator('[data-k="wu-stand"]')).to_be_visible()
    await expect(inhalt).not_to_contain_text("Bestätigung")
    await zum_veroeffentlichen(p, basis)
    await expect(p.locator('[data-k="web-veroeffentlichen"]')).to_be_enabled()
    await expect(p.locator('[data-k="web-medien-pruefung"]')).to_have_count(0)
    vorher = (await zustand(p))["website"]["veroeffentlicht"]["nummer"]
    await p.locator('[data-k="web-veroeffentlichen"]').click()
    await expect(p.get_by_text(re.compile("^Veröffentlicht[.,] "))).to_be_visible()
    z = await zustand(p)
    assert z["website"]["veroeffentlicht"]["nummer"] == vorher + 1, z["website"]["veroeffentlicht"]["nummer"]
    medien = z["website"]["veroeffentlicht"]["stand"]["medien"]
    assert "m-park" in medien and "m-station" in medien, medien
    await p.goto(adresse(basis, "website"))
    await expect(inhalt).to_contain_text("Alles ist veröffentlicht.")
    ohne_fehler("Bilder ohne Bestätigung")
    schritt("Bilder aus Texten und von Seiten gehen ohne eigene Bestätigung mit der Veröffentlichung öffentlich (ab 0.9.0)")


async def ins_bild(loc):
    """Scrollt ein Element in die Mitte; zeichnet die Seite gerade neu (Speichern), noch einmal."""
    for _ in range(20):
        try:
            await loc.evaluate("e => e.scrollIntoView({ block: 'center' })", timeout=2000)
            return
        except Exception:
            await loc.page.wait_for_timeout(100)
    await loc.scroll_into_view_if_needed()


async def bilder_und_bloecke(p, basis, foto, ohne_fehler):
    """Ab 0.1.7: Galerie, Zitat mit Quelle, Einbettung (nur Positivliste) und Angaben im Text-Editor;
    ab Etappe 2c die Bausteine der Website (Aufruf, Neueste Beiträge) im Text einer Seite; Bildausschnitt
    in der Bibliothek."""
    # ------------------------------------------------ Text: Galerie, Einbettung, Zitat mit Quelle
    await p.goto(adresse(basis, "schreibwerkstatt", "texte", "t-glossar"))
    await expect(p.locator(".ta-blatt")).to_be_visible()
    # Ab 0.5.0 stehen die Bausteine hinter „+ Baustein“ in der Werkzeugleiste.
    await baustein_einfuegen(p, "galerie", "bilder")
    galerie = p.locator(".ta-blatt .bl-galerie")
    await expect(galerie).to_contain_text("Noch keine Bilder")
    await galerie.locator('[data-k="bl-galerie-hinzu"]').click()
    wahl = p.get_by_role("dialog", name="Bilder wählen")
    await expect(wahl).to_be_visible()
    # Nur hochgeladene Bilder, nichts aus dem Papierkorb.
    await expect(wahl.locator('[data-k="bl-wahl-m-reader"]')).to_have_count(0)
    await expect(wahl.locator('[data-k="bl-wahl-m-alt"]')).to_have_count(0)
    await wahl.locator('[data-k="bl-wahl-m-park"]').click()
    await wahl.locator('[data-k="bl-wahl-m-karte"]').click()
    await expect(wahl.locator('[data-k="bl-wahl-m-park"]')).to_have_attribute("aria-pressed", "true")
    await foto("text-galerie-auswahl")
    await wahl.locator('[data-k="bl-wahl-ok"]').click()
    await expect(galerie.locator(".bl-bild")).to_have_count(2)
    # Anordnung und Spalten stehen ab 1.0.0 in der Leiste, die über dem gewählten Baustein schwebt, nicht im Text.
    await expect(galerie.locator(".bl-leiste")).to_have_count(0)
    leiste = p.locator("[data-blockleiste]")
    await expect(leiste).to_have_attribute("data-gesetzt", "1")
    await expect(leiste.locator('[data-k="bl-galerie-hinzu"]')).to_be_visible()
    await leiste.locator('[data-k="bl-spalten-3"]').click()
    await galerie.locator('[data-k="bl-unterschrift-0"]').fill("Der Park am Abend")
    # Die Bildbeschreibung steht hinter ihrem Knopf am Bild (mit Zeiger oder Fokus sichtbar).
    await expect(galerie.locator('[data-k="bl-alt-1"]')).to_have_count(0)
    await galerie.locator(".bl-bild").nth(1).hover()
    await galerie.locator('[data-k="bl-alt-1-oeffnen"]').click()
    await galerie.locator('[data-k="bl-alt-1"]').fill("Karte mit vierzehn Stationen")
    await warte_auf(p, "z.texte.find(t => t.id === 't-glossar').bloecke.some(b => b.art === 'galerie' && b.daten.spalten === 3 && b.daten.bilder.length === 2 && b.daten.bilder[0].unterschrift === 'Der Park am Abend' && b.daten.bilder[1].alt === 'Karte mit vierzehn Stationen')")
    await p.keyboard.press("Escape")  # Das Feld der Bildbeschreibung ist ein Aufklappfeld.
    await expect(galerie.locator('[data-k="bl-alt-1"]')).to_have_count(0)
    # Einbettung: Fremdes lehnt der Server ab, nichts landet im Text; YouTube in fester Form.
    await baustein_einfuegen(p, "einbettung", "bilder")
    eb = p.locator(".ta-blatt .bl-einbettung").last
    await eb.locator('[data-k="bl-einbettung-adresse"]').fill("javascript:alert(document.cookie)")
    await eb.locator('[data-k="bl-einbettung-ok"]').click()
    await expect(eb.get_by_role("alert")).to_contain_text("lässt sich nicht einbetten")
    await expect(eb.locator('[data-k="bl-einbettung-adresse"]')).to_have_attribute("aria-invalid", "true")
    await foto("text-einbettung-abgelehnt")
    await eb.locator('[data-k="bl-einbettung-adresse"]').fill("https://www.youtube.com/watch?v=dQw4w9WgXcQ")
    await eb.locator('[data-k="bl-einbettung-adresse"]').press("Enter")
    await expect(eb).to_contain_text("Inhalt von YouTube")
    await expect(eb).to_contain_text("https://www.youtube-nocookie.com/embed/dQw4w9WgXcQ")
    await eb.locator('[data-k="bl-einbettung-titel"]').fill("Messfahrt im Video")
    await warte_auf(p, "z.texte.find(t => t.id === 't-glossar').bloecke.some(b => b.art === 'einbettung' && b.daten.adresse === 'https://www.youtube-nocookie.com/embed/dQw4w9WgXcQ' && b.daten.titel === 'Messfahrt im Video')")
    # Zitat mit Quelle: einen Absatz zum Zitat machen, darunter die Quelle.
    absatz = p.locator(".ta-blatt .ta-zeile").filter(has=p.locator(".ta-p")).first
    await absatz.locator(".ta-ed").first.click()
    # Ab 0.8.1 wandelt der Zitat-Baustein der Palette (Register Text) den aktiven Absatz um.
    await baustein_einfuegen(p, "zitat", "text")
    quelle = p.locator('.ta-blatt [aria-label="Quelle (Name, Werk)"]').first
    await expect(quelle).to_be_visible()
    await quelle.click()
    await p.keyboard.type("Kim Beispiel, Stadtzeitung")
    await warte_auf(p, "z.texte.find(t => t.id === 't-glossar').bloecke.some(b => b.art === 'zitat' && b.daten && b.daten.von === 'Kim Beispiel, Stadtzeitung')")
    await ins_bild(p.locator(".ta-blatt .bl-galerie").first)
    await foto("text-galerie-einbettung-zitat")
    # Direkt an der Oberfläche vorbei: Eine fremde Adresse lehnt die Speicherung ab.
    antwort = await p.evaluate("""() => Verbindung.befehl('text_lesen', { id: 't-glossar' }).then(t => Verbindung.befehl('text_speichern', { id: 't-glossar', revision: t.revision,
        bloecke: t.bloecke.concat([{ art: 'einbettung', daten: { adresse: 'https://www.youtube.com@evil.example/embed/dQw4w9WgXcQ' } }]) })).then(() => 'ok', f => f.code)""")
    assert antwort == "ungueltig", antwort
    # Angaben je Fassung, ab Etappe 2d im Seitenfeld „Angaben“ des Editors (bis dahin im Teil Einordnung).
    await p.goto(adresse(basis, "schreibwerkstatt", "texte", "t-glossar"))
    await angaben_oeffnen(p)
    angaben = p.locator('[data-k="text-angaben"]')
    await expect(angaben).to_contain_text("Kategorie und Datum")
    await angaben.locator('[data-k="text-angabe-neu"]').click()
    await expect(angaben.locator('[data-k="text-angabe-bezeichnung-0"]')).to_be_focused()
    await p.keyboard.type("Auftraggeber")
    await angaben.locator('[data-k="text-angabe-wert-0"]').fill("Stadtwerke Beispielstadt")
    await angaben.locator('[data-k="text-angabe-neu"]').click()
    await angaben.locator('[data-k="text-angabe-bezeichnung-1"]').fill("Ort")
    await angaben.locator('[data-k="text-angabe-wert-1"]').fill("Innenhof Nord")
    await warte_auf(p, "JSON.stringify(z.texte.find(t => t.id === 't-glossar').angaben) === JSON.stringify([{ bezeichnung: 'Auftraggeber', wert: 'Stadtwerke Beispielstadt' }, { bezeichnung: 'Ort', wert: 'Innenhof Nord' }])")
    await ins_bild(angaben)
    await foto("text-angaben")
    # Nach dem Neuladen stehen Blöcke und Angaben wie gespeichert da.
    await p.reload()
    await expect(p.locator('[data-k="text-angabe-wert-1"]')).to_have_value("Innenhof Nord")
    ohne_fehler("Text: Galerie, Einbettung, Zitat, Angaben")
    schritt("Text: Galerie aus der Bibliothek (Spalten, Alternativtext, Unterschrift), Einbettung nur aus der Positivliste (fremde Adresse abgelehnt, auch direkt), Zitat mit Quelle, Angaben im Seitenfeld")

    # ------------------------------------------------ Bausteine der Website im Text einer Seite (ab Etappe 2c)
    await p.goto(adresse(basis, "schreibwerkstatt", "texte", "ueber"))
    await expect(p.locator(".ta-blatt")).to_be_visible()
    await baustein_einfuegen(p, "aufrufAkzent", "website")
    aufruf = p.locator('.ta-blatt .ta-website[data-art="aufruf"]').last
    await expect(aufruf).to_be_visible()
    await aufruf.get_by_label("Titel").fill("Zusammenarbeiten")
    await aufruf.get_by_label("Text des Knopfs").fill("Schreib mir")
    ziel = aufruf.get_by_role("textbox", name=re.compile("^Ziel des Knopfs"))
    await expect(ziel).to_have_count(0)
    await aufruf.locator(".bs-knopf-platz").hover()
    await aufruf.locator('.bs-knopf-link button[aria-haspopup]').click()
    await ziel.fill("javascript:alert(1)")
    await expect(aufruf.get_by_role("alert")).to_contain_text("https://")
    await ziel.fill("/kontakt")
    await expect(aufruf.get_by_role("alert")).to_have_count(0)
    await p.keyboard.press("Escape")
    await expect(ziel).to_have_count(0)
    await baustein_einfuegen(p, "neuigkeiten", "website")
    liste = p.locator('.ta-blatt .ta-website[data-art="textliste"]').last
    await expect(liste).to_contain_text("Zeigt die veröffentlichten Beiträge des Blogs, neueste zuerst.")
    await expect(liste.get_by_label("Titel")).to_have_value("Aus dem Blog")
    await warte_auf(p, """(() => { const b = z.texte.find(t => t.id === 'ueber').bloecke;
        return b.some(x => x.art === 'aufruf' && x.daten.titel === 'Zusammenarbeiten' && x.daten.cta === 'Schreib mir' && x.daten.link === '/kontakt')
        && b.some(x => x.art === 'textliste' && x.daten.titel === 'Aus dem Blog'); })()""")
    await ins_bild(aufruf)
    await foto("website-bausteine")
    ohne_fehler("Bausteine der Website")
    schritt("Bausteine der Website im Text einer Seite: Aufruf mit Titel, Knopf und Ziel (unsichere Adresse markiert), Neueste Beiträge mit Hinweis")

    # ------------------------------------------------ Bibliothek: Bildausschnitt
    await p.goto(adresse(basis, "bibliothek"))
    # Ab 0.8.0 zeigt die Wurzel die Ordner; die Datei liegt in „Fotos“.
    await p.locator(".bib-ordner-link", has_text="Fotos").click()
    await p.locator(".bib-zeile", has_text="Stadtpark_Abend.jpg").locator(".bib-zeile-haupt").click()
    # Der Bildausschnitt ist zugeklappt: Bis dahin zeigt das Bild keine Marke, ein Klick darauf setzt nichts.
    fokus = p.locator("#bib-fokus-teil")
    auf = p.locator('[data-k="bib-fokus-auf"]')
    await expect(auf).to_have_text("Bildausschnitt")
    await expect(auf).to_have_attribute("aria-expanded", "false")
    await expect(auf).to_have_attribute("aria-controls", "bib-fokus-teil")
    await expect(fokus).to_be_hidden()
    await expect(p.locator('[data-k="bib-fokus-x"]')).to_be_hidden()
    await p.locator('[data-k="bib-vorschau"]').click(position={"x": 60, "y": 60})
    await expect(auf).to_have_attribute("aria-expanded", "false")
    await auf.focus()
    await p.keyboard.press("Enter")
    await expect(auf).to_have_attribute("aria-expanded", "true")
    await expect(fokus).to_be_visible()
    assert await p.evaluate("JSON.parse(localStorage.getItem('publisher.attrappe')).medien.dateien.find(d => d.id === 'm-park').fokus || null") is None
    flaeche = p.locator('[data-k="bib-fokus-flaeche"]')
    # Erst wenn das Fenster fertig aufgegangen ist (es skaliert beim Öffnen), stimmt die Lage.
    await p.wait_for_function("() => !document.getAnimations().some(a => a.playState === 'running')")
    await flaeche.evaluate("e => e.scrollIntoView({ block: 'center' })")
    box = await flaeche.bounding_box()
    await p.mouse.click(box["x"] + box["width"] * 0.25, box["y"] + box["height"] * 0.75)
    await expect(p.locator('[data-k="bib-fokus-ok"]')).to_contain_text("Bildausschnitt gespeichert.")
    await expect(p.locator('[data-k="bib-fokus-stand"]')).to_contain_text("Bildausschnitt gespeichert.")
    await warte_auf(p, "(() => { const f = z.medien.dateien.find(d => d.id === 'm-park').fokus; return f && Math.abs(f.x - 25) <= 2 && Math.abs(f.y - 75) <= 2; })()")
    x = p.locator('[data-k="bib-fokus-x"]')
    await x.focus()
    vorher = int(await x.input_value())
    await p.keyboard.press("ArrowRight")
    await p.keyboard.press("ArrowRight")
    await expect(x).to_have_value(str(vorher + 2))
    await expect(p.locator('[data-k="bib-fokus-stand"]')).to_contain_text("%d %% von links" % (vorher + 2))
    await warte_auf(p, "z.medien.dateien.find(d => d.id === 'm-park').fokus.x === a[0]", vorher + 2)
    # Ziehen am Regler reißt nicht ab (der Knoten bleibt beim Zeichnen bestehen).
    y = p.locator('[data-k="bib-fokus-y"]')
    yb = await y.bounding_box()
    mitte_y = yb["y"] + yb["height"] / 2
    await p.mouse.move(yb["x"] + yb["width"] * 0.75, mitte_y)
    await p.mouse.down()
    for s in range(1, 6):
        await p.mouse.move(yb["x"] + yb["width"] * (0.75 - 0.1 * s), mitte_y)
    await p.mouse.up()
    gezogen = int(await y.input_value())
    assert gezogen <= 35, gezogen
    await warte_auf(p, "z.medien.dateien.find(d => d.id === 'm-park').fokus.y === a[0]", gezogen)
    await expect(p.locator('[data-k="bib-fokus-stand"]')).to_contain_text("%d %% von oben Bildausschnitt gespeichert." % gezogen)
    await ins_bild(p.locator('[data-k="bib-fokus-x"]'))
    await foto("bibliothek-bildausschnitt")
    await p.set_viewport_size({"width": 390, "height": 844})
    await ins_bild(fokus)
    assert await p.evaluate("() => document.documentElement.scrollWidth") <= 390
    await foto("bibliothek-bildausschnitt-390")
    await p.set_viewport_size({"width": 1440, "height": 900})
    await p.locator('[data-k="bib-fokus-mitte"]').click()
    await warte_auf(p, "z.medien.dateien.find(d => d.id === 'm-park').fokus === null")
    await p.keyboard.press("Escape")
    ohne_fehler("Bildausschnitt")
    schritt("Bibliothek: Bildausschnitt per Klick ins Bild und mit den Reglern (Tastatur, Ansage), Vorschau der Zuschnitte, zurück zur Mitte, 390 px")


async def angaben(p, basis, foto, ohne_fehler):
    """Website › Angaben (ab Etappe 4a): Website, Pflichtangaben, Impressum und
    Datenschutzerklärung (Seite gewählt oder aus der Vorlage), Kontaktformular (Zustand,
    Benachrichtigung), Zugriff; jede Änderung speichert sich selbst, ein Fehler steht am Feld; ab Etappe 2c
    der Baustein im Text einer Seite mit Bild und „Bild zuerst“, 390 px."""
    await p.goto(backend(basis, "website/angaben"))
    await expect(p.locator(".pb-seitenkopf h1")).to_have_text("Angaben")
    for k in ("wan-website", "wan-pflicht", "wan-recht", "wan-kontakt", "wan-zugriff"):
        await expect(p.locator('section[data-k="%s"]' % k)).to_be_visible()
    # Pflichtangaben: Telefon nur mit Ziffern, die Anschrift ohne Leerzeilen.
    # Einen Knopf zum Speichern gibt es nicht: Beim Verlassen des Felds wird gespeichert.
    telefon, stand = p.locator('[data-k="an-telefon"]'), p.locator('[data-k="wan-stand"]')
    await expect(p.locator('[data-k$="-speichern"], [data-k$="-verwerfen"]')).to_have_count(0)
    await telefon.fill("ruf an")
    await telefon.press("Tab")
    await expect(telefon).to_have_attribute("aria-invalid", "true")
    await expect(p.locator('[data-k="an-telefon-fehler"]')).to_be_visible()
    await expect(stand).to_have_text("Nicht gespeichert")
    await expect(telefon).to_have_value("ruf an")
    await telefon.fill("+49 30 1234567")
    await p.locator('[data-k="an-anschrift"]').fill("Beispielweg 1\n\n12345 Beispielstadt ")
    await p.locator('[data-k="an-anschrift"]').press("Tab")
    await warte_auf(p, "z.website.angaben.telefon === '+49 30 1234567' && z.website.angaben.anschrift === 'Beispielweg 1\\n12345 Beispielstadt'")
    await expect(stand).to_have_text("Gespeichert")
    await expect(p.locator('[data-k="an-telefon-fehler"]')).to_have_count(0)
    await expect(telefon).not_to_have_attribute("aria-invalid", "true")
    await expect(p.locator('[data-k="an-anschrift"]')).to_have_value("Beispielweg 1\n12345 Beispielstadt")
    # Ohne Namen keine Vorlage; der Hinweis sagt, was fehlt.
    await p.locator('[data-k="an-name"]').fill("")
    await p.locator('[data-k="an-name"]').press("Tab")
    await expect(p.locator('[data-k="wan-vorlage-fehlt"]')).to_be_visible()
    await expect(p.locator('[data-k="wan-recht-impressum-vorlage"]')).to_be_disabled()
    antwort = await p.evaluate("() => Verbindung.befehl('website_rechtsseite_anlegen', {art: 'impressum'}).then(() => 'ok', f => f.code + ':' + f.details.feld + ':' + f.details.fehlend.join())")
    assert antwort == "ungueltig:angaben:name", antwort
    await p.locator('[data-k="an-name"]').fill("Alex Beispiel")
    await p.locator('[data-k="an-name"]').press("Tab")
    await expect(p.locator('[data-k="wan-vorlage-fehlt"]')).to_have_count(0)
    # Impressum: eine vorhandene Seite; Datenschutzerklärung: aus der Vorlage, gleich im Fuß.
    await expect(p.locator('[data-k="wan-recht-hinweis-impressum"]')).to_contain_text("Fehlt noch.")
    await p.locator('[data-k="wan-recht-impressum-wahl"]').select_option(label="Impressum (/impressum)")
    await warte_auf(p, "z.website.aufbau.rahmen.impressum && z.website.aufbau.rahmen.impressum.seite === 'impressum'")
    await expect(stand).to_have_text("Gespeichert")
    await expect(p.locator('[data-k="wan-recht-impressum-wahl"]')).to_have_value("impressum")
    await expect(p.locator('[data-k="wan-recht-hinweis-impressum"]')).to_have_count(0)
    await p.locator('[data-k="wan-recht-datenschutz-vorlage"]').click()
    await expect(p.locator(".pb-toast")).to_contain_text("Seite „Datenschutzerklärung“ angelegt.")
    ds = "z.texte.find(t => z.website.aufbau.rahmen.datenschutz && t.id === z.website.aufbau.rahmen.datenschutz.seite)"
    await warte_auf(p, ds + " && " + ds + ".titel === 'Datenschutzerklärung' && " + ds + ".ort === 'seite'")
    z = await zustand(p)
    seite = next(t for t in z["texte"] if t["id"] == z["website"]["aufbau"]["rahmen"]["datenschutz"]["seite"])
    assert "Beispielweg 1\n12345 Beispielstadt" in "\n".join(b["text"] for b in seite["bloecke"]), seite["bloecke"]
    await expect(p.locator('[data-k="wan-recht-pruefen-datenschutz"]')).to_contain_text("Vorher in Ruhe prüfen.")
    await expect(p.locator('[data-k="wan-recht-datenschutz-wahl"]')).to_have_value(seite["id"])
    await expect(p.locator('[data-k="wan-recht-datenschutz-vorlage"]')).to_have_text("Neu aus Vorlage anlegen")
    # Kontaktformular: Zustand und Benachrichtigung; noch auf keiner Seite.
    await expect(p.locator('[data-k="wkf-seiten"]')).to_contain_text("Noch auf keiner Seite.")
    await expect(p.locator('[data-k="wkf-ohne-datenschutz"]')).to_have_count(0)
    await ins_bild(p.locator('[data-k="wan-recht"]'))
    await foto("angaben")
    ohne_fehler("Angaben: Pflichtangaben und Rechtsseiten")
    schritt("Angaben: Pflichtangaben speichern sich beim Verlassen des Felds, ein falsches Telefon bleibt mit seinem Fehler am Feld, die Anschrift ohne Leerzeilen; ohne Namen keine Vorlage (422 mit fehlend), Impressum als Seite gewählt, Datenschutzerklärung aus der Vorlage mit den Angaben und im Fuß gesetzt")
    # Ab Etappe 2c ist das Formular ein Baustein im Text einer Seite (Einfügen › Abschnitte der Website): Titel und
    # Hinweis aus den Vorgaben, ein Bild aus der Bibliothek und „Bild zuerst“; Felder und Texte sind fest.
    await p.goto(adresse(basis, "schreibwerkstatt", "texte", "kontakt"))
    await expect(p.locator(".ta-blatt")).to_be_visible()
    await baustein_einfuegen(p, "kontakt", "website")
    block = p.locator('.ta-blatt .ta-website[data-art="kontaktformular"]')
    await expect(block).to_contain_text("Felder und Texte des Formulars sind fest. Ob es Briefe annimmt, steht unter Website › Angaben.")
    await expect(block.get_by_label("Titel")).to_have_value("Schreib uns")
    pfad = "z.texte.find(t => t.id === 'kontakt').bloecke.find(b => b.art === 'kontaktformular')"
    await warte_auf(p, pfad + " && " + pfad + ".daten.titel === 'Schreib uns'")
    await block.get_by_role("button", name="Bild auswählen").click()
    wahl = p.get_by_role("dialog", name="Bilder wählen")
    await wahl.locator('[data-k="bl-wahl-m-station"]').click()
    await wahl.locator('[data-k="bl-wahl-ok"]').click()
    await warte_auf(p, pfad + ".daten.medien === 'm-station'")
    # Die Einstellung steht in der Leiste des gewählten Bausteins.
    await expect(block.get_by_role("checkbox")).to_have_count(0)
    schalter = p.locator("[data-blockleiste]").get_by_role("checkbox", name="Auf dem Handy das Bild vor dem Formular")
    await expect(schalter).not_to_be_checked()
    await schalter.check()
    await warte_auf(p, pfad + ".daten.bildZuerst === true")
    await ins_bild(block)
    await foto("kontaktformular-baustein")
    # An der Oberfläche vorbei: „Bild zuerst“ ist ja oder nein, das Bild eines aus der Bibliothek.
    t = next(x for x in (await zustand(p))["texte"] if x["id"] == "kontakt")
    for daten, erwartet in [("{bildZuerst: 'ja'}", "ungueltig"), ("{medien: 'm-gibt-es-nicht'}", "nicht_gefunden")]:
        antwort = await p.evaluate("() => Verbindung.befehl('text_speichern', {id: 'kontakt', revision: %d, bloecke: [{id: 'x1', art: 'kontaktformular', text: '', daten: %s}]}).then(() => 'ok', f => f.code)" % (t["revision"], daten))
        assert antwort == erwartet, (daten, antwort)
    # „Steht auf“ zeigt Website › Angaben › Kontaktformular; der alte Weg führt dorthin.
    await p.goto(backend(basis, "website/kontaktformular/texte"))
    await expect(p).to_have_url(backend(basis, "website/angaben"))
    await expect(p.locator('[data-k="wkf-seiten"]')).to_have_text("Steht aufKontakt (/kontakt)")
    await expect(p.locator('[data-k="wan-kontakt"]')).to_be_in_viewport()
    await p.set_viewport_size({"width": 390, "height": 844})
    await bereit(p)
    await foto("kontaktformular-390")
    breite = await p.evaluate("document.documentElement.scrollWidth")
    assert breite <= 390, "waagrecht scrollbar: %d" % breite
    await p.set_viewport_size({"width": 1440, "height": 900})
    ohne_fehler("Kontaktformular: Baustein")
    schritt("Kontaktformular: Baustein aus der Palette im Text der Seite, Bild aus der Bibliothek, „Bild zuerst“ gespeichert, falsche Werte direkt abgelehnt; „Steht auf“, 390 px")


async def website_aufbau(b, basis):
    """Website › Seiten und Website › Aussehen: das Menü entsteht von selbst (alle Seiten außer Startseite,
    Impressum und Datenschutzerklärung, dazu die Suche) und steht als Liste unter Seiten; Reihenfolge mit Tastatur und Knöpfen,
    Ausblenden mit dem Schalter; eine Seite, die keine mehr ist, fällt heraus. Logo, Kontaktangaben im
    Fuß, Profile; Impressum und Datenschutzerklärung unter Angaben; Pflicht-Hinweis unter
    Veröffentlichen; Blog-Layout; Angaben, die es nicht mehr gibt, lehnt der Kern ab; 390 px. Eigener
    Browserkontext mit den Beispieldaten."""
    k = await b.new_context(viewport={"width": 1440, "height": 900}, device_scale_factor=1, locale="de-DE")
    p = await k.new_page()
    fehler = []
    p.on("pageerror", lambda e: fehler.append("Skriptfehler: " + str(e)))
    p.on("console", lambda m: fehler.append("Konsole: " + m.text) if m.type == "error" else None)

    def foto(name):
        return p.screenshot(path=fotopfad(name + ".png"))

    def ohne_fehler(wo):
        assert not fehler, "%s: %s" % (wo, fehler[:3])

    async def menue_ist(*ids):
        """Die Einträge des Menüs unter Website › Seiten in ihrer Reihenfolge (wartend verglichen)."""
        zeilen = p.locator('[data-k="wst-tabelle"] tr[data-eintrag]')
        await expect(zeilen).to_have_count(len(ids))
        for i, x in enumerate(ids):
            await expect(zeilen.nth(i)).to_have_attribute("data-k", "wst-zeile-" + x)

    await p.goto(adresse(basis) + "?neu")
    await expect(p.locator(".pb-nav")).to_be_visible()

    # ------------------------------------------------ Pflicht-Hinweis im Fenster „Veröffentlichen“
    await zum_veroeffentlichen(p, basis)
    pflicht = p.locator('[data-k="web-pflicht"]')
    await expect(pflicht).to_contain_text("Impressum: nicht festgelegt.")
    await expect(pflicht).to_contain_text("Datenschutzerklärung: nicht festgelegt.")
    await foto("aufbau-pflicht")
    await pflicht.locator('[data-k="web-pflicht-link"]').click()
    await expect(p).to_have_url(re.compile(r"/admin/website/angaben$"))
    await expect(p.get_by_role("heading", name="Rechtliche Seiten")).to_be_in_viewport()
    ohne_fehler("Aufbau: Pflicht")
    schritt("Aufbau: Pflicht-Hinweis zu Impressum und Datenschutzerklärung unter Veröffentlichen, Link zur Abhilfe")

    # ------------------------------------------------ Menü: von selbst, Tastatur, Knöpfe, Schalter
    # Unter Aussehen sagt ein Satz, wo das Menü steht; der Link führt zu den Seiten.
    await p.goto(adresse(basis, "website", "aussehen", "kopf"))
    await p.locator('[data-k="wae-zu-seiten"]').click()
    await expect(p).to_have_url(re.compile(r"/admin/website/seiten$"))
    liste = p.get_by_role("table", name="Seiten der Website")
    # Die Seiten der Beispielwebsite ohne Startseite, am Ende die Suche; das Impressum ist noch keine
    # Rechtsseite und darum ausgeblendet (es stand früher im Fußmenü).
    await menue_ist("forschung", "lehre", "ueber", "kontakt", "impressum", "suche")
    await expect(liste.locator('[data-k="wst-zeile-impressum"]')).to_have_attribute("data-aus", "1")
    await expect(liste.locator('[data-k="wst-zeile-suche"]')).to_contain_text("Suche")
    # Die Startseite steht zuoberst, ohne Schalter und ohne Pfeile, nur mit dem Menü „⋯“.
    await expect(liste.locator("tbody tr").first).to_have_attribute("data-k", "wst-zeile-start")
    await expect(liste.locator('[data-k="wst-zeile-start"] button')).to_have_count(1)
    lehre = p.locator('[data-k="wst-oeffnen-lehre"]')
    await lehre.focus()
    await p.keyboard.press("Alt+ArrowUp")
    await warte_auf(p, "z.website.aufbau.menue.reihenfolge[0] === 'lehre'")
    await expect(p.locator('[data-k="wa-ansage"]')).to_have_text("„Lehre“ steht jetzt an Position 1 von 6.")
    await expect(lehre).to_be_focused()
    await menue_ist("lehre", "forschung", "ueber", "kontakt", "impressum", "suche")
    await p.locator('[data-k="wst-runter-kontakt"]').click()
    await menue_ist("lehre", "forschung", "ueber", "impressum", "kontakt", "suche")
    await expect(p.locator('[data-k="wst-hoch-lehre"]')).to_be_disabled()
    await expect(p.locator('[data-k="wst-runter-suche"]')).to_be_disabled()
    await p.locator('[data-k="wst-zeigen-ueber"]').click()
    await warte_auf(p, "z.website.aufbau.menue.aus.includes('ueber') && z.website.aufbau.menue.aus.includes('impressum')")
    # Wie das Verschieben meldet sich das Ausblenden in der Live-Region, nicht als Toast.
    await expect(p.locator('[data-k="wa-ansage"]')).to_have_text("„Über mich“ erscheint nicht im Menü.")
    await expect(liste.locator('[data-k="wst-zeile-ueber"]')).to_have_attribute("data-aus", "1")
    await expect(p.locator('[data-k="wst-zeigen-ueber"]')).to_have_attribute("aria-checked", "false")
    await foto("aufbau-menue")
    # Was es nicht mehr gibt (Fuß- und Untermenüs, freie Punkte, Copyright, Kontaktblock), nimmt
    # der Kern nicht still hin.
    for befehl, args in [("website_menue_setzen", {"menue": "kopf", "punkte": []}), ("website_rahmen_setzen", {"copyright": {"de": "x"}}),
                         ("website_rahmen_setzen", {"kontakt": None}), ("website_rahmen_setzen", {"datenschutz": {"url": "data:text/html,x"}})]:
        antwort = await p.evaluate("([b, a]) => Verbindung.befehl(b, a).then(() => 'ok', f => f.code)", [befehl, args])
        assert antwort == "ungueltig", (befehl, args, antwort)
    ohne_fehler("Aufbau: Menü")
    schritt("Menü: von selbst aus den Seiten und der Suche; Alt + Pfeil und Knöpfe verschieben (mit Ansage, Fokus bleibt), der Schalter blendet aus; Fußmenü, Copyright und Kontaktblock lehnt der Kern ab")

    # ------------------------------------------------ Ort des Texts
    # Wird eine Seite zu „Nur hier“, fällt sie aus dem Menü (sie ist keine Seite mehr).
    await p.goto(adresse(basis, "schreibwerkstatt", "texte", "lehre"))
    await angaben_oeffnen(p)
    await p.locator('[data-k="ei-ort-hier"]').check()
    await expect(p.locator('[data-k="ei-wartet"]')).to_have_attribute("data-aenderung", "entfernen")
    await p.goto(adresse(basis, "website", "seiten"))
    await menue_ist("forschung", "ueber", "impressum", "kontakt", "suche")
    await expect(liste.locator('[data-k="wst-zeile-lehre"]')).to_have_count(0)
    ohne_fehler("Aufbau: Ort einer Seite")
    schritt("Ort des Texts: Eine Seite, die nur hier bleibt, fällt aus dem Menü")

    # ------------------------------------------------ Logo, Kontaktangaben und Profile im Fuß
    logo = fotopfad("aufbau-logo.png")
    png_schreiben(logo, 240, 80)
    await p.goto(adresse(basis, "website", "aussehen", "kopf"))
    await p.locator('[data-k="wa-logo-datei"]').set_input_files(logo)
    await expect(p.locator('[data-k="wa-logo"] img')).to_be_visible()
    await warte_auf(p, "z.website.aufbau.rahmen.logo && z.website.aufbau.rahmen.logo.sha256.length === 64")
    await expect(p.locator('[data-k="wa-logo"]')).to_contain_text("240 × 80 px")
    await p.locator('[data-k="reiter-fuss"]').click()
    kontakt = p.locator('[data-k="wa-kontakt"]')
    await expect(kontakt).to_contain_text("alex@example.org")
    await kontakt.get_by_role("switch").click()
    await warte_auf(p, "z.website.aufbau.rahmen.kontaktZeigen === true")
    await expect(p.locator(".pb-toast")).to_contain_text("E-Mail und Telefon erscheinen im Fuß.")
    await p.locator('[data-k="wa-sozial-plattform"]').select_option("mastodon")
    await p.locator('[data-k="wa-sozial-url"]').fill("http://beispiel.example.org/@alex")
    await p.locator('[data-k="wa-sozial-ok"]').click()
    await expect(p.locator(".pb-toast")).to_contain_text("https://")
    await p.locator('[data-k="wa-sozial-url"]').fill("https://beispiel.example.org/@alex")
    await p.locator('[data-k="wa-sozial-ok"]').click()
    await warte_auf(p, "z.website.aufbau.rahmen.sozial.length === 1 && z.website.aufbau.rahmen.sozial[0].plattform === 'mastodon'")
    await expect(p.locator(".wa-sozial-liste")).to_contain_text("Mastodon")
    await warte_auf(p, "z.website.aufbau.rahmen.kontaktZeigen === true && z.website.aufbau.rahmen.logo.sha256.length === 64")
    await expect(p.locator("#wa-gruppe-recht")).to_have_count(0)
    await foto("aufbau-fuss")
    ohne_fehler("Aufbau: Logo und Fuß")
    schritt("Logo hochgeladen (Größe der Datei), E-Mail und Telefon im Fuß eingeschaltet, Profil nur mit https; keine Rechtslinks mehr unter Aussehen")

    # ------------------------------------------------ Impressum und Datenschutzerklärung (Angaben)
    # Rechtsseiten stehen nie im Menü: Das Impressum fällt heraus, die neue Datenschutzerklärung kommt nicht hinein.
    await p.goto(adresse(basis, "website", "angaben"))
    await p.locator('[data-k="wan-recht-impressum-wahl"]').select_option("impressum")
    await warte_auf(p, "z.website.aufbau.rahmen.impressum && z.website.aufbau.rahmen.impressum.seite === 'impressum'")
    await expect(p.locator('[data-k="wan-recht-hinweis-impressum"]')).to_have_count(0)
    await p.locator('[data-k="wan-recht-datenschutz-vorlage"]').click()
    await warte_auf(p, "z.website.aufbau.rahmen.datenschutz && z.texte.some(t => t.id === z.website.aufbau.rahmen.datenschutz.seite)")
    await p.goto(adresse(basis, "website", "seiten"))
    await menue_ist("forschung", "ueber", "kontakt", "suche")
    # Beide Rechtsseiten stehen unter dem Menü, ohne Schalter: Sie gehören in den Fuß.
    for x in ("impressum", (await zustand(p))["website"]["aufbau"]["rahmen"]["datenschutz"]["seite"]):
        await expect(liste.locator('[data-k="wst-zeile-%s"]' % x)).to_contain_text("Im Fuß")
        await expect(liste.locator('[data-k="wst-zeigen-%s"]' % x)).to_have_count(0)
    await zum_veroeffentlichen(p, basis)
    await expect(p.locator(".web-aenderung", has_text="Menü geändert")).to_be_visible()
    await expect(p.locator(".web-aenderung", has_text="Logo oder Fuß geändert")).to_be_visible()
    await expect(p.locator('[data-k="web-pflicht"]')).to_have_count(0)
    ohne_fehler("Aufbau: Rechtsseiten")
    schritt("Impressum (Seite) und Datenschutzerklärung (Vorlage) unter Angaben, beide nicht im Menü; Veröffentlichen ohne Pflicht-Hinweis, mit „Menü geändert“ und „Logo oder Fuß geändert“")

    # ------------------------------------------------ Blog: Liste oder Karten
    await p.goto(adresse(basis, "website", "aussehen", "blog"))
    layouts = p.get_by_role("radiogroup", name="Layout")
    await expect(layouts.get_by_role("radio")).to_have_count(2)
    await p.locator('[data-k="web-layout-raster"]').click()
    await warte_auf(p, "z.website.blog.layout === 'raster'")
    await expect(p.locator('[data-k="web-layout-raster"]')).to_have_attribute("aria-checked", "true")
    antwort = await p.evaluate("() => Verbindung.befehl('website_blog_setzen', {layout: 'magazin'}).then(() => 'ok', f => f.code)")
    assert antwort == "ungueltig", antwort
    await zum_veroeffentlichen(p, basis)
    await expect(p.locator(".web-aenderung", has_text="Blogeinstellungen geändert")).to_be_visible()
    await foto("aufbau-veroeffentlichen")
    ohne_fehler("Aufbau: Blog")
    schritt("Blog: Liste oder Karten (ein früheres Layout lehnt der Kern ab); Veröffentlichen nennt die Blogeinstellungen")

    # ------------------------------------------------ Hilfe
    await p.goto(adresse(basis, "hilfe", "aufbau"))
    await expect(p.get_by_role("heading", name="Menü, Kopf und Fuß")).to_be_visible()
    await expect(p.locator(".pb-seiteninhalt")).to_contain_text("Impressum und Datenschutzerklärung")
    await expect(p.locator(".pb-seiteninhalt")).not_to_contain_text("Fußmenü")
    ohne_fehler("Aufbau: Hilfe")
    schritt("Hilfe: Kapitel „Menü, Kopf und Fuß“ ohne Fußmenü")

    # ------------------------------------------------ Schmal (390 px)
    await p.set_viewport_size({"width": 390, "height": 844})
    await p.goto(adresse(basis, "website", "seiten"))
    await expect(liste).to_be_visible()
    await bereit(p)
    await foto("aufbau-menue-390")
    breite = await p.evaluate("document.documentElement.scrollWidth")
    assert breite <= 391, breite
    ohne_fehler("Aufbau: 390 px")
    schritt("Seiten auf 390 px: ohne waagrechtes Scrollen")
    await k.close()


async def website_rahmenfolge(b, basis):
    """Website › Aussehen und Website › Seiten (bis Etappe 4b website_schreibfolge_050 und
    website_lesefolge_050 mit Copyright und Kontaktblock): Menü und Rahmen schreibt immer nur ein Auftrag zugleich, jüngere
    Eingaben bleiben über älteren und verspäteten Antworten sichtbar, die Teilantwort des Logo-Uploads
    erhält die übrigen Felder, ein Fehler nimmt nur seinen eigenen Auftrag zurück."""
    k = await b.new_context(viewport={"width": 1440, "height": 900}, locale="de-DE")
    p = await k.new_page()
    fehler = []
    p.on("pageerror", lambda f: fehler.append(str(f)))
    try:
        await p.goto(basis + "/admin/?neu")
        await expect(p.locator("nav.pb-nav")).to_be_visible()
        await p.evaluate("""() => __PUBLISHER_ATTRAPPE__.testAendern(z => {
          Object.assign(z.website.aufbau.rahmen, { kontaktZeigen: true, impressum: { seite: 'impressum' },
            datenschutz: { url: 'https://beispiel.example.org/datenschutz' },
            sozial: [{ plattform: 'mastodon', url: 'https://beispiel.example.org/@alex' }] });
        })""")
        await p.goto(adresse(basis, "website", "aussehen", "fuss"))
        kontakt = p.locator('[data-k="wa-kontakt"]').get_by_role("switch")
        await expect(kontakt).to_have_attribute("aria-checked", "true")
        await p.evaluate("""() => {
          const probe = window.__aufbauProbe = { aktiv: 0, maximum: 0, anfragen: [], pausen: [], fehlschlag: false };
          const original = Verbindung.befehl;
          Verbindung.befehl = function (name, args, optionen) {
            if (name !== 'website_rahmen_setzen' && name !== 'website_menue_setzen') return original(name, args, optionen);
            probe.aktiv++; probe.maximum = Math.max(probe.maximum, probe.aktiv);
            probe.anfragen.push({ name, felder: Object.keys(args).sort() });
            const pause = probe.pausen.shift() || 0, fehlschlag = probe.fehlschlag;
            probe.fehlschlag = false;
            return new Promise(fertig => setTimeout(fertig, pause)).then(() => {
              if (fehlschlag) throw { code: 'netz', text: 'Beispielfehler beim Speichern' };
              return original(name, args, optionen);
            }).finally(() => { probe.aktiv--; });
          };
        }""")

        # Das Hochladen antwortet nur mit dem Logo: Die übrigen Felder bleiben.
        vorher = (await zustand(p))["website"]["aufbau"]["rahmen"]
        logo = fotopfad("rahmenfolge-logo.png")
        png_schreiben(logo, 240, 80)
        await p.locator('[data-k="reiter-kopf"]').click()
        await p.locator('[data-k="wa-logo-datei"]').set_input_files(logo)
        await expect(p.locator('[data-k="wa-logo"] img')).to_be_visible()
        await p.locator('[data-k="reiter-fuss"]').click()
        await expect(kontakt).to_have_attribute("aria-checked", "true")
        await expect(p.locator(".wa-sozial-liste")).to_contain_text("Mastodon")
        nachher = (await zustand(p))["website"]["aufbau"]["rahmen"]
        for feld in ("kontaktZeigen", "impressum", "datenschutz", "sozial"):
            assert nachher.get(feld) == vorher.get(feld), (feld, nachher.get(feld), vorher.get(feld))
        schritt("Logo: Die Teilantwort des Uploads erhält Kontaktangaben, Rechtsseiten und Profile")

        # Ein langsamer erster Auftrag, gleich danach ein zweiter: beide sofort sichtbar, nacheinander gesendet.
        await p.evaluate("window.__aufbauProbe.pausen = [650]")
        await kontakt.click()
        await p.locator('[data-k="wa-sozial-plattform"]').select_option("tumblr")
        await p.locator('[data-k="wa-sozial-url"]').fill("https://beispiel.example.org/tumblr")
        await p.locator('[data-k="wa-sozial-ok"]').click()
        await expect(kontakt).to_have_attribute("aria-checked", "false")
        await expect(p.locator(".wa-sozial-liste li")).to_have_count(2)
        await warte_auf(p, "z.website.aufbau.rahmen.kontaktZeigen === false && z.website.aufbau.rahmen.sozial.length === 2")
        # Zwei Verschiebungen während einer langsamen Antwort: Die zweite baut auf der ersten auf.
        await p.locator('nav.pb-nav [data-k="nav-website-seiten"]').click()
        await p.evaluate("window.__aufbauProbe.pausen = [650]")
        await p.locator('[data-k="wst-oeffnen-kontakt"]').focus()
        await p.keyboard.press("Alt+ArrowUp")
        # (Das Impressum ist hier Rechtsseite und steht darum nicht im Menü.)
        await expect(p.locator('[data-k="wa-ansage"]')).to_have_text("„Kontakt“ steht jetzt an Position 3 von 5.")
        await expect(p.locator('[data-k="wst-oeffnen-kontakt"]')).to_be_focused()
        await p.keyboard.press("Alt+ArrowUp")
        await warte_auf(p, "z.website.aufbau.menue.reihenfolge.join() === 'forschung,kontakt,lehre,ueber,suche'")
        await expect(p.locator('[data-k="wst-oeffnen-kontakt"]')).to_be_focused()
        probe = await p.evaluate("window.__aufbauProbe")
        assert probe["maximum"] == 1, probe
        assert [a["felder"] for a in probe["anfragen"]] == [["kontaktZeigen"], ["sozial"], ["aus", "reihenfolge"], ["aus", "reihenfolge"]], probe["anfragen"]
        schritt("Schreiben: immer nur ein Auftrag zugleich; Schalter, Profil und zwei Verschiebungen während langsamer Antworten bleiben alle erhalten")

        # Eine Leseantwort, die vor dem Schreiben berechnet und erst danach ausgeliefert wird, nimmt nichts zurück.
        await p.evaluate("__PUBLISHER_ATTRAPPE__.testVerzoegern('website_lesen', 1300); P.navigiere('texte'); P.navigiere('website', 'aussehen', 'fuss')")
        await expect(kontakt).to_be_visible()
        await kontakt.click()
        await warte_auf(p, "z.website.aufbau.rahmen.kontaktZeigen === true")
        await p.evaluate("() => __PUBLISHER_ATTRAPPE__.ruhig(5000)")
        await expect(kontakt).to_have_attribute("aria-checked", "true")
        await expect(p.locator(".wa-sozial-liste li")).to_have_count(2)
        schritt("Lesen: Eine verspätete Antwort von website_lesen überschreibt den jüngeren Schalter nicht")

        # Ein Fehler nimmt nur den eigenen Auftrag zurück und blockiert keinen späteren.
        await p.evaluate("window.__aufbauProbe.fehlschlag = true")
        await kontakt.click()
        await expect(p.locator(".pb-toast").filter(has_text="Beispielfehler")).to_have_count(1)
        await expect(kontakt).to_have_attribute("aria-checked", "true")
        await expect(p.locator(".wa-sozial-liste li")).to_have_count(2)
        await p.locator('nav.pb-nav [data-k="nav-website-seiten"]').click()
        await p.locator('[data-k="wst-zeigen-suche"]').click()
        await warte_auf(p, "z.website.aufbau.menue.aus.includes('suche') && z.website.aufbau.rahmen.kontaktZeigen === true")
        assert not fehler, fehler
        with open(fotopfad("aufbau-schreibfolge.json"), "w") as datei:
            json.dump({"transport": await p.evaluate("window.__aufbauProbe"), "daten": (await zustand(p))["website"]["aufbau"]}, datei, ensure_ascii=False, indent=2)
        schritt("Fehler: gemeldet, nur der eigene Auftrag zurückgenommen, der nächste speichert")
    finally:
        await k.close()


async def themes(b, basis):
    """Die sechs Themes (Etappe 3, ab 1.0.0 mit Atelier und Portfolio) unter Website › Aussehen (ab Etappe 4b): unter „Theme“ wählen,
    ohne Gestaltungswahl und Theme-Optionen, die Vorschau daneben lädt nach jeder Änderung neu,
    Änderung unter Veröffentlichen, Namen in vier Sprachen, Vorschau mit dem Renderer. Eigener
    Browserkontext mit den Beispieldaten."""
    k = await b.new_context(viewport={"width": 1440, "height": 900}, device_scale_factor=1, locale="de-DE")
    p = await k.new_page()
    fehler = []
    p.on("pageerror", lambda e: fehler.append("Skriptfehler: " + str(e)))
    p.on("console", lambda m: fehler.append("Konsole: " + m.text) if m.type == "error" else None)

    def foto(name):
        return p.screenshot(path=fotopfad(name + ".png"))

    def ohne_fehler(wo):
        assert not fehler, "%s: %s" % (wo, fehler[:3])

    await p.goto(adresse(basis) + "?neu")
    await expect(p.locator(".pb-nav")).to_be_visible()
    await p.goto(adresse(basis, "website", "aussehen"))
    bib = p.get_by_role("radiogroup", name="Theme", exact=True)
    # Namen und Beschreibungen kommen vom Server (website_lesen.themes).
    namen = await p.evaluate("() => Verbindung.befehl('website_lesen', {}).then(w => w.themes.map(x => x.kennung + ':' + x.name).join(','))")
    assert namen == "sentimental:Sentimental,linie:Linie,satz:Satz,fluss:Fluss,atelier:Atelier,portfolio:Portfolio", namen
    await expect(bib.locator('[role="radio"]')).to_have_count(6)
    linie = bib.locator('[role="radio"][title="Linie aktivieren"]')
    await expect(linie).to_have_attribute("data-theme-kennung", "linie")
    await expect(linie).to_contain_text("Große Grotesk-Zeile")
    # Daneben die Vorschau des Entwurfs (1280 px breit, verkleinert); sie lädt nach dem Speichern neu.
    live = p.locator('iframe[data-k="web-vorschau-iframe"]')
    await expect(live).to_be_visible()
    await expect(live).to_have_attribute("src", "/_entwurf/?farbmodus=hell")
    await expect(p.locator('[data-k="wae-vorschau"] [data-vorschau-platz]')).to_have_attribute("data-breite", "1280")
    await live.evaluate("i => { window.__ladungen = 0; i.addEventListener('load', () => { window.__ladungen++; }); }")
    await linie.click()
    await warte_auf(p, "z.website.theme === 'linie'")
    await p.wait_for_function("() => window.__ladungen >= 1")
    await expect(linie).to_have_attribute("aria-checked", "true")
    # Ein Aussehen je Theme (Etappe 3): keine Wahl der Gestaltung, keine Theme-Optionen.
    await expect(p.locator('[data-k="web-gestaltung"], [data-k="web-theme-optionen"]')).to_have_count(0)
    await foto("themes")
    # Den Befehl für Theme-Optionen gibt es nicht mehr (direkt, an der Oberfläche vorbei).
    fehlerart = await p.evaluate("""() => Verbindung.befehl('website_theme_optionen_setzen', { optionen: { ladeanimation: true } }).then(() => 'angenommen', f => f.code)""")
    assert fehlerart != "angenommen", fehlerart
    ohne_fehler("Linie: Theme")
    schritt("Sechs Themes mit Namen vom Server, Linie gewählt, die Vorschau daneben lädt neu; ohne Gestaltungswahl und Theme-Optionen, deren Befehl es nicht mehr gibt")

    await zum_veroeffentlichen(p, basis)
    await expect(p.locator(".web-aenderung", has_text="Theme „Linie“ aktiviert")).to_be_visible()
    schritt("Linie: Veröffentlichen nennt das Theme")

    await p.goto(adresse(basis, "website", "aussehen"))
    await bib.locator('[role="radio"][title="Sentimental aktivieren"]').click()
    await warte_auf(p, "z.website.theme === 'sentimental'")
    await p.set_viewport_size({"width": 390, "height": 844})
    await expect(bib).to_be_visible()
    breite = await p.evaluate("document.documentElement.scrollWidth")
    assert breite <= 391, breite
    await foto("themes-390")
    ohne_fehler("Themes 390 px")
    schritt("Themes auf 390 px ohne waagrechtes Scrollen")

    # Namen in allen vier Oberflächensprachen (Abnahme 17): Eigennamen, Beschreibung übersetzt.
    await p.set_viewport_size({"width": 1440, "height": 900})
    for sprache, beschreibung, atelier in [("en", "Large grotesque line", "White space"), ("fr", "Grande ligne linéale", "Espace blanc"), ("es", "Gran línea de palo seco", "Espacio blanco"), ("de", "Große Grotesk-Zeile", "Weißer Raum")]:
        await p.evaluate("l => P.setze({ sprache: l })", sprache)
        # Die Gruppe heißt in jeder Sprache anders; die Karten tragen ihre Kennung.
        karten = p.locator(".web-themes")
        await expect(karten.locator('[data-theme-kennung="linie"]')).to_contain_text("Linie")
        await expect(karten.locator('[data-theme-kennung="linie"]')).to_contain_text(beschreibung)
        await expect(karten.locator('[data-theme-kennung="sentimental"]')).to_contain_text("Sentimental")
        await expect(karten.locator('[data-theme-kennung="atelier"]')).to_contain_text(atelier)
        await expect(karten.locator('[data-theme-kennung="portfolio"]')).to_contain_text("Portfolio")
    ohne_fehler("Namen in vier Sprachen")
    schritt("Die sechs Themes in Deutsch, Englisch, Französisch und Spanisch")

    # ------------------------------------------------ 8e. Vorschau mit dem Renderer der Website
    await p.goto(adresse(basis, "website", "aussehen"))
    await expect(p.locator(".pb-seitenkopf h1")).to_have_text("Aussehen")
    await bereit(p)
    # Im Seitenkopf steht keine zweite Vorschau; die ganze öffnet ein Knopf am Kopf der Vorschau.
    await expect(p.locator('[data-k^="web-vorschau-oeffnen"]')).to_have_count(0)
    await p.locator('[data-k="wae-vorschau-gross"]').click()
    vorschau = p.locator('[data-k="web-vorschau"]')
    await expect(vorschau).to_be_visible()
    iframe = p.locator('iframe[data-k="web-vorschau-iframe"]')
    await expect(iframe).to_be_visible()
    await expect(iframe).to_have_attribute("src", "/_entwurf/?farbmodus=hell")
    await expect(iframe).to_have_attribute("title", re.compile("Vorschau der Website: Entwurf"))
    await expect(p.frame_locator('iframe[data-k="web-vorschau-iframe"]').locator("[data-pfad]")).to_have_attribute("data-pfad", "/_entwurf/")
    await expect(p.locator('[data-k="web-vorschau-hinweis"]')).to_contain_text("bleibt auf diesem Rechner")
    await expect(p.locator('[data-k="web-vorschau-tab"]')).to_have_attribute("href", "/_entwurf/")
    await foto("vorschau-entwurf")
    # Das iframe lädt beim Zeichnen nicht neu (es liegt außerhalb des gezeichneten Baums).
    await p.evaluate("() => { document.querySelector('iframe[data-k=\"web-vorschau-iframe\"]').dataset.merker = 'eins'; P.planen(); }")
    await bereit(p)
    await expect(iframe).to_have_attribute("data-merker", "eins")
    await p.locator('[data-k="web-vorschau-geraet-smartphone"]').click()
    await expect(p.locator('[data-k="web-vorschau-geraet-smartphone"]')).to_have_attribute("aria-pressed", "true")
    breite = await iframe.evaluate("i => i.getBoundingClientRect().width")
    assert 380 <= breite <= 392, breite
    await p.locator('[data-k="web-vorschau-fassung-veroeffentlicht"]').click()
    await expect(iframe).to_have_attribute("src", "/?farbmodus=hell")
    await expect(p.locator('[data-k="web-vorschau-hinweis"]')).to_contain_text("wie Besucherinnen und Besucher")
    await foto("vorschau-veroeffentlicht-smartphone")
    await p.locator('[data-k="web-vorschau-fassung-entwurf"]').click()
    await p.set_viewport_size({"width": 390, "height": 844})
    await expect(vorschau).to_be_visible()
    breite = await p.evaluate("document.documentElement.scrollWidth")
    assert breite <= 391, breite
    # Ab 0.5.0 eine Seite im Rahmen: das iframe beginnt unter dem Hinweis, nichts liegt darüber.
    # Nach dem Wechsel der Breite zeichnet die Oberfläche neu; solange ist der Rahmen kurz ausgeblendet und
    # misst 0. Es zählt die Lage, in der er stehen bleibt.
    await expect(iframe).to_be_visible()
    await bereit(p)
    await expect(iframe).to_be_visible()
    oben = await iframe.evaluate("i => i.getBoundingClientRect().top")
    unten = await p.locator('[data-k="web-vorschau-hinweis"]').evaluate("l => l.getBoundingClientRect().bottom")
    assert oben >= unten - 1, (oben, unten)
    await foto("vorschau-390")
    # Auf dem Handy stehen die Aktionen des Seitenkopfs im Menü „…“.
    await p.locator('[data-k="web-vorschau-mehr"]').click()
    await p.locator('[data-k="web-vorschau-zurueck-menue"]').click()
    await expect(vorschau).to_have_count(0)
    await expect(p.locator(".web-vorschau-portal")).to_be_hidden()
    ohne_fehler("Vorschau")
    schritt("Vorschau mit dem Renderer der Website: iframe auf den Entwurf, kein Neuladen beim Zeichnen, Gerät und Fassung, 390 px, Zurück")
    await k.close()


async def beitragsschutz(b, basis):
    """Passwortgeschützte Beiträge (ab 0.4.0, eigener Browserkontext mit den Beispieldaten,
    docs/TEXTE.md; ab 1.0.0 verschlüsselt, E12): unter Veröffentlichen › Status „Mit Passwort
    schützen“ mit Feld und Bestätigung (Regel ab 12 Zeichen und Ungleichheit am Feld, aria-invalid,
    Enter schickt ab, Vorschlag aus vier Silbenwörtern), Option „Kurzbeschreibung trotzdem zeigen“,
    Passwort ändern (Esc gibt den Fokus zurück), Schutz entfernen mit Rückfrage; das Passwort steht
    nirgends im Zustand und erscheint nie wieder; Hinweis zur Wirkung; Chip „Passwortgeschützt“ in
    der Texte-Liste, auch unter „Beiträge“ (1440, 820, 390 px); Website ›
    Veröffentlichen nennt „mit Passwort geschützt“ und „Passwortschutz entfernt“; Schutz aus einer
    früheren Fassung („Passwort neu setzen“, Veröffentlichen verweigert); 390 und 320 px ohne
    waagrechte Bildlaufleiste."""
    k = await b.new_context(viewport={"width": 1440, "height": 900}, device_scale_factor=1, locale="de-DE")
    p = await k.new_page()
    fehler = []
    p.on("pageerror", lambda e: fehler.append("Skriptfehler: " + str(e)))
    p.on("console", lambda m: fehler.append("Konsole: " + m.text) if m.type == "error" and "403" not in m.text and "409" not in m.text and "422" not in m.text else None)

    def foto(name, **o):
        return p.screenshot(path=fotopfad("beitragsschutz-" + name + ".png"), **o)

    def ohne_fehler(wo):
        assert not fehler, "%s: %s" % (wo, fehler[:3])

    async def befehl(name, args):
        return await p.evaluate("([n, a]) => Verbindung.befehl(n, a).then(r => ({ok: true, r}), f => ({ok: false, code: f.code, feld: f.details && f.details.feld}))", [name, args])

    async def zeigen(sel):
        # Der Kern zeichnet neu; scrollen über das Element, das gerade da ist.
        await p.evaluate("s => { const e = document.querySelector(s); if (e) e.scrollIntoView({block: 'center'}); }", sel)
        await bereit(p)

    PW = "Lesesaal-Passwort-2026"
    await p.goto(adresse(basis) + "?neu")
    await expect(p.locator(".pb-nav")).to_be_visible()
    await p.goto(adresse(basis, "schreibwerkstatt", "texte", "t-stadtklima"))
    await angaben_oeffnen(p)
    teil = p.locator('[data-k="schutz-teil"]')
    await expect(teil).to_be_visible()
    await expect(p.locator('[data-k="schutz-zustand"]')).to_have_text("Nicht verschlüsselt")
    await expect(teil).to_contain_text("wirken mit der nächsten Veröffentlichung der Website")
    await zeigen('[data-k="schutz-teil"]')
    await foto("status-ungeschuetzt")

    # Setzen: Feld mit Bestätigung, Regeln am Feld.
    await p.locator('[data-k="schutz-setzen"]').click()
    fenster = p.get_by_role("dialog", name="Beitrag verschlüsseln")
    await expect(fenster).to_be_visible()
    await expect(p.locator('[data-k="schutz-pw"]')).to_be_focused()
    speichern = p.locator('[data-k="schutz-speichern"]')
    await expect(speichern).to_be_disabled()
    await expect(fenster).to_contain_text("Ohne Passwort lässt sich der Beitrag nicht entschlüsseln")
    await p.locator('[data-k="schutz-pw"]').fill("elf-Zeichen")
    await expect(fenster).to_contain_text("Noch zu kurz: mindestens 12 Zeichen.")
    await expect(p.locator('[data-k="schutz-pw"]')).to_have_attribute("aria-invalid", "true")
    await expect(p.locator('[data-k="schutz-pw"]')).to_have_accessible_description(re.compile("zu kurz"))
    # Vorschlag (ab 1.0.0): vier Silbenwörter aus crypto.getRandomValues, einmal lesbar zum
    # Abschreiben; in beiden Feldern, die verdeckt bleiben.
    silbe = "[bdfgkmnprstvz][aeiou][bdfgkmnprstvz][aeiou][bdfgkmnprstvz]"
    vorschlag_code = p.locator('[data-k="schutz-vorschlag-text"] code')
    await p.locator('[data-k="schutz-vorschlag"]').click()
    await expect(vorschlag_code).to_have_text(re.compile("^" + "-".join([silbe] * 4) + "$"))
    vorschlag = await vorschlag_code.text_content()
    await expect(p.locator('[data-k="schutz-pw"]')).to_have_value(vorschlag)
    await expect(p.locator('[data-k="schutz-pw2"]')).to_have_value(vorschlag)
    await expect(p.locator('[data-k="schutz-pw"]')).to_have_attribute("type", "password")
    await expect(speichern).to_be_enabled()
    await p.locator('[data-k="schutz-vorschlag"]').click()
    await expect(vorschlag_code).not_to_have_text(vorschlag)
    zweiter = await vorschlag_code.text_content()
    assert re.fullmatch("-".join([silbe] * 4), zweiter), zweiter
    await expect(p.locator('[data-k="schutz-pw"]')).to_have_value(zweiter)
    await bereit(p)
    await foto("dialog-vorschlag")
    await p.locator('[data-k="schutz-pw"]').fill(PW)
    await expect(p.locator('[data-k="schutz-vorschlag-text"]')).to_have_count(0)
    await p.locator('[data-k="schutz-pw2"]').fill(PW + "x")
    await expect(fenster).to_contain_text("stimmen nicht überein")
    await expect(p.locator('[data-k="schutz-pw2"]')).to_have_attribute("aria-invalid", "true")
    await expect(speichern).to_be_disabled()
    await p.locator('[data-k="schutz-pw2"]').fill(PW)
    await expect(speichern).to_be_enabled()
    await expect(p.locator('[data-k="schutz-kurz-wahl"]')).not_to_be_checked()
    await expect(fenster).to_contain_text("nächsten Veröffentlichung der Website")
    await bereit(p)
    await foto("dialog-setzen")
    await p.locator('[data-k="schutz-pw2"]').press("Enter")
    await expect(fenster).to_have_count(0)
    await expect(p.locator(".pb-toast")).to_contain_text("nächsten Veröffentlichung")
    await expect(p.locator('[data-k="schutz-zustand"]')).to_have_text("Verschlüsselt")
    await expect(p.locator('[data-k="schutz-zustand"]')).to_be_focused()
    await expect(teil).to_contain_text("Das Passwort wird nie angezeigt")
    z = await zustand(p)
    assert PW not in json.dumps(z), "Das Passwort steht im Zustand"
    t = text_von(z, "Stadtklima im Quartier")
    assert t["websiteSchutz"]["kurzZeigen"] is False, t["websiteSchutz"]
    kopf = await befehl("text_lesen", {"id": "t-stadtklima"})
    assert kopf["r"]["websiteSchutz"] == {"kurzZeigen": False}, kopf
    assert PW not in json.dumps(kopf)
    await foto("status-geschuetzt")
    ohne_fehler("Schutz setzen")
    schritt("Beitragsschutz: Passwort mit Bestätigung gesetzt (Regel und Ungleichheit am Feld), nie wieder angezeigt")

    # Option „Kurzbeschreibung trotzdem zeigen“.
    await teil.get_by_role("switch", name="Kurzbeschreibung trotzdem zeigen").click()
    await expect(teil.get_by_role("switch", name="Kurzbeschreibung trotzdem zeigen")).to_have_attribute("aria-checked", "true")
    assert text_von(await zustand(p), "Stadtklima im Quartier")["websiteSchutz"]["kurzZeigen"] is True

    # Ändern: Esc schließt und gibt den Fokus zurück; danach mit neuem Passwort.
    await p.locator('[data-k="schutz-aendern"]').click()
    aendern = p.get_by_role("dialog", name="Passwort ändern")
    await expect(aendern).to_be_visible()
    await expect(p.locator('[data-k="schutz-kurz-wahl"]')).to_be_checked()
    await p.keyboard.press("Escape")
    await expect(aendern).to_have_count(0)
    await expect(p.locator('[data-k="schutz-aendern"]')).to_be_focused()
    await p.locator('[data-k="schutz-aendern"]').click()
    await p.locator('[data-k="schutz-pw"]').fill("Ein-neues-Passwort")
    await p.locator('[data-k="schutz-pw2"]').fill("Ein-neues-Passwort")
    await p.locator('[data-k="schutz-speichern"]').click()
    await expect(aendern).to_have_count(0)
    await expect(p.locator(".pb-toast")).to_contain_text("gilt sofort für die erzeugte Website")
    stand = text_von(await zustand(p), "Stadtklima im Quartier")["websiteSchutz"]
    assert stand["stand"] == 2 and stand["kurzZeigen"] is True, stand
    # Direkt: zu kurz (11 Zeichen, ab 1.0.0 braucht es 12), mit Feld.
    r = await befehl("text_website_schutz_setzen", {"id": "t-stadtklima", "passwort": "elf-Zeichen"})
    assert r == {"ok": False, "code": "ungueltig", "feld": "passwort"}, r
    ohne_fehler("Schutz ändern")
    schritt("Beitragsschutz: Option Kurzbeschreibung, Passwort ändern (Esc, Fokus zurück)")

    # Alle Texte: Chip „Verschlüsselt“ neben dem Status der Zeile (bis 1.0.0 in der Kachel und im Reiter
    # „Website-Beiträge“; ab 1.0.0 eine Liste mit Chips für die Art).
    for px in (1440, 820, 390):
        await p.set_viewport_size({"width": px, "height": 900})
        await p.goto(adresse(basis, "schreibwerkstatt", "texte"))
        await texte_ansicht(p, "alle")
        zeile = p.locator(".tx-zeile", has_text="Stadtklima im Quartier")
        await expect(zeile.locator('[data-k="tx-schutz"]')).to_have_text("Verschlüsselt")
        await expect(zeile.locator('[data-k="tx-schutz"]')).to_be_visible()
        await expect(p.locator(".tx-zeile", has_text="Förderantrag 2027").locator('[data-k="tx-schutz"]')).to_have_count(0)
        await ohne_waagrecht(p, px, "Chip in der Texte-Liste %d px" % px)
        await zeigen('[data-k="tx-schutz"]')
        await foto("texte-chip-%d" % px)
        # Unter „Beiträge“ dieselbe Zeile mit demselben Chip.
        await texte_ansicht(p, "beitraege")
        eintrag = p.get_by_role("table", name="Texte").get_by_role("row").filter(has=p.locator('[data-k="tx-oeffnen-t-stadtklima"]'))
        await expect(eintrag.locator('[data-k="tx-schutz"]')).to_have_text("Verschlüsselt")
        await expect(eintrag.locator('[data-k="tx-schutz"]')).to_be_visible()
        await ohne_waagrecht(p, px, "Chip unter Beiträge %d px" % px)
        await bereit(p)
        await foto("website-beitraege-chip-%d" % px)
    await p.set_viewport_size({"width": 1440, "height": 900})

    # Das Fenster „Veröffentlichen“ nennt jede Änderung am Schutz; veröffentlicht wird mit seinem Knopf
    # (data-k="web-veroeffentlichen").
    async def aenderung(text, name):
        await zum_veroeffentlichen(p, basis)
        zeile = p.locator(".web-aenderung", has_text=text)
        await expect(zeile).to_be_visible()
        await expect(zeile).to_contain_text("„Stadtklima im Quartier“")
        # Nur die Fläche unter dem Kopf rollen (scrollIntoView rollte auch den Bereich darüber).
        await p.evaluate("""t => { const e = [...document.querySelectorAll('.web-aenderung')].find(x => x.textContent.includes(t)); const f = e && e.closest('.web-scroll');
          if (f) f.scrollTop += e.getBoundingClientRect().top - f.getBoundingClientRect().top - f.clientHeight / 3; else if (e) e.scrollIntoView({block: 'center'}); }""", text)
        await bereit(p)
        await foto("website-veroeffentlichen-" + name)

    async def veroeffentlichen():
        knopf = p.locator('[data-k="web-veroeffentlichen"]')
        await expect(knopf).to_be_enabled()
        await knopf.click()
        await expect(p.get_by_text(re.compile("^Veröffentlicht[.,] "))).to_be_visible()
        await p.reload()
        await p.locator('[data-k="veroeff-knopf"]').click()
        await expect(p.locator('[data-k="vf-alles"]')).to_be_visible()
        await expect(p.locator(".web-aenderung", has_text="Stadtklima im Quartier")).to_have_count(0)

    await aenderung("“ verschlüsselt", "neu")
    await veroeffentlichen()
    r = await befehl("text_website_schutz_setzen", {"id": "t-stadtklima", "passwort": "Noch-ein-Passwort-2026"})
    assert r["ok"], r
    await aenderung("Passwort geändert", "geaendert")
    await veroeffentlichen()
    r = await befehl("text_website_schutz_setzen", {"id": "t-stadtklima", "kurzZeigen": False})
    assert r["ok"], r
    await aenderung("Kurzbeschreibung des verschlüsselten Beitrags geändert", "kurz")
    await veroeffentlichen()
    ohne_fehler("Chip und Website")
    schritt("Beitragsschutz: Chip „Verschlüsselt“ in der Texte-Liste, auch unter „Beiträge“ (1440, 820, 390 px); das Fenster „Veröffentlichen“ nennt Schutz, neues Passwort und Kurzbeschreibung, veröffentlicht mit seinem Knopf")

    # Schutz aus einer früheren Fassung (ab 1.0.0, Migration 0002): „Passwort neu setzen“ im
    # Abschnitt (mit Warnung) und als Chip; das Veröffentlichen verweigert den Beitrag (409), bis
    # ein neues Passwort gesetzt ist.
    await p.evaluate("() => window.__PUBLISHER_ATTRAPPE__.testAendern(z => { z.texte.find(x => x.id === 't-stadtklima').websiteSchutz.neuSetzen = true; })")
    r = await befehl("website_veroeffentlichen", {})
    assert r["ok"] is False and r["code"] == "konflikt", r
    await p.goto(adresse(basis, "schreibwerkstatt", "texte"))
    await texte_ansicht(p, "alle")
    chip = p.locator(".tx-zeile", has_text="Stadtklima im Quartier").locator('[data-k="tx-schutz"]')
    await expect(chip).to_have_text("Passwort neu setzen")
    await expect(chip).to_have_attribute("data-neu-setzen", "1")
    await p.goto(adresse(basis, "schreibwerkstatt", "texte", "t-stadtklima"))
    await angaben_oeffnen(p)
    await expect(p.locator('[data-k="schutz-zustand"]')).to_have_text("Passwort neu setzen")
    await expect(p.locator('[data-k="schutz-neu-hinweis"]')).to_contain_text("Seit 1.0.0 geht er verschlüsselt hinaus")
    await zeigen('[data-k="schutz-teil"]')
    await foto("status-neu-setzen")
    await p.locator('[data-k="schutz-aendern"]').click()
    neu_setzen = p.get_by_role("dialog", name="Passwort neu setzen")
    await expect(neu_setzen).to_be_visible()
    await expect(neu_setzen).to_contain_text("Es darf das bisherige sein")
    await p.locator('[data-k="schutz-pw"]').fill(PW)
    await p.locator('[data-k="schutz-pw2"]').fill(PW)
    await expect(p.locator('[data-k="schutz-speichern"]')).to_have_text("Passwort setzen")
    await p.locator('[data-k="schutz-speichern"]').click()
    await expect(neu_setzen).to_have_count(0)
    await expect(p.locator(".pb-toast")).to_contain_text("neu gesetzt")
    await expect(p.locator('[data-k="schutz-zustand"]')).to_have_text("Verschlüsselt")
    await expect(p.locator('[data-k="schutz-neu-hinweis"]')).to_have_count(0)
    kopf = await befehl("text_lesen", {"id": "t-stadtklima"})
    assert kopf["r"]["websiteSchutz"] == {"kurzZeigen": False}, kopf
    await aenderung("Passwort geändert", "nach-neu-setzen")
    await veroeffentlichen()
    ohne_fehler("Passwort neu setzen")
    schritt("Beitragsschutz: Schutz aus einer früheren Fassung zeigt „Passwort neu setzen“ (Abschnitt mit Warnung, Chip); das Veröffentlichen verweigert ihn (409), ein neues Passwort beendet es")

    # Schmal: keine waagrechte Bildlaufleiste, Dialog passt.
    await p.goto(adresse(basis, "schreibwerkstatt", "texte", "t-stadtklima"))
    for px in (390, 320):
        await p.set_viewport_size({"width": px, "height": 800})
        await bereit(p)
        # Schmal ist das Seitenfeld ein Blatt von unten, das bis zum Seitenwechsel gilt.
        await angaben_oeffnen(p)
        await ohne_waagrecht(p, px, "Beitragsschutz %d px" % px)
    await zeigen('[data-k="schutz-teil"]')
    await foto("status-390")
    await p.locator('[data-k="schutz-aendern"]').click()
    await expect(p.get_by_role("dialog", name="Passwort ändern")).to_be_visible()
    await ohne_waagrecht(p, 320, "Dialog 320 px")
    await bereit(p)
    await foto("dialog-320")
    await p.keyboard.press("Escape")
    await p.set_viewport_size({"width": 1440, "height": 900})

    # Entfernen mit Rückfrage.
    await p.locator('[data-k="schutz-entfernen"]').click()
    frage = p.get_by_role("dialog", name="Verschlüsselung aufheben?")
    await expect(frage).to_be_visible()
    await expect(frage).to_contain_text("kann jede Person den Beitrag lesen")
    await bereit(p)
    await foto("dialog-entfernen")
    await p.locator('[data-k="schutz-entfernen-ja"]').click()
    await expect(frage).to_have_count(0)
    await expect(p.locator('[data-k="schutz-zustand"]')).to_have_text("Nicht verschlüsselt")
    assert text_von(await zustand(p), "Stadtklima im Quartier").get("websiteSchutz") is None
    await aenderung("Verschlüsselung aufgehoben", "entfernt")
    await expect(p.locator(".web-aenderung", has_text="“ verschlüsselt")).to_have_count(0)
    ohne_fehler("Schutz entfernen")
    schritt("Beitragsschutz: Schutz entfernen mit Rückfrage, 390 und 320 px")

    await k.close()


async def veroeffentlichen_spaete_antwort_040(b, basis):
    """Website › Veröffentlichen gegen eine verspätete Auffrischung (ab 0.4.0, eigener Browserkontext):
    Eine Auffrischung der Änderungsliste (wie nach dem Speichern einer Seite) hält die Attrappe an
    (berechnet vor der Veröffentlichung, ausgeliefert danach). Nach „Jetzt veröffentlichen“ bleibt die
    Liste leer und „Zuletzt veröffentlicht“ neu: Nur die jüngste Anfrage gilt (B.daten), und die Seite
    lädt nach dem Veröffentlichen selbst neu."""
    k = await b.new_context(viewport={"width": 1440, "height": 900}, device_scale_factor=1, locale="de-DE")
    p = await k.new_page()
    fehler = []
    p.on("pageerror", lambda e: fehler.append("Skriptfehler: " + str(e)))
    p.on("console", lambda m: fehler.append("Konsole: " + m.text) if m.type == "error" else None)
    await p.goto(adresse(basis) + "?neu")
    await expect(p.locator(".pb-nav")).to_be_visible()
    r = await p.evaluate("() => Verbindung.befehl('website_blog_setzen', {layout: 'raster'}).then(() => true, f => f.code)")
    assert r is True, r
    await zum_veroeffentlichen(p, basis)
    aenderung = p.locator(".web-aenderung", has_text="Blogeinstellungen geändert")
    await expect(aenderung).to_be_visible()
    zuletzt = p.locator('[data-k="wu-zuletzt"]')
    vorher = await zuletzt.inner_text()
    # Die nächste Auffrischung kommt erst nach 3 s an.
    await p.evaluate("() => window.__PUBLISHER_ATTRAPPE__.testVerzoegern('website_veroeffentlichung', 3000)")
    # Die Auffrischung direkt anstoßen, wie website.js nach dem Speichern einer Seite (bis zum Wegfall der
    # KI-Kennzeichnung über „Alle ohne KI-Text“).
    await p.evaluate("() => { B.daten('webVeroeff', 'website_veroeffentlichung', {}, true); }")
    # Die angehaltene Antwort ist jetzt berechnet (alter Stand, höchstens 0,2 s nach der Anfrage);
    # erst dann veröffentlichen.
    await p.wait_for_timeout(700)
    knopf = p.locator('[data-k="web-veroeffentlichen"]')
    await expect(knopf).to_be_enabled()
    await knopf.click()
    await expect(p.get_by_text(re.compile("^Veröffentlicht[.,] "))).to_be_visible()
    await expect(p.locator('[data-k="vf"]')).to_have_count(0)
    # Die verspätete Antwort kommt an; sie darf den neuen Stand nicht überschreiben.
    await p.wait_for_timeout(3200)
    await expect(p.locator('[data-k="wu-stand"]')).to_contain_text("Alles ist veröffentlicht.")
    assert await zuletzt.inner_text() != vorher, ("Zuletzt veröffentlicht", vorher)
    await p.locator('[data-k="veroeff-knopf"]').click()
    await expect(p.locator('[data-k="vf-alles"]')).to_be_visible()
    await expect(aenderung).to_have_count(0)
    await expect(knopf).to_be_disabled()
    assert not fehler, fehler[:3]
    schritt("Fenster „Veröffentlichen“: Eine Auffrischung, die vor der Veröffentlichung abging und danach ankommt, überschreibt den neuen Stand nicht (Übersicht „Alles ist veröffentlicht.“, „Zuletzt veröffentlicht“ neu, Liste leer)")
    await k.close()


async def veroeffentlichen_wartet_0250(b, basis):
    """„Jetzt veröffentlichen“ sichert zuerst offene Texte (ab Etappe 2c sind Seiten Texte, P.texteSichern;
    bis dahin wartete es auf die Sicherungen des Seiteneditors): Eine Eingabe im Text der Seite „Über
    mich“, deren Sicherung die Attrappe 3 s aufhält; veröffentlicht wird erst danach, und hinterher wartet
    nichts mehr."""
    k = await b.new_context(viewport={"width": 1440, "height": 900}, device_scale_factor=1, locale="de-DE")
    p = await k.new_page()
    ohne_fehler = fehlerprotokoll(p)
    await p.goto(adresse(basis) + "?neu")
    await expect(p.locator(".pb-nav")).to_be_visible()
    # Erst den veröffentlichten Stand festhalten (die Attrappe nimmt beim ersten Lesen den Beispielstand als
    # veröffentlicht), dann eine offene Änderung, damit „Jetzt veröffentlichen“ bereitsteht.
    await p.evaluate("() => Verbindung.befehl('website_veroeffentlichung', {})")
    await p.evaluate("() => window.__PUBLISHER_ATTRAPPE__.testAendern(z => { const t = z.texte.find(x => x.id === 'lehre'); t.titel = 'Lehre und Seminare'; t.revision += 1; })")
    await p.goto(adresse(basis, "schreibwerkstatt", "texte", "ueber"))
    await expect(p.locator(".ta-blatt")).to_be_visible()
    await p.evaluate("""() => { window.__gesendet = []; const alt = Verbindung.befehl;
      Verbindung.befehl = function (n, a) { window.__gesendet.push([n, Date.now()]); return alt.apply(this, arguments); }; }""")
    await p.evaluate("() => window.__PUBLISHER_ATTRAPPE__.testVerzoegern('text_speichern', 3000)")
    await p.locator("[data-blatt] [contenteditable]").nth(1).click()
    await p.keyboard.press("End")
    await p.keyboard.type(" Noch nicht gesichert.")
    await p.locator('[data-k="veroeff-knopf"]').click()
    knopf = p.locator('[data-k="web-veroeffentlichen"]')
    await expect(knopf).to_be_enabled()
    await knopf.click()
    await expect(p.get_by_text(re.compile("^Veröffentlicht[.,] "))).to_be_visible(timeout=15000)
    gesendet = await p.evaluate("() => window.__gesendet")
    speichern = [z for n, z in gesendet if n == "text_speichern"]
    veroeff = [z for n, z in gesendet if n == "website_veroeffentlichen"]
    assert speichern and len(veroeff) == 1 and veroeff[0] - speichern[0] >= 2500, ("erst nach der Sicherung", speichern, veroeff)
    await p.wait_for_timeout(800)
    await p.locator('[data-k="veroeff-knopf"]').click()
    await expect(p.locator('[data-k="vf-alles"]')).to_be_visible()
    assert "Noch nicht gesichert." in json.dumps(next(x for x in (await zustand(p))["texte"] if x["id"] == "ueber")["bloecke"], ensure_ascii=False)
    ohne_fehler("Veröffentlichen wartet")
    await k.close()
    schritt("„Jetzt veröffentlichen“ sichert zuerst den offenen Text einer Seite (3 s verzögert) und veröffentlicht erst danach; hinterher wartet nichts mehr")


# ------------------------------------------------ Website ab 0.5.0 (Paket W, docs/ENTWURF-0.5.0.md §5)
# Ab 0.18.0 als Spalte mit Karten, ab Etappe 4a Website › Angaben in Abschnitten. Je sichtbarem Kind eines
# Abschnitts: Abstand zur linken Innenkante, Breite, ob es eine Karte ist (Formular oder Gruppe), Rand und
# Innenabstand.
WSE_SPALTE_JS = """() => {
  const s = document.querySelector('.web-einst-seite');
  if (!s) return null;
  // Ab Gestaltung 2 steht die Spalte mittig: gemessen wird ab ihrem linken Rand.
  const cs = getComputedStyle(s), pl = parseFloat(cs.paddingLeft), innen = s.clientWidth - pl - parseFloat(cs.paddingRight);
  const links = s.getBoundingClientRect().left + pl + Math.max(0, (innen - 880) / 2);
  return [...s.querySelectorAll(':scope > section > *')].filter(e => e.getClientRects().length).map(e => { const r = e.getBoundingClientRect(), c = getComputedStyle(e);
    return { k: e.getAttribute('data-k'), klasse: e.className, karte: e.matches('.wse-form, .wse-gruppe'), l: r.left - links, w: r.width,
      rand: c.borderTopWidth + ' ' + c.borderTopStyle, innen: [c.paddingTop, c.paddingRight, c.paddingBottom, c.paddingLeft] }; });
}"""


async def website_050(b, basis):
    """Website ab 0.5.0 (Paket W; eigene Browserkontexte, Beispieldaten): Orte der Seitenleiste
    (Seiten, Aussehen, Angaben, Webspace; die alten Wege von Gestaltung und Blog führen zum passenden Reiter
    unter Aussehen oder zu den Seiten, der alte Weg einer Seite zu ihrem Text), Website › Angaben (Website mit
    Zähler und Sprache, ohne Knopf gespeichert, Zugriffsschutz), Favicon, Hinweis im Fußbereich; Tablet 820 px und Handy 390 px
    (iPhone 13)."""
    k = await b.new_context(viewport={"width": 1600, "height": 1000}, device_scale_factor=1, locale="de-DE")
    p = await k.new_page()
    fehler = []
    p.on("pageerror", lambda e: fehler.append("Skriptfehler: " + str(e)))
    p.on("console", lambda m: fehler.append("Konsole: " + m.text) if m.type == "error" else None)

    def foto(name, seite=None, **o):
        return (seite or p).screenshot(path=fotopfad("website-050-" + name + ".png"), **o)

    def ohne_fehler(wo):
        assert not fehler, "%s: %s" % (wo, fehler[:3])

    async def aktiv(seite=None):
        """Der aktive Ort (ab 0.25.0): Eintrag der Seitenleiste und Reiter im Seitenkopf, je ohne Vorsilbe."""
        return tuple(await (seite or p).evaluate("""() => { const a = document.querySelector('.pb-baum [aria-current="page"]'), r = document.querySelector('.pb-seitenkopf [data-k="reiter"] [aria-current="page"]');
          return [a ? a.dataset.k.replace(/^nav-/, '') : null, r ? r.dataset.k.replace(/^reiter-/, '') : null]; }"""))

    async def laden(weg, titel=None, seite=None):
        s = seite or p
        await s.goto(adresse(basis, *weg.split("/")))
        await expect(s.locator(".pb-seitenkopf h1")).to_be_visible()
        if titel:
            await expect(s.locator(".pb-seitenkopf h1")).to_have_text(titel)
        await expect(s.locator(".pb-laden")).to_have_count(0)
        await bereit(s)

    async def spalte(wo, karten):
        """Ab 0.18.0 steht Website › Angaben wie die Einstellungen in einer Spalte (ab Gestaltung 2 mittig):
        direkte Kinder höchstens 880 px breit, das Formular und jede Gruppe eine Karte (Rand 1 px,
        Innenabstand 24 px). `karten`: die Kennungen der Karten von oben nach unten (None für eine Gruppe
        ohne Kennung). Bei 1600 px füllen die Karten die Spalte ganz."""
        m = await p.evaluate(WSE_SPALTE_JS)
        assert m, (wo, "keine Seite .web-einst-seite")
        assert all(abs(x["l"]) <= 0.5 and x["w"] <= 880.5 for x in m), (wo, "Spalte von 880 px, mittig", m)
        k = [x for x in m if x["karte"]]
        assert [x["k"] for x in k] == karten, (wo, "Karten", m)
        assert all(x["rand"] == "1px solid" and x["innen"] == ["24px", "24px", "24px", "24px"] and abs(x["w"] - 880) <= 0.5 for x in k), (wo, "Karte", k)

    toast = p.locator(".pb-toast")
    await p.goto(adresse(basis) + "?neu")
    await expect(p.locator("nav.pb-nav")).to_be_visible()
    # ------------------------------------------------ Website in der Seitenleiste (ab 0.25.0: zwei Ebenen, Reiter im Seitenkopf)
    await laden("website", "Übersicht")
    leiste = (await nav_leiste(p))["website"]
    assert leiste == ["website-seiten", "website-aussehen", "website-angaben", "website-webspace"], leiste
    # Die Übersicht (ab 1.0.0 eigene Wurzel) hat keine Reiter.
    assert await aktiv() == ("uebersicht", None), await aktiv()
    await expect(p.locator('.pb-seitenkopf [data-k="reiter"], [data-k="reiter-wahl"]')).to_have_count(0)
    await krumen_sind(p, titel="Übersicht")
    # Veröffentlichen und „Zur Website“ stehen nicht mehr in der Leiste (E1); keine dritte Ebene.
    await expect(p.locator('nav.pb-nav [data-k="nav-website-veroeffentlichen"], nav.pb-nav a[href="/"]')).to_have_count(0)
    await expect(p.locator('nav.pb-nav .pb-baum [aria-level="3"]')).to_have_count(0)
    def AU(reiter):
        return ("website-aussehen", reiter)
    SE, A_, SEITEN = ("website-seiten", None), ("website-angaben", None), re.compile(r"^Seiten \(\d+\)$")
    # Die Vorschau ist ein versteckter Ort unter Website: Die Leiste zeigt den Bereich als aktiv.
    S, V = ("uebersicht", None), ("website", None)
    # Die Wege von Gestaltung und Blog führen zum passenden Reiter unter Aussehen, das Menü zu den Seiten.
    for weg, ort, titel, abschnitt in [("website/seiten", SE, SEITEN, None), ("website/aussehen", AU("theme"), "Aussehen", None),
                                       ("website/aussehen/farben", AU("farben"), "Aussehen", None), ("website/aussehen/kopf", AU("kopf"), "Aussehen", None),
                                       ("website/aussehen/blog", AU("blog"), "Aussehen", None), ("website/aussehen/fuss", AU("fuss"), "Aussehen", None),
                                       ("website/aussehen/gibt-es-nicht", AU("theme"), "Aussehen", None), ("website/gestaltung/menues", SE, SEITEN, None),
                                       ("website/gestaltung/kopf-fuss", AU("fuss"), "Aussehen", "wae-fuss"), ("website/gestaltung/themes", AU("theme"), "Aussehen", None),
                                       ("website/gestaltung/farben", AU("farben"), "Aussehen", "wae-farben"), ("website/gestaltung/logo", AU("kopf"), "Aussehen", "wae-logo"),
                                       ("website/gestaltung", AU("theme"), "Aussehen", None), ("website/blog", AU("blog"), "Aussehen", "wae-blog"), ("website/blog/layout", AU("blog"), "Aussehen", "wae-blog"),
                                       ("website/angaben", A_, "Angaben", None), ("website/kontaktformular", A_, "Angaben", None), ("website/kontaktformular/datenschutz", A_, "Angaben", None),
                                       ("website/veroeffentlichen", S, "Übersicht", None), ("website/einstellungen", A_, "Angaben", None),
                                       ("website/einstellungen/zugriff", A_, "Angaben", None),
                                       ("website/einstellungen/favicon", AU("kopf"), "Aussehen", "web-favicon"),
                                       ("website/vorschau/start", V, "Startseite", None), ("website/gibt-es-nicht", S, "Übersicht", None)]:
        await laden(weg, titel)
        assert await aktiv() == ort, (weg, await aktiv())
        if abschnitt:
            await expect(p.locator('[data-k="%s"]' % abschnitt)).to_be_in_viewport()
        assert await p.evaluate("document.documentElement.scrollWidth") <= 1601, weg
    await krumen_sind(p, titel="Übersicht")
    await laden("website/vorschau/start", "Startseite")
    await krumen_sind(p, "Website", "Vorschau", titel="Startseite")
    # Ein Weg aus der Zeit der Seitenliste führt zum Text der Seite.
    await p.goto(adresse(basis, "website", "seiten", "start"))
    await expect(p).to_have_url(adresse(basis, "schreibwerkstatt", "texte", "start"))
    await expect(p.locator(".ta-blatt")).to_be_visible()
    # Ein Lesezeichen aus der Zeit vor den Pfaden (Anker) erreicht den Server nicht; mit einem Weg, den es ab
    # 0.25.0 nicht mehr gibt, landet es auf der Übersicht der Website statt auf einer leeren Seite. Ab 1.0.0 ist
    # sie die Startseite und hat die Adresse /admin/ (wie der Eintrag der Seitenleiste).
    await p.goto(adresse(basis) + "#/website/menues")
    await expect(p).to_have_url(adresse(basis))
    await expect(p.locator(".pb-seitenkopf h1")).to_have_text("Übersicht")
    ohne_fehler("Baum der Website")
    schritt("Website in der Seitenleiste: Seiten, Aussehen, Angaben, Webspace, ohne dritte Ebene; Aussehen mit fünf Reitern, jeder mit eigener Adresse; alte Wege von Gestaltung und Blog springen zum Reiter und Abschnitt unter Aussehen, das Menü zu den Seiten, die von Kontaktformular und Einstellungen zu den Angaben, ein alter Weg einer Seite zu ihrem Text")

    # ------------------------------------------------ Website › Angaben: Website (Name, Adresse, Beschreibung, Sprache)
    await laden("website/angaben", "Angaben")
    await krumen_sind(p, "Website", titel="Angaben")
    await spalte("Angaben", ["ws-form", "an-form", None, None, "ws-zugriff-karte", "wan-wartung-karte"])
    # Eine Website hat genau eine Sprache (E33): kein Hinweis auf weitere Sprachen (ws-zu-sprachen) und
    # keine Kurzbeschreibung je Sprache. Ab Etappe 4a steht die Sprache im selben Formular.
    await expect(p.locator('[data-k="ws-zu-sprachen"]')).to_have_count(0)
    await expect(p.locator('[data-k^="ws-beschreibung-"], [data-k^="ws-zaehler-"]')).to_have_count(0)
    await expect(p.locator('.pb-seitenkopf [data-k="reiter"]')).to_have_count(0)
    name, adr = p.locator('[data-k="ws-name"]'), p.locator('[data-k="ws-adresse"]')
    beschreibung, zaehler, stand = p.locator('[data-k="ws-beschreibung"]'), p.locator('[data-k="ws-zaehler"]'), p.locator('[data-k="wan-stand"]')
    await expect(name).to_have_value("Alex Beispiel")
    await expect(adr).to_have_value("https://beispiel.example.org")
    # Alles speichert sich selbst: keine Knöpfe dafür, der Seitenkopf sagt den Stand.
    await expect(p.locator('[data-k="ws-speichern"], [data-k="ws-verwerfen"]')).to_have_count(0)
    await expect(stand).to_have_text("Gespeichert")
    # Ab 1.0.0 ohne Betrieb mit Docker (docs/UMBAU.md, 3): Der Hinweis an der Adresse, nach einem Wechsel der
    # Domain das Installationsskript (installieren.sh) erneut auszuführen, entfällt mit dem Skript.
    await expect(p.locator('[data-k="ws-form"]')).not_to_contain_text("installieren.sh")
    await expect(p.locator('[data-k="ws-form"]')).not_to_contain_text("Installationsskript")
    await beschreibung.fill("Stadtklima " * 16)
    await expect(zaehler).to_have_text("176 / 160")
    await expect(zaehler).to_have_attribute("data-ueber", "1")
    await beschreibung.fill("Messnetz, Texte und Lehre zum Stadtklima im Quartier.")
    await expect(zaehler).to_have_text("53 / 160")
    await name.fill("Stadtklima Beispiel")
    await adr.fill("https://neu.example.org/")
    await adr.press("Tab")
    await warte_auf(p, "z.website.adresse === 'neu.example.org'")
    await expect(stand).to_have_text("Gespeichert")
    w = (await zustand(p))["website"]
    assert (w["name"], w["sprache"], w["adresse"], w["beschreibung"]) == ("Stadtklima Beispiel", "de", "neu.example.org", "Messnetz, Texte und Lehre zum Stadtklima im Quartier."), w
    await expect(adr).to_have_value("https://neu.example.org")
    await foto("angaben-website")
    sprache = p.locator('[data-k="ws-sprache"]')
    await expect(sprache).to_have_value("de")
    # Eine Auswahl gilt sofort, auch nach dem Neuladen; danach zurück.
    await sprache.select_option("en")
    await warte_auf(p, "z.website.sprache === 'en'")
    await expect(stand).to_have_text("Gespeichert")
    await laden("website/angaben", "Angaben")
    await expect(sprache).to_have_value("en")
    await expect(name).to_have_value("Stadtklima Beispiel")
    await sprache.select_option("de")
    await warte_auf(p, "z.website.sprache === 'de'")
    ohne_fehler("Angaben: Website")
    schritt("Website › Angaben: Name, Adresse, Beschreibung mit Zähler und Sprache speichern sich selbst und stehen nach dem Neuladen da")

    # ------------------------------------------------ Zugriffsschutz, Favicon, Hinweis im Fußbereich
    await laden("website/einstellungen/zugriff", "Angaben")
    await expect(p).to_have_url(adresse(basis, "website", "angaben"))
    zugriff = p.locator('[data-k="web-zugriff"]')
    await expect(p.locator('section[data-k="wan-zugriff"] > div.wse-gruppe[data-k="ws-zugriff-karte"] [data-k="web-zugriff"]')).to_have_count(1)
    await expect(p.locator('section[data-k="wan-zugriff"]')).to_be_in_viewport()
    await expect(zugriff.get_by_role("radio")).to_have_count(2)
    await zugriff.get_by_role("radio", name="Passwortgeschützt").click()
    # Ab 1.0.0 (E13): HTTP-Anmeldung mit Anmeldename, 12 Zeichen bis 72 Bytes (bcrypt), Vorschlag.
    await expect(zugriff).to_contain_text("HTTP-Anmeldung über .htaccess")
    name_feld, pw_feld = p.locator('[data-k="web-zugriff-name"]'), p.locator('[data-k="web-zugriff-pw"]')
    setzen = p.get_by_role("button", name="Passwort setzen", exact=True)
    await expect(name_feld).to_have_value("gast")
    await pw_feld.fill("geheim-2026")
    await expect(zugriff).to_contain_text("Noch zu kurz: mindestens 12 Zeichen.")
    await expect(pw_feld).to_have_attribute("aria-invalid", "true")
    await expect(setzen).to_be_disabled()
    await pw_feld.fill("ä" * 37)
    await expect(zugriff).to_contain_text("Zu lang: höchstens 72 Bytes.")
    await expect(setzen).to_be_disabled()
    await name_feld.fill("zwei worte")
    await expect(zugriff).to_contain_text("Der Anmeldename braucht 1 bis 64 Zeichen")
    await expect(name_feld).to_have_attribute("aria-invalid", "true")
    await name_feld.fill("freunde")
    await p.locator('[data-k="web-zugriff-vorschlag"]').click()
    silbe = "[bdfgkmnprstvz][aeiou][bdfgkmnprstvz][aeiou][bdfgkmnprstvz]"
    vorschlag_code = p.locator('[data-k="web-zugriff-vorschlag-text"] code')
    await expect(vorschlag_code).to_have_text(re.compile("^" + "-".join([silbe] * 4) + "$"))
    vorschlag = await vorschlag_code.text_content()
    await expect(pw_feld).to_have_value(vorschlag)
    await expect(setzen).to_be_enabled()
    await bereit(p)
    await foto("einstellungen-zugriff-formular")
    await pw_feld.press("Enter")
    await expect(toast).to_contain_text("Passwortschutz für die Website aktiv.")
    await warte_auf(p, "z.website.zugriff === 'passwort'")
    await expect(zugriff.get_by_role("radio", name="Passwortgeschützt")).to_have_attribute("aria-checked", "true")
    await expect(zugriff).to_contain_text("Ein Passwort ist gesetzt. Anmeldename: freunde.")
    await expect(p.locator('[data-k="web-zugriff-vorschlag-text"]')).to_have_count(0)
    assert vorschlag not in json.dumps(await zustand(p)), "Das Passwort steht im Zustand"
    await foto("einstellungen-zugriff")
    await zugriff.get_by_role("radio", name="Öffentlich").click()
    await warte_auf(p, "z.website.zugriff === 'oeffentlich'")
    await laden("website/einstellungen/favicon", "Aussehen")
    await expect(p.locator('[data-k="web-favicon"]')).to_contain_text("Noch kein Favicon.")
    await expect(p.locator('[data-k="web-favicon-datei"]')).to_be_attached()
    await foto("einstellungen-favicon")
    # Der Hinweis im Fuß wirkt sofort; die Vorschau neben den Abschnitten lädt danach neu.
    await p.locator('[data-k="reiter-fuss"]').click()
    hinweis = p.get_by_role("switch", name="„Publisher by SlowAutomatics“ im Fußbereich der Website zeigen")
    live = p.locator('iframe[data-k="web-vorschau-iframe"]')
    await expect(live).to_be_visible()
    await expect(hinweis).to_have_attribute("aria-checked", "true")
    await live.evaluate("i => { window.__ladungen = 0; i.addEventListener('load', () => { window.__ladungen++; }); }")
    await hinweis.click()
    await expect(toast).to_contain_text("Hinweis im Fußbereich aus")
    await p.wait_for_function("() => window.__ladungen >= 1")
    assert (await zustand(p))["website"]["publisherHinweis"] is False
    await hinweis.click()
    await expect(toast).to_contain_text("Hinweis im Fußbereich an")
    ohne_fehler("Zugriff, Favicon, Hinweis")
    schritt("Website › Angaben › Zugriff (Passwort setzen, wieder öffentlich; der alte Weg springt hin), Favicon und Hinweis im Fußbereich unter Aussehen, sofort mit neu geladener Vorschau")
    await k.close()

    # ------------------------------------------------ Tablet 820 px und Handy 390 px: ohne waagrechte Bildlaufleiste
    kt = await b.new_context(viewport={"width": 820, "height": 1180}, device_scale_factor=1, has_touch=True, locale="de-DE")
    t = await kt.new_page()
    t.on("pageerror", lambda e: fehler.append("Skriptfehler: " + str(e)))
    await t.goto(adresse(basis) + "?neu")
    for weg in ("website", "website/seiten", "website/aussehen", "website/aussehen/farben", "website/aussehen/kopf", "website/aussehen/blog", "website/aussehen/fuss",
                "website/angaben", "website/webspace", "website/vorschau"):
        await laden(weg, None, t)
        assert await t.evaluate("document.documentElement.scrollWidth") <= 821, weg
    await kt.close()
    ohne_fehler("Tablet")
    schritt("Tablet 820 px: alle Website-Seiten ohne waagrechte Bildlaufleiste")

    kh = await b.new_context(viewport={"width": 390, "height": 844}, device_scale_factor=3, is_mobile=True, has_touch=True, locale="de-DE")
    h = await kh.new_page()
    h.on("pageerror", lambda e: fehler.append("Skriptfehler: " + str(e)))
    await h.goto(adresse(basis) + "?neu")
    leiste_js = "() => [...document.querySelectorAll('.pb-werkzeuge .btn')].map(e => { const b = e.getBoundingClientRect(); return [b.left, b.right]; })"
    for weg in ("website", "website/seiten", "website/aussehen", "website/aussehen/farben", "website/aussehen/kopf", "website/aussehen/blog", "website/aussehen/fuss",
                "website/angaben", "website/webspace", "website/vorschau"):
        await laden(weg, None, h)
        assert await h.evaluate("document.documentElement.scrollWidth") <= 391, weg
        leiste = await h.evaluate(leiste_js)
        assert all(leiste[i][1] <= leiste[i + 1][0] for i in range(len(leiste) - 1)) and (not leiste or leiste[-1][1] <= 390 - 15), (weg, leiste)
        await foto("handy-" + weg.replace("/", "-"), h)
    await expect(h.locator('[data-k="web-vorschau-geraet"]')).to_have_count(0)
    await kh.close()
    ohne_fehler("Handy")
    schritt("Handy 390 px: alle Website-Seiten ohne waagrechtes Scrollen, Werkzeuge ohne Überlappung")


async def veroeffentlichung_051(b, basis):
    """Veröffentlichung eines Texts ab Etappe 1 (docs/VEREINFACHUNG.md, V2; ab Etappe 2c die Wahl „Wo
    erscheint der Text?“): „Beitrag im Blog“ mit dem, was wartet, ein Doppelklick ergibt einen Auftrag, der Weg zum Fenster
    „Veröffentlichen“ mit Häkchen, eine spätere Revision wartet wieder; Anker, Herkunft und Verlauf,
    mobile Auswahl."""
    k = await b.new_context(viewport={"width": 1440, "height": 1000}, locale="de-DE")
    p = await k.new_page()
    fehler = []
    p.on("pageerror", lambda f: fehler.append(str(f)))
    schalter, wartet = p.locator('[data-k="ei-ort-beitrag"]'), p.locator('[data-k="ei-wartet"]')
    try:
        await p.goto(adresse(basis) + "?neu")
        await expect(p.locator(".pb-seitentitel")).to_be_visible()
        tid = await p.evaluate("async () => (await Verbindung.befehl('text_anlegen', {titel:'Prüfbarer Veröffentlichungsablauf',bloecke:[{art:'absatz',text:'Dieser Beispielsatz wird bewusst veröffentlicht.'}]})).id")
        await p.goto(adresse(basis, "schreibwerkstatt", "texte", tid))
        await angaben_oeffnen(p)
        await expect(schalter).not_to_be_checked()
        await expect(p.locator('[data-k="ei-ort-hier"]')).to_be_checked()
        await expect(wartet).to_have_count(0)
        # Die rechte Seitenleiste in den vier Oberflächensprachen (ab Etappe 2d das Seitenfeld „Angaben“; bis
        # dahin ein eigener Teil mit Ankern). Ab 1.0.0 nennt sie ihr Name für Vorlesende.
        for sprache, name in (("de", "Angaben"), ("en", "Details"), ("fr", "Informations"), ("es", "Datos")):
            await p.evaluate("sprache => P.setze({sprache})", sprache)
            await expect(p.locator("aside#text-kontext")).to_have_attribute("aria-label", name)
            await expect(schalter).to_be_enabled()
        await p.evaluate("P.setze({sprache:'de'})")
        # Ein schneller zweiter Klick darf keinen zweiten Auftrag erzeugen: Solange der erste läuft,
        # ist die Wahl gesperrt.
        await p.evaluate("() => { window.__ver051 = {schreiben:0}; __PUBLISHER_ATTRAPPE__.testVerzoegern('text_website_setzen',900); const original=Verbindung.befehl; Verbindung.befehl=function(n,a,o){if(n==='text_website_setzen')__ver051.schreiben++;return original(n,a,o);}; }")
        # Die Sperre im Browser selbst beobachten, bei jeder Änderung im Dokument: Unter Last fragte Playwright
        # sonst erst nach, als der verzögerte Auftrag (900 ms) schon fertig war, und auch Bilder fallen dann aus.
        # Geklickt wird das Feld, das jetzt im Dokument steht: Der Sprachwechsel oben zeichnet neu, und ein
        # Klick auf das ersetzte Feld löste nichts aus.
        gesperrt = await schalter.evaluate("""e => new Promise(fertig => {
          const k = e.getAttribute('data-k'), jetzt = () => document.querySelector('[data-k="' + k + '"]');
          const sehen = () => { const x = jetzt(); return !!(x && x.matches(':disabled')); };
          const beob = new MutationObserver(() => { if (sehen()) ende(true); });
          const ende = w => { beob.disconnect(); clearTimeout(uhr); fertig(w); };
          const uhr = setTimeout(() => ende(sehen()), 850);
          beob.observe(document, { subtree: true, childList: true, attributes: true, attributeFilter: ['disabled'] });
          jetzt().click(); jetzt().click();
          if (sehen()) ende(true);
        })""")
        assert gesperrt, "die Wahl ist gesperrt, solange der erste Auftrag läuft"
        await expect(schalter).to_be_enabled()
        assert await p.evaluate("__ver051.schreiben") == 1
        await expect(schalter).to_be_checked()
        # Beitrag im Blog heißt: Es wartet, bis „Veröffentlichen“ oben rechts es mitnimmt. Einen zweiten
        # Knopf dafür gibt es in der Seitenleiste ab 1.0.0 nicht mehr.
        await expect(wartet).to_have_attribute("data-aenderung", "neu")
        await warte_auf(p, "z.texte.some(t => t.id === a[0] && t.ort === 'beitrag' && !t.veroeffentlicht)", tid)
        await expect(p.locator('[data-k="ei-zum-veroeffentlichen"]')).to_have_count(0)
        await p.locator('[data-k="veroeff-knopf"]').click()
        haken = p.locator('[data-k="vf-haken-%s"]' % tid)
        await expect(haken).to_be_checked()
        # Ohne Häkchen bleibt er zurück; dann gibt es nichts zu veröffentlichen.
        await haken.uncheck()
        await expect(p.locator('[data-k="vf-text-%s"]' % tid)).to_contain_text("zurückgehalten")
        await expect(p.locator('[data-k="web-veroeffentlichen"]')).to_be_disabled()
        await haken.check()
        await p.locator('[data-k="web-veroeffentlichen"]').click()
        await expect(p.get_by_text(re.compile("^Veröffentlicht[.,] "))).to_be_visible()
        await expect(p.locator('[data-k="vf"]')).to_have_count(0)
        await expect(p.locator('[data-k="veroeff-knopf"]')).to_be_focused()
        # Ab 1.0.0 steht der Stand als Zeichen hinter dem Titel in der Kopfzeile (bis dahin oben im Seitenfeld).
        await expect(p.locator('.pb-krumen [data-k="text-website-stand"]')).to_have_attribute("data-wert", "online")
        await expect(p.locator('[data-k="text-website-stand"]')).to_have_accessible_name("Auf Website veröffentlicht")
        await expect(p.locator('.ei-status-zeile, [data-k="ei-vk-text"]')).to_have_count(0)
        await expect(wartet).to_have_count(0)
        # Eine spätere Revision wartet wieder, bis veröffentlicht wird.
        await p.evaluate("async id => { const t=await Verbindung.befehl('text_lesen',{id}); await Verbindung.befehl('text_speichern',{id,revision:t.revision,bloecke:t.bloecke.concat([{art:'absatz',text:'Neue Arbeitsrevision nach dem Veröffentlichen.'}])}); }", tid)
        await p.reload()
        await expect(wartet).to_have_attribute("data-aenderung", "revision")
        await expect(p.locator('[data-k="text-website-stand"]')).to_have_attribute("data-wert", "online")
        # Herkunft und Verlauf: aus dem Fenster „Versionen“ unter „Mehr“; Esc gibt den Fokus an „Mehr“.
        await versionen_oeffnen(p)
        await p.locator('[data-k="text-herkunft-verlauf"]').click()
        await expect(p.get_by_role("dialog")).to_have_count(1)
        await expect(p.locator('[data-k="ei-verlauf-fenster"]')).to_be_visible()
        await p.keyboard.press("Escape")
        await expect(p.get_by_role("dialog")).to_have_count(0)
        await expect(p.locator('[data-k="text-band-mehr"]')).to_be_focused()
        # In der Liste der Texte öffnet das Menü ⋯ der Zeile den Verlauf (bis 1.0.0 ein Symbol an der Kachel
        # mit einer Kurzübersicht; die Kacheln gibt es nicht mehr).
        await p.goto(adresse(basis, "schreibwerkstatt", "texte"))
        await expect(p.locator('[data-k^="ei-vk-"], .ei-pop')).to_have_count(0)
        mehr = p.locator('[data-k="tx-mehr-%s"]' % tid)
        await mehr.click()
        # Auf dem CI-Chromium 141 war das Zeichnen nach dem Klick zeitweise langsamer als der Test. Der Test
        # verzögert das Zeichnen hier absichtlich (wie ein langsamer Rechner) und wartet auf das Fenster
        # selbst und seinen Fokus (Untersuchung in #30).
        await p.evaluate("() => { const r = window.requestAnimationFrame; window.__rafOriginal = r; window.requestAnimationFrame = f => r.call(window, t => setTimeout(() => f(t), 80)); }")
        await p.get_by_role("menuitem", name="Verlauf").click()
        fenster = p.locator('[data-k="ei-verlauf-fenster"]')
        await expect(fenster).to_be_visible()
        await expect(fenster).to_have_attribute("role", "dialog")
        await expect(p.locator('[data-k="ei-verlauf-fenster-zu"]')).to_be_focused()
        await expect(p.get_by_role("menu")).to_have_count(0)
        await expect(p.get_by_role("dialog")).to_have_count(1)
        await expect(fenster.get_by_role("row")).not_to_have_count(0)
        await p.keyboard.press("Escape")
        await expect(fenster).to_have_count(0)
        await expect(mehr).to_be_focused()
        await p.evaluate("() => { window.requestAnimationFrame = window.__rafOriginal; }")
        # Die Rückgabe des Fokus öffnet das Menü nicht wieder.
        await expect(mehr).to_have_attribute("aria-expanded", "false")
        await expect(p.get_by_role("menu")).to_have_count(0)
        await p.goto(adresse(basis, "schreibwerkstatt", "texte", tid))
        for breite in (390, 320):
            await p.set_viewport_size({"width": breite, "height": 844})
            await bereit(p)  # erst neu gezeichnet, dann sagt der Klappknopf, ob die Leiste offen ist
            await angaben_oeffnen(p)
            await expect(schalter).to_be_visible()
            await ohne_waagrecht(p, breite, "Seitenfeld %d px" % breite)
        assert not fehler, fehler
    finally:
        await k.close()
    schritt("Veröffentlichung eines Texts (ab Etappe 1): „Beitrag im Blog“ ohne Freigabe, Doppelklick nur ein Auftrag, was wartet mit Weg zum Fenster „Veröffentlichen“ (Häkchen, zurückgehalten), eine spätere Revision wartet wieder, Desktopanker (Herkunft und Verlauf) und mobile Auswahl, vier Sprachen")


# ------------------------------------------------------------ Website und Bibliothek ab 0.25.0 (Paket W, ENTWURF-0.25.0 E12)
# Der Seitenkopf nach E4: Titel, Reiter und die Hauptaktion in einer Zeile, die Hauptaktion rechts außen
# (danach höchstens „⋯“), Sekundäraktionen gleich links daneben statt in der Mitte; die Reiter brechen nicht um.
KOPF_W_JS = """() => {
  const k = document.querySelector('.pb-seitenkopf'), sicht = e => !!e && e.getClientRects().length > 0 && getComputedStyle(e).display !== 'none' && getComputedStyle(e).visibility !== 'hidden';
  const r = e => { if (!sicht(e)) return null; const b = e.getBoundingClientRect(); return { l: b.left, r: b.right, t: b.top, b: b.bottom, m: b.top + b.height / 2 }; };
  const eintraege = [...k.querySelectorAll(':scope > .pb-reiter .pb-reiter-eintrag')], reiter = eintraege.map(e => e.getBoundingClientRect().top);
  const kr = k.getBoundingClientRect(), cs = getComputedStyle(k), leiste = k.querySelector(':scope > .pb-reiter'), lr = leiste && leiste.getBoundingClientRect();
  return { innen: kr.right - parseFloat(cs.paddingRight), titel: r(k.querySelector(':scope > .pb-seitentitel')), reiter: r(leiste),
    reiterZeilen: reiter.length ? Math.max(...reiter) - Math.min(...reiter) : 0, reiterZeile: k.hasAttribute('data-reiter-zeile'),
    // Ab 0.25.1: Reiter, die ihre Leiste (oder der Kopf) abschneidet, auch unsichtbar gerollte.
    reiterAbgeschnitten: eintraege.filter(e => { const b = e.getBoundingClientRect(); return b.left < lr.left - 1 || b.right > lr.right + 1 || b.right > kr.right - parseFloat(cs.paddingRight) + 1; }).map(e => e.textContent.trim()),
    aktionen: [...k.querySelectorAll(':scope > .pb-seitenaktionen > *')].map(r).filter(Boolean), primaer: r(k.querySelector(':scope > .pb-primaer')),
    primaerText: ((k.querySelector(':scope > .pb-primaer') || {}).textContent || '').replace(/\\s+/g, ' ').trim(), mehr: r(k.querySelector(':scope > .pb-seite-mehr')),
    stand: r(k.querySelector(':scope > .pb-stand')),
    doc: document.documentElement.scrollWidth, vw: innerWidth };
}"""


async def kopf_rechts(p, wo):
    """Prüft den Seitenkopf nach KOPF_W_JS und gibt die Messung zurück."""
    m = await p.evaluate(KOPF_W_JS)
    t, pr = m["titel"], m["primaer"]
    assert t, (wo, "Titel", m)
    # Ab Etappe 1 hat nicht jeder Kopf eine Hauptaktion („Veröffentlichen“ steht oben rechts in der
    # Kopfzeile); dann steht die letzte Aktion rechts außen, oder der Speicherstand, wenn er in der Zeile steht.
    zeile = m["aktionen"] + ([m["stand"]] if m["stand"] and abs(m["stand"]["m"] - t["m"]) <= 3 else [])
    rechts = pr or (max(zeile, key=lambda a: a["r"]) if zeile else None)
    if rechts:
        assert abs(rechts["m"] - t["m"]) <= 3, (wo, "Hauptaktion in der Zeile des Titels", m)
        ende = m["mehr"]["r"] if m["mehr"] and m["mehr"]["l"] >= rechts["r"] - 1 else rechts["r"]
        assert abs(ende - m["innen"]) <= 1.5, (wo, "Hauptaktion (oder „⋯“ danach) rechts außen", m)
    for a in m["aktionen"]:
        assert abs(a["m"] - t["m"]) <= 3 and (not pr or a["r"] <= pr["l"] + 0.5), (wo, "Sekundäraktion in der Zeile, links der Hauptaktion", a, m)
    if pr and m["aktionen"]:
        assert pr["l"] - max(a["r"] for a in m["aktionen"]) <= 16, (wo, "Sekundäraktionen gleich neben der Hauptaktion, nicht in der Mitte", m)
    if m["reiter"]:
        assert not m["reiterAbgeschnitten"], (wo, "Reiter abgeschnitten", m)
        if m["reiterZeile"]:
            # Ab 0.25.1: Passen sie nicht neben Titel und Aktionen, stehen sie in einer eigenen Zeile darunter.
            assert m["reiter"]["t"] >= max(t["b"], (pr or t)["b"]) - 1, (wo, "Reiter in eigener Zeile unter Titel und Hauptaktion", m)
        else:
            assert abs(m["reiter"]["m"] - t["m"]) <= 3 and m["reiterZeilen"] <= 1, (wo, "Reiter in einer Zeile neben dem Titel", m)
    assert m["doc"] <= m["vw"] + 1, (wo, "waagrechtes Scrollen", m)
    return m


def fehlerprotokoll(p):
    fehler = []
    p.on("pageerror", lambda e: fehler.append("Skriptfehler: " + str(e)))
    p.on("console", lambda m: fehler.append("Konsole: " + m.text) if m.type == "error" else None)

    def ohne_fehler(wo):
        assert not fehler, "%s: %s" % (wo, fehler[:3])
    return ohne_fehler


async def website_uebersicht_0250(b, basis):
    """Website › Übersicht (ab 0.25.0 die Standardseite der Website, E12): Stand, zuletzt veröffentlicht und
    Zugriff, Prüfungen mit dem Weg zur Abhilfe; rechts „Website ansehen“ (neuer Tab, Extern-Symbol). Ab
    Etappe 1 (docs/VEREINFACHUNG.md) steht „Veröffentlichen · n“ oben rechts auf jeder Seite und öffnet ein
    Fenster mit den Änderungen und allen Prüfungen; ein gescheiterter Bau steht dort, und die nächste
    Veröffentlichung baut neu; „Frühere Veröffentlichung wiederherstellen“. 1440 und 390 px."""
    k = await b.new_context(viewport={"width": 1440, "height": 900}, device_scale_factor=1, locale="de-DE")
    p = await k.new_page()
    ohne_fehler = fehlerprotokoll(p)
    nav = p.locator("nav.pb-nav")
    await p.goto(adresse(basis) + "?neu")
    await expect(nav).to_be_visible()

    # ------------------------------------------------ Übersicht: Kopf, Zu tun, Website, Prüfungen
    # Ab 1.0.0 ist die Übersicht die Startseite unter /admin/ und eigene Wurzel: der erste Eintrag der
    # Seitenleiste. In keiner Brotkrume steht sie.
    await p.locator('nav.pb-nav [data-k="nav-uebersicht"]').click()
    await expect(p).to_have_url(adresse(basis))
    await expect(p.locator(".pb-seitenkopf h1")).to_have_text("Übersicht")
    await krumen_sind(p, titel="Übersicht")
    await expect(nav.locator('[data-k="nav-uebersicht"]')).to_have_attribute("href", "/admin/")
    # Tab nach E3: das letzte Segment (Übersicht ist weder Objekt noch Reiter), dann „Publisher“.
    assert await p.title() == "Übersicht · Publisher", await p.title()
    await expect(nav.locator('[data-k="nav-uebersicht"]')).to_have_attribute("aria-current", "page")
    # „Website ansehen“ steht ab 1.0.0 im Abschnitt Website der Übersicht.
    zw, knopf = p.locator('[data-k="wu-website"] [data-k="wu-zur-website"]'), p.locator('[data-k="veroeff-knopf"]')
    await expect(zw).to_have_text("Website ansehen")
    assert (await zw.get_attribute("href"), await zw.get_attribute("target")) == ("/", "_blank")
    assert "noopener" in (await zw.get_attribute("rel") or "")
    await expect(zw.locator(".pb-knopf-extern")).to_have_count(1)
    # Nichts wartet: „Veröffentlichen“ oben rechts nur umrandet, ohne Zahl.
    await expect(knopf).to_have_text("Veröffentlichen")
    await expect(knopf).to_have_class(re.compile(r"\bpb-umrandet\b"))
    await bereit(p)
    await kopf_rechts(p, "Übersicht 1440")
    stand = p.locator('[data-k="wu-stand"]')
    await expect(stand).to_contain_text("Alles ist veröffentlicht.")
    await expect(p.locator('[data-k="wu-zuletzt"]')).to_contain_text("Zuletzt veröffentlicht: 28.10.2026")
    await expect(p.locator('[data-k="wu-zugriff"]')).to_contain_text("Zugriff: öffentlich")
    await expect(p.locator('[data-k="wu-zugriff-link"]')).to_have_attribute("href", "/admin/website/angaben")
    # Zu tun: die Lage in einem Satz, darunter jeder offene Punkt mit dem Knopf, der ihn erledigt.
    await expect(p.locator('[data-k="wu-lage"]')).to_have_text(re.compile(r"^\d+ Punkte? (ist|sind) offen\.$"))
    await expect(p.locator('[data-k="wu-tun-pflicht"]')).to_contain_text("Pflichtangaben fehlen")
    await expect(p.locator('[data-k="wu-tun-aenderungen"]')).to_have_count(0)
    # Prüfungen mit ihrem Ergebnis unter Website; den Weg zur Abhilfe hat der Punkt unter „Zu tun“.
    # Die Beschreibung prüft die Startseite und, was das Menü zeigt; das Impressum der Beispieldaten ist dort
    # ausgeblendet (am Ende dieses Ablaufs gezeigt).
    for pr, warn, text, ziel in [("beschreibung", False, "Alle Seiten im Menü haben Titel und Beschreibung.", None),
                                 ("schutz", False, "Verschlüsselte Seiten und Beiträge haben ein Passwort.", None),
                                 ("pflicht", True, "Impressum: nicht festgelegt.", "/admin/website/angaben")]:
        zeile = p.locator('[data-k="wu-pruef-%s"]' % pr)
        await expect(zeile).to_contain_text(text)
        assert (await zeile.get_attribute("data-warn") == "1") == warn, pr
        if ziel:
            await expect(p.locator('[data-k="wu-tun-%s-knopf"]' % pr)).to_have_attribute("href", ziel)
        else:
            await expect(p.locator('[data-k="wu-tun-%s"]' % pr)).to_have_count(0)
    await p.screenshot(path=fotopfad("w-uebersicht-1440.png"))
    ohne_fehler("Übersicht")
    schritt("Übersicht: Startseite und Wurzel, „Website ansehen“ (neuer Tab, Extern-Symbol) unter Website, „Veröffentlichen“ oben rechts umrandet, solange nichts wartet; Stand, zuletzt veröffentlicht, Zugriff; Zu tun mit der Lage und den offenen Punkten samt Knopf; Prüfungen Beschreibungen, Schutz und Pflichtangaben")

    # ------------------------------------------------ Eine Änderung: Zähler, Fenster, veröffentlichen
    await p.evaluate("() => window.__PUBLISHER_ATTRAPPE__.testAendern(z => { const t = z.texte.find(x => x.id === 'lehre'); t.beschreibung = 'Seminare und Kurse.'; t.revision += 1; })")
    await p.reload()
    await expect(stand).to_contain_text("1 Änderung nicht veröffentlicht.")
    await expect(knopf).to_have_text(re.compile(r"^Veröffentlichen\s*·\s*1$"))
    await expect(knopf).to_have_class(re.compile(r"\bbtn-primary\b"))
    # Unter „Zu tun“ öffnet „Veröffentlichen“ dasselbe Fenster wie der Knopf; die Seite bleibt die Übersicht.
    await expect(p.locator('[data-k="wu-tun-aenderungen"]')).to_contain_text("1 Änderung ist noch nicht veröffentlicht")
    await p.locator('[data-k="wu-tun-aenderungen-knopf"]').click()
    fenster = p.locator('[data-k="vf"]')
    await expect(fenster).to_be_visible()
    await expect(p.locator('[data-k="vf-haken-lehre"]')).to_be_checked()
    await expect(fenster).to_contain_text("Lehre")
    await expect(p).to_have_url(adresse(basis))
    assert "website-veroeffentlichen" not in (await nav_leiste(p))["website"]
    await expect(nav.locator('[data-k="nav-website-veroeffentlichen"]')).to_have_count(0)
    jetzt = p.locator('[data-k="web-veroeffentlichen"]')
    await expect(jetzt).to_be_focused()
    await p.screenshot(path=fotopfad("w-veroeffentlichen-1440.png"))
    vorher = (await zustand(p))["website"]["veroeffentlicht"]["nummer"]
    await jetzt.click()
    await expect(p.get_by_text(re.compile("^Veröffentlicht[.,] "))).to_be_visible()
    await expect(fenster).to_have_count(0)
    assert (await zustand(p))["website"]["veroeffentlicht"]["nummer"] == vorher + 1
    await expect(stand).to_contain_text("Alles ist veröffentlicht.")
    await expect(knopf).to_have_text(re.compile(r"^(Veröffentlichen|Lädt hoch …)$"))
    ohne_fehler("Veröffentlichen")
    schritt("Übersicht: „Veröffentlichen · 1“ oben rechts (wie „Ansehen“ beim Stand) öffnet das Fenster mit der Änderung; dort veröffentlicht, ohne die Seite zu wechseln; die Übersicht meldet „Alles ist veröffentlicht.“")

    # ------------------------------------------------ Frühere Veröffentlichung wiederherstellen (ab Etappe 1)
    await p.locator('[data-k="wu-frueher"]').click()
    wh = p.locator('[data-k="wh"]')
    await expect(wh).to_be_visible()
    await expect(wh).to_contain_text("Dein Entwurf bleibt, wie er ist")
    await expect(wh.locator('[data-k^="wh-los-"]')).to_have_count(2)
    await expect(p.locator('[data-k="wh-los-%d"]' % vorher)).to_be_focused()
    await p.screenshot(path=fotopfad("w-frueher-1440.png"))
    await p.keyboard.press("Escape")
    await expect(wh).to_have_count(0)
    await expect(p.locator('[data-k="wu-frueher"]')).to_be_focused()
    await p.locator('[data-k="wu-frueher"]').click()
    await p.locator('[data-k="wh-los-%d"]' % vorher).click()
    await expect(p.get_by_text(re.compile("^Wiederhergestellt[.,] "))).to_be_visible()
    await expect(wh).to_have_count(0)
    assert (await zustand(p))["website"]["veroeffentlicht"]["nummer"] == vorher + 2
    # Der Entwurf bleibt: Seine Änderung wartet wieder.
    await expect(stand).to_contain_text("1 Änderung nicht veröffentlicht.")
    ohne_fehler("Wiederherstellen")
    schritt("Übersicht › „Frühere Veröffentlichung wiederherstellen“: Fenster mit den gehaltenen Ständen (Esc schließt, Fokus zurück); wiederhergestellt wird eine neue Veröffentlichung, der Entwurf bleibt, seine Änderung wartet wieder")

    # ------------------------------------------------ Das Favicon wartet mit (ab Format 6 im Stand; die Texte des
    # Kontaktformulars sind ab Etappe 4a fest)
    await p.evaluate("() => window.__PUBLISHER_ATTRAPPE__.testAendern(z => { z.website.favicon = { stand: 'f1', seite: 64 }; })")
    await p.reload()
    await expect(stand).to_contain_text("2 Änderungen nicht veröffentlicht.")
    await knopf.click()
    andere = p.locator('[data-k="vf-andere"]')
    await expect(andere).to_contain_text("Favicon geändert")
    await expect(andere).not_to_contain_text("Kontaktformular")
    await p.keyboard.press("Escape")
    await expect(fenster).to_have_count(0)
    await p.evaluate("() => window.__PUBLISHER_ATTRAPPE__.testAendern(z => { z.website.favicon = null; })")
    await p.reload()
    await expect(stand).to_contain_text("1 Änderung nicht veröffentlicht.")
    ohne_fehler("Favicon")
    schritt("Fenster „Veröffentlichen“: das Favicon wartet wie alles andere („Favicon geändert“); das Kontaktformular hat ab Etappe 4a nichts mehr, das warten könnte")

    # ------------------------------------------------ Erzeugte Website (ab 1.0.0): gescheiterter Bau
    erzeugt = p.locator('[data-k="wu-pruef-ausgabe"]')
    await expect(erzeugt).to_contain_text("Die erzeugte Website ist auf dem neuesten Stand.")
    await expect(p.locator('[data-k="wu-tun-ausgabe"]')).to_have_count(0)
    await p.evaluate("() => window.__PUBLISHER_ATTRAPPE__.testAendern(z => { z.website.bauFehler = 'Die Adresse /suche/ gäbe es zweimal. Benenne die Seite um und veröffentliche neu.'; })")
    await p.reload()
    await expect(erzeugt).to_contain_text("Die Website ließ sich nicht erzeugen.")
    assert await erzeugt.get_attribute("data-warn") == "1"
    await expect(p.locator('[data-k="wu-tun-ausgabe"]')).to_contain_text("Die Website ließ sich nicht erzeugen.")
    await p.locator('[data-k="wu-tun-ausgabe-knopf"]').click()
    hinweis = p.locator('[data-k="web-ausgabe-veraltet"]')
    await expect(hinweis).to_contain_text("Die Website ließ sich nicht erzeugen.")
    await expect(hinweis).to_contain_text("gäbe es zweimal")
    await p.screenshot(path=fotopfad("w-ausgabe-fehler-1440.png"))
    # Die nächste Veröffentlichung baut neu (ab Etappe 1 statt „Neu erzeugen“).
    await expect(jetzt).to_be_enabled()
    await jetzt.click()
    await expect(p.get_by_text(re.compile("^Veröffentlicht[.,] "))).to_be_visible()
    await expect(erzeugt).to_contain_text("Die erzeugte Website ist auf dem neuesten Stand.")
    assert "bauFehler" not in (await zustand(p))["website"]
    ohne_fehler("Neu bauen")
    schritt("Erzeugte Website: Die Übersicht prüft sie mit; ein gescheiterter Bau steht dort und im Fenster „Veröffentlichen“ mit Grund, die nächste Veröffentlichung baut sie neu")

    # ------------------------------------------------ Beschreibung folgt dem Menü (ab Etappe 4b)
    assert await p.evaluate("() => Verbindung.befehl('website_menue_setzen', {reihenfolge: [], aus: []}).then(() => true)")
    await p.reload()
    zeile = p.locator('[data-k="wu-pruef-beschreibung"]')
    await expect(zeile).to_contain_text("Ohne Beschreibung für Suchmaschinen: Impressum")
    assert await zeile.get_attribute("data-warn") == "1"
    await expect(p.locator('[data-k="wu-tun-beschreibung-knopf"]')).to_have_attribute("href", "/admin/schreibwerkstatt/texte/impressum")
    ohne_fehler("Beschreibung im Menü")
    schritt("Übersicht: Eine Seite ohne Beschreibung zählt, sobald das Menü sie zeigt, mit dem Weg zu ihrem Text")
    await k.close()

    # ------------------------------------------------ 390 px
    kh = await b.new_context(viewport={"width": 390, "height": 844}, device_scale_factor=1, is_mobile=True, has_touch=True, locale="de-DE")
    h = await kh.new_page()
    ohne_fehler_h = fehlerprotokoll(h)
    await h.goto(adresse(basis) + "?neu")
    await h.goto(adresse(basis, "website"))
    await expect(h.locator('[data-k="wu-stand"]')).to_be_visible()
    await bereit(h)
    await ohne_waagrecht(h, 390, "Übersicht 390 px")
    # Auf dem Handy: „Veröffentlichen“ oben rechts als Symbol.
    await expect(h.locator('[data-k="veroeff-knopf"]')).to_be_visible()
    await expect(h.locator('[data-k="veroeff-knopf"]')).to_have_attribute("aria-label", "Veröffentlichen")
    await bereit(h)
    schlecht = await h.evaluate(TEXTKONTRAST_JS)
    assert not schlecht, ("Kontrast", schlecht[:5])
    await h.screenshot(path=fotopfad("w-uebersicht-390.png"), full_page=True)
    await h.locator('[data-k="veroeff-knopf"]').tap()
    await expect(h.locator('[data-k="vf"]')).to_be_visible()
    await ohne_waagrecht(h, 390, "Veröffentlichen 390 px")
    await h.screenshot(path=fotopfad("w-veroeffentlichen-390.png"))
    ohne_fehler_h("390 px")
    await kh.close()
    schritt("Übersicht und Fenster „Veröffentlichen“ bei 390 px: ohne waagrechtes Scrollen, „Veröffentlichen“ als Symbol oben rechts, Kontrast ≥ 4,5 : 1")


async def erste_schritte_4c(b, basis):
    """Übersicht einer neuen Website (Etappe 4c von docs/VEREINFACHUNG.md): „Noch nicht veröffentlicht.“ und drei
    Schritte bis online, Angaben, Aussehen und Webspace, je mit Link. Angaben ist erledigt, sobald Adresse,
    Name, Anschrift und E-Mail stehen (der Link führt zum ersten Abschnitt, dem etwas fehlt), Aussehen,
    sobald die Seite einmal offen war, Webspace, sobald er verbunden ist. Nach der ersten Veröffentlichung
    verschwinden die Schritte. Sie-Form; 390 px."""
    k = await b.new_context(viewport={"width": 1440, "height": 900}, device_scale_factor=1, locale="de-DE")
    p = await k.new_page()
    ohne_fehler = fehlerprotokoll(p)
    await p.goto(adresse(basis) + "?neu")
    await expect(p.locator(".pb-nav")).to_be_visible()
    await p.evaluate("() => Verbindung.werkstatt('werkstatt_website_anlegen', {name: 'Atelier Sommer'})")
    await p.goto(adresse(basis))
    # Ab 1.0.0 nennt die Lage unter „Zu tun“ den Weg, darunter die Schritte.
    erste, lage = p.locator('[data-k="wu-erste"]'), p.locator('[data-k="wu-lage"]')
    await expect(lage).to_have_text("So kommt deine Website online")
    await expect(p.locator('[data-k="wu-stand"]')).to_contain_text("Noch nicht veröffentlicht.")
    zeilen = erste.locator("li.wu-erster")
    await expect(zeilen).to_have_count(3)
    for i, (schluessel, titel, link) in enumerate((("angaben", "Angaben eintragen", "Eintragen"), ("aussehen", "Aussehen wählen", "Ansehen"),
                                                   ("webspace", "Webspace verbinden", "Verbinden"))):
        zeile = p.locator('[data-k="wu-erste-%s"]' % schluessel)
        await expect(zeilen.nth(i)).to_have_attribute("data-k", "wu-erste-%s" % schluessel)
        await expect(zeile).to_contain_text(titel)
        await expect(zeile).not_to_have_attribute("data-fertig", "1")
        await expect(p.locator('[data-k="wu-erste-%s-link"]' % schluessel)).to_have_text(link)
    await p.screenshot(path=fotopfad("w-erste-schritte-1440.png"))

    # ------------------------------------------------ 1. Angaben: erst die Adresse, dann die Pflichtangaben
    await p.locator('[data-k="wu-erste-angaben-link"]').click()
    await expect(p).to_have_url(adresse(basis, "website", "angaben"))
    await expect(p.locator('[data-k="wan-website"]')).to_be_in_viewport()
    assert await p.evaluate("() => Verbindung.befehl('website_grunddaten_setzen', {adresse: 'https://www.example.org'}).then(() => true)")
    await p.goto(adresse(basis))
    await expect(p.locator('[data-k="wu-erste-angaben"]')).not_to_have_attribute("data-fertig", "1")
    await p.locator('[data-k="wu-erste-angaben-link"]').click()
    await expect(p.locator('[data-k="wan-pflicht"]')).to_be_in_viewport()
    assert await p.evaluate("""() => Verbindung.befehl('website_angaben_setzen', {name: 'Sam Sommer', anschrift: 'Beispielweg 2\\n12345 Beispielstadt',
        email: 'sam@example.org'}).then(() => true)""")
    await p.goto(adresse(basis))
    await expect(p.locator('[data-k="wu-erste-angaben"]')).to_have_attribute("data-fertig", "1")
    await expect(p.locator('[data-k="wu-erste-angaben"]')).to_contain_text("erledigt")
    await expect(p.locator('[data-k="wu-erste-angaben-link"]')).to_have_count(0)
    ohne_fehler("Erste Schritte: Angaben")
    schritt("Übersicht einer neuen Website: drei Schritte (Angaben, Aussehen, Webspace) mit Link; Angaben führt erst zur Adresse, dann zu den Pflichtangaben und ist danach erledigt")

    # ------------------------------------------------ 2. Aussehen: einmal offen, dann erledigt
    await p.locator('[data-k="wu-erste-aussehen-link"]').click()
    await expect(p).to_have_url(adresse(basis, "website", "aussehen"))
    await expect(p.locator('[data-k="wae-theme"]')).to_be_visible()
    await p.goto(adresse(basis))
    await expect(p.locator('[data-k="wu-erste-aussehen"]')).to_have_attribute("data-fertig", "1")
    # Je Website: Die erste Website hat ihre Schritte hinter sich (veröffentlicht), die neue merkt sich nur ihr Aussehen.
    gemerkt = await p.evaluate("() => Object.keys(localStorage).filter(k => k.startsWith('publisher.aussehen-gesehen'))")
    assert len(gemerkt) == 1 and gemerkt[0].startswith("publisher.aussehen-gesehen@"), gemerkt

    # ------------------------------------------------ 3. Webspace
    await expect(p.locator('[data-k="wu-erste-webspace-link"]')).to_have_attribute("href", "/admin/website/webspace")
    await p.evaluate("""() => window.__PUBLISHER_ATTRAPPE__.testAendern(z => { z.webspace.host = 'sftp.example.org'; z.webspace.benutzer = 'sam';
        z.webspace.hostSchluessel = { fingerabdruck: 'SHA256:beispiel' }; z.webspace.anmeldung = 'schluessel'; z.webspace.webOrdner = '/html'; })""")
    await p.reload()
    await expect(p.locator('[data-k="wu-erste-webspace"]')).to_have_attribute("data-fertig", "1")
    await expect(p.locator('li.wu-erster[data-fertig="1"]')).to_have_count(3)
    await p.screenshot(path=fotopfad("w-erste-schritte-erledigt-1440.png"))
    ohne_fehler("Erste Schritte: erledigt")
    schritt("Erste Schritte: Aussehen erledigt, sobald die Seite einmal offen war (je Website gemerkt), Webspace, sobald er verbunden ist")

    # ------------------------------------------------ Sie-Form und 390 px
    await p.evaluate("() => Verbindung.werkstatt('werkstatt_profil_setzen', {anrede: 'sie'})")
    await p.reload()
    await expect(lage).to_have_text("So kommt Ihre Website online")
    await p.set_viewport_size({"width": 390, "height": 844})
    await p.reload()
    await expect(erste).to_be_visible()
    await bereit(p)
    await ohne_waagrecht(p, 390, "Erste Schritte 390 px")
    await p.screenshot(path=fotopfad("w-erste-schritte-390.png"), full_page=True)
    await p.evaluate("() => Verbindung.werkstatt('werkstatt_profil_setzen', {anrede: 'du'})")
    await p.set_viewport_size({"width": 1440, "height": 900})

    # ------------------------------------------------ Nach der ersten Veröffentlichung keine Schritte mehr
    await p.reload()
    await zum_veroeffentlichen(p, basis)
    await p.locator('[data-k="web-veroeffentlichen"]').click()
    await expect(p.get_by_text(re.compile("^Veröffentlicht[.,] "))).to_be_visible()
    await p.goto(adresse(basis))
    await expect(p.locator('[data-k="wu-stand"]')).to_be_visible()
    await expect(erste).to_have_count(0)
    ohne_fehler("Erste Schritte: veröffentlicht")
    schritt("Erste Schritte: in der Sie-Form, auf 390 px ohne waagrechtes Scrollen; nach der ersten Veröffentlichung verschwunden")
    await k.close()


async def website_leiste(b, basis):
    """Website in der Seitenleiste: Seiten, Aussehen, Angaben und Webspace, nirgends eine dritte Ebene; die
    fünf Reiter von Aussehen stehen im Seitenkopf, nicht im Navigationsregister. Je Eintrag Weg,
    aria-current, Titel, Brotkrumen und Tab; der Kopf bricht nicht um, die Hauptaktion steht
    rechts außen (1440 und 1024 px); 390 px ohne waagrechtes Scrollen."""
    k = await b.new_context(viewport={"width": 1440, "height": 900}, device_scale_factor=1, locale="de-DE")
    p = await k.new_page()
    ohne_fehler = fehlerprotokoll(p)
    nav = p.locator("nav.pb-nav")
    await p.goto(adresse(basis) + "?neu")
    await expect(nav).to_be_visible()

    # ------------------------------------------------ Keine dritte Ebene, keine Reiter
    leiste = await nav_leiste(p)
    assert leiste["website"] == ["website-seiten", "website-aussehen", "website-angaben", "website-webspace"], leiste
    assert leiste["bibliothek"] == [], leiste
    tiefer = await p.evaluate("() => P.nav.leiste().flatMap(g => g.kinder.filter(k => P.nav.kinder(k.id).length).map(k => k.id))")
    assert tiefer == [], ("Einträge mit einer dritten Ebene", tiefer)
    reiter = await p.evaluate("() => P.nav.alle().filter(k => k.reiter && (typeof k.reiter === 'function' ? k.reiter() : k.reiter).length).map(k => k.id)")
    assert reiter == [], ("Orte mit Reitern", reiter)
    for bereich in ("bibliothek", "website/aussehen"):
        await p.goto(adresse(basis, *bereich.split("/")))
        await expect(nav.locator('[aria-level="3"], .pb-baum ul ul ul')).to_have_count(0)
    await expect(nav.locator('[data-k="nav-website"]')).to_have_attribute("aria-expanded", "true")
    assert await nav.locator('[data-k="nav-bibliothek"]').get_attribute("aria-expanded") is None, "Bibliothek ohne Unterseiten"
    ohne_fehler("Leiste")
    schritt("Leiste: Website mit vier Einträgen (ab 1.0.0 ist die Übersicht eigene Wurzel), die Bibliothek ohne Unterseiten; kein Ort hat Reiter oder eine dritte Ebene")

    # ------------------------------------------------ Seiten, Aussehen und Angaben
    for knoten, weg, name, reiter in [("website-seiten", "seiten", "Seiten", 0), ("website-aussehen", "aussehen", "Aussehen", 5), ("website-angaben", "angaben", "Angaben", 0)]:
        await nav.locator('[data-k="nav-%s"]' % knoten).click()
        await expect(p).to_have_url(adresse(basis, "website", weg))
        await expect(p.locator(".pb-seitenkopf h1")).to_have_text(re.compile(r"^%s( \(\d+\))?$" % name))
        await expect(p.locator('.pb-seitenkopf [data-k="reiter"] a')).to_have_count(reiter)
        await krumen_sind(p, "Website", titel=name)
        assert await p.title() == "%s · Publisher" % name, await p.title()
        await expect(nav.locator('[data-k="nav-%s"]' % knoten)).to_have_attribute("aria-current", "page")
        await bereit(p)
        await kopf_rechts(p, "%s 1440" % weg)
        await p.screenshot(path=fotopfad("w-leiste-%s-1440.png" % weg))
    # Die Orte der Website heißen in jeder Sprache verschieden.
    doppelt = await p.evaluate("""() => { const aus = {}, alt = P.zustand.sprache;
      for (const sp of ['de', 'en', 'fr', 'es']) { P.zustand.sprache = sp;
        const n = P.nav.alle().filter(k => k.eltern === 'website' && !k.versteckt).map(k => P.nav.text(k));
        aus[sp] = { zahl: n.length, doppelt: n.filter((x, i) => n.indexOf(x) !== i) }; }
      P.zustand.sprache = alt; return aus; }""")
    assert all(x["doppelt"] == [] and x["zahl"] >= 4 for x in doppelt.values()), doppelt
    ohne_fehler("Orte")
    schritt("Seiten, Aussehen und Angaben: Weg, aria-current, Titel, Brotkrumen und Tab; nur Aussehen hat Reiter; Hauptaktion rechts außen (1440 px); Namen in vier Sprachen verschieden")

    # ------------------------------------------------ 1024 px
    await p.set_viewport_size({"width": 1024, "height": 800})
    for weg in ("seiten", "aussehen", "angaben"):
        await p.goto(adresse(basis, "website", weg))
        await expect(p.locator(".pb-seitenkopf h1")).to_be_visible()
        await bereit(p)
        await kopf_rechts(p, weg + " 1024")
    await p.screenshot(path=fotopfad("w-leiste-aussehen-1024.png"))
    ohne_fehler("1024 px")
    schritt("1024 px: die Hauptaktion bleibt rechts außen, kein waagrechtes Scrollen")
    await k.close()

    # ------------------------------------------------ 390 px
    kh = await b.new_context(viewport={"width": 390, "height": 844}, device_scale_factor=1, is_mobile=True, has_touch=True, locale="de-DE")
    h = await kh.new_page()
    ohne_fehler_h = fehlerprotokoll(h)
    await h.goto(adresse(basis) + "?neu")
    for weg in ("seiten", "aussehen", "angaben"):
        await h.goto(adresse(basis, "website", weg))
        await expect(h.locator(".pb-seitenkopf h1")).to_be_visible()
        await bereit(h)
        await ohne_waagrecht(h, 390, weg + " 390 px")
    await h.goto(adresse(basis, "website", "aussehen"))
    await bereit(h)
    await h.screenshot(path=fotopfad("w-leiste-aussehen-390.png"))
    ohne_fehler_h("390 px")
    await kh.close()
    schritt("390 px: Seiten, Aussehen und Angaben ohne waagrechtes Scrollen")


BEFEHLE_JS = """namen => { window.__gesendet = []; const alt = Verbindung.befehl;
  Verbindung.befehl = function (n, a) { if (namen.includes(n)) window.__gesendet.push([n, JSON.parse(JSON.stringify(a || {}))]); return alt.apply(this, arguments); }; }"""


async def seiten_liste(b, basis):
    """Website › Seiten: alle Seiten in der Reihenfolge des Menüs mit Stand und „Zuletzt bearbeitet“.
    Verschieben mit Alt und Pfeil, mit den Pfeilknöpfen (Tastatur) und am Griff, je genau ein
    website_menue_setzen {reihenfolge, aus}, Esc bricht das Ziehen ab; der Schalter „Im Menü“ blendet aus,
    ohne den Platz zu ändern; ein Klick öffnet die Seite im Editor. „Neue Seite“ mit Titel und Vorlage legt
    an, hängt sie ans Menü und öffnet den Editor (auch über /admin/website/seiten/neu); ohne Titel steht der
    Fehler am Feld. Leerzustand, vier Sprachen, 390 px."""
    k = await b.new_context(viewport={"width": 1280, "height": 800}, device_scale_factor=1, locale="de-DE")
    p = await k.new_page()
    ohne_fehler = fehlerprotokoll(p)
    zeilen = p.locator('[data-k="wst-tabelle"] tbody tr')

    async def reihenfolge():
        return await zeilen.evaluate_all("l => l.map(z => z.dataset.k.replace('wst-zeile-', ''))")

    async def menue_ist(*ids):
        """Oben die Startseite, dann das Menü in dieser Reihenfolge (wartend verglichen)."""
        await expect(zeilen).to_have_count(len(ids) + 1)
        for i, x in enumerate(("start",) + ids):
            await expect(zeilen.nth(i)).to_have_attribute("data-k", "wst-zeile-" + x)

    async def gesendet():
        l = await p.evaluate("() => window.__gesendet.splice(0)")
        assert all(n == "website_menue_setzen" and sorted(a) == ["aus", "reihenfolge"] for n, a in l), l
        return [(a["reihenfolge"], a["aus"]) for _, a in l]

    await p.goto(adresse(basis) + "?neu")
    await p.locator('nav.pb-nav [data-k="nav-website"]').click()
    await p.locator('nav.pb-nav [data-k="nav-website-seiten"]').click()
    await expect(p).to_have_url(adresse(basis, "website", "seiten"))
    await expect(p.locator(".pb-seitenkopf h1")).to_have_text("Seiten (6)")
    await menue_ist("forschung", "lehre", "ueber", "kontakt", "impressum", "suche")
    kontakt = p.locator('[data-k="wst-zeile-kontakt"]')
    await expect(kontakt.locator(".tx-stand")).to_have_text("Auf der Website")
    await expect(kontakt.locator("time")).to_have_count(1)
    await expect(p.locator('[data-k="wst-zeile-suche"] .tx-stand')).to_have_count(0)
    await bereit(p)
    await p.screenshot(path=fotopfad("w-seiten-1280.png"))
    await p.evaluate(BEFEHLE_JS, ["website_menue_setzen"])

    # ------------------------------------------------ Reihenfolge per Tastatur: Alt und Pfeil, Knöpfe
    ansage = p.locator('[data-k="wa-ansage"]')
    await p.locator('[data-k="wst-oeffnen-ueber"]').focus()
    await p.keyboard.press("Alt+ArrowUp")
    await expect(ansage).to_have_text("„Über mich“ steht jetzt an Position 2 von 6.")
    await menue_ist("forschung", "ueber", "lehre", "kontakt", "impressum", "suche")
    await expect(p.locator('[data-k="wst-oeffnen-ueber"]')).to_be_focused()
    await warte_auf(p, "z.website.aufbau.menue.reihenfolge.join() === 'forschung,ueber,lehre,kontakt,impressum,suche'")
    assert await gesendet() == [(["forschung", "ueber", "lehre", "kontakt", "impressum", "suche"], ["impressum"])]
    # Der Pfeilknopf mit der Eingabetaste; am oberen Rand ist er gesperrt, der Fokus geht auf den anderen.
    hoch, runter = p.locator('[data-k="wst-hoch-ueber"]'), p.locator('[data-k="wst-runter-ueber"]')
    await expect(hoch).to_have_accessible_name("„Über mich“ nach oben")
    await hoch.focus()
    await p.keyboard.press("Enter")
    await menue_ist("ueber", "forschung", "lehre", "kontakt", "impressum", "suche")
    await expect(hoch).to_be_disabled()
    await expect(runter).to_be_focused()
    await p.keyboard.press("Enter")
    await menue_ist("forschung", "ueber", "lehre", "kontakt", "impressum", "suche")
    await expect(runter).to_be_focused()
    # Zwei Tasten kurz hintereinander: Der zweite Befehl folgt, wenn der erste beantwortet ist.
    await p.wait_for_function("() => window.__gesendet.length === 2")
    await warte_auf(p, "z.website.aufbau.menue.reihenfolge.join() === 'forschung,ueber,lehre,kontakt,impressum,suche'")
    assert [x[0][0] for x in await gesendet()] == ["ueber", "forschung"]
    # Am Rand der Liste bewirkt die Taste nichts.
    await p.locator('[data-k="wst-oeffnen-forschung"]').focus()
    await p.keyboard.press("Alt+ArrowUp")
    await p.wait_for_timeout(300)
    assert await gesendet() == [], "Verschieben über den Rand hinaus"
    ohne_fehler("Seiten: Tastatur")
    schritt("Seiten: Reihenfolge des Menüs mit Alt und Pfeil und mit den Pfeilknöpfen (Tastatur), je ein website_menue_setzen, Ansage und Fokus bleiben")

    # ------------------------------------------------ Ziehen am Griff, Esc bricht ab
    async def ziehen(was, nach, ende):
        a, z = await p.locator('[data-k="wst-griff-%s"]' % was).bounding_box(), await p.locator('[data-k="wst-zeile-%s"]' % nach).bounding_box()
        await p.mouse.move(a["x"] + a["width"] / 2, a["y"] + a["height"] / 2)
        await p.mouse.down()
        await p.mouse.move(a["x"] + a["width"] / 2, z["y"] + z["height"] / 2 + (4 if z["y"] > a["y"] else -4), steps=8)
        await expect(p.locator('[data-k="wst-zeile-%s"]' % was)).to_have_attribute("data-zieht", "1")
        await ende()
    await ziehen("forschung", "kontakt", lambda: p.keyboard.press("Escape"))
    await p.mouse.up()
    await expect(p.locator('tr[data-zieht]')).to_have_count(0)
    await menue_ist("forschung", "ueber", "lehre", "kontakt", "impressum", "suche")
    assert await gesendet() == [], "Esc bricht das Ziehen ab"
    await ziehen("forschung", "kontakt", p.mouse.up)
    await menue_ist("ueber", "lehre", "kontakt", "forschung", "impressum", "suche")
    await warte_auf(p, "z.website.aufbau.menue.reihenfolge.join() === 'ueber,lehre,kontakt,forschung,impressum,suche'")
    assert len(await gesendet()) == 1
    schritt("Seiten: Ziehen am Griff schreibt beim Loslassen einmal, Esc bricht ab")

    # ------------------------------------------------ Schalter „Im Menü“
    schalter = p.locator('[data-k="wst-zeigen-lehre"]')
    await expect(schalter).to_have_accessible_name("„Lehre“ im Menü zeigen")
    await schalter.focus()
    await p.keyboard.press("Space")
    await expect(schalter).to_have_attribute("aria-checked", "false")
    await expect(schalter).to_be_focused()
    await expect(ansage).to_have_text("„Lehre“ erscheint nicht im Menü.")
    await warte_auf(p, "z.website.aufbau.menue.aus.includes('lehre')")
    assert [(a, sorted(b)) for a, b in await gesendet()] == [(["ueber", "lehre", "kontakt", "forschung", "impressum", "suche"], ["impressum", "lehre"])]
    await menue_ist("ueber", "lehre", "kontakt", "forschung", "impressum", "suche")
    await p.reload()
    await menue_ist("ueber", "lehre", "kontakt", "forschung", "impressum", "suche")
    await expect(schalter).to_have_attribute("aria-checked", "false")
    await expect(p.locator('[data-k="wst-zeile-lehre"]')).to_have_attribute("data-aus", "1")
    schritt("Seiten: Der Schalter „Im Menü“ blendet aus und behält den Platz, auch nach dem Neuladen")

    # ------------------------------------------------ Klick in die Zeile öffnet den Editor
    await p.locator('[data-k="wst-zeile-kontakt"] time').click()
    await expect(p).to_have_url(adresse(basis, "schreibwerkstatt", "texte", "kontakt"))
    await expect(p.locator(".ta-blatt")).to_be_visible()
    await p.go_back()
    await expect(p).to_have_url(adresse(basis, "website", "seiten"))

    # ------------------------------------------------ Neue Seite: Titel und Vorlage
    fenster, titel, ja = p.locator('[data-k="wst-neu-fenster"]'), p.locator('[data-k="wst-neu-titel"]'), p.locator('[data-k="wst-neu-ja"]')
    await p.locator('[data-k="wst-neu"]').click()
    await expect(titel).to_be_focused()
    await expect(fenster.locator('input[type="radio"]')).to_have_count(7)
    await expect(p.locator('[data-k="wst-vorlage-leer"]')).to_be_checked()
    vorher = len((await zustand(p))["texte"])
    await titel.press("Enter")
    await expect(p.locator("#wst-neu-fehler")).to_have_text("Die Seite braucht einen Titel.")
    await expect(titel).to_have_attribute("aria-invalid", "true")
    await expect(titel).to_be_focused()
    assert len((await zustand(p))["texte"]) == vorher, "ohne Titel angelegt"
    # Eine Vorlage schlägt ihren Titel vor, ein eigener Titel bleibt beim Wechsel der Vorlage.
    await p.locator('[data-k="wst-vorlage-leer"]').focus()
    await p.keyboard.press("ArrowRight")
    await p.keyboard.press("ArrowRight")
    await expect(p.locator('[data-k="wst-vorlage-ueber"]')).to_be_checked()
    await expect(titel).to_have_value("Über mich")
    await titel.fill("Sprechstunde")
    await p.locator('[data-k="wst-vorlage-kontakt"]').check(force=True)
    await expect(titel).to_have_value("Sprechstunde")
    await bereit(p)
    await p.screenshot(path=fotopfad("w-seiten-neu-1280.png"))
    await titel.press("Enter")
    await expect(p).to_have_url(re.compile(r"/admin/schreibwerkstatt/texte/[^/]+$"))
    await expect(p.locator(".ta-blatt")).to_be_visible()
    neu = next(x for x in (await zustand(p))["texte"] if x["titel"] == "Sprechstunde")
    assert neu["ort"] == "seite" and len(neu["bloecke"]) > 1, neu
    assert p.url.endswith("/" + neu["id"]), (p.url, neu["id"])
    await p.goto(adresse(basis, "website", "seiten"))
    # Eine neue Seite steht von selbst im Menü, noch nicht auf der Website.
    zeile = p.locator('[data-k="wst-zeile-%s"]' % neu["id"])
    await expect(zeile.locator(".tx-stand")).to_have_text("Nicht veröffentlicht")
    await expect(p.locator('[data-k="wst-zeigen-%s"]' % neu["id"])).to_have_attribute("aria-checked", "true")
    await expect(p.locator(".pb-seitenkopf h1")).to_have_text("Seiten (7)")
    ohne_fehler("Neue Seite")
    schritt("Neue Seite: ohne Titel der Fehler am Feld, Vorlage per Tastatur mit Titelvorschlag, angelegt als Seite im Menü, der Editor öffnet sich")
    # Der alte Weg öffnet dasselbe Fenster; Esc schließt es und gibt den Fokus zurück.
    await p.goto(adresse(basis, "website", "seiten", "neu"))
    await expect(titel).to_be_focused()
    await p.keyboard.press("Escape")
    await expect(fenster).to_have_count(0)
    await expect(p.locator('[data-k="wst-neu"]')).to_be_focused()

    # ------------------------------------------------ Vier Sprachen, 390 px, Leerzustand
    for sprache, name in (("en", "New page"), ("fr", "Nouvelle page"), ("es", "Página nueva"), ("de", "Neue Seite")):
        await p.evaluate("sprache => P.setze({sprache})", sprache)
        await expect(p.locator('[data-k="wst-neu"]')).to_have_text(name)
    await p.set_viewport_size({"width": 390, "height": 844})
    await p.reload()
    await expect(zeilen.first).to_be_visible()
    await bereit(p)
    await ohne_waagrecht(p, 390, "Seiten 390 px")
    await p.locator('[data-k="wst-runter-ueber"]').click()
    await warte_auf(p, "z.website.aufbau.menue.reihenfolge[0] === 'lehre'")
    await p.screenshot(path=fotopfad("w-seiten-390.png"))
    await p.locator('[data-k="wst-neu"]').click()
    await expect(titel).to_be_focused()
    await ohne_waagrecht(p, 390, "Neue Seite 390 px")
    await p.keyboard.press("Escape")
    await p.evaluate("() => window.__PUBLISHER_ATTRAPPE__.testAendern(z => { z.texte = z.texte.filter(x => x.ort !== 'seite'); })")
    await p.reload()
    # Eine Website, die nie gefragt wurde, fragt einmal je Sitzung nach den ersten Seiten; Esc verschiebt es.
    await expect(p.locator('[data-k="wk-seiten-frage"]')).to_be_visible()
    await p.keyboard.press("Escape")
    await expect(p.locator('[data-k="wk-seiten-frage"]')).to_have_count(0)
    leer = p.locator('[data-k="wst-leer"]')
    await expect(leer).to_contain_text("Noch keine Seiten")
    await leer.locator('[data-k="wst-neu"]').click()
    await expect(titel).to_be_focused()
    ohne_fehler("Seiten: 390 px und leer")
    schritt("Seiten: vier Sprachen, 390 px ohne waagrechtes Scrollen, Leerzustand mit dem Knopf „Neue Seite“")
    await k.close()


async def aussehen_reiter(b, basis):
    """Website › Aussehen in fünf Reitern (Theme, Farben und Schrift, Kopf und Menü, Blog, Fuß), jeder mit
    eigener Adresse, per Tastatur erreichbar, nach dem Neuladen derselbe. Bei 1280×800 stehen Einstellungen
    und Vorschau zugleich im Bild, die Vorschau bleibt beim Rollen stehen, unter „Blog“ zeigt sie die
    Blogseite. Themes gleich breit, „Aktiv“ und „Aktivieren“ je Reihe auf einer Höhe, keine Karte
    angeschnitten. Ohne Platz für zwei Spalten steht die Vorschau oben und lässt sich einklappen; 390 px."""
    k = await b.new_context(viewport={"width": 1280, "height": 800}, device_scale_factor=1, locale="de-DE")
    p = await k.new_page()
    ohne_fehler = fehlerprotokoll(p)
    REITER = [("theme", "Theme", ()), ("farben", "Farben und Schrift", ("farben",)), ("kopf", "Kopf und Menü", ("kopf",)), ("blog", "Blog", ("blog",)), ("fuss", "Fuß", ("fuss",))]
    vorschau, abschnitte = p.locator('[data-k="wae-vorschau"]'), p.locator(".wae-abschnitte > section")
    await p.goto(adresse(basis) + "?neu")
    await p.goto(adresse(basis, "website", "aussehen"))
    await expect(p.locator('.pb-seitenkopf [data-k="reiter"] a')).to_have_text([x[1] for x in REITER])

    async def im_bild(wo):
        """Einstellungen und Vorschau nebeneinander auf dem ersten Bildschirm, ohne waagrechtes Rollen."""
        await expect(p.locator('iframe[data-k="web-vorschau-iframe"]')).to_be_visible()
        await bereit(p)
        a, v = await abschnitte.first.bounding_box(), await vorschau.bounding_box()
        assert a["y"] < 200 and v["y"] < 200 and v["y"] + v["height"] <= 800, (wo, a, v)
        assert a["x"] + a["width"] <= v["x"] and v["width"] >= 440 and v["x"] + v["width"] <= 1280, (wo, a, v)
        await ohne_waagrecht(p, 1280, wo)
        eng = await p.evaluate("""() => { const s = document.querySelector('.wae-abschnitte'), r = s.getBoundingClientRect();
          return [...s.querySelectorAll('button, a, input, select, .web-layout, .web-theme')].filter(e => e.getClientRects().length && !e.closest('.pb-unsichtbar'))
            .map(e => [e.dataset.k || e.className, e.getBoundingClientRect()]).filter(([, b]) => b.right > r.right + 1 || b.left < r.left - 1).map(([n]) => n); }""")
        assert eng == [], (wo, "angeschnitten", eng)

    # ------------------------------------------------ Reiter per Tastatur, je mit Adresse und Vorschau im Bild
    await p.locator('[data-k="reiter-theme"]').focus()
    for i, (kennung, name, weg) in enumerate(REITER):
        if i:
            await p.keyboard.press("Tab")
            await expect(p.locator('[data-k="reiter-%s"]' % kennung)).to_be_focused()
            await p.keyboard.press("Enter")
        await expect(p).to_have_url(adresse(basis, "website", "aussehen", *weg))
        reiter = p.locator('[data-k="reiter-%s"]' % kennung)
        await expect(reiter).to_have_attribute("aria-current", "page")
        await expect(p.locator('.pb-seitenkopf [data-k="reiter"] [aria-current]')).to_have_count(1)
        await expect(reiter).to_be_focused()
        await im_bild("Aussehen › " + name)
        await p.screenshot(path=fotopfad("w-aussehen-%s-1280.png" % kennung))
        # Eine Vorschau, ein Weg zur ganzen.
        await expect(p.locator(".pb-seite iframe, .web-vorschau-portal iframe")).to_have_count(1)
        await expect(p.locator('.pb-seite a[href$="/website/vorschau"]')).to_have_count(1)
    await p.reload()
    await expect(p.locator('[data-k="reiter-fuss"]')).to_have_attribute("aria-current", "page")
    # Je Reiter ein Schritt im Verlauf, auch wo die Vorschau eine andere Seite zeigt.
    await p.go_back()
    await expect(p).to_have_url(adresse(basis, "website", "aussehen", "blog"))
    await expect(p.locator('[data-k="wae-blog"]')).to_be_visible()
    # Unter „Blog“ zeigt die Vorschau die Blogseite, sonst die Startseite.
    rahmen = p.locator('iframe[data-k="web-vorschau-iframe"]')
    await expect(rahmen).to_have_attribute("src", re.compile(r"^/_entwurf/forschung/"))
    await p.locator('[data-k="reiter-theme"]').click()
    await expect(rahmen).to_have_attribute("src", re.compile(r"^/_entwurf/(\?|$)"))
    ohne_fehler("Aussehen: Reiter")
    schritt("Aussehen: fünf Reiter mit eigener Adresse, per Tastatur, nach Neuladen und Zurück derselbe; bei 1280×800 Einstellungen und genau eine Vorschau zugleich im Bild, unter „Blog“ die Blogseite")

    # ------------------------------------------------ Theme-Karten; die Vorschau bleibt beim Rollen stehen
    await bereit(p)
    karten = await p.evaluate("""() => [...document.querySelectorAll('.web-themes [data-theme-kennung]')].map(e => { const b = e.getBoundingClientRect(), k = e.querySelector('.web-theme-status').getBoundingClientRect();
      return { breite: b.width, oben: b.top, wahl: k.top - b.top, rest: b.right - k.right }; })""")
    assert len(karten) == 6 and max(x["breite"] for x in karten) - min(x["breite"] for x in karten) <= 1, karten
    assert max(x["wahl"] for x in karten) - min(x["wahl"] for x in karten) <= 1 and max(x["rest"] for x in karten) - min(x["rest"] for x in karten) <= 1, ("Aktiv/Aktivieren", karten)
    vorher = await vorschau.bounding_box()
    await p.mouse.move(450, 500)
    await p.mouse.wheel(0, 2000)
    await expect(p.locator('[data-theme-kennung="portfolio"]')).to_be_in_viewport(ratio=1)
    nachher = await vorschau.bounding_box()
    assert nachher["y"] >= 0 and nachher["y"] + nachher["height"] <= 800 and nachher["height"] == vorher["height"], (vorher, nachher)
    schritt("Aussehen: sechs Theme-Karten gleich breit, „Aktiv“ und „Aktivieren“ auf einer Höhe; die Vorschau bleibt beim Rollen im Bild")

    # ------------------------------------------------ Schmaler als zwei Spalten (820 px Inhalt): oben, einklappbar
    await p.set_viewport_size({"width": 860, "height": 800})
    await p.goto(adresse(basis, "website", "aussehen", "farben"))
    klapp = p.locator('[data-k="wae-vorschau-klapp"]')
    await expect(klapp).to_have_attribute("aria-expanded", "true")
    await bereit(p)
    a, v = await abschnitte.first.bounding_box(), await vorschau.bounding_box()
    assert v["y"] + v["height"] <= a["y"], (a, v)
    await ohne_waagrecht(p, 860, "Aussehen 860 px")
    await p.screenshot(path=fotopfad("w-aussehen-farben-860.png"))
    await klapp.click()
    await expect(klapp).to_have_attribute("aria-expanded", "false")
    await expect(rahmen).to_be_hidden()
    await expect(abschnitte.first).to_be_in_viewport()

    # ------------------------------------------------ 390 px
    await p.set_viewport_size({"width": 390, "height": 844})
    for kennung, name, weg in REITER:
        await p.goto(adresse(basis, "website", "aussehen", *weg))
        await expect(p.locator('[data-k="reiter-%s"]' % kennung)).to_have_attribute("aria-current", "page")
        await expect(klapp).to_have_attribute("aria-expanded", "false")
        await bereit(p)
        await ohne_waagrecht(p, 390, "Aussehen › %s 390 px" % name)
        await expect(abschnitte.first).to_be_in_viewport()
    await klapp.click()
    await expect(rahmen).to_be_visible()
    await ohne_waagrecht(p, 390, "Aussehen 390 px mit Vorschau")
    ohne_fehler("Aussehen: schmal")
    schritt("Aussehen: ohne Platz für zwei Spalten steht die Vorschau oben und lässt sich einklappen; auf 390 px ist sie zuerst zu, kein Reiter rollt waagrecht")
    await k.close()


async def angaben_selbst(b, basis):
    """Website › Angaben ohne Knopf zum Speichern: Ein Text speichert sich kurz nach der letzten Eingabe
    und beim Verlassen des Felds, eine Adresse erst beim Verlassen; der Fokus und die Eingabe bleiben. Ein
    ungültiger Wert bleibt mit seinem Fehler am Feld, ohne die anderen aufzuhalten; ein Fehler des Netzes
    bietet „Erneut versuchen“. Wer die Seite verlässt, verliert nichts: Offenes wird abgeschickt, scheitert
    es, sagt es eine Meldung mit dem Weg zurück. Eine Anzeige, auch auf 390 px."""
    k = await b.new_context(viewport={"width": 1280, "height": 800}, device_scale_factor=1, locale="de-DE")
    p = await k.new_page()
    ohne_fehler = fehlerprotokoll(p)
    stand = p.locator('[data-k="wan-stand"]')
    name, adr, email = p.locator('[data-k="ws-name"]'), p.locator('[data-k="ws-adresse"]'), p.locator('[data-k="an-email"]')
    BEFEHLE = ["website_grunddaten_setzen", "website_angaben_setzen", "website_kontaktformular_setzen"]
    await p.goto(adresse(basis) + "?neu")
    await p.goto(adresse(basis, "website", "angaben"))
    await expect(stand).to_have_text("Gespeichert")
    await expect(p.locator(".pb-stand")).to_have_count(1)
    await expect(p.locator('.pb-seite button[data-k$="-speichern"], .pb-seite button[data-k$="-verwerfen"]')).to_have_count(0)
    # Die Adresse der Website steht einmal, hier.
    await expect(adr).to_have_count(1)
    await p.evaluate(BEFEHLE_JS, BEFEHLE)

    # ------------------------------------------------ Kurz nach der letzten Eingabe, ohne das Feld zu verlassen
    await name.click()
    await p.keyboard.press("End")
    await p.keyboard.type(" und Team ")
    await expect(stand).to_have_text("Wird gespeichert …")
    await warte_auf(p, "z.website.name === 'Alex Beispiel und Team'")
    await expect(stand).to_have_text("Gespeichert")
    await expect(name).to_be_focused()
    await expect(name).to_have_value("Alex Beispiel und Team ")
    await p.keyboard.type("am Platz")
    await warte_auf(p, "z.website.name === 'Alex Beispiel und Team am Platz'")
    assert await p.evaluate("() => window.__gesendet.splice(0)") == [["website_grunddaten_setzen", {"name": "Alex Beispiel und Team"}], ["website_grunddaten_setzen", {"name": "Alex Beispiel und Team am Platz"}]]
    # Eine Adresse ist beim Tippen meist unfertig: Sie wartet auf das Verlassen des Felds.
    await adr.fill("neu.example.org")
    await p.wait_for_timeout(1500)
    assert await p.evaluate("() => window.__gesendet.length") == 0, "Adresse vor dem Verlassen des Felds gespeichert"
    await expect(stand).to_have_text("Noch nicht gespeichert")
    await adr.press("Enter")
    await warte_auf(p, "z.website.adresse === 'neu.example.org'")
    await expect(stand).to_have_text("Gespeichert")
    ohne_fehler("Angaben: von selbst")
    schritt("Angaben: Der Name speichert sich beim Schreiben (Fokus und Eingabe bleiben), die Adresse beim Verlassen des Felds oder mit Enter; ohne Knopf, der Seitenkopf sagt den Stand")

    # ------------------------------------------------ Ein Neuaufbau der Seite lässt Cursor und Markierung stehen
    # Jede Eingabe und jede Antwort baut die Seite neu. type="email" kennt keine Auswahl (selectionStart ist
    # null), der Cursor spränge ans Ende und die Adresse würde falsch gespeichert.
    NEUBAU = """() => new Promise(r => { const alt = document.activeElement; P.planen();
      (function warte() { alt.isConnected ? requestAnimationFrame(warte) : r(); })(); })"""
    for feld, wert in ((email, "alex@example.org"), (p.locator('[data-k="wkf-empfaenger"]'), "")):
        await feld.fill("beispiel@example.org")
        await feld.press("Home")
        await p.keyboard.type("alex.")
        await expect(feld).to_have_value("alex.beispiel@example.org")
        await feld.press("ControlOrMeta+a")
        await p.evaluate(NEUBAU)
        await expect(feld).to_be_focused()
        await p.keyboard.insert_text(wert or "kim@example.org")
        await expect(feld).to_have_value(wert or "kim@example.org")
        await feld.fill(wert)
        await feld.press("Tab")
    await expect(stand).to_have_text("Gespeichert")
    await warte_auf(p, "z.website.angaben.email === 'alex@example.org'")
    ohne_fehler("Angaben: Cursor")
    schritt("Angaben: In den Feldern für E-Mail bleiben Cursor und Markierung beim Neuaufbau der Seite stehen")

    # ------------------------------------------------ Ein Fehler bleibt an seinem Feld
    await email.fill("alex-at-example")
    await email.press("Tab")
    fehler = p.locator('[data-k="an-email-fehler"]')
    await expect(fehler).to_be_visible()
    await expect(email).to_have_attribute("aria-invalid", "true")
    assert await email.get_attribute("aria-describedby") and await fehler.get_attribute("id") in (await email.get_attribute("aria-describedby")).split(), "Der Fehler gehört zum Feld"
    await expect(p.locator('[data-k="an-email-erneut"]')).to_have_count(0)
    # Ein anderes Feld speichert trotzdem; der Fehler bleibt stehen und zählt weiter.
    await p.locator('[data-k="an-name"]').fill("Kim Beispiel")
    await p.locator('[data-k="an-name"]').press("Tab")
    await warte_auf(p, "z.website.angaben.name === 'Kim Beispiel' && z.website.angaben.email === 'alex@example.org'")
    await expect(fehler).to_be_visible()
    await expect(email).to_have_value("alex-at-example")
    await expect(stand).to_have_text("Nicht gespeichert")
    await expect(stand).to_have_attribute("data-fehler", "1")
    await bereit(p)
    await email.scroll_into_view_if_needed()
    await p.screenshot(path=fotopfad("w-angaben-fehler-1280.png"))
    await email.fill("kim@example.org")
    await email.press("Tab")
    await expect(fehler).to_have_count(0)
    await expect(stand).to_have_text("Gespeichert")
    # Ein Fehler, für den die Eingabe nichts kann, bietet „Erneut versuchen“.
    # Er hält an, bis der Test ihn behebt: Baut sich die Seite beim Verlassen gerade neu auf, speichert das Feld
    # zweimal, und ein Fehler nur beim ersten Mal wäre schon wieder fort.
    await p.evaluate("""() => { const alt = Verbindung.befehl; window.__netzfehler = true;
      Verbindung.befehl = function (n, a) { if (n === 'website_angaben_setzen' && window.__netzfehler) return Promise.reject({ code: 'netz', text: 'Beispielfehler beim Speichern' }); return alt.apply(this, arguments); }; }""")
    telefon = p.locator('[data-k="an-telefon"]')
    await telefon.fill("+49 30 7654321")
    await telefon.press("Tab")
    await expect(p.locator('[data-k="an-telefon-fehler"]')).to_contain_text("Beispielfehler beim Speichern")
    await expect(telefon).to_have_value("+49 30 7654321")
    await p.evaluate("() => { window.__netzfehler = false; }")
    await p.locator('[data-k="an-telefon-erneut"]').click()
    await warte_auf(p, "z.website.angaben.telefon === '+49 30 7654321'")
    await expect(p.locator('[data-k="an-telefon-fehler"]')).to_have_count(0)
    await expect(stand).to_have_text("Gespeichert")
    ohne_fehler("Angaben: Fehler am Feld")
    schritt("Angaben: Ein ungültiger Wert bleibt mit seinem Fehler am Feld, andere Felder speichern weiter; nach einem Fehler des Netzes speichert „Erneut versuchen“")

    # ------------------------------------------------ Die Seite verlassen
    # Enter in der Suche oder ein Klick in die Seitenleiste: Der letzte Stand des Felds geht mit hinaus.
    await p.locator('[data-k="ws-beschreibung"]').fill("Messnetz, Texte und Lehre.")
    await p.evaluate("() => P.navigiere('website', 'webspace')")
    await expect(p.locator(".pb-seitenkopf h1")).to_have_text("Webspace")
    await warte_auf(p, "z.website.beschreibung === 'Messnetz, Texte und Lehre.'")
    await expect(p.locator('[data-k="wan-toast"]')).to_have_count(0)
    # Scheitert es erst danach, sagt es eine Meldung; ihr Link führt zurück zum Feld mit der Eingabe.
    await p.goto(adresse(basis, "website", "angaben"))
    await email.fill("kim-at-example")
    await p.evaluate("() => P.navigiere('website', 'webspace')")
    await p.locator('[data-k="wan-toast"]').click()
    await expect(p).to_have_url(adresse(basis, "website", "angaben"))
    await expect(email).to_have_value("kim-at-example")
    await expect(fehler).to_be_visible()
    await email.fill("alex@example.org")
    await email.press("Tab")
    await warte_auf(p, "z.website.angaben.email === 'alex@example.org'")
    # Das Fenster „Veröffentlichen“ sichert zuerst, was noch offen ist.
    await adr.fill("beispiel.example.org")
    await p.evaluate(BEFEHLE_JS, BEFEHLE + ["website_veroeffentlichen"])
    await p.locator('[data-k="veroeff-knopf"]').click()
    await p.locator('[data-k="web-veroeffentlichen"]').click()
    await expect(p.get_by_text(re.compile("^Veröffentlicht[.,] "))).to_be_visible()
    assert [n for n, _ in await p.evaluate("() => window.__gesendet")] == ["website_grunddaten_setzen", "website_veroeffentlichen"]
    ohne_fehler("Angaben: Seite verlassen")
    schritt("Angaben: Beim Verlassen der Seite geht Offenes hinaus; scheitert es, führt eine Meldung zurück zum Feld; „Jetzt veröffentlichen“ sichert zuerst")

    # ------------------------------------------------ 390 px: der Stand steht auch dort
    await p.set_viewport_size({"width": 390, "height": 844})
    await p.goto(adresse(basis, "website", "angaben"))
    await expect(stand).to_be_visible()
    await expect(stand).to_have_text("Gespeichert")
    await expect(p.locator(".pb-stand")).to_have_count(1)
    await bereit(p)
    await ohne_waagrecht(p, 390, "Angaben 390 px")
    ohne_fehler("Angaben: 390 px")
    schritt("Angaben auf 390 px: Der Speicherstand ist zu sehen, ohne waagrechtes Scrollen")
    await k.close()


async def zugriff_neu_geladen(b, basis):
    """Zugriff der Website, während der Datenspeicher neu lädt: Eine Lesung des Veröffentlichungsstands, vor
    dem Setzen berechnet, kommt an, solange `website_zugriff_setzen` noch unterwegs ist, und ersetzt das
    angezeigte Objekt. Die Antwort gehört in den aktuellen Eintrag, nicht in das festgehaltene Objekt: Die Wahl
    steht danach auf „Passwortgeschützt“ (früher blieb sie auf „Öffentlich“) und zurück ebenso."""
    k = await b.new_context(viewport={"width": 1280, "height": 800}, device_scale_factor=1, locale="de-DE")
    p = await k.new_page()
    ohne_fehler = fehlerprotokoll(p)
    await p.goto(adresse(basis) + "?neu")
    await p.goto(adresse(basis, "website", "angaben"))
    zugriff = p.locator('[data-k="web-zugriff"]')
    oeffentlich, passwort = zugriff.get_by_role("radio", name="Öffentlich"), zugriff.get_by_role("radio", name="Passwortgeschützt")

    async def dazwischen_laden(ausloesen, erwartet):
        """Startet eine Lesung (nach 0,3 s berechnet, nach 0,7 s da) und löst dann aus (Antwort nach 1,6 s)."""
        await p.evaluate("""() => { const A = window.__PUBLISHER_ATTRAPPE__, e = B.daten('webVeroeff', 'website_veroeffentlichung', {});
          window.__alt = e.wert; A.testVerzoegern('website_veroeffentlichung', 700); A.testVerzoegern('website_zugriff_setzen', 1600);
          B.daten('webVeroeff', 'website_veroeffentlichung', {}, true); }""")
        await p.wait_for_timeout(300)
        await ausloesen()
        # Die Lesung ist da (ein neues Objekt mit dem alten Stand), die Antwort auf das Setzen noch nicht.
        await p.wait_for_function("() => { const e = B.daten('webVeroeff', 'website_veroeffentlichung', {}); return e.wert && e.wert !== window.__alt; }")
        assert await p.evaluate("() => B.daten('webVeroeff', 'website_veroeffentlichung', {}).wert.zugriff") != erwartet, "Die Lesung zeigt schon den neuen Stand"
        await warte_auf(p, "z.website.zugriff === a[0]", erwartet)

    await passwort.click()
    await p.locator('[data-k="web-zugriff-pw"]').fill("Ganz-geheim-2026")
    await dazwischen_laden(lambda: p.locator('[data-k="web-zugriff-pw"]').press("Enter"), "passwort")
    await expect(p.locator(".pb-toast")).to_contain_text("Passwortschutz für die Website aktiv.")
    await expect(passwort).to_have_attribute("aria-checked", "true")
    await expect(zugriff).to_contain_text("Ein Passwort ist gesetzt.")
    await dazwischen_laden(oeffentlich.click, "oeffentlich")
    await expect(oeffentlich).to_have_attribute("aria-checked", "true")
    await expect(passwort).to_have_attribute("aria-checked", "false")
    ohne_fehler("Zugriff bei Neuladen")
    schritt("Zugriff: Lädt der Veröffentlichungsstand zwischen Absenden und Antwort neu, zeigt die Wahl danach trotzdem den neuen Stand (Passwort und wieder öffentlich)")
    await k.close()


async def bibliothek_0250(b, basis):
    """Bibliothek (E1, E12, E13): ab Etappe 7 eine Seite ohne Unterseiten, die zuletzt hinzugefügten Dateien
    oben; Kacheln mit zweizeiligen Namen im Raster minmax(220px, 1fr), Tooltip mit dem vollen Namen, keine
    harte Kürzung; kein sichtbares „Mediathek“; Leerzustand und Skelett; eine gelöschte Datei liegt ab Etappe 6 im einen
    Papierkorb (der frühere Weg /admin/bibliothek/papierkorb führt dorthin) und kommt von dort zurück;
    1440 und 390 px."""
    k = await b.new_context(viewport={"width": 1440, "height": 900}, device_scale_factor=1, locale="de-DE")
    p = await k.new_page()
    ohne_fehler = fehlerprotokoll(p)
    nav = p.locator("nav.pb-nav")
    ORDNER = "Messreihen und Gespräche aus dem Hitzesommer im Quartier am Fluss"
    DATEI = "Hitzesommer_im_Quartier_am_Fluss_Messprotokoll_mit_Auswertung_Fassung_2026.pdf"
    await p.goto(adresse(basis) + "?neu")
    await expect(nav).to_be_visible()
    await p.evaluate("""([o, d]) => window.__PUBLISHER_ATTRAPPE__.testAendern(z => {
      z.medien.ordner.push(o);
      z.medien.dateien.push({ id: 'm-lang', name: d, typ: 'application/pdf', groesse: 482113, ordner: '', erstellt: new Date().toISOString(), geaendert: new Date().toISOString(),
        papierkorb: false, rechte: '', beschreibung: '', bild: null }); })""", [ORDNER, DATEI])

    # ------------------------------------------------ Eine Seite, die neuesten Dateien oben
    await nav.locator('[data-k="nav-bibliothek"]').click()
    await expect(p).to_have_url(adresse(basis, "bibliothek"))
    # Ab 1.0.0 steht die Zahl der Dateien hinter dem Titel wie in den anderen Listen (bis dahin allein in
    # einer Fußleiste, die es nicht mehr gibt): alle Dateien außerhalb des Papierkorbs.
    await p.wait_for_function("() => { const e = (P.zustand.daten || {})['bib-medien']; return !!(e && e.status === 'ok' && Array.isArray(e.wert)); }")
    dateien = await p.evaluate("() => P.zustand.daten['bib-medien'].wert.filter(x => !x.papierkorb).length")
    assert dateien > 5, dateien
    await expect(p.locator(".pb-seitenkopf h1")).to_have_text("Bibliothek (%d)" % dateien)
    await expect(p.locator(".pb-seite .pb-statusleiste")).to_have_count(0)
    await krumen_sind(p, titel="Bibliothek")
    await expect(nav.locator('[data-k="nav-bibliothek"]')).to_have_attribute("aria-current", "page")
    await expect(p.locator(".bib-zeile").first).to_contain_text(DATEI)
    await expect(p.locator('[data-k="bib-tabelle"] th').filter(has_text="Hochgeladen")).to_have_count(1)
    text = await p.evaluate("() => document.title + ' ' + document.body.innerText")
    assert "Mediathek" not in text, "Mediathek sichtbar"
    # Die früheren Unterseiten zeigen die eine Seite.
    for weg in ("zuletzt", "markiert"):
        await p.goto(adresse(basis, "bibliothek", weg))
        await expect(p.locator(".pb-seitenkopf h1")).to_have_text("Bibliothek (%d)" % dateien)
    ohne_fehler("Eine Seite")
    schritt("Bibliothek (Etappe 7 bis 1.0.0 „Bilder“): eine Seite mit Weg, Titel und Brotkrumen, die zuletzt hinzugefügte Datei oben, Spalte „Hochgeladen“; frühere Unterseiten zeigen sie; nirgends „Mediathek“")

    # ------------------------------------------------ Mehr als eine Seite (ab 1.0.0): „Weitere laden“
    # Der Kern liefert höchstens 5000 Dateien auf einmal; hier mit Seiten zu 2 Dateien. Erst zählen, wenn die
    # Liste geladen ist (unter Last kann sie nach dem Wechsel der Seite noch laden).
    await p.wait_for_function("() => { const e = (P.zustand.daten || {})['bib-medien']; return !!(e && e.status === 'ok' && Array.isArray(e.wert)); }")
    await expect(p.locator(".bib-zeile").first).to_contain_text(DATEI)
    voll = await p.locator(".bib-zeile").count()
    gesamt = await p.evaluate("() => P.zustand.daten['bib-medien'].wert.length")
    await expect(p.locator('[data-k="bib-weitere"]')).to_have_count(0)
    await p.evaluate("""() => { P.bibliothekSeite = 2; const d = P.zustand.daten || {};
      Object.keys(d).forEach(k => { if (/^bib-medien/.test(k)) delete d[k]; }); P.planen(); }""")
    await expect(p.locator('[data-k="bib-mehr"]')).to_contain_text("Gezeigt sind die 2 zuletzt geänderten Dateien.")
    # Solange noch Dateien fehlen, nennt der Titel keine Zahl (sie wäre zu klein).
    await expect(p.locator(".pb-seitenkopf h1")).to_have_text("Bibliothek")
    for _ in range(gesamt):
        if not await p.locator('[data-k="bib-weitere"]').count():
            break
        n = await p.evaluate("() => P.zustand.daten['bib-medien'].wert.length")
        await p.locator('[data-k="bib-weitere"]').click()
        await p.wait_for_function("""n => { const e = P.zustand.daten['bib-medien']; return e && !e.mehrLaeuft && (e.wert.length > n || e.ende); }""", arg=n)
    await expect(p.locator('[data-k="bib-weitere"]')).to_have_count(0)
    assert await p.evaluate("() => P.zustand.daten['bib-medien'].wert.length") == gesamt
    await expect(p.locator(".pb-seitenkopf h1")).to_have_text("Bibliothek (%d)" % dateien)
    await expect(p.locator(".bib-zeile")).to_have_count(voll)
    await expect(p.locator(".bib-zeile").first).to_contain_text(DATEI)
    await p.evaluate("() => { P.bibliothekSeite = null; }")
    ohne_fehler("Weitere laden")
    schritt("Bibliothek mit mehr Dateien als eine Seite des Kerns: Hinweis und „Weitere laden“, bis alle da sind, ohne doppelte; danach verschwindet der Knopf")

    # ------------------------------------------------ Kacheln: minmax(220px, 1fr), zwei Zeilen, Tooltip
    await p.locator('[data-k="bib-raster"]').click()
    raster = p.locator(".bib-raster")
    await expect(raster).to_be_visible()
    regel = await p.evaluate("""() => { const l = []; for (const s of document.styleSheets) { let r; try { r = s.cssRules; } catch (e) { continue; }
        for (const x of r) if (x.selectorText === '.bib-raster' || x.selectorText === '.bib-ordner-raster') l.push(x.style.gridTemplateColumns); } return l; }""")
    assert regel and all(x == "repeat(auto-fill, minmax(220px, 1fr))" for x in regel), regel
    MESSUNG = """(sel) => [...document.querySelectorAll(sel)].map(x => { const n = x.querySelector('.bib-kachel-name'), cs = getComputedStyle(n), lh = parseFloat(cs.lineHeight);
        return { breite: x.getBoundingClientRect().width, name: n.textContent, title: n.getAttribute('title'), zeilen: Math.round(n.getBoundingClientRect().height / lh),
          clamp: cs.webkitLineClamp, umbruch: cs.whiteSpace, voll: n.scrollHeight > n.clientHeight + 1 }; })"""
    ordner = await p.evaluate(MESSUNG, ".bib-ordner-raster .bib-ordner-kachel")
    dateien = await p.evaluate(MESSUNG, ".bib-raster .bib-kachel")
    assert ordner and dateien, (ordner, dateien)
    assert all(x["breite"] >= 220 for x in ordner + dateien), ("Kachelbreite ≥ 220 px", ordner + dateien)
    for x in ordner + dateien:
        assert x["title"] == x["name"] and x["clamp"] == "2" and x["umbruch"] != "nowrap" and x["zeilen"] <= 2, x
    lang = [x for x in ordner if x["name"] == ORDNER] + [x for x in dateien if x["name"] == DATEI]
    assert len(lang) == 2 and all(x["zeilen"] == 2 for x in lang), ("lange Namen zweizeilig", lang)
    kurz = next(x for x in ordner if x["name"] == "Fotos")
    assert kurz["zeilen"] == 1 and not kurz["voll"], kurz
    await expect(p.locator('.bib-ordner-kachel .bib-kachel-name[title="%s"]' % ORDNER)).to_have_text(ORDNER)
    await p.screenshot(path=fotopfad("w-bibliothek-raster-1440.png"))
    ohne_fehler("Kacheln")

    # ------------------------------------------------ Große Dateien über den Dialog des Systems
    # Im Programmfenster wählt „Hochladen“ im Dialog des Systems; der Kern liest die Dateien selbst, je
    # bis 2 GB (werkstatt_bibliothek_hinzufuegen). „Herunterladen“ geht über „Speichern unter“.
    film = {"name": "Sommerfest 2026.mp4", "typ": "video/mp4", "groesse": 1500 * 1024 * 1024}
    await p.evaluate("f => window.__PUBLISHER_ATTRAPPE__.werkstattAendern(w => { w.dialog = true; w.dialogWahl = { dateien: [f], speichern: 'D:/Filme/' + f.name }; })", film)
    await p.reload()
    await p.locator('[data-k="bib-hinzu"]').click()
    await expect(p.locator(".pb-toast")).to_contain_text("1 Datei hochgeladen.")
    await expect(p.locator(".bib-kachel").filter(has_text=film["name"])).to_have_count(1)
    await p.locator(".bib-kachel").filter(has_text=film["name"]).click()
    knopf = p.locator('[data-k="bib-speichern"]')
    await expect(knopf).to_have_attribute("type", "button")
    await knopf.click()
    # Der Ort steht im Fenster selbst; eine Meldung am Rand läge unter ihm.
    await expect(p.locator('[data-k="bib-stand"]')).to_have_text("Gespeichert: D:/Filme/" + film["name"])
    await p.keyboard.press("Escape")
    # Jede Datei für sich (ab 1.0.0): eine zu große und eine unlesbare kommen nicht hinein, die dritte
    # schon; eine Meldung nennt beides, „Einzelheiten“ je Datei Name und Grund.
    wahl = [{"name": "Ganzer Film.mkv", "typ": "video/x-matroska", "groesse": 3 * 1024 ** 3},
            {"name": "Programmheft.pdf", "typ": "application/pdf", "groesse": 52000},
            {"name": "Defekt.mov", "typ": "video/quicktime", "groesse": 1000, "unlesbar": True}]
    await p.evaluate("l => window.__PUBLISHER_ATTRAPPE__.werkstattAendern(w => { w.dialogWahl = { dateien: l }; })", wahl)
    await p.locator('[data-k="bib-hinzu"]').click()
    meldung = p.locator(".pb-toast").last
    await expect(meldung).to_contain_text("1 hochgeladen, 2 nicht.")
    await expect(meldung).to_have_attribute("role", "alert")
    await expect(p.locator(".bib-kachel").filter(has_text="Programmheft.pdf")).to_have_count(1)
    await meldung.locator('[data-k="bib-fehler-zeigen"]').click()
    liste = p.locator('[data-k="bib-fehlerliste"] li')
    await expect(liste).to_have_count(2)
    await expect(liste.nth(0)).to_contain_text("Ganzer Film.mkv")
    await expect(liste.nth(0)).to_contain_text("größer als 2 GB")
    await expect(liste.nth(1)).to_contain_text("Defekt.mov")
    await p.keyboard.press("Escape")
    await expect(liste).to_have_count(0)
    await p.evaluate("() => window.__PUBLISHER_ATTRAPPE__.werkstattAendern(w => { delete w.dialog; delete w.dialogWahl; delete w.gespeichert; })")
    await p.reload()
    ohne_fehler("Große Dateien")
    schritt("Bibliothek im Programmfenster: „Hochladen“ wählt im Dialog des Systems (ein Film mit 1,5 GB), „Herunterladen“ speichert über „Speichern unter“; jede Datei für sich, „Einzelheiten“ nennt, was nicht hineinkam")
    schritt("Bibliothek als Kacheln: Raster repeat(auto-fill, minmax(220px, 1fr)) für Ordner und Dateien, Namen in höchstens zwei Zeilen ohne harte Kürzung, der volle Name als Tooltip")

    # ------------------------------------------------ Papierkorb, Leerzustand, Skelett
    await p.locator('[data-k="bib-liste"]').click()
    zeile = p.locator(".bib-zeile", has_text=DATEI)
    # Ab 1.0.0 hat jede Datei der Liste das Menü „⋯“ (bis dahin ein Papierkorb, der erst beim Überfahren
    # erschien und für Tastatur und Handy kaum zu finden war): sichtbar ohne Überfahren, zwei Einträge.
    mehr = zeile.get_by_role("button", name="Weitere Aktionen: " + DATEI)
    await expect(mehr).to_be_visible()
    await expect(zeile.locator(".bib-rund")).to_have_count(0)
    await mehr.click()
    await expect(p.get_by_role("menuitem")).to_have_text(["Öffnen", "In den Papierkorb"])
    await p.keyboard.press("Escape")
    await expect(p.get_by_role("menuitem")).to_have_count(0)
    await expect(mehr).to_be_focused()
    await mehr.click()
    await p.get_by_role("menuitem", name="In den Papierkorb").click()
    await expect(p.locator(".pb-toast")).to_contain_text("in den Papierkorb verschoben")
    await expect(zeile).to_have_count(0)
    # Der frühere Weg führt in den einen Papierkorb; dort steht die Datei und kommt zurück.
    await p.goto(adresse(basis, "bibliothek", "papierkorb"))
    await expect(p).to_have_url(adresse(basis, "schreibwerkstatt", "papierkorb"))
    korb = p.locator(".pk-zeile", has_text=DATEI)
    await expect(korb).to_be_visible()
    await expect(korb.locator(".pk-zelle-titel")).to_have_attribute("data-art", "datei")
    await korb.get_by_role("button", name="Wiederherstellen: " + DATEI).click()
    await expect(korb).to_have_count(0)
    await expect(p.locator(".pb-toast")).to_contain_text("wiederhergestellt")
    await p.goto(adresse(basis, "bibliothek"))
    await expect(zeile).to_be_visible()
    await p.locator(".bib-ordner-link", has_text=ORDNER).click()
    leer = p.locator('[data-k="bib-leer"]')
    await expect(leer.locator(".pb-leer-titel")).to_have_text("Dieser Ordner ist leer")
    await expect(leer).to_have_attribute("data-bild", "1")
    await bereit(p)  # keine späte Antwort, die die Liste vor dem Skelett füllt
    # Dateien und Papierkorb laden parallel mit demselben Befehlsnamen. Nur die Dateiliste
    # zurückhalten, bis das Skelett geprüft ist; die zufällige Antwortfolge bestimmt den Test nicht.
    await p.evaluate("""() => {
        const original = Verbindung.befehl;
        let freigeben;
        const wartet = new Promise(ja => { freigeben = ja; });
        window.__bibSkelettFreigeben = () => { Verbindung.befehl = original; freigeben(); delete window.__bibSkelettFreigeben; };
        Verbindung.befehl = function(n, a, o) {
            const antwort = original(n, a, o);
            return n === 'bibliothek_liste' && !(a && a.papierkorb) ? antwort.then(w => wartet.then(() => w)) : antwort;
        };
        P.bibliothek.neuLaden(); P.navigiere('bibliothek');
    }""")
    try:
        await expect(p.locator('[data-k="bib-skelett"][data-sichtbar="1"]')).to_be_visible()
    finally:
        await p.evaluate("() => window.__bibSkelettFreigeben()")
    await expect(p.locator('[data-k="bib-skelett"]')).to_have_count(0, timeout=5000)
    await expect(p.locator(".pb-laden")).to_have_count(0)
    ohne_fehler("Papierkorb, Leerzustand, Skelett")
    schritt("Bibliothek: eine gelöschte Datei im einen Papierkorb (früherer Weg führt hin) und zurück, Leerzustand nach dem Muster (Symbol im Kreis, Titel, Satz), Skelett beim Laden")
    await k.close()

    # ------------------------------------------------ 390 px
    kh = await b.new_context(viewport={"width": 390, "height": 844}, device_scale_factor=1, is_mobile=True, has_touch=True, locale="de-DE")
    h = await kh.new_page()
    ohne_fehler_h = fehlerprotokoll(h)
    await h.goto(adresse(basis) + "?neu")
    await h.evaluate("() => localStorage.setItem('publisher.bibRaster', '1')")
    await h.evaluate("""(o) => window.__PUBLISHER_ATTRAPPE__.testAendern(z => { z.medien.ordner.push(o); })""", ORDNER)
    await h.goto(adresse(basis, "bibliothek"))
    await expect(h.locator(".bib-ordner-raster")).to_be_visible()
    await bereit(h)
    await ohne_waagrecht(h, 390, "Bibliothek 390 px")
    n = await h.evaluate("(o) => { const x = document.querySelector('.bib-ordner-kachel .bib-kachel-name[title=\"' + o + '\"]'); return Math.round(x.getBoundingClientRect().height / parseFloat(getComputedStyle(x).lineHeight)); }", ORDNER)
    assert n <= 2, n
    await h.screenshot(path=fotopfad("w-bibliothek-raster-390.png"), full_page=True)
    ohne_fehler_h("390 px")
    await kh.close()
    schritt("Bibliothek bei 390 px: Kacheln in einer Spalte ohne waagrechtes Scrollen, Namen zweizeilig")


async def bibliothek_fenster(b, basis):
    """Bibliothek: „Neuer Ordner …“ als eigener Knopf neben „Hochladen“ (kein Pfeil mehr), Ordner und
    Dateien mit derselben Art Menü „⋯“ in Liste und Raster, das Fenster einer Datei: Name, Beschreibung,
    Rechte und Ordner gelten sofort (beim Verlassen, mit Enter, beim Schließen), Größe, Maße, „Verwendet
    in“ mit Links zu den Texten, In den Papierkorb; der Bildausschnitt nur mit Website-Funktion; 1440 und
    390 px."""
    k = await b.new_context(viewport={"width": 1440, "height": 900}, device_scale_factor=1, locale="de-DE")
    p = await k.new_page()
    ohne_fehler = fehlerprotokoll(p)
    await p.goto(adresse(basis) + "?neu")
    await expect(p.locator("nav.pb-nav")).to_be_visible()
    await p.goto(adresse(basis, "bibliothek"))
    await expect(p.locator('[data-k="bib-tabelle"]')).to_be_visible()

    # ------------------------------------------------ Neuer Ordner als Knopf
    neu = p.locator('[data-k="bib-ordner-neu-knopf"]')
    await expect(neu).to_have_text("Neuer Ordner …")
    await expect(p.locator('[data-k="bib-hinzu"]')).to_have_text("Hochladen")
    await expect(p.locator('[data-k="bib-hinzu-mehr"], .pb-teilknopf')).to_have_count(0)
    await bereit(p)
    folge = await p.locator('.pb-seitenkopf :is([data-k="bib-ordner-neu-knopf"], [data-k="bib-hinzu"])').evaluate_all("l => l.map(x => x.dataset.k)")
    assert folge == ["bib-ordner-neu-knopf", "bib-hinzu"], folge
    await neu.click()
    fenster = p.get_by_role("dialog", name="Neuer Ordner")
    name = p.locator('[data-k="bib-ordnername"]')
    anlegen = p.locator('[data-k="bib-ordner-anlegen"]')
    await expect(name).to_be_focused()
    await expect(anlegen).to_be_disabled()
    await p.keyboard.press("Escape")
    await expect(fenster).to_have_count(0)
    await expect(neu).to_be_focused()
    await neu.click()
    await name.fill("Fotos")
    await expect(anlegen).to_be_enabled()
    await anlegen.click()
    await expect(p.locator("#bib-ordner-fehler")).to_have_text("Einen Ordner mit diesem Namen gibt es schon.")
    await expect(name).to_have_attribute("aria-describedby", "bib-ordner-fehler")
    await expect(name).to_have_value("Fotos")
    await name.fill("Lesung im Hof")
    await name.press("Enter")
    await expect(fenster).to_have_count(0)
    await expect(p.locator(".pb-toast")).to_contain_text("Ordner „Lesung im Hof“ angelegt.")
    await expect(p).to_have_url(re.compile("/admin/bibliothek/ordner/[^/]+$"))
    await expect(p.locator(".pb-seitenkopf h1")).to_contain_text("Lesung im Hof")
    # In einem Ordner legt derselbe Knopf den Unterordner darin an.
    await neu.click()
    await name.fill("Probe")
    await anlegen.click()
    await krumen_sind(p, "Bibliothek", "Lesung im Hof", titel="Probe")
    ohne_fehler("Neuer Ordner")
    schritt("Bibliothek: „Neuer Ordner …“ als eigener Knopf neben „Hochladen“, Fenster mit Fokus im Namen, ein doppelter Name steht als Fehler am Feld, Enter legt an und öffnet den Ordner, darin entsteht ein Unterordner")

    # ------------------------------------------------ Ein Menü für Ordner und Dateien, Liste und Raster
    await p.goto(adresse(basis, "bibliothek"))
    for raster in (False, True):
        await p.locator('[data-k="%s"]' % ("bib-raster" if raster else "bib-liste")).click()
        ordner = p.locator(".bib-ordner-kachel" if raster else ".bib-ordner", has_text="Fotos")
        dateien = p.locator(".bib-kachel:not(.bib-ordner-kachel)" if raster else ".bib-zeile", has_text="Interview_Anwohner.m4a")
        om, dm = ordner.locator(".pb-zeilen-mehr"), dateien.locator(".pb-zeilen-mehr")
        await expect(om).to_have_accessible_name("Weitere Aktionen: Fotos")
        await expect(dm).to_have_accessible_name("Weitere Aktionen: Interview_Anwohner.m4a")
        await om.click()
        await expect(p.get_by_role("menuitem")).to_have_text(["Öffnen", "Ordnereinstellungen …", "Ordner entfernen"])
        await p.keyboard.press("Escape")
        await expect(om).to_be_focused()
        await dm.click()
        await expect(p.get_by_role("menuitem")).to_have_text(["Öffnen", "In den Papierkorb"])
        await p.keyboard.press("Escape")
        await expect(dm).to_be_focused()
        await expect(p.get_by_role("dialog")).to_have_count(0)
    await p.locator('[data-k="bib-liste"]').click()
    # Einstellungen und Entfernen eines Ordners, je in seinem Fenster.
    om = p.locator(".bib-ordner", has_text="Fotos").locator(".pb-zeilen-mehr")
    await om.click()
    await p.get_by_role("menuitem", name="Ordnereinstellungen …").click()
    await expect(p.locator('[data-k="ord-name"]')).to_have_value("Fotos")
    await p.keyboard.press("Escape")
    await om.click()
    await p.get_by_role("menuitem", name="Ordner entfernen").click()
    await expect(p.locator('[data-k="ord-fenster"]')).to_contain_text("„Fotos“")
    await p.keyboard.press("Escape")
    await expect(p.locator(".bib-ordner", has_text="Fotos")).to_have_count(1)
    # „Öffnen“ öffnet den Ordner.
    await om.click()
    await p.get_by_role("menuitem", name="Öffnen").click()
    await expect(p.locator(".pb-seitenkopf h1")).to_have_text("Fotos (3)")
    ohne_fehler("Menüs")
    schritt("Bibliothek: Ordner und Dateien haben in Liste und Raster dieselbe Art Menü „⋯“ (Öffnen, Ordnereinstellungen, Ordner entfernen; Öffnen, In den Papierkorb), Esc gibt den Fokus zurück")

    # ------------------------------------------------ Fenster eines Bildes
    await p.goto(adresse(basis, "bibliothek"))
    await p.locator(".bib-ordner-link", has_text="Website").click()
    haupt = p.locator(".bib-zeile", has_text="Standort_Karte.png").locator(".bib-zeile-haupt")
    await haupt.click()
    bild = p.locator('[data-k="bib-datei"]')
    stand = p.locator('[data-k="bib-stand"]')
    await expect(p.get_by_role("dialog", name="Bild", exact=True)).to_have_count(1)
    await expect(p.locator('[data-k="bib-datei-fertig"]')).to_be_focused()
    await expect(p.locator('[data-k="bib-vorschau"] img').first).to_be_visible()
    await expect(p.locator('[data-k="bib-name"]')).to_have_value("Standort_Karte.png")
    await expect(p.locator('[data-k="bib-beschreibung"]')).to_have_value("Karte des Messnetzes mit vierzehn Stationen")
    await expect(p.locator('[data-k="bib-rechte"]')).to_have_value("eigene Rechte")
    await expect(p.locator('[data-k="bib-ordner-wahl"] option:checked')).to_have_text("Website")
    liste = p.locator(".bib-datei-liste")
    await expect(liste.locator("dt")).to_have_text(["Größe", "Maße", "Hochgeladen", "Verwendet in"])
    await expect(liste.locator("dd").nth(1)).to_have_text("1600 × 1000 Pixel")
    await expect(liste.locator(".bib-verwendet a")).to_have_text(["Hitzetelefon im Quartier", "Newsletter November"])
    await expect(liste.locator('[data-k="bib-in-t-newsletter"]')).to_have_attribute("href", "/admin/schreibwerkstatt/texte/t-newsletter")
    # Die Vorschau steht links, die Angaben rechts daneben; nichts ragt heraus.
    await bereit(p)
    vb, ab = await p.locator('[data-k="bib-vorschau"]').bounding_box(), await p.locator(".bib-datei-angaben").bounding_box()
    assert vb["x"] + vb["width"] <= ab["x"], (vb, ab)
    await expect(p.locator('[data-k="bib-herunterladen"]')).to_have_attribute("download", "Standort_Karte.png")
    await p.screenshot(path=fotopfad("w-bibliothek-datei-1440.png"))

    # Jede Änderung gilt sofort: beim Verlassen des Felds …
    await expect(stand).to_be_empty()
    await p.locator('[data-k="bib-rechte"]').fill("Foto: Alex Beispiel")
    await p.locator('[data-k="bib-beschreibung"]').fill("Karte mit allen Stationen")
    await expect(stand).to_have_text("Gespeichert.")
    await warte_auf(p, "z.medien.dateien.find(d => d.id === 'm-karte').rechte === 'Foto: Alex Beispiel'")
    # … mit Enter …
    await p.locator('[data-k="bib-name"]').fill("Karte.png")
    await p.locator('[data-k="bib-name"]').press("Enter")
    await warte_auf(p, "z.medien.dateien.find(d => d.id === 'm-karte').name === 'Karte.png' && z.medien.dateien.find(d => d.id === 'm-karte').beschreibung === 'Karte mit allen Stationen'")
    await expect(bild).to_be_visible()
    # … und ohne Namen bleibt der alte.
    await p.locator('[data-k="bib-name"]').fill("  ")
    await p.locator('[data-k="bib-name"]').press("Enter")
    await expect(p.locator('[data-k="bib-name"]')).to_have_value("Karte.png")
    # Was der Kern ablehnt, bleibt im Feld stehen, mit Grund im Fuß.
    await p.evaluate("""() => { const o = Verbindung.befehl; window.__zurueck = () => { Verbindung.befehl = o; };
      Verbindung.befehl = (n, a, x) => n === 'bibliothek_angaben_setzen' ? Promise.reject({ code: 'ungueltig', meldung: 'Die Angaben sind zu lang.', message: 'Die Angaben sind zu lang.' }) : o(n, a, x); }""")
    await p.locator('[data-k="bib-rechte"]').fill("CC BY 4.0")
    await p.locator('[data-k="bib-rechte"]').press("Enter")
    await expect(stand).to_have_attribute("data-art", "fehler")
    await expect(stand).to_have_attribute("role", "alert")
    await expect(p.locator('[data-k="bib-rechte"]')).to_have_value("CC BY 4.0")
    await p.evaluate("() => window.__zurueck()")
    await p.locator('[data-k="bib-rechte"]').press("Enter")
    await expect(stand).to_have_attribute("data-art", "gespeichert")
    await warte_auf(p, "z.medien.dateien.find(d => d.id === 'm-karte').rechte === 'CC BY 4.0'")
    # Der Ordner wechselt mit der Auswahl.
    await p.locator('[data-k="bib-ordner-wahl"]').select_option(label="Fotos")
    await warte_auf(p, "z.medien.dateien.find(d => d.id === 'm-karte').ordner === 'Fotos'")
    # Beim Schließen geht eine offene Eingabe mit.
    await p.locator('[data-k="bib-beschreibung"]').fill("Zuletzt getippt")
    await p.keyboard.press("Escape")
    await expect(bild).to_have_count(0)
    await warte_auf(p, "z.medien.dateien.find(d => d.id === 'm-karte').beschreibung === 'Zuletzt getippt'")
    ohne_fehler("Fenster eines Bildes")
    schritt("Fenster eines Bildes: Vorschau links, rechts Name, Alternativtext, Rechte, Ordner, Größe, Maße und „Verwendet in“; jede Änderung gilt sofort (Verlassen, Enter, Schließen), ein leerer Name bleibt der alte, eine abgelehnte Eingabe bleibt mit Grund stehen")

    # ------------------------------------------------ Verwendet in: Link zum Text; nirgends
    await p.goto(adresse(basis, "bibliothek"))
    await p.locator(".bib-ordner-link", has_text="Fotos").click()
    await p.locator(".bib-zeile", has_text="Karte.png").locator(".bib-zeile-haupt").click()
    await p.locator('[data-k="bib-in-t-newsletter"]').click()
    await expect(p).to_have_url(adresse(basis, "schreibwerkstatt", "texte", "t-newsletter"))
    await expect(bild).to_have_count(0)
    # Eine Datei ohne Vorschau: schmales Fenster, die Art als Titel, kein Bildausschnitt.
    await p.goto(adresse(basis, "bibliothek"))
    await p.locator(".bib-zeile", has_text="Interview_Anwohner.m4a").locator(".bib-zeile-haupt").click()
    await expect(p.get_by_role("dialog", name="Audio", exact=True)).to_have_count(1)
    await expect(p.locator('[data-k="bib-vorschau"], [data-k="bib-fokus-auf"]')).to_have_count(0)
    await expect(liste.locator("dt")).to_have_text(["Größe", "Hochgeladen", "Verwendet in"])
    await expect(liste.locator("dd").last).to_have_text("In keinem Text")
    # In den Papierkorb aus dem Fenster: ohne Rückfrage, mit „Rückgängig“.
    await p.locator('[data-k="bib-datei-papierkorb"]').click()
    await expect(bild).to_have_count(0)
    await expect(p.locator(".pb-toast")).to_contain_text("„Interview_Anwohner.m4a“ in den Papierkorb verschoben.")
    await expect(p.locator(".bib-zeile", has_text="Interview_Anwohner.m4a")).to_have_count(0)
    await p.locator(".pb-toast").get_by_role("button", name="Rückgängig").click()
    await expect(p.locator(".bib-zeile", has_text="Interview_Anwohner.m4a")).to_have_count(1)
    ohne_fehler("Verwendet in")
    schritt("Fenster einer Datei: „Verwendet in“ führt zum Text oder sagt „In keinem Text“, andere Dateien ohne Vorschau und Bildausschnitt, In den Papierkorb mit „Rückgängig“")

    # ------------------------------------------------ Ohne Website-Funktion kein Bildausschnitt
    await p.evaluate("() => Verbindung.werkstatt('werkstatt_website_funktion_setzen', { an: false })")
    await p.goto(adresse(basis, "bibliothek"))
    await p.locator(".bib-ordner-link", has_text="Fotos").click()
    await p.locator(".bib-zeile", has_text="Stadtpark_Abend.jpg").locator(".bib-zeile-haupt").click()
    await expect(p.locator('[data-k="bib-vorschau"] img')).to_be_visible()
    await expect(p.locator('[data-k="bib-fokus-auf"]')).to_have_count(0)
    await p.keyboard.press("Escape")
    ohne_fehler("Ohne Website-Funktion")
    schritt("Ohne Website-Funktion zeigt das Fenster eines Bildes keinen Bildausschnitt")
    await k.close()

    # ------------------------------------------------ 390 px
    kh = await b.new_context(viewport={"width": 390, "height": 844}, device_scale_factor=1, is_mobile=True, has_touch=True, locale="de-DE")
    h = await kh.new_page()
    ohne_fehler_h = fehlerprotokoll(h)
    await h.goto(adresse(basis) + "?neu")
    await h.goto(adresse(basis, "bibliothek"))
    # Der Knopf bleibt neben „Hochladen“ sichtbar, statt im Menü „⋯“ zu verschwinden.
    neu = h.locator('[data-k="bib-ordner-neu-knopf"]')
    await expect(neu).to_be_visible()
    await expect(neu).to_have_accessible_name("Neuer Ordner …")
    await bereit(h)
    m = await neu.bounding_box()
    assert m["width"] >= 43.5 and m["height"] >= 43.5 and m["x"] >= 0 and m["x"] + m["width"] <= 390, m
    # Ansicht, Filter, „Neuer Ordner …“ und „Hochladen“ stehen in einer Zeile, ganz außen die Hauptaktion.
    zeile = await h.evaluate("""() => ['bib-liste', 'bib-raster', 'bib-ordner-neu-knopf', 'bib-hinzu'].map(k => {
      const r = document.querySelector('[data-k="' + k + '"]').getBoundingClientRect(); return { k, x: r.left, y: r.top, r: r.right }; })""")
    assert max(x["y"] for x in zeile) - min(x["y"] for x in zeile) <= 1 and [x["x"] for x in zeile] == sorted(x["x"] for x in zeile) and zeile[-1]["r"] <= 390, zeile
    await ohne_waagrecht(h, 390, "Bibliothek 390 px")
    await h.locator(".bib-ordner-link", has_text="Fotos").click()
    await h.locator(".bib-zeile", has_text="Stadtpark_Abend.jpg").locator(".bib-zeile-haupt").click()
    await expect(h.locator('[data-k="bib-vorschau"] img')).to_be_visible()
    await bereit(h)
    await ohne_waagrecht(h, 390, "Fenster einer Datei 390 px")
    klein = [x for x in await h.evaluate(ZIELE_JS, '[data-k="bib-datei"]') if not x["abgeschnitten"]]
    assert not klein, ("Ziele unter 44 px", klein[:4])
    for kn in ("bib-datei-papierkorb", "bib-herunterladen", "bib-datei-fertig"):
        m = await h.locator('[data-k="%s"]' % kn).bounding_box()
        assert m["x"] >= 0 and m["x"] + m["width"] <= 390.5 and m["y"] + m["height"] <= 844.5, (kn, m)
    await expect(h.locator('[data-k="bib-datei-papierkorb"]')).to_have_accessible_name("In den Papierkorb")
    await h.screenshot(path=fotopfad("w-bibliothek-datei-390.png"))
    ohne_fehler_h("390 px")
    await kh.close()
    schritt("390 px: „Neuer Ordner …“ bleibt als Symbol neben „Hochladen“, das Fenster einer Datei ohne waagrechtes Scrollen, Fußknöpfe im Bild, Ziele 44 px")


async def paket_100(b, basis):
    """Die Website als Paket für Anbieter ohne SFTP (Cloudflare Pages, src/statik/paket.rs): unter Website ›
    Webspace (die zuletzt veröffentlichte Fassung), nicht im Fenster „Veröffentlichen“; ohne Programmfenster ein Link auf
    /api/website/paket, im Programmfenster ein Knopf, der über „Speichern unter“ speichert (Toast mit Ort,
    Hinweis ab 1001 Dateien, Abbrechen meldet nichts); mit Passwort für die ganze Website statt dessen die
    Begründung; vor der ersten Veröffentlichung sagt der Abschnitt, wann es eins gibt; vier Sprachen; 390 px."""
    k = await b.new_context(viewport={"width": 1440, "height": 1000}, locale="de-DE")
    p = await k.new_page()
    ohne_fehler = fehlerprotokoll(p)
    abschnitt, paket = p.locator('[data-k="vf-paket-abschnitt"]'), p.locator('[data-k="vf-paket"]')

    async def webspace():
        await p.goto(adresse(basis, "website", "webspace"))
        await expect(abschnitt).to_be_visible()
    try:
        await p.goto(adresse(basis) + "?neu")
        await expect(p.locator("nav.pb-nav")).to_be_visible()
        # Das Fenster „Veröffentlichen“ bleibt schlank: kein Paket.
        await p.locator('[data-k="veroeff-knopf"]').click()
        await expect(p.locator('[data-k="vf"]')).to_be_visible()
        await expect(p.locator('[data-k="web-veroeffentlichen"]')).to_be_visible()
        await expect(p.locator('[data-k^="vf-paket"]')).to_have_count(0)
        await expect(p.locator('[data-k="vf"]')).not_to_contain_text(re.compile("ZIP|Paket"))
        await webspace()
        await expect(abschnitt.locator("h2")).to_have_text("Als Paket herunterladen")
        await expect(abschnitt).to_contain_text("etwa Netlify")
        await expect(abschnitt).to_contain_text("Das Kontaktformular funktioniert dort nicht.")
        await expect(paket).to_have_attribute("href", "/api/website/paket")
        await expect(paket).to_have_attribute("download", re.compile(r"^.*$"))
        for sprache, titel in (("en", "Download as a package"), ("fr", "Télécharger en paquet"), ("es", "Descargar como paquete"), ("de", "Als Paket herunterladen")):
            await p.evaluate("sprache => P.setze({sprache})", sprache)
            await expect(abschnitt.locator("h2")).to_have_text(titel)
        await p.set_viewport_size({"width": 390, "height": 844})
        # Der Wechsel auf das Handy zeichnet das Fenster neu; erst danach ins Bild holen.
        await expect(p.locator(".pb-app")).to_have_attribute("data-modus", "handy")
        await expect(abschnitt).to_be_attached()
        await p.wait_for_function("() => new Promise(r => requestAnimationFrame(() => requestAnimationFrame(() => r(true))))")
        await abschnitt.scroll_into_view_if_needed()
        await expect(paket).to_be_visible()
        await ohne_waagrecht(p, 390, "Paket 390 px")
        await p.set_viewport_size({"width": 1440, "height": 1000})
        # Im Programmfenster speichert der Kern das Paket über „Speichern unter“; es geht nicht durch die
        # Web-Engine. Mehr als 1000 Dateien nimmt Cloudflare Pages nicht per Hineinziehen.
        ziel = "D:/Websites/beispiel.zip"
        await p.evaluate("z => window.__PUBLISHER_ATTRAPPE__.werkstattAendern(w => { w.dialog = true; w.dialogWahl = { speichern: z, dateien: 1234 }; })", ziel)
        await webspace()
        await expect(paket).to_have_attribute("type", "button")
        await expect(paket).not_to_have_attribute("href", re.compile(r".*"))
        await paket.click()
        toast = p.locator(".pb-toast")
        await expect(toast).to_contain_text("Paket gespeichert: " + ziel)
        await expect(toast).to_contain_text("1234 Dateien")
        w = await p.evaluate("() => window.__PUBLISHER_ATTRAPPE__.werkstattLesen()")
        assert w.get("gespeichert") == {"paket": True, "pfad": ziel}, w
        await p.evaluate("() => window.__PUBLISHER_ATTRAPPE__.werkstattAendern(w => { w.dialogWahl = {}; delete w.gespeichert; })")
        await paket.click()
        await expect(paket).to_be_enabled()
        assert "gespeichert" not in await p.evaluate("() => window.__PUBLISHER_ATTRAPPE__.werkstattLesen()"), "abgebrochen"
        # Mit Passwort für die ganze Website kein Paket, nur die Begründung.
        await p.evaluate("async () => Verbindung.befehl('website_zugriff_setzen', {zugriff:'passwort', passwort:'Ganz-geheim-2026'})")
        await webspace()
        await expect(paket).to_have_count(0)
        await expect(p.locator('[data-k="vf-paket-passwort"]')).to_contain_text("kein Paket")
        # Eine neue Website ist noch nie veröffentlicht: Der Abschnitt sagt, wann es ein Paket gibt.
        await p.evaluate("() => Verbindung.werkstatt('werkstatt_website_anlegen', {name: 'Atelier Sommer'})")
        await webspace()
        await expect(paket).to_have_count(0)
        await expect(p.locator('[data-k="vf-paket-nie"]')).to_have_text("Das Paket gibt es nach der ersten Veröffentlichung.")
        ohne_fehler("Paket")
    finally:
        await k.close()
    schritt("Website als Paket (Cloudflare Pages) unter Webspace, nicht im Fenster „Veröffentlichen“: Link ohne Programmfenster, Speichern unter im Programmfenster mit Ort und Hinweis ab 1001 Dateien, Abbrechen still, mit Passwort für die ganze Website keines; vier Sprachen, 390 px")


async def geplant_100(b, basis):
    """Geplante Beiträge (ab 1.0.0, UMBAU 12.4 Schritt 5; ab Etappe 2c von docs/VEREINFACHUNG.md mit der
    Wahl „Beitrag im Blog“): „Erscheint am“ für einen Text, der noch nie online war, wartet mit ihm
    auf „Veröffentlichen“; danach Chip, Status und Hinweise; Zeitpunkt vorher und nachher ändern;
    Ablehnungen; Liste der Texte, Übersicht der Website mit dem nächsten geplanten Beitrag,
    unter „Beiträge“ ohne Link auf die Website; Zurückziehen vor dem Zeitpunkt; vier Sprachen; 390/320 px. Der erste
    geplante Beitrag fragt einmal, ob Publisher im Hintergrund weiterlaufen soll („Ja“ ist vorgewählt)."""
    k = await b.new_context(viewport={"width": 1440, "height": 1000}, device_scale_factor=1, locale="de-DE", timezone_id="Europe/Berlin")
    p = await k.new_page()
    ohne_fehler = fehlerprotokoll(p)
    try:
        await p.goto(adresse(basis) + "?neu")
        await expect(p.locator("nav.pb-nav")).to_be_visible()
        tid = await p.evaluate("async () => (await Verbindung.befehl('text_anlegen', {titel:'Sommerfest im Hof',bloecke:[{art:'absatz',text:'Am Samstag feiern wir im Hof.'}]})).id")
        # Zeitpunkte in der Ortszeit des Browsers (Feld datetime-local), in zwei und drei Tagen um 9 Uhr.
        ortszeit = """t => { const d = new Date(Date.now() + t * 864e5), z = n => String(n).padStart(2, '0');
          return d.getFullYear() + '-' + z(d.getMonth() + 1) + '-' + z(d.getDate()) + 'T09:00'; }"""
        am2, am3 = await p.evaluate(ortszeit, 2), await p.evaluate(ortszeit, 3)
        # Wie im Programmfenster mit Symbol im Infobereich: Der erste geplante Beitrag fragt einmal nach
        # dem Hintergrund (docs/VEREINFACHUNG.md 4.7).
        await p.evaluate("() => window.__PUBLISHER_ATTRAPPE__.werkstattAendern(w => { w.infobereich = true; })")
        # Ab Etappe 2d steht die Wahl im Seitenfeld „Angaben“ des Editors (bis dahin im Teil Veröffentlichung).
        textseite = adresse(basis, "schreibwerkstatt", "texte", tid)
        await p.goto(textseite)
        await angaben_oeffnen(p)
        schalter, hier, wartet = p.locator('[data-k="ei-ort-beitrag"]'), p.locator('[data-k="ei-ort-hier"]'), p.locator('[data-k="ei-wartet"]')
        feld, plan = p.locator('[data-k="ei-erscheint-am"]'), p.locator('[data-k="ei-plan"]')
        setzen, hinweise = p.locator('[data-k="ei-erscheint-setzen"]'), p.locator('[data-k="ei-geplant"]')
        chip = p.locator('[data-k="text-website-stand"]')
        geplant_am = "z.texte.some(t => t.id === a[0] && t.ort === 'beitrag' && !t.veroeffentlicht && t.geplantAm === new Date(a[1]).toISOString())"
        erscheint_am = "z.texte.some(t => t.id === a[0] && t.veroeffentlicht && t.veroeffentlichtAm === new Date(a[1]).toISOString())"

        async def veroeffentlichen():
            await p.locator('[data-k="veroeff-knopf"]').click()
            await expect(p.locator('[data-k="vf-haken-%s"]' % tid)).to_be_checked()
            await p.locator('[data-k="web-veroeffentlichen"]').click()
            await expect(p.get_by_text(re.compile("^Veröffentlicht[.,] "))).to_be_visible()
            await expect(wartet).to_have_count(0)

        # ------------------------------------------------ „Erscheint am“ gibt es für Beiträge im Blog
        await expect(feld).to_have_count(0)
        await schalter.check()
        await expect(schalter).to_be_checked()
        await expect(feld).to_be_visible()
        await expect(feld).to_have_value("")
        await expect(plan).to_contain_text("Erscheint am")
        await expect(plan).to_contain_text("Leer lassen: Der Text erscheint mit der nächsten Veröffentlichung der Website.")
        await expect(setzen).to_have_count(0)
        await feld.fill(am2)
        await expect(setzen).to_have_text("Zeitpunkt übernehmen")
        await setzen.click()
        await warte_auf(p, geplant_am, tid, am2)
        frage = p.locator('[data-k="wk-hg-frage"]')
        await expect(frage).to_contain_text("Ein geplanter Beitrag erscheint nur pünktlich, wenn Publisher zu diesem Zeitpunkt läuft.")
        await expect(p.locator('[data-k="wk-hg-ja"]')).to_be_focused()
        await p.locator('[data-k="wk-hg-ja"]').click()
        await expect(frage).to_have_count(0)
        await expect(p.locator(".pb-toast").last).to_contain_text("Publisher läuft nach dem Schließen im Hintergrund weiter.")
        s = await p.evaluate("() => Verbindung.werkstatt('werkstatt_stand', {})")
        assert (s["hintergrund"], s["hintergrundGefragt"]) == (True, True), s
        await expect(setzen).to_have_count(0)
        await expect(feld).to_have_value(am2)
        # Das ist der Wunsch: Online ist der Text noch nicht; er wartet mit seinem Termin auf „Veröffentlichen“.
        await expect(chip).to_have_attribute("data-wert", "nicht_online")
        await expect(wartet).to_have_attribute("data-aenderung", "neu")
        await expect(hinweise).to_have_count(0)
        await feld.fill(am3)
        await setzen.click()
        await warte_auf(p, geplant_am, tid, am3)
        await expect(feld).to_have_value(am3)
        await expect(frage).to_have_count(0)

        # ------------------------------------------------ Ablehnungen (wie der Kern)
        r = await p.evaluate("""async id => {
          const v = (x, tid) => Verbindung.befehl('text_website_setzen', Object.assign({id: tid || id}, x)).then(() => 'ok', f => f.code + ':' + ((f.details || {}).feld || ''));
          const morgen = new Date(Date.now() + 864e5).toISOString();
          return [await v({erscheintAm: '2020-01-01T09:00:00+01:00'}), await v({erscheintAm: '2027-03-01T09:00:00'}),
            await v({erscheintAm: new Date(Date.now() + 400 * 864e5).toISOString()}), await v({ort: 'hier', erscheintAm: morgen}),
            await v({ort: 'beitrag', erscheintAm: morgen}, 't-stadtklima')];
        }""", tid)
        assert r == ["ungueltig:erscheintAm"] * 4 + ["konflikt:"], r
        await warte_auf(p, geplant_am, tid, am3)

        # ------------------------------------------------ Veröffentlichen: Der Text geht mit seinem Termin hinaus
        await p.locator('[data-k="veroeff-knopf"]').click()
        await expect(p.locator('[data-k="vf"]')).to_contain_text(re.compile("Sommerfest im Hof.{0,60}Erscheint am "))
        await p.keyboard.press("Escape")
        await veroeffentlichen()
        await warte_auf(p, erscheint_am, tid, am3)
        await expect(chip).to_have_attribute("data-wert", "geplant")
        await expect(chip).to_have_accessible_name(re.compile("^Geplant · "))
        await expect(hinweise).to_contain_text("Läuft Publisher zum Zeitpunkt nicht, erscheint der Beitrag beim nächsten Start.")
        await expect(hinweise).to_contain_text("Aufgaben laufen nur, solange Publisher läuft.")
        # Die Veröffentlichung enthält ihn schon; er erscheint pünktlich.
        await expect(p.locator('[data-k="ei-geplant-veroeffentlichen"]')).to_have_count(0)
        await expect(feld).to_have_value(am3)

        # ------------------------------------------------ Zeitpunkt danach ändern: Der neue Termin wartet
        await feld.fill(am2)
        await setzen.click()
        await expect(wartet).to_have_attribute("data-aenderung", "zeitpunkt")
        await warte_auf(p, erscheint_am, tid, am3)
        await veroeffentlichen()
        await warte_auf(p, erscheint_am, tid, am2)
        await expect(chip).to_have_attribute("data-wert", "geplant")

        # ------------------------------------------------ Vier Sprachen
        for sprache, satz in (("en", "Tasks only run while Publisher is running."), ("fr", "Les tâches ne s’exécutent que lorsque Publisher est ouvert."),
                              ("es", "Las tareas solo se ejecutan mientras Publisher está abierto."), ("de", "Aufgaben laufen nur, solange Publisher läuft.")):
            await p.evaluate("sprache => P.setze({sprache})", sprache)
            await expect(hinweise).to_contain_text(satz)
            await expect(chip).to_have_attribute("data-wert", "geplant")
        for breite in (390, 320):
            await p.set_viewport_size({"width": breite, "height": 844})
            await bereit(p)  # erst neu gezeichnet, dann sagt der Klappknopf, ob die Leiste offen ist
            await angaben_oeffnen(p)
            await expect(feld).to_be_visible()
            await ohne_waagrecht(p, breite, "Erscheint am %d px" % breite)
        await p.set_viewport_size({"width": 1440, "height": 1000})

        # ------------------------------------------------ Liste der Texte, Übersicht der Website, Chip „Beiträge“
        await p.goto(adresse(basis, "schreibwerkstatt", "texte"))
        await texte_ansicht(p, "alle")
        await expect(p.locator('[data-k="tx-status-%s"] .tx-stand' % tid)).to_have_attribute("data-stand", "geplant")
        await expect(p.locator('[data-k="tx-status-%s"]' % tid)).to_contain_text("Geplant · ")
        await p.goto(adresse(basis))
        naechster = p.locator('[data-k="wu-geplant"]')
        await expect(naechster).to_contain_text("Nächster geplanter Beitrag: „Sommerfest im Hof“, erscheint am ")
        await expect(naechster).not_to_contain_text("vorher veröffentlichst")
        await expect(p.locator('[data-k="wu-geplant-link"]')).to_have_attribute("href", "/admin/schreibwerkstatt/texte/" + tid)
        # Unter „Beiträge“ steht der geplante Beitrag mit seinem Stand; die Zeile führt in den Editor, kein
        # Link zeigt auf die Website (bis 1.0.0 der Reiter „Website-Beiträge“ mit der öffentlichen Fassung).
        await p.goto(adresse(basis, "schreibwerkstatt", "texte"))
        await texte_ansicht(p, "beitraege")
        zeile = p.get_by_role("table", name="Texte").get_by_role("row").filter(has=p.locator('[data-k="tx-oeffnen-%s"]' % tid))
        await expect(zeile.locator('[data-k="tx-status-%s"] .tx-stand' % tid)).to_have_attribute("data-stand", "geplant")
        await expect(zeile.locator('[data-k="tx-status-%s"]' % tid)).to_contain_text("Geplant · ")
        hrefs = await zeile.locator("a[href]").evaluate_all("l => l.map(a => a.getAttribute('href'))")
        assert hrefs == ["/admin/schreibwerkstatt/texte/" + tid], hrefs

        # ------------------------------------------------ Zurückziehen vor dem Zeitpunkt: wieder nie online
        await p.goto(textseite)
        await angaben_oeffnen(p)
        await hier.check()
        await expect(schalter).not_to_be_checked()
        await expect(feld).to_have_count(0)
        await expect(wartet).to_have_attribute("data-aenderung", "entfernen")
        await veroeffentlichen()
        await expect(chip).to_have_attribute("data-wert", "nicht_online")
        await warte_auf(p, "z.texte.some(t => t.id === a[0] && !t.veroeffentlicht && !t.veroeffentlichtAm && t.onlineRevision == null)", tid)
        await p.goto(adresse(basis))
        await expect(p.locator('[data-k="wu-stand"]')).to_be_visible()
        await expect(naechster).to_have_count(0)
        ohne_fehler("Geplante Beiträge")
    finally:
        await k.close()
    schritt("Geplante Beiträge 1.0.0 (ab Etappe 2c mit der Wahl „Beitrag im Blog“): „Erscheint am“ wartet mit dem Text auf „Veröffentlichen“, "
            "Chip und Status „Geplant“ mit Zeitpunkt, Hinweise, Zeitpunkt vorher und nachher ändern, Ablehnungen, Liste, Übersicht mit dem nächsten "
            "geplanten Beitrag, unter „Beiträge“ ohne Link auf die Website, Zurückziehen, vier Sprachen, 390/320 px")

async def seiten_menue_130(b, basis):
    """Website › Seiten (ab 1.3.0): das Menü „⋯“ am Ende jeder Zeile (Umbenennen, Zur Startseite machen, In den
    Papierkorb mit Rückgängig, die Startseite nur nach Rückfrage), eine Website ohne Startseite und die Frage
    nach den ersten Seiten: ohne Seiten beginnen, später aus dem Leerzustand anlegen, Rechtsseiten mit
    Platzhalter; 390 px."""
    k = await b.new_context(viewport={"width": 1280, "height": 900}, device_scale_factor=1, locale="de-DE")
    p = await k.new_page()
    fehler = []
    p.on("pageerror", lambda e: fehler.append(str(e)))

    def ohne_fehler(wo):
        assert not fehler, "%s: %s" % (wo, fehler[:3])

    await p.goto(adresse(basis, "website", "seiten") + "?neu")
    zeile = lambda i: p.locator('[data-k="wst-zeile-%s"]' % i)
    mehr = lambda i: p.locator('[data-k="wst-mehr-%s"]' % i)
    await expect(zeile("start")).to_be_visible()
    # Jede Seite hat das Menü, die Suche nicht; es ist das Letzte in der Zeile.
    n = await p.locator(".wst-zeile[data-seite]").count()
    await expect(p.locator('[data-k^="wst-mehr-"]')).to_have_count(n)
    await expect(mehr("suche")).to_have_count(0)
    rechts = await p.evaluate("""() => [...document.querySelectorAll('.wst-zeile[data-seite]')].map(z => {
      const m = z.querySelector('[data-k^="wst-mehr-"]').getBoundingClientRect(), a = [...z.querySelectorAll('button')].map(x => x.getBoundingClientRect().right);
      return [Math.round(m.right), Math.round(Math.max(...a))]; })""")
    assert all(m == x for m, x in rechts) and len(set(m for m, _ in rechts)) == 1, rechts

    # ------------------------------------------------ Umbenennen: nur der Titel, die Adresse bleibt
    await mehr("lehre").click()
    await p.screenshot(path=fotopfad("w-seiten-menue.png"))
    await p.locator('[data-k="wst-umbenennen-lehre"]').click()
    titel = p.locator('[data-k="wst-um-titel"]')
    await expect(titel).to_be_focused()
    await expect(titel).to_have_value("Lehre")
    await expect(p.locator("#wst-um-hilfe")).to_contain_text("Die Adresse /lehre bleibt")
    await titel.fill("  ")
    await p.locator('[data-k="wst-um-ja"]').click()
    await expect(p.locator("#wst-um-fehler")).to_have_text("Die Seite braucht einen Titel.")
    await titel.fill("Seminare")
    await titel.press("Enter")
    await expect(zeile("lehre").locator(".tx-titel")).to_have_text("Seminare")
    await expect(mehr("lehre")).to_be_focused()
    t = next(x for x in (await zustand(p))["texte"] if x["id"] == "lehre")
    assert (t["titel"], t["slug"]) == ("Seminare", "lehre"), t
    ohne_fehler("Umbenennen")
    schritt("Seiten: Menü „⋯“ am Ende jeder Zeile (nicht bei der Suche); Umbenennen ändert nur den Titel, die Adresse bleibt, ohne Titel der Fehler am Feld")

    # ------------------------------------------------ In den Papierkorb, Rückgängig, die Startseite
    await mehr("lehre").click()
    await p.locator('[data-k="wst-loeschen-lehre"]').click()
    await expect(zeile("lehre")).to_have_count(0)
    await p.locator(".pb-toast").get_by_role("button", name="Rückgängig").click()
    await expect(zeile("lehre")).to_be_visible()
    await mehr("start").click()
    await expect(p.locator('[data-k="wst-zur-start-start"]')).to_have_count(0)
    await p.locator('[data-k="wst-loeschen-start"]').click()
    frage = p.locator('[data-k="wst-start-frage"]')
    await expect(frage).to_contain_text("Ohne Startseite lässt sich die Website nicht veröffentlichen")
    await p.keyboard.press("Escape")
    await expect(zeile("start")).to_be_visible()
    await mehr("start").click()
    await p.locator('[data-k="wst-loeschen-start"]').click()
    await p.locator('[data-k="wst-start-ja"]').click()
    await expect(zeile("start")).to_have_count(0)
    await expect(p.locator('[data-k="wst-ohne-start"]')).to_contain_text("Die Website hat keine Startseite")
    antwort = await p.evaluate("() => Verbindung.befehl('website_veroeffentlichen', {}).then(() => 'ok', f => f.code)")
    assert antwort == "keine_startseite", antwort
    await mehr("lehre").click()
    await p.locator('[data-k="wst-zur-start-lehre"]').click()
    await expect(p.locator('[data-k="wst-ohne-start"]')).to_have_count(0)
    await expect(zeile("lehre").locator(".wst-fest")).to_have_text("Über Name oder Logo")
    ohne_fehler("Papierkorb")
    schritt("Seiten: In den Papierkorb mit „Rückgängig“; die Startseite nur nach Rückfrage, danach ein Hinweis und 409 beim Veröffentlichen, bis eine andere Seite Startseite ist")

    # ------------------------------------------------ Ohne Seiten beginnen, später anlegen
    await p.evaluate("() => window.__PUBLISHER_ATTRAPPE__.testAendern(z => { z.texte = z.texte.filter(x => x.ort !== 'seite'); z.papierkorb = []; z.website.aufbau.rahmen = {}; })")
    await p.goto(adresse(basis, "website", "seiten"))  # ohne ?neu, das die Beispieldaten zurückbrächte
    fenster = p.locator('[data-k="wk-seiten-frage"]')
    await expect(fenster.locator("input")).to_have_count(7)
    await p.screenshot(path=fotopfad("w-erste-seiten.png"))
    await p.locator('[data-k="wk-seiten-ohne"]').click()
    await expect(fenster).to_have_count(0)
    leer = p.locator('[data-k="wst-leer"]')
    await expect(leer).to_contain_text("Noch keine Seiten")
    await p.reload()
    await expect(leer).to_be_visible()
    await expect(fenster).to_have_count(0)
    await p.goto(adresse(basis))
    await expect(p.locator('[data-k="wu-tun-start"]')).to_contain_text("Die Website hat noch keine Seiten")
    await p.locator('[data-k="wu-tun-start-knopf"]').click()
    await leer.locator('[data-k="wst-erste-seiten"]').click()
    await expect(fenster).to_be_visible()
    await p.locator('[data-k="wk-seite-blog"]').uncheck()
    await p.locator('[data-k="wk-seiten-anlegen"]').click()
    await expect(p.locator(".wst-zeile[data-seite]")).to_have_count(6)
    await p.goto(adresse(basis, "website", "angaben"))
    for art in ("impressum", "datenschutz", "nutzungsbedingungen"):
        await expect(p.locator('[data-k="wan-recht-%s"]' % art)).to_have_attribute("data-zustand", "platzhalter")
    await expect(p.locator('[data-k="wan-recht-hinweis-impressum"]')).to_have_text("Hier steht erst ein Hinweis. Füge deine Angaben ein.")
    ohne_fehler("Erste Seiten")
    schritt("Erste Seiten: gefragt statt angelegt, „Ohne Seiten beginnen“ gilt auch nach dem Neuladen, Übersicht und Leerzustand sagen es; später gewählte angelegt, Impressum, Datenschutzerklärung und Nutzungsbedingungen mit Platzhalter")

    await p.set_viewport_size({"width": 390, "height": 844})
    await p.goto(adresse(basis, "website", "seiten"))
    await expect(p.locator(".wst-zeile").first).to_be_visible()
    await ohne_waagrecht(p, 390, "Seiten mit Menü 390 px")
    await p.screenshot(path=fotopfad("w-seiten-menue-390.png"))
    ohne_fehler("Seiten 390 px")
    await k.close()


async def wartung_130(b, basis):
    """Website › Angaben › Wartungsmodus (ab 1.3.0): der Schalter wirkt sofort, der eigene Satz speichert
    sich selbst, die Übersicht nennt den Modus unter „Zu tun“; vier Sprachen, 390 px."""
    k = await b.new_context(viewport={"width": 1280, "height": 900}, device_scale_factor=1, locale="de-DE")
    p = await k.new_page()
    fehler = []
    p.on("pageerror", lambda e: fehler.append(str(e)))
    await p.goto(adresse(basis, "website", "angaben") + "?neu")
    an = p.locator('[data-k="wan-wartung-an"]')
    await expect(an).to_have_attribute("aria-checked", "false")
    await an.click()
    await expect(an).to_have_attribute("aria-checked", "true")
    await expect(p.locator(".pb-toast")).to_contain_text("Der Wartungsmodus ist an.")
    satz = p.locator('[data-k="wwa-text"]')
    await expect(satz).to_have_attribute("placeholder", "Diese Website wird gerade überarbeitet und ist bald wieder da.")
    await satz.fill("Wir bauen um, bis 18 Uhr.")
    await satz.blur()
    await warte_auf(p, "z.website.wartung === true && z.website.wartungText === 'Wir bauen um, bis 18 Uhr.'")
    await p.locator('[data-k="wan-wartung"]').scroll_into_view_if_needed()
    await p.screenshot(path=fotopfad("w-wartung.png"))
    await p.goto(adresse(basis))
    tun = p.locator('[data-k="wu-tun-wartung"]')
    await expect(tun).to_contain_text("Die Website ist im Wartungsmodus")
    await p.locator('[data-k="wu-tun-wartung-knopf"]').click()
    await expect(p.locator('[data-k="wan-wartung"] h2')).to_be_in_viewport()
    for sprache, name in (("en", "Maintenance mode"), ("fr", "Mode maintenance"), ("es", "Modo de mantenimiento"), ("de", "Wartungsmodus")):
        await p.evaluate("sprache => P.setze({sprache})", sprache)
        await expect(p.locator('[data-k="wan-wartung"] h2')).to_have_text(name)
    await p.set_viewport_size({"width": 390, "height": 844})
    await ohne_waagrecht(p, 390, "Wartung 390 px")
    await an.click()
    await expect(an).to_have_attribute("aria-checked", "false")
    await warte_auf(p, "z.website.wartung === false && z.website.wartungText !== ''")
    assert not fehler, fehler[:3]
    schritt("Wartungsmodus: Schalter wirkt sofort, eigener Satz bleibt beim Ausschalten, die Übersicht nennt ihn unter „Zu tun“ mit dem Weg dorthin; vier Sprachen, 390 px")
    await k.close()


TEILE = [website_aufbau, website_rahmenfolge, themes, beitragsschutz, veroeffentlichen_spaete_antwort_040, veroeffentlichen_wartet_0250, website_050, veroeffentlichung_051,
         website_uebersicht_0250, erste_schritte_4c, website_leiste, seiten_liste, seiten_menue_130, wartung_130, aussehen_reiter, angaben_selbst, zugriff_neu_geladen,
         bibliothek_0250, bibliothek_fenster, geplant_100, paket_100]
