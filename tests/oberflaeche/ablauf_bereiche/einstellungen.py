"""Einstellungen ab Etappe 6 (docs/VEREINFACHUNG.md 4.8): eine Seite mit vier Abschnitten (Du und
Publisher, Sicherung und Schlüssel, Updates, Über Publisher), darin das Protokoll (eingeklappt unter
Über Publisher), Sicherung und Zustand, der Ordner für Sicherungen, Updates und die Anrede (Stand
Einzelplatz: ohne Konten, Rollen und Anmeldung).

Jeder Teil in TEILE läuft in eigenen Browserkontexten mit den Beispieldaten der Attrappe
(`?neu`) und lässt sich einzeln starten: `python3 tests/oberflaeche/ablauf.py --nur <teil>`.
`einstellungen_unterseiten` braucht der Hauptablauf (`hauptablauf.py`); sie setzt dessen Stand voraus.
"""
import re
from playwright.async_api import expect
from .gemeinsam import (EINST_ABSCHNITTE, EINST_TITEL, adresse, angaben_oeffnen, backend, bereit, einst_oeffnen, fotopfad, krumen_sind, ohne_waagrecht, palette_oeffnen,
    schritt, warte_auf, zustand)


async def gruppe_foto(p, element_id, name):
    """Bildschirmfoto eines Teils der Einstellungen. Der Inhalt scrollt in einem eigenen Behälter und
    schnitte das Foto ab, darum kurz ein hohes Fenster (Skalierung bleibt 1)."""
    alt = p.viewport_size
    await p.set_viewport_size({"width": alt["width"], "height": 2400})
    # Die Seite zeichnet nach der Größenänderung neu; der Locator findet den Inhalt danach wieder.
    await bereit(p)
    await p.locator("#" + element_id).screenshot(path=fotopfad(name + ".png"))
    await p.set_viewport_size(alt)


# Die Abschnitte als Karten (Rand, Innenabstand, Überschrift, letzte Zeile, Breite und Lage in der
# Spalte). Gruppen in einem Abschnitt zählen nicht; die letzte Zeile zählt nur, wenn nach ihr nichts
# mehr in der Karte steht.
KARTEN_JS = """() => {
  // Ab Gestaltung 2 steht die Spalte (höchstens 880 px) mittig in der Seite.
  const seite = document.querySelector('.pe-seite'), cs = getComputedStyle(seite), pl = parseFloat(cs.paddingLeft);
  const links = seite.getBoundingClientRect().left + pl + Math.max(0, (seite.clientWidth - pl - parseFloat(cs.paddingRight) - 880) / 2);
  return [...seite.querySelectorAll('section.pe-ab')].filter(s => !s.parentElement.closest('.pe-ab')).map(s => {
    const c = getComputedStyle(s), t = s.querySelector(':scope > .pe-ab-titel'), r = s.getBoundingClientRect();
    const zeilen = [...s.querySelectorAll('.pb-einstellung')].filter(x => x.getClientRects().length), letzte = zeilen[zeilen.length - 1];
    const amEnde = letzte && Math.abs(letzte.getBoundingClientRect().bottom - (r.bottom - parseFloat(c.paddingBottom) - parseFloat(c.borderBottomWidth))) <= 1;
    return { id: s.id, ebene: t ? t.tagName : null, rand: c.borderTopWidth + ' ' + c.borderTopStyle, innen: [c.paddingTop, c.paddingRight, c.paddingBottom, c.paddingLeft],
      radius: c.borderTopLeftRadius, titel: t ? getComputedStyle(t).borderBottomWidth : null, zeilen: zeilen.length, letzte: amEnde ? getComputedStyle(letzte).borderBottomWidth : null,
      breite: Math.round(r.width), links: r.left, sollLinks: links };
  });
}"""


async def oben_sichtbar(p, element_id):
    """Das Element steht sichtbar im Inhalt (etwa nach einem Sprung wie /admin/einstellungen/sicherung),
    seine Überschrift nicht unter dem Seitenkopf."""
    el = p.locator("#" + element_id)
    await expect(el).to_be_visible()
    await bereit(p)
    r = await p.evaluate("""id => { const el = document.getElementById(id), t = el.querySelector('h2, h3') || el, r = t.getBoundingClientRect();
      const k = document.querySelector('.pb-seitenkopf').getBoundingClientRect(); return { top: r.top, kopf: k.bottom, hoehe: innerHeight }; }""", element_id)
    assert r["top"] >= r["kopf"] - 1 and r["top"] < r["hoehe"], ("nicht sichtbar", element_id, r)
    return r


async def klappe_auf(p, k):
    """Öffnet eine eingeklappte Gruppe der Einstellungen (etwa die Liste der Sicherungen oder das
    Protokoll); offen bleibt sie offen."""
    knopf = p.locator('[data-k="%s"]' % k)
    await expect(knopf).to_be_visible()
    if await knopf.get_attribute("aria-expanded") != "true":
        await knopf.click()
    await expect(knopf).to_have_attribute("aria-expanded", "true")


# Wege der Seiten bis Etappe 5: Sie führen zu ihrem Abschnitt (einstellungen.js, umleiten).
EINST_ALT = {"sprache": "du", "websites": "du", "system": "ueber", "audit": "ueber"}


# Wege früherer Stände und unbekannte Wege führen zum Anfang der Seite.
EINST_ENTFALLEN = ["profil", "konto", "sicherheit", "benachrichtigungen", "meine-daten", "allgemein", "betrieb", "aufbewahrung", "darstellung",
                   "google", "rss-feeds", "benutzer", "rollen", "funktionen", "datenschutz", "apps", "ki", "diagnose", "wartung", "website",
                   "gibt-es-nicht", "sicherung/alt"]


def abschnitte_js():
    return "() => [...document.querySelectorAll('.pe-seite section.pe-ab')].filter(s => !s.parentElement.closest('.pe-ab')).map(s => s.querySelector('h2').textContent.trim())"


async def einstellungen_unterseiten(p, basis, foto, ohne_fehler):
    """Die Einstellungen als eine Seite (ab Etappe 6): /admin/einstellungen mit den vier Abschnitten,
    der Knopf im Fuß der Leiste führt hin (ohne Neuladen) und trägt den Ort, Titel, Tab und Brotkrume
    ab 1.0.0 ohne Brotkrumen (über ihr steht nichts), keine Reiter und kein Flyout; /admin/einstellungen/<abschnitt> zeigt dieselbe
    Seite und rückt den Abschnitt in den Blick (Fokus auf seiner Überschrift, Verlauf, Zurück im
    Browser); Wege der früheren Seiten führen zu ihrem Abschnitt, entfallene zum Anfang; kein
    Kontomenü und keine Glocke; die Suchpalette kennt jeden Abschnitt, auch über alte Begriffe."""
    await p.goto(backend(basis, "schreibwerkstatt/texte"))
    await expect(p.locator('[data-k="nav-konto"], .pb-konto, [data-k="nav-glocke"]')).to_have_count(0)
    await p.evaluate("window.__ohneNeuladen = true")
    await einst_oeffnen(p)
    await expect(p).to_have_url(backend(basis, "einstellungen"))
    await expect(p.locator(".pb-seitentitel")).to_have_text("Einstellungen")
    await krumen_sind(p, titel="Einstellungen")
    await expect(p).to_have_title("Einstellungen · Publisher")
    assert await p.evaluate("window.__ohneNeuladen === true"), "Der Knopf Einstellungen hat neu geladen"
    assert await p.evaluate(abschnitte_js()) == EINST_TITEL
    await expect(p.locator('nav.pb-nav [data-k="nav-zurueck"], nav.pb-nav .pb-einst-nav, [data-k="einst-flyout"], .pb-register, [data-k^="reiter-"]')).to_have_count(0)
    await foto("einstellungen-seite")
    # Jeder Abschnitt über seinen Weg (wie ein Verweis aus dem Programm): dieselbe Seite, der Abschnitt
    # im Blick, der Fokus auf seiner Überschrift, ein Eintrag im Verlauf.
    for ab in EINST_ABSCHNITTE:
        await p.evaluate("a => P.navigiere('einstellungen', a)", ab)
        await expect(p).to_have_url(backend(basis, "einstellungen/" + ab))
        await expect(p.locator("#pe-%s-titel" % ab)).to_be_focused()
        await oben_sichtbar(p, "pe-" + ab)
        await expect(p.locator(".pb-seitentitel")).to_have_text("Einstellungen")
    assert await p.evaluate("window.__ohneNeuladen === true"), "Ein Sprung hat neu geladen"
    await p.go_back()
    await expect(p).to_have_url(backend(basis, "einstellungen/updates"))
    await expect(p.locator("#pe-updates-titel")).to_be_focused()
    await p.go_forward()
    await expect(p).to_have_url(backend(basis, "einstellungen/ueber"))
    ohne_fehler("Einstellungen: eine Seite")
    schritt("Einstellungen (ab Etappe 6): eine Seite mit Du und Publisher, Sicherung und Schlüssel, Updates und Über Publisher; der Knopf im Fuß führt ohne Neuladen hin, Titel, Tab und Brotkrume „Einstellungen“, keine Reiter und kein Flyout; jeder Abschnitt über seinen Weg mit Fokus auf der Überschrift, Zurück und Vor im Browser")

    # Wege der früheren Seiten führen zu ihrem Abschnitt, entfallene und unbekannte zum Anfang (Adresse ersetzt).
    for alt, ab in EINST_ALT.items():
        await p.goto(backend(basis, "einstellungen/" + alt))
        await expect(p).to_have_url(backend(basis, "einstellungen/" + ab))
        await expect(p.locator("#pe-%s-titel" % ab)).to_be_focused()
    for weg in EINST_ENTFALLEN:
        await p.goto(backend(basis, "einstellungen/" + weg))
        await expect(p).to_have_url(backend(basis, "einstellungen"))
        await expect(p.locator("#pe-du")).to_be_visible()
    ohne_fehler("Einstellungen: alte Wege")
    schritt("Alte Wege (sprache, websites, system, audit) führen zu ihrem Abschnitt; entfallene (aufbewahrung, profil, benutzer, datenschutz, wartung, diagnose …) und unbekannte zum Anfang der Einstellungen")

    # Suchpalette: jeder Abschnitt mit seinem Pfad, auch über alte Begriffe; „Zugriff“ findet Website › Angaben.
    for suche, text, ziel in (("Protokoll", "Einstellungen › Über Publisher", "einstellungen/ueber"),
                              ("Anrede", "Einstellungen › Du und Publisher", "einstellungen/du"),
                              ("Backup", "Einstellungen › Sicherung und Schlüssel", "einstellungen/sicherung"),
                              ("Aktualisierung", "Einstellungen › Updates", "einstellungen/updates"),
                              ("Zugriff", "Website › Angaben", "website/angaben")):
        await p.goto(backend(basis, "schreibwerkstatt/texte"))
        await (await palette_oeffnen(p)).fill(suche)
        await p.locator(".pb-palette-eintrag", has_text=text).first.click()
        await expect(p).to_have_url(backend(basis, ziel))
    ohne_fehler("Einstellungen: Palette")
    schritt("Kein Kontomenü und keine Glocke; die Suchpalette kennt jeden Abschnitt der Einstellungen (Protokoll, Anrede, Backup, Aktualisierung) und Website › Angaben über „Zugriff“")


async def einstellungen_050(b, basis):
    """Einstellungen (eine Seite, eigene Browserkontexte, Beispieldaten): Einstellungszeilen
    (Beschriftung links, Steuerung rechts), die vier Abschnitte als Karten in einer Spalte, Symbol im
    Seitenkopf; „Jetzt sichern“ in Sicherung und Schlüssel, der Assistent „Wiederherstellen“ mit drei
    Wegen; Liste der Sicherungen und Protokoll eingeklappt; 1024, Zoom 200 % und Tablet 820 mit
    eingeklappter Leiste sowie Handy 390, jeweils ohne waagrechtes Scrollen."""
    k = await b.new_context(viewport={"width": 1440, "height": 900}, device_scale_factor=1, locale="de-DE")
    p = await k.new_page()
    fehler = []
    p.on("pageerror", lambda e: fehler.append("Skriptfehler: " + str(e)))
    p.on("console", lambda m: fehler.append("Konsole: " + m.text) if m.type == "error" else None)

    def foto(name):
        return p.screenshot(path=fotopfad("einst050-" + name + ".png"))

    def ohne_fehler(wo):
        assert not fehler, "%s: %s" % (wo, fehler[:3])

    await p.goto(adresse(basis) + "?neu")
    await expect(p.locator(".pb-nav")).to_be_visible()

    # ------------------------------------------------ Einstellungszeilen, Karten, Seitenkopf
    await einst_oeffnen(p)
    sprache = p.get_by_role("radiogroup", name="Sprache der Oberfläche")
    await expect(sprache.get_by_role("radio")).to_have_text(["Deutsch", "English", "Français", "Español"])
    await expect(sprache.get_by_role("radio", name="Deutsch")).to_have_attribute("aria-checked", "true")
    # In einem Zug gemessen: Die Seite zeichnet beim Nachladen neu.
    m = await (await p.wait_for_function("""() => { const x = document.getElementById('pe-sprache-zeile');
      const t = x && x.querySelector('.pb-einstellung-titel').getBoundingClientRect(), s = x && x.querySelector('.pb-einstellung-steuerung').getBoundingClientRect();
      return t && t.width && s.width ? { titelRechts: t.right, steuerungLinks: s.left } : null; }""")).json_value()
    assert m["steuerungLinks"] > m["titelRechts"], ("Steuerung rechts der Beschriftung", m)
    # Keine Serifenschrift in den Überschriften (ENTWURF §4).
    assert await p.evaluate("() => [...document.querySelectorAll('.pe-ab-titel, .pb-seitentitel')].every(h => !/Serif|Georgia/.test(getComputedStyle(h).fontFamily))")
    # Jeder Abschnitt ist eine Karte mit h2 in einer lesbaren Spalte: Rand 1 px, Innenabstand 24 px,
    # die Überschrift ohne Linie, die letzte Zeile der Karte endet ohne Linie; 880 px breit und ab
    # Gestaltung 2 mittig in der Seite.
    await bereit(p)
    karten = await p.evaluate(KARTEN_JS)
    assert [x["id"] for x in karten] == ["pe-" + x for x in EINST_ABSCHNITTE], karten
    for x in karten:
        assert x["ebene"] == "H2", ("Abschnitt mit h2", x)
        assert x["rand"] == "1px solid" and x["innen"] == ["24px", "24px", "24px", "24px"] and x["radius"] != "0px", ("Abschnitt als Karte", x)
        assert x["titel"] == "0px" and x["letzte"] in (None, "0px"), ("Überschrift und letzte Zeile ohne Linie", x)
        assert x["breite"] == 880 and abs(x["links"] - x["sollLinks"]) <= 1, ("Spalte 880 px mittig", x)
    # Der Seitenkopf zeigt das Symbol der Einstellungen aus dem Register (wie der Knopf im Fuß).
    symbol = await p.evaluate("""() => { const i = document.querySelector('.pb-seitentitel > i');
      return [i && [...i.classList].find(c => c.startsWith('sym-')), 'sym-' + P.nav.knoten('einstellungen').icon, !!(i && i.querySelector('svg path'))]; }""")
    assert symbol == ["sym-gear-six", "sym-gear-six", True], symbol
    # „Jetzt sichern“ steht in seiner Zeile unter Sicherung und Schlüssel, der Zeitplan ist fest.
    jetzt = p.locator('#pe-sicherung [data-k="pe-jetzt-sichern"]')
    await expect(jetzt).to_have_text(re.compile("Jetzt sichern"))
    await expect(jetzt).to_be_enabled()
    await expect(p.locator('[data-k="pe-stand"]')).to_contain_text("Publisher sichert täglich und behält die letzten zehn.")
    await expect(p.get_by_role("radiogroup", name="Automatisch sichern")).to_have_count(0)
    await expect(p.get_by_role("radiogroup", name="Aufbewahren")).to_have_count(0)
    # Eingeklappt: die Liste der Sicherungen und das Protokoll.
    await expect(p.locator('[data-k="pe-sicherungen-klappe"]')).to_have_attribute("aria-expanded", "false")
    await expect(p.locator('[data-k="pe-sicherungen"]')).to_have_count(0)
    await expect(p.locator('[data-k="au-klappe"]')).to_have_attribute("aria-expanded", "false")
    await expect(p.locator('[data-k="au-liste"]')).to_have_count(0)
    # Über Publisher: Hilfe und die Rechtstexte als Verweise, die Fassung.
    await expect(p.locator('[data-k="pe-verweise"] a')).to_have_text(["Hilfe", "Nutzungsbedingungen", "Datenschutzhinweise"])
    await expect(p.locator('[data-k="pe-fassung"]')).to_contain_text("0.1.0")
    await gruppe_foto(p, "einst-seite", "einst050-seite")
    ohne_fehler("Zeilen und Karten")
    schritt("Einstellungen: Zeilen mit Steuerung rechts, vier Abschnitte als Karten (h2) in einer Spalte von 880 px, Überschriften ohne Serife, Symbol im Seitenkopf, „Jetzt sichern“ unter Sicherung und Schlüssel mit festem Zeitplan, Liste der Sicherungen und Protokoll eingeklappt, Verweise und Fassung unter Über Publisher")

    # ------------------------------------------------ Assistent „Wiederherstellen“
    knopf = p.locator('[data-k="pe-wiederherstellen"]')
    await knopf.click()
    fenster = p.locator('[data-k="wk-woher-fenster"]')
    await expect(fenster).to_contain_text("Woher kommt die Sicherung?")
    await expect(fenster.locator("button.wk-woher-wahl")).to_have_count(3)
    await expect(fenster.locator('[data-k="wk-woher-dieser"]')).to_contain_text("Früherer Stand dieser Website")
    await expect(fenster.locator('[data-k="wk-woher-datei"]')).to_contain_text("Aus einer Sicherungsdatei")
    await expect(fenster.locator('[data-k="wk-woher-vom"]')).to_contain_text("Vom Webspace")
    await foto("woher")
    await p.keyboard.press("Escape")
    await expect(fenster).to_have_count(0)
    await expect(knopf).to_be_focused()
    # Aus einer Datei: das Fenster dafür; der frühere Stand: „Auf diesen Stand zurücksetzen?“.
    await knopf.click()
    await p.locator('[data-k="wk-woher-datei"]').click()
    await expect(p.locator('[data-k="wk-wieder-fenster"]')).to_be_visible()
    await expect(fenster).to_have_count(0)
    await p.keyboard.press("Escape")
    await expect(p.locator('[data-k="wk-wieder-fenster"]')).to_have_count(0)
    await knopf.click()
    await p.locator('[data-k="wk-woher-vom"]').click()
    await expect(p.locator('[data-k="wk-vom-fenster"]')).to_be_visible()
    await p.keyboard.press("Escape")
    await expect(p.locator('[data-k="wk-vom-fenster"]')).to_have_count(0)
    await knopf.click()
    await p.locator('[data-k="wk-woher-dieser"]').click()
    zr = p.locator('[data-k="pe-zr-fenster"]')
    await expect(zr).to_contain_text("bekommt wieder den Stand vom")
    await expect(p.locator('[data-k="pe-zr-sicherung"] option')).to_have_count(3)
    await expect(p.locator('[data-k="pe-zr-schluessel"]')).to_be_focused()
    await p.keyboard.press("Escape")
    await expect(zr).to_have_count(0)
    # Ohne fertige Sicherung gibt es den früheren Stand nicht.
    await p.evaluate("() => window.__PUBLISHER_ATTRAPPE__.testAendern(z => { z.sicherung.liste = []; })")
    await p.reload()
    await knopf.click()
    await expect(fenster.locator("button.wk-woher-wahl")).to_have_count(2)
    await expect(p.locator('[data-k="wk-woher-dieser"]')).to_have_count(0)
    await p.keyboard.press("Escape")
    ohne_fehler("Wiederherstellen")
    schritt("Wiederherstellen als Assistent: „Woher kommt die Sicherung?“ mit früherem Stand dieser Website, Sicherungsdatei und Webspace; jeder Weg führt in sein Fenster, Esc gibt den Fokus zurück; ohne fertige Sicherung nur Datei und Webspace")

    # ------------------------------------------------ 1024, Zoom 200 % und Tablet 820
    await p.goto(adresse(basis) + "?neu")
    await expect(p.locator(".pb-nav")).to_be_visible()
    await p.set_viewport_size({"width": 1024, "height": 768})
    await p.goto(adresse(basis, "einstellungen", "sicherung"))
    await klappe_auf(p, "pe-sicherungen-klappe")
    await expect(p.locator('[data-k="pe-sicherungen"]')).to_be_visible()
    await ohne_waagrecht(p, 1024, "Sicherung 1024")
    await foto("sicherung-1024")
    # Zoom 200 % (1440 px Bildschirm: 720 × 450 CSS-Pixel): nichts ragt heraus, die Seite rollt als eins,
    # auch mit offener Liste der Sicherungen und offenem Protokoll.
    await p.set_viewport_size({"width": 720, "height": 450})
    await bereit(p)
    await klappe_auf(p, "au-klappe")
    for ab in EINST_ABSCHNITTE:
        await p.evaluate("a => P.navigiere('einstellungen', a)", ab)
        await expect(p.locator("#pe-%s-titel" % ab)).to_be_focused()
        await bereit(p)
        await ohne_waagrecht(p, 720, ab + " Zoom 200 %")
    await p.set_viewport_size({"width": 820, "height": 1180})
    await bereit(p)
    await ohne_waagrecht(p, 820, "Einstellungen 820")
    # Eingeklappte Leiste: Der Knopf Einstellungen im Fuß ist ein Symbol mit seinem Namen als `title`.
    # In den Einstellungen trägt er die Auswahl, kein Eintrag der Leiste.
    nav = p.locator("nav.pb-nav")
    await p.goto(adresse(basis, "bibliothek"))
    await expect(nav).to_have_attribute("data-zu", "1")
    knopf = nav.locator('[data-k="nav-einst"]')
    await expect(knopf).to_have_attribute("title", "Einstellungen")
    await expect(knopf).not_to_have_attribute("data-an", "1")
    await einst_oeffnen(p)
    await expect(knopf).to_have_attribute("data-an", "1")
    await expect(nav.locator('.pb-nav-liste [aria-current="page"]')).to_have_count(0)
    await ohne_waagrecht(p, 820, "Einstellungen 820 mit eingeklappter Leiste")
    await foto("leiste-820")
    ohne_fehler("Tablet")
    schritt("Einstellungen: 1024, Zoom 200 % (mit offener Liste und offenem Protokoll) und Tablet 820 ohne waagrechtes Scrollen; eingeklappte Leiste mit dem Knopf Einstellungen als Symbol, der die Auswahl trägt")
    await k.close()

    # ------------------------------------------------ Handy 390: Schublade, eine Spalte
    k = await b.new_context(viewport={"width": 390, "height": 844}, device_scale_factor=1, is_mobile=True, has_touch=True, locale="de-DE")
    p = await k.new_page()
    p.on("pageerror", lambda e: fehler.append("Skriptfehler: " + str(e)))
    p.on("console", lambda m: fehler.append("Konsole: " + m.text) if m.type == "error" else None)
    await p.goto(adresse(basis) + "?neu")
    menue, sch = p.locator('[data-k="nav-menue"]'), p.locator(".pb-nav-schublade")
    await expect(menue).to_be_visible()
    await p.goto(adresse(basis, "schreibwerkstatt", "texte"))
    await expect(menue).to_be_visible()
    # Unten in der Schublade steht der Knopf Einstellungen; er führt zur Seite und schließt die Schublade.
    await einst_oeffnen(p)
    await expect(p).to_have_url(adresse(basis, "einstellungen"))
    await expect(sch).to_have_count(0)
    await expect(p.locator(".pb-kopf-titel")).to_have_text("Einstellungen")
    await bereit(p)
    await ohne_waagrecht(p, 390, "Einstellungen 390")
    await p.screenshot(path=fotopfad("einst050-seite-390.png"))
    await klappe_auf(p, "pe-sicherungen-klappe")
    await expect(p.locator('[data-k="pe-sicherungen"]')).to_be_visible()
    await bereit(p)
    await ohne_waagrecht(p, 390, "Sicherungen 390")
    # Ein aufgeklappter Eintrag des Protokolls: Die langen Prüfsummen brechen um, nichts ragt heraus.
    await klappe_auf(p, "au-klappe")
    await p.locator('[data-k="au-e-11"] .au-kopf').tap()
    await expect(p.locator('[data-k="au-detail-11"]')).to_contain_text("Eintrag-Hash")
    await bereit(p)
    await ohne_waagrecht(p, 390, "Protokoll mit Details 390")
    await p.screenshot(path=fotopfad("einst050-protokoll-390.png"))
    ohne_fehler("Handy")
    schritt("Einstellungen auf dem Handy 390: in der Schublade unten der Knopf Einstellungen, die Seite in einer Spalte, offene Liste der Sicherungen und ein aufgeklappter Eintrag des Protokolls ohne waagrechtes Scrollen")
    await k.close()


async def protokoll_090(b, basis):
    """Einstellungen › Über Publisher › Protokoll (einstellungen_audit.js, eingeklappt; ersetzt „Audit &
    Sicherheit“ bis 0.29): die Prüfung der Kette beim Aufklappen (unversehrt mit Zahl der Einträge, nach
    einer Änderung an einem Eintrag „verändert“ mit der Nummer, an der die Kette bricht, auch im Zustand
    darüber), die Einträge neueste zuerst mit
    Ergebnis, aufklappbaren Details (Nummer, Zeit, Aktion, Objekt, Ergebnis, Fehlercode, Anfrage, beide
    Prüfsummen) und „Weitere laden“; kein Filter, kein Export, keine Aufbewahrung, kein Knopf, der einen
    Eintrag ändert. Daten: Attrappe 60-betrieb.js (elf Einträge, Nr. 5 fehlgeschlagen mit „konflikt“)."""
    k = await b.new_context(viewport={"width": 1440, "height": 900}, device_scale_factor=1, locale="de-DE")
    p = await k.new_page()
    fehler = []
    p.on("pageerror", lambda e: fehler.append("Skriptfehler: " + str(e)))
    p.on("console", lambda m: fehler.append("Konsole: " + m.text) if m.type == "error" else None)

    def foto(name, **o):
        return p.screenshot(path=fotopfad("protokoll-" + name + ".png"), **o)

    def ohne_fehler(wo):
        assert not fehler, "%s: %s" % (wo, fehler[:3])

    async def testaendern(js):
        await p.evaluate("() => window.__PUBLISHER_ATTRAPPE__.testAendern(z => { %s })" % js)

    await p.goto(adresse(basis) + "?neu")
    await expect(p.locator(".pb-nav")).to_be_visible()

    # ------------------------------------------------ Seite, Prüfung, Einträge
    await einst_oeffnen(p, "ueber")
    await expect(p.locator('[data-k="au-klappe"]')).to_have_text("Protokoll")
    await expect(p.locator('[data-k="au-pruefung"]')).to_have_count(0)
    await klappe_auf(p, "au-klappe")
    # Was es nicht mehr gibt: Filter, Export, Aufbewahrung, Befunde mit Wiederherstellung, Wartungszugriff.
    await expect(p.locator('[data-k="au-ergebnis"], [data-k="au-aktion"], [data-k^="au-filter"], [data-k^="au-export"], [data-k="au-tage"], '
                           '[data-k^="au-aufbewahrung"], [data-k="au-befunde"], [data-k="au-integritaet"], [data-k^="au-wartung"]')).to_have_count(0)
    status = p.locator('[data-k="au-pruefung"]')
    await expect(status).to_have_attribute("data-status", "ok")
    await expect(status).to_have_attribute("role", "status")
    await expect(status).to_contain_text("Protokoll unversehrt")
    await expect(status).to_contain_text("Alle 11 Einträge sind lückenlos verkettet. Sie passen zum Stand im Schlüsselbund (Eintrag 11).")
    await expect(status).to_have_attribute("data-anker", "bestaetigt")
    await expect(status).to_contain_text("Wer auch an das Schlüsselbund kommt, kann beides ändern.")
    zeilen = p.locator('[data-k="au-liste"] > li.au-eintrag')
    await expect(zeilen).to_have_count(11)
    nummern = await zeilen.evaluate_all("l => l.map(x => x.dataset.k)")
    assert nummern == ["au-e-%d" % n for n in range(11, 0, -1)], nummern
    await expect(p.locator('[data-k="au-e-11"] .au-was')).to_contain_text("website_grunddaten_setzen")
    await expect(p.locator('[data-k="au-e-5"]')).to_have_attribute("data-ergebnis", "fehlgeschlagen")
    await expect(p.locator('[data-k="au-e-5"] .au-chip')).to_have_text("fehlgeschlagen")
    await expect(p.locator('[data-k="au-liste"] > li[data-ergebnis="fehlgeschlagen"]')).to_have_count(1)
    await expect(p.locator('[data-k="au-mehr"], [data-k="au-leer"]')).to_have_count(0)
    # Es gibt bewusst keinen Knopf, der einen Eintrag ändert oder löscht: nur Prüfen und Aufklappen.
    knoepfe = await p.locator("#pe-audit button").evaluate_all("l => l.map(x => x.dataset.k || x.className)")
    assert all(x == "au-pruefen" or x == "au-kopf" for x in knoepfe), knoepfe
    await foto("seite")
    await gruppe_foto(p, "pe-audit", "protokoll-ganz")
    ohne_fehler("Protokoll: Seite")
    schritt("Protokoll: eingeklappt unter Über Publisher, beim Aufklappen geprüft: „Protokoll unversehrt“ (11 Einträge lückenlos verkettet) als Status, elf Einträge neueste zuerst, Nr. 5 fehlgeschlagen; kein Filter, kein Export, keine Aufbewahrung, kein Knopf zum Ändern")

    # ------------------------------------------------ Details
    kopf = p.locator('[data-k="au-e-5"] .au-kopf')
    await expect(kopf).to_have_attribute("aria-expanded", "false")
    await expect(kopf).to_contain_text("text_speichern")
    await kopf.click()
    await expect(kopf).to_have_attribute("aria-expanded", "true")
    await expect(kopf).to_have_attribute("aria-controls", "au-d-5")
    detail = p.locator('[data-k="au-detail-5"]')
    begriffe = [x.strip() for x in await detail.locator("dt").all_inner_texts()]
    assert begriffe == ["Nr.", "Zeit (UTC)", "Aktion", "Objekt", "Ergebnis", "Fehlercode", "Anfrage", "Vorheriger Hash", "Eintrag-Hash"], begriffe
    await expect(detail).to_contain_text("konflikt")
    await expect(detail).to_contain_text("a83d5f12-4c6e-4b70-9e2a-d1b7c08f5e69")
    # Beide Prüfsummen vollständig: Der Vorgänger von Nr. 5 ist die Prüfsumme von Nr. 4.
    z = await zustand(p)
    e4, e5 = (next(x for x in z["protokoll"] if x["nummer"] == n) for n in (4, 5))
    assert e5["vorherigerHash"] == e4["eintragHash"], (e4, e5)
    await expect(detail).to_contain_text(e5["eintragHash"])
    await expect(detail).to_contain_text(e4["eintragHash"])
    await foto("detail")
    # Ein Eintrag ohne Objekt, Fehler und Anfrage (das Ereignis der Werkstatt „website_anlegen“, wie
    # src/werkstatt.rs es beim Anlegen einträgt): keine leeren Zeilen; er hat den Anfangswert als Vorgänger.
    await p.locator('[data-k="au-e-1"] .au-kopf').click()
    # Wartend vergleichen: Unter Last stand das Aufklappen beim sofortigen Auslesen noch aus (leere Liste).
    await expect(p.locator('[data-k="au-detail-1"] dt')).to_have_text(["Nr.", "Zeit (UTC)", "Aktion", "Ergebnis", "Vorheriger Hash", "Eintrag-Hash"])
    await expect(p.locator('[data-k="au-detail-1"]')).to_contain_text("website_anlegen")
    await expect(p.locator('[data-k="au-detail-1"]')).to_contain_text("0" * 64)
    await kopf.click()
    await expect(kopf).to_have_attribute("aria-expanded", "false")
    await expect(detail).to_have_count(0)
    await expect(p.locator('[data-k="au-detail-1"]')).to_be_visible()
    ohne_fehler("Protokoll: Details")
    schritt("Protokoll: Details aufklappbar (aria-expanded, aria-controls) mit Nr., Zeit, Aktion, Objekt, Ergebnis, Fehlercode, Anfrage und beiden Prüfsummen; leere Angaben fehlen, der erste Eintrag verweist auf den Anfangswert")

    # ------------------------------------------------ Bruch der Kette, auch im Zustand
    await testaendern("z.protokoll[3].name = 'text_loeschen';")
    await p.locator('[data-k="au-pruefen"]').click()
    await expect(status).to_have_attribute("data-status", "bruch")
    await expect(status).to_contain_text("Protokoll verändert")
    await expect(status).to_contain_text("Die Kette bricht bei Eintrag 4")
    await foto("bruch")
    await p.locator('[data-k="pe-diagnose-erneut"]').click()
    diag = p.locator('#pe-ueber .pe-diag[data-status="fehler"]')
    await expect(diag).to_have_count(1)
    await expect(diag).to_contain_text("Protokoll")
    await expect(diag).to_contain_text("Die Kette bricht bei Eintrag 4")
    # Wieder hergestellt: Nach dem Neuladen prüft das Aufklappen neu, die Kette ist unversehrt.
    await testaendern("z.protokoll[3].name = 'bibliothek_umbenennen';")
    await p.reload()
    await klappe_auf(p, "au-klappe")
    await expect(status).to_have_attribute("data-status", "ok")
    await expect(status).to_contain_text("Alle 11 Einträge sind lückenlos verkettet.")
    await p.locator('[data-k="au-pruefen"]').click()
    await expect(status).to_have_attribute("data-status", "ok")
    # Die Kette stimmt in sich, passt aber nicht zum Anker im Schlüsselbund (neu gerechnet, gekürzt
    # oder eine ältere Datenbank): verändert, mit dem Satz des Ankers statt eines Bruchs.
    await testaendern("z.protokollAnkerFalsch = 9;")
    await p.locator('[data-k="au-pruefen"]').click()
    await expect(status).to_have_attribute("data-status", "bruch")
    await expect(status).to_have_attribute("data-anker", "falsch")
    await expect(status).to_contain_text("Protokoll verändert")
    await expect(status).to_contain_text("Das Protokoll passt nicht zum Stand im Schlüsselbund (Eintrag 9)")
    await testaendern("delete z.protokollAnkerFalsch;")
    await p.locator('[data-k="au-pruefen"]').click()
    await expect(status).to_have_attribute("data-status", "ok")
    ohne_fehler("Protokoll: Bruch")
    schritt("Protokoll: ein nachträglich geänderter Eintrag lässt die Prüfung „Protokoll verändert“ melden (Bruch bei Eintrag 4), der Zustand unter Über Publisher ebenso; danach wieder unversehrt; passt die Kette nicht zum Anker im Schlüsselbund, ebenfalls „verändert“ mit Nummer")

    # ------------------------------------------------ Mehr als eine Seite: „Weitere laden“
    # 50 weitere Einträge (in der Attrappe ohne gültige Prüfsumme: Die Kette bricht beim ersten davon).
    await testaendern("const l = z.protokoll[z.protokoll.length - 1]; for (let n = 12; n <= 61; n++) z.protokoll.push(Object.assign({}, l, { nummer: n, anfrage: 'anfrage-' + n }));")
    await p.reload()
    await klappe_auf(p, "au-klappe")
    await expect(zeilen).to_have_count(50)
    await expect(zeilen.first).to_have_attribute("data-k", "au-e-61")
    await expect(zeilen.last).to_have_attribute("data-k", "au-e-12")
    await expect(status).to_have_attribute("data-status", "bruch")
    await expect(status).to_contain_text("Die Kette bricht bei Eintrag 12")
    mehr = p.locator('[data-k="au-mehr"]')
    await expect(mehr).to_be_visible()
    await mehr.click()
    await expect(zeilen).to_have_count(61)
    await expect(zeilen.last).to_have_attribute("data-k", "au-e-1")
    await expect(mehr).to_have_count(0)
    ohne_fehler("Protokoll: Weitere laden")
    schritt("Protokoll: 50 Einträge je Seite, „Weitere laden“ hängt die älteren an und verschwindet am Ende")
    await k.close()


async def betrieb_090(b, basis):
    """Einstellungen › Sicherung und Schlüssel und der Zustand unter Über Publisher (einstellungen.js;
    Attrappe 60-betrieb.js): der Zeitplan ist fest (täglich, die letzten zehn, die nächste Sicherung
    genannt; nichts zu wählen); ohne Schlüssel der Hinweis und „Jetzt sichern“ gesperrt; ein neuer
    Wiederherstellungsschlüssel der Werkstatt (seiten/werkstatt.js) erscheint nach einer Rückfrage
    genau einmal (Fokus zuerst auf „Kopieren“, Druckblatt, Schließen erst nach „aufbewahrt“), danach
    steht der neue Fingerabdruck da und die bisherigen Sicherungen gelten als für einen anderen
    Schlüssel verschlüsselt; der Zustand zeigt nur, was nicht in Ordnung ist, mit „Erneut prüfen“ und
    „Diagnosebericht kopieren“."""
    k = await b.new_context(viewport={"width": 1440, "height": 900}, device_scale_factor=1, locale="de-DE")
    await k.grant_permissions(["clipboard-read", "clipboard-write"], origin=basis)
    p = await k.new_page()
    fehler = []
    p.on("pageerror", lambda e: fehler.append("Skriptfehler: " + str(e)))
    p.on("console", lambda m: fehler.append("Konsole: " + m.text) if m.type == "error" else None)

    def foto(name):
        return p.screenshot(path=fotopfad("betrieb-" + name + ".png"))

    def ohne_fehler(wo):
        assert not fehler, "%s: %s" % (wo, fehler[:3])

    await p.goto(adresse(basis) + "?neu")
    await expect(p.locator(".pb-nav")).to_be_visible()

    # ------------------------------------------------ Sicherung: fester Zeitplan
    await einst_oeffnen(p, "sicherung")
    await expect(p).to_have_url(adresse(basis, "einstellungen", "sicherung"))
    await klappe_auf(p, "pe-sicherungen-klappe")
    zeilen = p.locator('[data-k="pe-sicherungen"] tbody tr')
    await expect(zeilen).to_have_count(3)
    await expect(p.locator('[data-k="pe-sicherungen-klappe"]')).to_have_text("Alle Sicherungen (3)")
    await expect(p.locator('[data-k="pe-einrichten"]')).to_have_count(0)
    stand = p.locator('[data-k="pe-stand"]')
    await expect(stand).to_contain_text("Publisher sichert täglich und behält die letzten zehn. Nächste Sicherung:")
    await expect(p.locator('[data-k="pe-letzte"]')).not_to_have_text("noch nie")
    await expect(p.get_by_role("radiogroup", name="Automatisch sichern")).to_have_count(0)
    await expect(p.get_by_role("radiogroup", name="Aufbewahren")).to_have_count(0)
    # Den Befehl zum Einstellen gibt es nicht mehr; der Rhythmus steht fest.
    r = await p.evaluate("() => Verbindung.befehl('sicherung_einstellungen_setzen', { rhythmus: 'aus' }).then(() => 'ok', f => f.code)")
    assert r == "unbekannt", r
    assert (await zustand(p))["sicherung"]["rhythmus"] == "taeglich"
    ohne_fehler("Sicherung: Zeitplan")
    schritt("Sicherung: fester Zeitplan (täglich, die letzten zehn, nächste Sicherung genannt), nichts zu wählen, Liste der Sicherungen eingeklappt mit Zahl")

    # ------------------------------------------------ Sicherung: neuer Wiederherstellungsschlüssel der Werkstatt
    # Eine Website ohne Empfänger (etwa nach einer Wiederherstellung): Hinweis, „Jetzt sichern“ gesperrt.
    await p.evaluate("() => window.__PUBLISHER_ATTRAPPE__.testAendern(z => { z.sicherung.eingerichtet = false; z.sicherung.schluessel = null; })")
    await p.reload()
    await expect(p.locator("#pe-sicherung-titel")).to_be_focused()
    hinweis = p.locator('[data-k="pe-einrichten"]')
    await expect(hinweis).to_contain_text("Diese Website hat noch keinen Schlüssel für Sicherungen")
    jetzt = p.locator('[data-k="pe-jetzt-sichern"]')
    await expect(jetzt).to_be_disabled()
    await expect(p.locator('[data-k="pe-schluessel-fp"]')).to_have_count(0)
    r = await p.evaluate("() => Verbindung.befehl('sicherung_anlegen', {}).then(() => 'ok', f => f.code)")
    assert r == "nicht_eingerichtet", r
    await foto("nicht-eingerichtet")
    alt = await p.evaluate("() => Verbindung.werkstatt('werkstatt_stand', {}).then(w => w.schluessel)")
    # Erst eine Rückfrage (vorhandene Sicherungen bleiben nur mit dem alten Schlüssel lesbar), dann der Schlüssel.
    await p.locator('[data-k="pe-einrichten-knopf"]').click()
    frage = p.locator('[data-k="wk-erneuern-fenster"]')
    await expect(frage).to_contain_text("Vorhandene Sicherungen bleiben nur mit dem bisherigen lesbar")
    await p.locator('[data-k="wk-erneuern-ja"]').click()
    fenster = p.locator('[data-k="wk-schluessel-fenster"]')
    await expect(fenster).to_be_visible()
    await expect(frage).to_have_count(0)
    geheim = p.locator('[data-k="wk-neu-schluessel-wert"]')
    await expect(geheim).to_have_text(re.compile(r"^AGE-SECRET-KEY-1[A-Z0-9]{58}$"))
    await expect(fenster).to_contain_text("zeigt ihn nur dieses eine Mal")
    # Der Fokus beginnt bei „Kopieren“: Ein schneller Druck auf die Eingabetaste schließt das Fenster nicht.
    await expect(p.locator('[data-k="wk-neu-schluessel-kopieren"]')).to_be_focused()
    schluessel = (await geheim.inner_text()).strip()
    # Die Uhr der Seite steuert der Test: Nach einer Minute ist der Schlüssel aus der Zwischenablage fort.
    await p.clock.install()
    await p.keyboard.press("Enter")
    await expect(fenster).to_be_visible()
    await expect(p.locator(".pb-toast")).to_contain_text("In einer Minute leert Publisher die Zwischenablage wieder.")
    assert await p.evaluate("() => navigator.clipboard.readText()") == schluessel, "Schlüssel nicht kopiert"
    await p.clock.run_for(30000)
    assert await p.evaluate("() => navigator.clipboard.readText()") == schluessel, "nach einer halben Minute noch da"
    await p.clock.run_for(31000)
    for _ in range(50):
        if await p.evaluate("() => navigator.clipboard.readText()") == "":
            break
        await p.wait_for_timeout(100)
    assert await p.evaluate("() => navigator.clipboard.readText()") == "", "Zwischenablage nach einer Minute nicht geleert"
    # Lehnt die Web-Engine das Leeren ab, bleibt der Schlüssel nicht liegen: Der nächste Tastendruck holt es nach.
    await p.evaluate("""() => { const c = navigator.clipboard, echt = c.writeText.bind(c); window.__abgelehnt = 0;
      c.writeText = t => t === '' && !window.__abgelehnt++ ? Promise.reject(new DOMException('abgelehnt', 'NotAllowedError')) : echt(t); }""")
    await p.locator('[data-k="wk-neu-schluessel-kopieren"]').press("Enter")
    for _ in range(50):
        if await p.evaluate("() => navigator.clipboard.readText()") == schluessel:
            break
        await p.wait_for_timeout(100)
    await p.clock.run_for(61000)
    await p.wait_for_function("() => window.__abgelehnt >= 1")
    await p.keyboard.press("Shift")
    for _ in range(50):
        if await p.evaluate("() => navigator.clipboard.readText()") == "":
            break
        await p.wait_for_timeout(100)
    assert await p.evaluate("() => navigator.clipboard.readText()") == "", "Nach einer Ablehnung blieb der Schlüssel in der Zwischenablage"
    await p.evaluate("() => { delete navigator.clipboard.writeText; }")
    # Unter Windows legt der Kern den Schlüssel selbst ab, ohne Verlauf und ohne Cloud
    # (werkstatt_schluessel_kopieren); die Oberfläche schreibt dann nichts in die Zwischenablage.
    # Welcher Weg gilt, sagt der Stand der Werkstatt (ablageOhneVerlauf), damit die Oberfläche ohne Hülle
    # noch im Klick selbst kopiert.
    await p.evaluate("""() => { window.__PUBLISHER_ATTRAPPE__.werkstattAendern(w => { w.ablageOhneVerlauf = true; });
        return Verbindung.werkstatt('werkstatt_stand', {}).then(w => { P.werkstattUebernehmen(w); return navigator.clipboard.writeText('vorher'); }); }""")
    await expect(fenster).to_be_visible()
    await p.locator('[data-k="wk-neu-schluessel-kopieren"]').click()
    await expect(p.locator(".pb-toast")).to_contain_text("In den Verlauf der Zwischenablage kommt der Schlüssel nicht")
    assert await p.evaluate("() => window.__PUBLISHER_ATTRAPPE__.abgelegtOhneVerlauf") == schluessel, "Schlüssel nicht über den Kern abgelegt"
    assert await p.evaluate("() => navigator.clipboard.readText()") == "vorher", "die Oberfläche hat selbst kopiert"
    await p.clock.run_for(61000)
    assert await p.evaluate("() => navigator.clipboard.readText()") == "vorher", "die Oberfläche hat selbst geleert"
    # Nur der Schlüssel der Werkstatt: Einen anderen legt der Kern nicht ab.
    r = await p.evaluate("() => Verbindung.werkstatt('werkstatt_schluessel_kopieren', { schluessel: 'AGE-SECRET-KEY-1' + 'Q'.repeat(58) }).then(() => 'ok', f => f.code + ':' + (f.details || {}).feld)")
    assert r == "ungueltig:schluessel", r
    await p.evaluate("() => { window.__PUBLISHER_ATTRAPPE__.werkstattAendern(w => { delete w.ablageOhneVerlauf; }); delete window.__PUBLISHER_ATTRAPPE__.abgelegtOhneVerlauf; }")
    # Das Druckblatt: gedruckt wird nur der Schlüssel (in Gruppen) mit Fingerabdruck und Hinweis.
    await p.emulate_media(media="print")
    blatt = p.locator(".wk-druckblatt")
    await expect(blatt).to_be_visible()
    await expect(p.locator("#app")).to_be_hidden()
    # Der feste Anfang bleibt am Stück, der Rest steht in Fünfergruppen (werkstatt.js, gruppiert).
    rest = schluessel[len("AGE-SECRET-KEY-1"):]
    gruppen = "AGE-SECRET-KEY-1 " + " ".join(rest[i:i + 5] for i in range(0, len(rest), 5))
    await expect(blatt.locator(".wk-druck-schluessel")).to_have_text(gruppen)
    await expect(blatt).to_contain_text("aller Websites in Publisher")
    await p.screenshot(path=fotopfad("betrieb-schluessel-druck.png"))
    await p.emulate_media(media="screen")
    await expect(blatt).to_be_hidden()
    await foto("schluessel")
    # Schließen und „Fertig“ erst nach der Bestätigung: Danach ist der Schlüssel fort.
    fertig = p.locator('[data-k="wk-neu-schluessel-fertig"]')
    await expect(fertig).to_have_attribute("aria-disabled", "true")
    # aria-disabled lässt den Knopf fokussier- und klickbar (er erklärt, was fehlt); Playwright wartet
    # sonst auf „enabled“.
    await fertig.click(force=True)
    await expect(p.locator(".pb-toast")).to_contain_text("Bestätige zuerst")
    await p.keyboard.press("Escape")
    await expect(fenster).to_be_visible()
    await p.locator('[data-k="wk-neu-schluessel-notiert"]').check()
    await expect(fertig).not_to_have_attribute("aria-disabled", "true")
    neu = await p.evaluate("() => Verbindung.werkstatt('werkstatt_stand', {}).then(w => w.schluessel)")
    assert neu and neu != alt, (alt, neu)
    await fertig.click()
    await expect(fenster).to_have_count(0)
    await expect(blatt).to_have_count(0)
    await expect(p.locator('[data-k="wk-erneuern"]')).to_be_focused()
    await expect(jetzt).to_be_enabled()
    await expect(hinweis).to_have_count(0)
    await expect(p.locator('[data-k="pe-schluessel-fp"]')).to_contain_text("Kennung " + neu)
    assert (await zustand(p))["sicherung"]["schluessel"] == neu
    # Den Schlüssel zeigt die Seite kein zweites Mal; alle bisherigen Sicherungen sind für einen anderen Schlüssel.
    await p.reload()
    await expect(p.get_by_text(schluessel)).to_have_count(0)
    await klappe_auf(p, "pe-sicherungen-klappe")
    await expect(p.locator('[data-k="pe-sicherungen"] tr[data-fremder-schluessel="1"]')).to_have_count(3)
    r = await p.evaluate("() => Verbindung.werkstatt('werkstatt_einrichten', {sprache: 'de'}).then(() => 'ok', f => f.code)")
    assert r == "konflikt", r
    ohne_fehler("Sicherung: neuer Schlüssel")
    schritt("Sicherung: ohne Schlüssel Hinweis und gesperrtes „Jetzt sichern“; neuer Wiederherstellungsschlüssel der Werkstatt nach Rückfrage genau einmal (Fokus auf „Kopieren“, Enter kopiert statt zu schließen; unter Windows legt ihn der Kern ohne Verlauf ab, nur den eigenen), Druckblatt nur mit Schlüssel in Gruppen, Schließen erst nach „aufbewahrt“, neuer Fingerabdruck, ältere Sicherungen als „anderer Schlüssel“ markiert, zweites Einrichten abgelehnt")

    # ------------------------------------------------ Zustand (Über Publisher)
    await p.evaluate("() => P.navigiere('einstellungen', 'ueber')")
    await expect(p.locator("#pe-ueber-titel")).to_be_focused()
    await expect(p.locator('[data-k="pe-fassung"]')).to_contain_text("0.1.0")
    # Nur was nicht in Ordnung ist, steht da: ohne gewählten Ordner für Sicherungen ein Hinweis (gelb).
    pruefungen = p.locator("#pe-ueber .pe-diag")
    await expect(pruefungen).to_have_count(1)
    await expect(p.locator('#pe-ueber .pe-diag[data-status="warnung"][data-k="pe-diag-sicherungsordner"]')).to_contain_text("Kein Ordner gewählt")
    await expect(p.locator('#pe-ueber .pe-diag[data-status="fehler"]')).to_have_count(0)
    await foto("zustand")
    # Der Bericht nennt alle sieben Prüfungen, ohne Inhalte.
    await p.locator('[data-k="pe-bericht-kopieren"]').click()
    bericht = await p.evaluate("() => navigator.clipboard.readText()")
    assert bericht.startswith("Publisher ") and "[ok] Datenbank" in bericht and "[ok] Protokoll" in bericht and "[warnung] Ordner für Sicherungen" in bericht, bericht
    assert len(bericht.strip().splitlines()) == 8, bericht
    # Mit gewähltem Ordner ist alles in Ordnung: ein Satz statt einer Liste.
    await p.evaluate("() => window.__PUBLISHER_ATTRAPPE__.werkstattAendern(w => { w.sicherungsordner = '/Volumes/Sicherung/Publisher'; w.sicherungsordnerErreichbar = true; })")
    await p.locator('[data-k="pe-diagnose-erneut"]').click()
    await expect(pruefungen).to_have_count(0)
    await expect(p.locator('[data-k="pe-zustand"]')).to_contain_text("7")
    # Ohne Einrichtung meldet der Zustand die Sicherung als Problem; „Erneut prüfen“ liest neu.
    await p.evaluate("() => window.__PUBLISHER_ATTRAPPE__.testAendern(z => { z.sicherung.eingerichtet = false; })")
    await p.locator('[data-k="pe-diagnose-erneut"]').click()
    fehlt = p.locator('#pe-ueber .pe-diag[data-status="fehler"]')
    await expect(fehlt).to_have_count(1)
    await expect(fehlt).to_contain_text("Nicht eingerichtet")
    await p.evaluate("() => window.__PUBLISHER_ATTRAPPE__.testAendern(z => { z.sicherung.eingerichtet = true; })")
    await p.locator('[data-k="pe-diagnose-erneut"]').click()
    await expect(fehlt).to_have_count(0)
    await p.evaluate("() => window.__PUBLISHER_ATTRAPPE__.werkstattAendern(w => { delete w.sicherungsordner; })")
    ohne_fehler("Zustand")
    schritt("Zustand unter Über Publisher: Fassung, nur Prüfungen mit Befund (ohne Ordner für Sicherungen gelb), sonst ein Satz; „Diagnosebericht kopieren“ mit allen sieben Prüfungen ohne Inhalte, „Erneut prüfen“ zeigt eine fehlende Einrichtung als Problem")
    await k.close()


# Ein Ordner außerhalb der Werkstatt in der Attrappe (erfunden; 00-kern.js prüft nur die Form).
ORDNER, ANDERER = "/Volumes/Sicherung/Publisher", "/Volumes/Anderswo"


async def sicherung_100(b, basis):
    """Einstellungen › Sicherung und Schlüssel (einstellungen.js; Attrappe 00-kern.js und 60-betrieb.js;
    docs/SICHERUNG.md): der Ordner für Sicherungen aller Websites (ohne Programmfenster nur das Feld,
    Fehler am Feld, ältere Sicherungen bleiben am bisherigen Ort, nicht erreichbar: Warnung, „Jetzt
    sichern“ scheitert mit klarem Satz; mit Dialog „Wählen …“), Zurücksetzen auf eine Sicherung (Fenster mit Erklärung,
    Passwortfeld ohne Vorschläge, das nach dem Abschicken leer ist; falscher Schlüssel am Feld, danach
    neu geladen mit Hinweis und der Sicherung „vor einem riskanten Schritt“; der Schlüssel steht
    nirgends im Browser)."""
    k = await b.new_context(viewport={"width": 1440, "height": 900}, device_scale_factor=1, locale="de-DE")
    p = await k.new_page()
    fehler = []
    p.on("pageerror", lambda e: fehler.append("Skriptfehler: " + str(e)))
    # 4xx-Antworten (absichtlich falsche Eingaben) meldet der Browser als Konsolenfehler nur beim Kern;
    # die Attrappe antwortet ohne Netz.
    p.on("console", lambda m: fehler.append("Konsole: " + m.text) if m.type == "error" else None)

    def ohne_fehler(wo):
        assert not fehler, "%s: %s" % (wo, fehler[:3])

    async def werkstatt_aendern(js):
        await p.evaluate("() => window.__PUBLISHER_ATTRAPPE__.werkstattAendern(w => { %s })" % js)

    await p.goto(adresse(basis) + "?neu")
    await expect(p.locator(".pb-nav")).to_be_visible()
    await einst_oeffnen(p, "sicherung")
    await klappe_auf(p, "pe-sicherungen-klappe")
    zeilen = p.locator('[data-k="pe-sicherungen"] tbody tr')
    await expect(zeilen).to_have_count(3)

    # ------------------------------------------------ Ordner für Sicherungen
    ab = p.locator("#pe-sicherungsordner")
    await expect(ab).to_contain_text("Gilt für alle Websites in Publisher")
    await expect(p.locator('[data-k="pe-ordner"]')).to_have_text("in den Ordner der Website")
    await expect(ab).to_contain_text("anderen Datenträger")
    # Ohne Programmfenster gibt es keinen Dialog: nur das Feld, mit „Speichern“ (bis 1.0.0 „Übernehmen“).
    await expect(p.locator('[data-k="pe-ordner-waehlen"]')).to_have_count(0)
    uebernehmen = p.locator('[data-k="pe-ordner-uebernehmen"]')
    await expect(uebernehmen).to_have_text("Speichern")
    await expect(uebernehmen).to_be_disabled()
    feld = p.locator('[data-k="pe-ordner-pfad"]')
    for falsch, satz in [("Sicherungen", "vollständigen Pfad"), ("/Volumes/fehlt", "gibt es nicht"),
                         ("/Users/alex/Library/Application Support/Publisher/websites", "außerhalb des Ordners von Publisher")]:
        await feld.fill(falsch)
        await uebernehmen.click()
        await expect(p.locator("#pe-ordner-pfad-fehler")).to_contain_text(satz)
        await expect(feld).to_have_attribute("aria-invalid", "true")
        await expect(feld).to_be_focused()
    assert (await p.evaluate("() => Verbindung.werkstatt('werkstatt_stand', {}).then(w => w.sicherungsordner)")) is None
    await feld.fill(ORDNER)
    await expect(p.locator("#pe-ordner-pfad-fehler")).to_have_count(0)
    await feld.press("Enter")
    await expect(p.locator(".pb-toast")).to_contain_text("Neue Sicherungen kommen in den gewählten Ordner")
    await expect(p.locator('[data-k="pe-ordner"]')).to_have_text(ORDNER)
    await expect(feld).to_have_value("")
    # Die drei älteren Sicherungen bleiben, wo sie sind, und stehen weiter in der Liste.
    alt = p.locator('[data-k="pe-ordner-alt"]')
    await expect(alt).to_contain_text("Ältere Sicherungen (3) bleiben dort")
    await expect(p.locator('[data-k="pe-ordner-alt-ort"]')).to_have_text("/Users/alex/Library/Application Support/Publisher/websites/alex-beispiel/sicherungen")
    await expect(zeilen).to_have_count(3)
    await gruppe_foto(p, "pe-sicherung", "sicherung-ordner")
    # Nicht erreichbar (etwa die Festplatte nicht angeschlossen): Warnung, „Jetzt sichern“ scheitert mit klarem Satz.
    await werkstatt_aendern("w.sicherungsordnerErreichbar = false;")
    await p.reload()
    await expect(p.locator('[data-k="pe-ordner-fehlt"]')).to_contain_text("nicht erreichbar")
    await p.locator('[data-k="pe-jetzt-sichern"]').click()
    await expect(p.locator(".pb-toast")).to_contain_text("Schließe den Datenträger an")
    await klappe_auf(p, "pe-sicherungen-klappe")
    await expect(zeilen).to_have_count(3)
    # Mit Dialog (Programmfenster): „Wählen …“ übernimmt den gewählten Ordner sofort.
    await werkstatt_aendern("w.dialog = true; w.dialogWahl = { ordner: %r };" % ANDERER)
    await p.reload()
    # Im Programmfenster wählt der Dialog des Systems; das Feld für den Pfad gibt es dann nicht.
    await expect(p.locator('[data-k="pe-ordner-waehlen"]')).to_have_text("Ordner wählen …")
    await expect(p.locator('[data-k="pe-ordner-pfad"], [data-k="pe-ordner-uebernehmen"]')).to_have_count(0)
    await p.locator('[data-k="pe-ordner-waehlen"]').click()
    await expect(p.locator('[data-k="pe-ordner"]')).to_have_text(ANDERER)
    await expect(p.locator('[data-k="pe-ordner-fehlt"]')).to_have_count(0)
    # Abgebrochen: nichts ändert sich.
    await werkstatt_aendern("w.dialogWahl = {};")
    await p.locator('[data-k="pe-ordner-waehlen"]').click()
    await expect(p.locator('[data-k="pe-ordner"]')).to_have_text(ANDERER)
    await p.locator('[data-k="pe-ordner-aufheben"]').click()
    await expect(p.locator(".pb-toast")).to_contain_text("wieder in den Ordner der Website")
    await expect(p.locator('[data-k="pe-ordner"]')).to_have_text("in den Ordner der Website")
    await expect(alt).to_have_count(0)
    ohne_fehler("Ordner für Sicherungen")
    schritt("Sicherung: Ordner für alle Websites (ohne Programmfenster nur das Feld; relativ, fehlend und in der Werkstatt am Feld abgelehnt; ältere Sicherungen bleiben am bisherigen Ort; nicht erreichbar: Warnung und klarer Satz beim Sichern; „Wählen …“ mit Dialog, Abbruch ändert nichts; zurück in den Ordner der Website)")

    # ------------------------------------------------ Zurücksetzen
    await klappe_auf(p, "pe-sicherungen-klappe")
    erste = zeilen.first
    erstellt = await p.evaluate("() => window.__PUBLISHER_ATTRAPPE__.zustand().sicherung.liste[0].erstellt")
    await erste.locator('[data-k="pe-sicherung-mehr"]').click()
    await p.locator('[data-k="pe-zuruecksetzen"]').click()
    fenster = p.locator('[data-k="pe-zr-fenster"]')
    await expect(fenster).to_contain_text("„Alex Beispiel“ bekommt wieder den Stand vom")
    await expect(fenster).to_contain_text("vor einem riskanten Schritt")
    schluessel = p.locator('[data-k="pe-zr-schluessel"]')
    await expect(schluessel).to_have_attribute("type", "password")
    await expect(schluessel).to_have_attribute("autocomplete", "off")
    await expect(schluessel).to_be_focused()
    ja = p.locator('[data-k="pe-zr-ja"]')
    await expect(ja).to_be_disabled()
    falsch = await p.evaluate("() => window.__PUBLISHER_ATTRAPPE__.FALSCHER_SCHLUESSEL")
    await schluessel.fill(falsch)
    await ja.click()
    await expect(p.locator("#pe-zr-fehler")).to_contain_text("passt nicht zu dieser Sicherung")
    await expect(schluessel).to_have_value("")
    await expect(schluessel).to_be_focused()
    await expect(zeilen).to_have_count(3)
    await p.screenshot(path=fotopfad("sicherung-zuruecksetzen.png"))
    # Esc schließt; das Feld ist beim nächsten Öffnen leer.
    await schluessel.fill("AGE-SECRET-KEY-1" + "A" * 58)
    await p.keyboard.press("Escape")
    await expect(fenster).to_have_count(0)
    await erste.locator('[data-k="pe-sicherung-mehr"]').click()
    await p.locator('[data-k="pe-zuruecksetzen"]').click()
    await expect(schluessel).to_have_value("")
    richtig = "AGE-SECRET-KEY-1" + "QPZRY9X8GF2TVDW0S3JN54KHCE6MUA7L" + "Q" * 26
    await schluessel.fill(richtig)
    await ja.click()
    # Danach neu geladen: der Hinweis, die Sicherung des Stands davor oben in der Liste.
    hinweis = p.locator('[data-k="pe-zurueckgesetzt"]')
    await expect(hinweis).to_contain_text("Auf den Stand vom")
    await expect(hinweis).to_contain_text("vor einem riskanten Schritt")
    await expect(zeilen).to_have_count(4)
    await expect(zeilen.first).to_have_attribute("data-art", "vor_schritt")
    await expect(zeilen.first).to_contain_text("vor einem riskanten Schritt")
    z = await zustand(p)
    assert z["sicherung"]["zurueckgesetzt"] and z["sicherung"]["liste"][1]["erstellt"] == erstellt, z["sicherung"]
    assert any(e["name"] == "website_zurueckgesetzt" for e in z["protokoll"]), "Protokoll ohne website_zurueckgesetzt"
    # Der Schlüssel steht nirgends im Browser.
    gespeichert = await p.evaluate("() => JSON.stringify(Object.assign({}, localStorage)) + JSON.stringify(Object.assign({}, sessionStorage)) + document.documentElement.outerHTML")
    assert richtig not in gespeichert and falsch not in gespeichert, "Schlüssel im Browser gespeichert"
    # Der Hinweis gilt nur einmal.
    await p.reload()
    await klappe_auf(p, "pe-sicherungen-klappe")
    await expect(zeilen).to_have_count(4)
    await expect(hinweis).to_have_count(0)
    ohne_fehler("Zurücksetzen")
    schritt("Sicherung: Zurücksetzen über das Menü der Zeile (Fenster mit Erklärung, Passwortfeld ohne Vorschläge mit Fokus, „Zurücksetzen“ erst mit Schlüssel; falscher Schlüssel am Feld, das danach leer ist; Esc leert); danach neu geladen mit einmaligem Hinweis, der Stand davor als „vor einem riskanten Schritt“ oben, Protokoll, kein Schlüssel im Browser")

    # ------------------------------------------------ Handy
    await p.set_viewport_size({"width": 390, "height": 844})
    await p.reload()
    await klappe_auf(p, "pe-sicherungen-klappe")
    await expect(zeilen).to_have_count(4)
    await ohne_waagrecht(p, 390, "Sicherung (Handy)")
    await p.locator("#pe-sicherungsordner").scroll_into_view_if_needed()
    await p.screenshot(path=fotopfad("sicherung-handy.png"))
    ohne_fehler("Handy")
    schritt("Sicherung auf dem Handy (390 px): Liste und Ordner ohne waagrechtes Scrollen")
    await k.close()


# Testpasswörter der Attrappe (erfunden): Sie dürfen in keiner Antwort, keinem Stand und keiner Seite stehen.
UPD_PASSWORT, UPD_RICHTIG = "geheim-1234", "richtig-5678"


async def updates_100(b, basis):
    """Einstellungen › Updates (einstellungen_updates.js; Attrappe 61-updates.js; ab 1.0.0,
    docs/UPDATES.md): ab Werk GitHub, noch ohne veröffentlichte Fassung; der Schalter „Von selbst nach
    Updates suchen“; das Angebot in der Seitenleiste (offen und eingeklappt) und nur, solange eine Fassung
    bereitliegt: Ein Klick lädt und installiert, mit Fenster ohne Schließen, erst wenn alles gespeichert ist;
    ohne Passwort bleibt alles, wie es ist, und bricht die Paketverwaltung ab, nennt die Seite den Befehl; eine eigene Quelle mit Fehlern am Feld (nur https, ein Passwort braucht einen Benutzer), das Passwort nur
    im Schlüsselbund (in keiner Antwort, nicht im Stand der Werkstatt, das Feld leert sich);
    „Jetzt prüfen“ zeigt das Update mit Fassung, Datum, Neuerungen und Größe, „Installieren“ tut dasselbe
    wie der Klick in der Seitenleiste; eine falsche
    Signatur als Warnung ohne Laden; eine abgelehnte Anmeldung; aktuell und eine ältere Fassung der
    Quelle; „Passwort entfernen“; unter macOS, und wo Linux es nicht hergibt, Ort und Anleitung statt „Installieren“; Handy
    390 ohne waagrechtes Scrollen."""
    k = await b.new_context(viewport={"width": 1440, "height": 900}, device_scale_factor=1, locale="de-DE")
    await k.grant_permissions(["clipboard-read", "clipboard-write"], origin=basis)
    p = await k.new_page()
    fehler = []
    p.on("pageerror", lambda e: fehler.append("Skriptfehler: " + str(e)))
    p.on("console", lambda m: fehler.append("Konsole: " + m.text) if m.type == "error" else None)

    def foto(name):
        return p.screenshot(path=fotopfad("updates-" + name + ".png"))

    def ohne_fehler(wo):
        assert not fehler, "%s: %s" % (wo, fehler[:3])

    def quelle(js):
        """Ändert die erfundene Quelle der Attrappe (siehe Kopf von 61-updates.js)."""
        return p.evaluate("() => window.__PUBLISHER_ATTRAPPE__.werkstattAendern(w => { %s })" % js)

    async def geheimnisse():
        # Ohne die erfundene Quelle (updatesQuelle): Sie kennt das richtige Passwort wie ein echter Server.
        return await p.evaluate("""async () => { const A = window.__PUBLISHER_ATTRAPPE__, s = await A.werkstatt("updates_stand", {});
          const w = JSON.parse(localStorage.getItem("publisher.attrappe.werkstatt")); delete w.updatesQuelle;
          return { stand: JSON.stringify(s), werkstatt: JSON.stringify(w), seite: document.body.innerText,
            felder: [...document.querySelectorAll("input")].map(x => x.value).join(" "), bund: localStorage.getItem("publisher.attrappe.schluesselbund") }; }""")

    await p.goto(adresse(basis) + "?neu")
    await expect(p.locator(".pb-nav")).to_be_visible()

    # ------------------------------------------------ Ab Werk: GitHub
    await quelle("w.updatesGithubLeer = true;")
    await einst_oeffnen(p, "updates")
    await expect(p).to_have_url(adresse(basis, "einstellungen", "updates"))
    pruefen = p.locator('#pe-updates [data-k="upd-pruefen"]')
    ergebnis = p.locator('[data-k="upd-ergebnis"]')
    angebot = p.locator('nav.pb-nav [data-k="nav-update"]')
    await expect(pruefen).to_have_text(re.compile("Jetzt prüfen"))
    await expect(pruefen).to_be_enabled()
    await expect(p.locator("#pe-updates")).to_contain_text("Neue Fassungen von Publisher kommen von GitHub.")
    # Eine eigene Quelle (Adresse, Benutzer, Passwort) steht ab 1.0.0 unter „Erweitert“, eingeklappt.
    erweitert = p.locator('[data-k="pe-erweitert-updates"]')
    await expect(erweitert).to_have_text("Erweitert")
    await expect(erweitert).to_have_attribute("aria-expanded", "false")
    await expect(p.locator('[data-k="upd-quelle-form"], [data-k="upd-adresse"]')).to_have_count(0)
    await expect(p.locator('[data-k="upd-diese"]')).to_contain_text("0.1.0")
    await expect(p.locator('[data-k="upd-zuletzt"]')).to_contain_text("noch nie")
    await expect(p.locator('[data-k="upd-ergebnis"], [data-k="upd-update"], [data-k="upd-paket"], [data-k="upd-passwort-entfernen"]')).to_have_count(0)
    await expect(p.locator('[data-k="upd-schutz"]')).to_contain_text("Signatur")
    await pruefen.click()
    await expect(ergebnis).to_have_attribute("data-grund", "nicht_gefunden")
    await expect(ergebnis).to_contain_text("Kein Update gefunden")
    await expect(ergebnis).to_contain_text("Bei GitHub liegt gerade keine veröffentlichte Fassung")
    await expect(angebot).to_have_count(0)
    # Der Schalter: ab Werk an, mit dem Hinweis, was GitHub sieht; er übersteht ein Neuladen.
    von_selbst = p.locator('[data-k="upd-von-selbst"]')
    await expect(von_selbst).to_have_attribute("aria-checked", "true")
    await expect(p.locator('[data-k="upd-von-selbst-zeile"]')).to_contain_text("GitHub sieht dabei deine IP-Adresse")
    await von_selbst.click()
    await expect(p.locator(".pb-toast")).to_contain_text("nur noch mit „Jetzt prüfen“")
    await p.reload()
    await expect(von_selbst).to_have_attribute("aria-checked", "false")
    await von_selbst.click()
    await expect(von_selbst).to_have_attribute("aria-checked", "true")
    await expect(p.locator(".pb-toast")).to_contain_text("sucht von selbst")
    await foto("github")
    ohne_fehler("Updates ab Werk")
    schritt("Updates ab Werk: GitHub als Quelle, „Jetzt prüfen“ ohne veröffentlichte Fassung mit klarem Satz, der Schalter „Von selbst nach Updates suchen“ übersteht ein Neuladen; eine eigene Quelle eingeklappt unter „Erweitert“")

    # ------------------------------------------------ Angebot in der Seitenleiste
    await quelle("w.updatesGithubLeer = false;")
    # Der Kern findet im Hintergrund eine Fassung; die Oberfläche merkt es, wenn das Fenster wieder vorn ist.
    await p.goto(adresse(basis, "hilfe"))
    await expect(p.locator(".pb-nav")).to_be_visible()
    await p.evaluate("() => window.__PUBLISHER_ATTRAPPE__.werkstatt('updates_pruefen', {})")
    await expect(angebot).to_have_count(0)
    await p.evaluate("() => window.dispatchEvent(new Event('focus'))")
    await expect(angebot).to_have_text("Update 0.2.0 installieren")
    await expect(angebot).to_have_attribute("aria-label", "Publisher 0.2.0 ist da. Klicken lädt und installiert das Update")
    lage = await p.evaluate("""() => { const r = s => document.querySelector(s).getBoundingClientRect(), a = r('[data-k="nav-update"]'), e = r('[data-k="nav-einst"]'), n = r('nav.pb-nav');
      return { hoehe: Math.round(a.height), einst: Math.round(e.height), ueber: a.bottom <= e.top, links: Math.round(a.left - e.left), innen: a.right <= n.right,
      ganz: [...document.querySelectorAll('[data-k="nav-update"] span')].every(x => x.scrollWidth <= x.clientWidth || getComputedStyle(x).display === "inline") }; }""")
    assert lage["hoehe"] == lage["einst"] and lage["ueber"] and lage["links"] == 0 and lage["innen"] and lage["ganz"], lage
    await foto("angebot")
    await p.locator('nav.pb-nav [data-k="nav-klappe"]').click()
    await expect(p.locator('nav.pb-nav[data-zu="1"] [data-k="nav-update"] .pb-nav-text')).to_be_hidden()
    await expect(angebot).to_be_visible()
    await foto("angebot-eingeklappt")
    await p.locator('nav.pb-nav [data-k="nav-klappe"]').click()
    # Ein Klick genügt. Ist noch etwas offen, das die Person selbst speichern muss, wird nichts installiert.
    lauf = p.locator('[data-k="upd-lauf"]')
    gestartet = lambda: p.evaluate("() => JSON.parse(localStorage.getItem('publisher.attrappe.werkstatt')).updatesGestartet || null")
    await quelle("w.updatesSystem = 'linux-x86_64-deb';")
    await p.evaluate("() => window.__PUBLISHER_ATTRAPPE__.werkstatt('updates_stand', {}).then(() => window.dispatchEvent(new Event('focus')))")
    await p.evaluate("() => P.ungespeichert('probe', () => true)")
    await angebot.click()
    await expect(p.locator(".pb-toast")).to_contain_text("Noch ist nicht alles gespeichert")
    await expect(lauf).to_have_count(0)
    assert await gestartet() is None
    await p.evaluate("() => P.ungespeichert('probe', null)")
    # Ohne Passwort bleibt alles, wie es ist; der nächste Klick versucht es wieder.
    await quelle("w.updatesScheitert = 'abgebrochen';")
    await angebot.click()
    await expect(p.locator(".pb-toast")).to_contain_text("Ohne das Passwort bleibt alles, wie es ist")
    await expect(lauf).to_have_count(0)
    await expect(p).to_have_url(adresse(basis, "hilfe"))
    # Bricht die Paketverwaltung ab, führt Publisher zum Befehl für das Terminal.
    await quelle("w.updatesScheitert = 'installation';")
    await angebot.click()
    await expect(p).to_have_url(adresse(basis, "einstellungen", "updates"))
    await expect(p.locator(".pb-toast")).to_contain_text("Die Paketverwaltung von Linux hat abgebrochen")
    await expect(p.locator('[data-k="upd-befehl"]')).to_have_text(re.compile(r"^sudo apt install '.*/updates/publisher-0\.2\.0-linux-x86_64-deb\.deb'$"))
    await foto("befehl")
    await quelle("delete w.updatesScheitert;")
    await p.goto(adresse(basis, "hilfe"))
    await p.evaluate("() => window.dispatchEvent(new Event('focus'))")
    await angebot.click()
    await expect(lauf).to_contain_text("Publisher 0.2.0 wird installiert")
    await expect(lauf).to_contain_text("Linux fragt nach deinem Passwort")
    await expect(lauf.locator("button")).to_have_count(0)
    await expect(lauf).to_be_focused()
    await p.keyboard.press("Tab")
    await expect(lauf).to_be_focused()
    await p.keyboard.press("Escape")
    await expect(lauf).to_be_visible()
    await expect(angebot).to_have_text("Update wird installiert …")
    await expect(angebot).to_have_attribute("aria-busy", "true")
    await expect(p).to_have_url(adresse(basis, "hilfe"))
    await p.wait_for_function("() => JSON.parse(localStorage.getItem('publisher.attrappe.werkstatt')).updatesGestartet === '0.2.0'")
    await foto("installiert")
    ohne_fehler("Updates: Angebot")
    schritt("Updates: Findet Publisher von selbst eine Fassung, steht „Update 0.2.0 installieren“ über dem Fuß der Seitenleiste (eingeklappt als Symbol); ein Klick lädt und installiert, mit einem Fenster ohne Schließen. Ungespeichertes und ein fehlendes Passwort halten es auf; bricht die Paketverwaltung ab, steht der Befehl da")
    await quelle("delete w.updatesSystem; delete w.updatesGestartet; delete w.updatesErgebnis;")
    await p.goto(adresse(basis, "einstellungen", "updates"))

    # ------------------------------------------------ Eigene Quelle eintragen
    feld_adresse, feld_benutzer, feld_passwort = (p.locator('[data-k="upd-%s"]' % x) for x in ("adresse", "benutzer", "passwort"))
    speichern = p.locator('[data-k="upd-speichern"]')
    await erweitert.click()
    await expect(erweitert).to_have_attribute("aria-expanded", "true")
    await expect(p.locator("#" + await erweitert.get_attribute("aria-controls"))).to_be_visible()
    await expect(p.locator("#upd-adresse-hilfe")).to_contain_text("Leer lassen für GitHub")
    await feld_adresse.fill("http://updates.example.org/publisher")
    await speichern.click()
    await expect(feld_adresse).to_have_attribute("aria-invalid", "true")
    await expect(p.locator("#upd-adresse-fehler")).to_contain_text("https://")
    await expect(feld_adresse).to_be_focused()
    # Ein Passwort ohne Benutzer: Der Fehler steht am Benutzer, das Passwortfeld ist wieder leer.
    await feld_adresse.fill("https://updates.example.org/publisher/")
    await expect(feld_adresse).not_to_have_attribute("aria-invalid", "true")
    await feld_passwort.fill(UPD_PASSWORT)
    await speichern.click()
    await expect(feld_benutzer).to_have_attribute("aria-invalid", "true")
    await expect(p.locator("#upd-benutzer-fehler")).to_contain_text("Benutzer")
    await expect(feld_passwort).to_have_value("")
    await foto("quelle-fehler")
    await feld_benutzer.fill("alex")
    await feld_passwort.fill(UPD_PASSWORT)
    await speichern.click()
    await expect(p.locator(".pb-toast")).to_contain_text("Gespeichert")
    await expect(feld_adresse).to_have_value("https://updates.example.org/publisher")
    await expect(feld_passwort).to_have_value("")
    await expect(feld_passwort).to_have_attribute("placeholder", "unverändert")
    await expect(p.locator("#upd-passwort-hilfe")).to_contain_text("Ein Passwort ist gespeichert")
    # Was GitHub angeboten hat, gilt für die eigene Quelle nicht.
    await expect(p.locator('[data-k="upd-update"]')).to_have_count(0)
    await expect(angebot).to_have_count(0)
    await expect(p.locator('[data-k="upd-von-selbst-zeile"]')).to_contain_text("Die Quelle sieht dabei deine IP-Adresse")
    g = await geheimnisse()
    for wo in ("stand", "werkstatt", "seite", "felder"):
        assert UPD_PASSWORT not in g[wo], ("Passwort sichtbar", wo)
    assert g["bund"] == UPD_PASSWORT and '"passwort":true' in g["werkstatt"], g["werkstatt"]
    ohne_fehler("Updates: Quelle")
    schritt("Updates: Quelle mit Fehlern am Feld (nur https, ein Passwort braucht einen Benutzer), gespeichert ohne „/“ am Ende; das Passwort nur im Schlüsselbund, in keiner Antwort, nicht im Stand der Werkstatt und nicht auf der Seite, das Feld leer")

    # ------------------------------------------------ Prüfen, Laden, Installieren
    await pruefen.click()
    await expect(ergebnis).to_have_attribute("data-ergebnis", "update")
    await expect(ergebnis).to_contain_text("Publisher 0.2.0 ist da")
    await expect(p.locator('[data-k="upd-zuletzt"]')).not_to_contain_text("noch nie")
    await expect(p.locator('[data-k="upd-neu-fassung"]')).to_contain_text("0.2.0")
    await expect(p.locator('[data-k="upd-neu-datum"]')).to_contain_text("01.12.2026")
    await expect(p.locator('[data-k="upd-neu-groesse"]')).to_contain_text("48,2 MB")
    await expect(p.locator('[data-k="upd-neuerungen"] p')).to_have_count(2)
    await expect(p.locator('[data-k="upd-neuerungen"]')).to_contain_text("Updates kommen jetzt mit Signatur")
    await expect(p.locator('[data-k="upd-paket"]')).to_have_count(0)
    await foto("update")
    await expect(p.locator('[data-k="upd-laden"]')).to_have_count(0)
    installieren = p.locator('[data-k="upd-installieren"]')
    await expect(installieren).to_be_enabled()
    await expect(p.locator('[data-k="upd-ort"], [data-k="upd-anleitung"]')).to_have_count(0)
    await expect(p.locator('[data-k="upd-installieren-zeile"]')).to_contain_text("startet das Installationsprogramm und schließt sich")
    await installieren.click()
    await expect(lauf).to_contain_text("Folge den Schritten des Installationsprogramms")
    await expect(installieren).to_be_disabled()
    await p.wait_for_function("() => JSON.parse(localStorage.getItem('publisher.attrappe.werkstatt')).updatesGestartet === '0.2.0'")
    await foto("gestartet")
    # Nach einem Neustart kennt Publisher nur noch das geladene Paket: Der Knopf steht dann dort.
    await quelle("delete w.updatesGestartet; w.updatesErgebnis.angebot = null;")
    await p.reload()
    await expect(p.locator('[data-k="upd-paket-datei"]')).to_contain_text("publisher-0.2.0-windows-x86_64.exe")
    await expect(p.locator('[data-k="upd-update"]')).to_have_count(0)
    await installieren.click()
    await expect(lauf).to_be_visible()
    await p.wait_for_function("() => JSON.parse(localStorage.getItem('publisher.attrappe.werkstatt')).updatesGestartet === '0.2.0'")
    ohne_fehler("Updates: Prüfen, Laden, Installieren")
    schritt("Updates: „Jetzt prüfen“ zeigt Publisher 0.2.0 mit Datum, zwei Absätzen Neuerungen und Größe; „Installieren“ lädt, prüft und startet das Installationsprogramm, auch nach einem Neustart mit dem schon geladenen Paket")

    # ------------------------------------------------ Signatur, Anmeldung, aktuell, ältere Fassung
    await p.reload()
    await quelle("w.updatesQuelle = { fassung: '0.3.0', signatur: 'falsch' };")
    await pruefen.click()
    await expect(ergebnis).to_have_attribute("data-ergebnis", "fehler")
    await expect(ergebnis).to_have_attribute("data-grund", "signatur")
    await expect(ergebnis).to_contain_text("Nicht von SlowAutomatics signiert: nicht installieren")
    await expect(ergebnis).to_contain_text("nicht installieren!")
    await expect(p.locator('[data-k="upd-update"], [data-k="upd-laden"]')).to_have_count(0)
    await foto("signatur")
    await quelle("w.updatesQuelle = { fassung: '0.1.0', verlangt: { benutzer: 'alex', passwort: '%s' } };" % UPD_RICHTIG)
    await pruefen.click()
    await expect(ergebnis).to_have_attribute("data-grund", "anmeldung")
    await expect(ergebnis).to_contain_text("Anmeldung abgelehnt")
    await expect(ergebnis).to_contain_text("Prüfe Benutzer und Passwort")
    # Ein neues Passwort verwirft das letzte Ergebnis; mit dem richtigen ist Publisher aktuell. Nach dem
    # Neuladen ist „Erweitert“ wieder zu.
    await expect(erweitert).to_have_attribute("aria-expanded", "false")
    await klappe_auf(p, "pe-erweitert-updates")
    await feld_passwort.fill(UPD_RICHTIG)
    await speichern.click()
    await expect(ergebnis).to_have_count(0)
    await expect(p.locator('[data-k="upd-zuletzt"]')).to_contain_text("noch nie")
    await pruefen.click()
    await expect(ergebnis).to_have_attribute("data-ergebnis", "aktuell")
    await expect(ergebnis).to_contain_text("Publisher ist aktuell")
    await quelle("w.updatesQuelle = { fassung: '0.0.9', verlangt: { benutzer: 'alex', passwort: '%s' } };" % UPD_RICHTIG)
    await pruefen.click()
    await expect(ergebnis).to_contain_text("Die Quelle nennt Fassung 0.0.9.")
    await expect(p.locator('[data-k="upd-update"]')).to_have_count(0)
    g = await geheimnisse()
    for wo in ("stand", "werkstatt", "seite", "felder"):
        assert UPD_RICHTIG not in g[wo], ("Passwort sichtbar", wo)
    # Passwort entfernen: Benutzer und Adresse bleiben, der Schlüsselbund ist leer.
    await p.locator('[data-k="upd-passwort-entfernen"]').click()
    await expect(p.locator(".pb-toast")).to_contain_text("Passwort entfernt")
    await expect(p.locator('[data-k="upd-passwort-entfernen"], #upd-passwort-hilfe')).to_have_count(0)
    await expect(feld_benutzer).to_have_value("alex")
    g = await geheimnisse()
    assert g["bund"] is None and '"passwort":false' in g["werkstatt"], g["werkstatt"]
    ohne_fehler("Updates: Ablehnungen")
    schritt("Updates: falsche Signatur als Warnung „nicht installieren“ ohne Laden, abgelehnte Anmeldung, neues Passwort verwirft das letzte Ergebnis, aktuell und eine ältere Fassung der Quelle (zurück geht es nie), „Passwort entfernen“")

    # ------------------------------------------------ macOS, und wo Linux es nicht hergibt: von Hand
    await quelle("w.updatesSystem = 'macos-aarch64'; w.updatesQuelle = { fassung: '0.2.0' }; delete w.updatesErgebnis;")
    await p.reload()
    await pruefen.click()
    await p.locator('[data-k="upd-laden"]').click()
    ort = p.locator('[data-k="upd-ort"]')
    await expect(ort).to_contain_text("/updates/publisher-0.2.0-macos-aarch64.dmg")
    await expect(p.locator('[data-k="upd-anleitung"]')).to_contain_text("„Programme“")
    await expect(p.locator('[data-k="upd-installieren"], [data-k="upd-befehl"]')).to_have_count(0)
    await p.locator("#pe-updates").get_by_role("button", name="Ort kopieren").click()
    assert (await p.evaluate("() => navigator.clipboard.readText()")).endswith("/updates/publisher-0.2.0-macos-aarch64.dmg")
    await foto("macos")
    # In der Seitenleiste führt der Klick hier zur Anleitung.
    await p.goto(adresse(basis, "hilfe"))
    await p.evaluate("() => window.dispatchEvent(new Event('focus'))")
    await angebot.click()
    await expect(p).to_have_url(adresse(basis, "einstellungen", "updates"))
    await expect(ort).to_be_visible()
    await quelle("w.updatesSystem = 'linux-x86_64-rpm'; w.updatesVonHand = true; delete w.updatesErgebnis;")
    await p.reload()
    await pruefen.click()
    await p.locator('[data-k="upd-laden"]').click()
    await expect(p.locator('[data-k="upd-befehl"]')).to_have_text(re.compile(r"^sudo dnf install '.*/updates/publisher-0\.2\.0-linux-x86_64-rpm\.rpm'$"))
    await expect(p.locator('[data-k="upd-anleitung"]')).to_contain_text("Terminal")
    # Ein Ordner mit Zeichen, die die Shell auswertet: Die Zeile zum Einfügen führt nichts davon aus.
    await quelle("w.updatesWurzel = \"/home/kim/Kim's `id` $(id) $HOME\"; delete w.updatesErgebnis;")
    await p.reload()
    await pruefen.click()
    await p.locator('[data-k="upd-laden"]').click()
    await expect(p.locator('[data-k="upd-befehl"]')).to_have_text(r"sudo dnf install '/home/kim/Kim'\''s `id` $(id) $HOME/updates/publisher-0.2.0-linux-x86_64-rpm.rpm'")
    await quelle("delete w.updatesWurzel;")
    await expect(p.locator('[data-k="upd-installieren"]')).to_have_count(0)
    # Ohne Paket für dieses System: der Hinweis statt „Laden“.
    await quelle("w.updatesQuelle = { fassung: '0.2.1', dateien: { 'windows-x86_64': 48300000 } };")
    await pruefen.click()
    await expect(ergebnis).to_contain_text("Publisher 0.2.1 ist da")
    await expect(p.locator('[data-k="upd-ohne-paket"]')).to_be_visible()
    await expect(p.locator('[data-k="upd-laden"]')).to_have_count(0)
    # Handy 390: nichts ragt heraus.
    await p.set_viewport_size({"width": 390, "height": 844})
    await bereit(p)
    await ohne_waagrecht(p, 390, "Updates 390")
    await foto("390")
    ohne_fehler("Updates: von Hand")
    schritt("Updates unter macOS (Ort zum Kopieren, Anleitung „Programme“) und Linux (Befehl „sudo dnf install …“) statt „Installieren“; ohne Paket für dieses System ein Hinweis statt „Laden“; Handy 390 ohne waagrechtes Scrollen")
    await k.close()


# Formen des Duzens im Deutschen; in der Höflichkeitsform darf keine davon auf einer Seite stehen.
DUZEN = re.compile(r"\b(du|dich|dir|dein|deine|deinen|deinem|deiner|deines)\b", re.I)


async def anrede_100(b, basis):
    """Du oder Sie (ab 1.0.0; kern.js P.texteFoermlich, app/anrede_sie.js; AGENTS.md › Anrede mitführen):
    Jeder Text mit Anrede hat seine Höflichkeitsform (P.anredeLuecken() ist leer), die Hilfe hat sie mit
    denselben Kapiteln und Abschnitten. Unter Einstellungen › Du und Publisher gesetzt, gilt „Sie“ sofort
    und nach dem Neuladen (der Abschnitt heißt dann „Sie und Publisher“); in den Einstellungen und der
    Hilfe steht dann kein Duzen mehr (die
    Rechtstexte bleiben ausgenommen). Auf Französisch „vous“, auf Spanisch „usted“; im Englischen gibt es
    keine Wahl."""
    k = await b.new_context(viewport={"width": 1440, "height": 900}, device_scale_factor=1, locale="de-DE")
    p = await k.new_page()
    fehler = []
    p.on("pageerror", lambda e: fehler.append("Skriptfehler: " + str(e)))
    p.on("console", lambda m: fehler.append("Konsole: " + m.text) if m.type == "error" else None)

    def ohne_fehler(wo):
        assert not fehler, "%s: %s" % (wo, fehler[:3])

    await p.goto(adresse(basis) + "?neu")
    await bereit(p)
    luecken = await p.evaluate("() => P.anredeLuecken()")
    assert luecken == [], ("Texte ohne Höflichkeitsform", luecken[:10])
    form = await p.evaluate("""() => {
        const gestalt = x => JSON.stringify(x, (k, v) => typeof v === 'string' ? (k === 'id' ? v : '') : v);
        return ['de', 'fr', 'es'].filter(sp => !P.hilfeCmsFoermlich[sp] || gestalt(P.hilfeCmsFoermlich[sp]) !== gestalt(P.hilfeCms[sp])); }""")
    assert form == [], ("Hilfe in der Höflichkeitsform mit anderer Gestalt", form)
    ohne_fehler("Lücken")

    # Einstellungen › Du und Publisher: Sie gilt sofort und gehört der Werkstatt.
    await einst_oeffnen(p, "du")
    zeile = p.locator("#pe-anrede-zeile")
    await expect(zeile).to_contain_text("Ob Publisher dich duzt oder siezt")
    await p.get_by_role("radiogroup", name="Anrede").get_by_role("radio", name="Sie").click()
    await expect(p.locator(".pb-toast")).to_contain_text("Gespeichert.")
    await expect(zeile).to_contain_text("Ob Publisher Sie duzt oder siezt")
    await expect(p.locator("#pe-du-titel")).to_have_text("Sie und Publisher")
    assert (await p.evaluate("() => Verbindung.werkstatt('werkstatt_stand', {})"))["anrede"] == "sie"
    await p.reload()
    await expect(zeile).to_contain_text("Ob Publisher Sie duzt oder siezt")
    # Die ganze Seite, mit offener Liste der Sicherungen; ohne die Befunde des Zustands: Dort stehen
    # Meldungen des Kerns, und die duzen (noch, docs/OBERFLAECHE.md › Anrede).
    await klappe_auf(p, "pe-sicherungen-klappe")
    await bereit(p)
    text = await p.evaluate("""() => { const m = document.querySelector('main').cloneNode(true);
        m.querySelectorAll('[data-k="pe-anrede"], .pe-diag').forEach(x => x.remove()); return m.innerText; }""")
    gefunden = sorted(set(x.group(0) for x in DUZEN.finditer(text)))
    assert not gefunden, ("Duzen in der Höflichkeitsform", gefunden)
    await p.goto(adresse(basis, "hilfe"))
    await expect(p.locator("main")).to_contain_text("Ihre")
    text = await p.locator("main").inner_text()
    gefunden = sorted(set(x.group(0) for x in DUZEN.finditer(text)))
    assert not gefunden, ("Duzen in der Hilfe", gefunden)
    ohne_fehler("Sie")
    schritt("Höflichkeitsform: keine Lücken, Hilfe mit gleicher Gestalt; „Sie“ unter Einstellungen › Du und Publisher gilt sofort und nach dem Neuladen, Einstellungen und Hilfe ohne Duzen")

    # Französisch und Spanisch: vous und usted; Englisch ohne Wahl.
    for sp, soll, titel in (("fr", "Publisher vous tutoie", "Vous et Publisher"), ("es", "Si Publisher le tutea", "Usted y Publisher")):
        await p.evaluate("(s) => Verbindung.werkstatt('werkstatt_sprache_setzen', {sprache: s})", sp)
        await p.goto(adresse(basis, "einstellungen", "du"))
        await expect(p.locator("#pe-anrede-zeile")).to_contain_text(soll)
        await expect(p.locator("#pe-du-titel")).to_have_text(titel)
    await p.evaluate("() => Verbindung.werkstatt('werkstatt_sprache_setzen', {sprache: 'en'})")
    await p.goto(adresse(basis, "einstellungen", "du"))
    await expect(p.locator("#pe-du-titel")).to_have_text("You and Publisher")
    await expect(p.locator('[data-k="pe-anrede"]')).to_have_count(0)
    await p.evaluate("() => Verbindung.werkstatt('werkstatt_sprache_setzen', {sprache: 'de'})")
    await p.evaluate("() => Verbindung.werkstatt('werkstatt_profil_setzen', {anrede: 'du'})")
    ohne_fehler("Sprachen")
    schritt("Höflichkeitsform auf Französisch (vous) und Spanisch (usted); im Englischen keine Wahl")
    await k.close()


async def website_aus_100(b, basis):
    """Nur Schreibwerkstatt (ab 1.0.0; werkstatt_website_funktion_setzen): Unter Einstellungen › Du und
    Publisher schaltet „Website-Funktion“ die Website aus. Dann fehlen in der Seitenleiste Website und
    Briefkasten, oben „Veröffentlichen“, in der Übersicht alles außer Schreiben und Sicherung, in Alle Texte
    die Chips der Art (Seiten, Beiträge) und die Spalte Status, im Seitenfeld eines Texts „Wo er erscheint“. Eine Seite der
    Website zeigt stattdessen „Die Website ist ausgeschaltet“ mit „Website einschalten“; Befehle, die ins
    Netz gehen, antworten 409 `website_aus`. Die Wahl übersteht das Neuladen; Einschalten bringt alles
    zurück, die Daten sind unverändert."""
    k = await b.new_context(viewport={"width": 1440, "height": 900}, device_scale_factor=1, locale="de-DE")
    p = await k.new_page()
    fehler = []
    p.on("pageerror", lambda e: fehler.append("Skriptfehler: " + str(e)))
    p.on("console", lambda m: fehler.append("Konsole: " + m.text) if m.type == "error" and "website_aus" not in m.text else None)

    def ohne_fehler(wo):
        assert not fehler, "%s: %s" % (wo, fehler[:3])

    await p.goto(adresse(basis) + "?neu")
    await bereit(p)
    nav = p.locator(".pb-baum")
    await expect(nav.locator('[data-k="nav-website"]')).to_have_count(1)
    await expect(p.locator('[data-k="kopf-veroeffentlichen"], [data-k="veroeff-knopf"]').first).to_be_visible()
    await p.goto(adresse(basis, "einstellungen", "du"))
    schalter = p.locator('[data-k="wk-website-funktion"]')
    await expect(schalter).to_have_attribute("aria-checked", "true")
    await schalter.click()
    await expect(p.locator(".pb-toast")).to_contain_text("Publisher ist jetzt nur Schreibwerkstatt")
    await expect(schalter).to_have_attribute("aria-checked", "false")
    await expect(nav.locator('[data-k="nav-website"]')).to_have_count(0)
    await expect(nav.locator('[data-k="nav-briefkasten"]')).to_have_count(0)
    await expect(nav.locator('[data-k="nav-schreibwerkstatt"]')).to_have_count(1)
    await expect(nav.locator('[data-k="nav-bibliothek"]')).to_have_count(1)
    await expect(p.locator('[data-k="kopf-veroeffentlichen"], [data-k="veroeff-knopf"]')).to_have_count(0)
    ohne_fehler("Ausschalten")

    await p.reload()
    await expect(schalter).to_have_attribute("aria-checked", "false")
    await p.goto(adresse(basis))
    await expect(p.locator('[data-k="wu-schreiben"]')).to_be_visible()
    await expect(p.locator('[data-k="wu-sicherung"]')).to_be_visible()
    await expect(p.locator('[data-k="wu-zutun"], [data-k="wu-website"]')).to_have_count(0)
    # Bis 1.0.0 stand hier der Weg „texte“, den es nicht gibt (er zeigt die Übersicht): Die folgenden
    # Prüfungen galten der falschen Seite. Jetzt die Liste selbst, erst sichtbar, dann geprüft.
    await p.goto(adresse(basis, "schreibwerkstatt", "texte"))
    await expect(p.locator('[data-k="tx-tabelle"]')).to_be_visible()
    # Ohne Website keine Chips der Art (Seiten und Beiträge gibt es dann nicht), auch nicht über die Adresse;
    # „Kategorie ▾“ bleibt.
    await expect(p.locator('[data-k^="tx-art-"]')).to_have_count(0)
    await expect(p.locator('[data-k="tx-kategorie"]')).to_be_visible()
    await p.goto(adresse(basis, "schreibwerkstatt", "texte") + "?art=seiten")
    await expect(p.locator('[data-k="tx-tabelle"]')).to_be_visible()
    await expect(p.locator('[data-k^="tx-art-"], [data-k="tx-leer-filter"]')).to_have_count(0)
    await expect(p.locator('[data-k="tx-tabelle"] th').filter(has_text="Status")).to_have_count(0)
    # Im Editor nichts, was nur für die Website gilt: keine Vorschau, kein Passwort, keine Bausteine
    # der Gruppe „Website“, von der Gliederung nur die Sprungliste.
    await p.goto(adresse(basis, "schreibwerkstatt", "texte", "t-stadtklima"))
    await expect(p.locator(".ta-blatt")).to_be_visible()
    angaben = await angaben_oeffnen(p)
    for weg in ("text-vorschau", "text-ort", "text-ang-passwort", "text-ang-ort", "text-gliederung-website", "text-website-stand"):
        await expect(p.locator('[data-k="%s"]' % weg)).to_have_count(0)
    # Kein Wort der Website: weder in der Werkzeugleiste und in „Mehr“ noch in den Angaben, der Statusleiste,
    # der Galerie oder der Liste hinter „/“; auch nicht in den Hinweisen der Knöpfe (title, aria-label).
    sichtbar_js = "e => [e.innerText, ...[...e.querySelectorAll('[title], [aria-label], [placeholder]')].flatMap(x => [x.title, x.getAttribute('aria-label'), x.getAttribute('placeholder')])].filter(Boolean).join(' | ')"

    async def ohne_website(ort, wo):
        text = await ort.evaluate(sichtbar_js)
        assert text.strip() and not re.search(r"Website|Vorschau|Veröffentlich|Beitrag|Besuch|Suchmaschine|Blog", text), (wo, text)

    await ohne_website(angaben, "Angaben")
    await ohne_website(p.locator('[data-k="text-band"]'), "Werkzeugleiste")
    await ohne_website(p.locator(".pb-statusleiste"), "Statusleiste")
    await ohne_website(p.locator(".pb-krumen"), "Kopfzeile")
    for knopf in ("text-band-mehr", "text-band-export"):
        await p.locator('[data-k="%s"]' % knopf).click()
        await ohne_website(p.get_by_role("menu"), knopf)
        await p.keyboard.press("Escape")
        await expect(p.get_by_role("menu")).to_have_count(0)
    await p.locator('[data-k="text-baustein"]').click()
    galerie = p.get_by_role("dialog", name="Einfügen")
    await expect(galerie.get_by_role("tab")).to_have_text(["Text", "Bilder", "Gestaltung"])
    for reiter in ("text", "bilder", "gestaltung"):
        await galerie.locator('[data-k="text-palette-tab-%s"]' % reiter).click()
        await ohne_website(galerie, "Galerie " + reiter)
    await p.keyboard.press("Escape")
    await expect(galerie).to_have_count(0)
    await p.locator("[data-blatt] .ta-p").first.click()
    await p.keyboard.press("Control+End")
    await p.keyboard.press("Enter")
    await p.keyboard.type("/")
    await expect(p.locator("#ta-schnell").get_by_role("option").first).to_be_visible()
    await ohne_website(p.locator("#ta-schnell"), "Liste hinter „/“")
    await p.keyboard.press("Escape")
    await p.keyboard.press("Backspace")
    await p.keyboard.press("Backspace")
    await p.goto(adresse(basis, "website", "aussehen"))
    await expect(p.locator('[data-k="wk-website-aus"]')).to_contain_text("Die Website ist ausgeschaltet")
    r = await p.evaluate("() => Verbindung.befehl('webspace_lesen', {}).then(() => 'ok', f => f.code)")
    assert r == "website_aus", r
    # Ohne Website kein Briefkasten, also auch kein Schlüssel dazu.
    await p.goto(adresse(basis, "einstellungen", "sicherung"))
    await expect(p.locator('#pe-sicherung [data-k="wk-erneuern"]')).to_be_visible()
    await expect(p.locator('[data-k="bk-schluessel"]')).to_have_count(0)
    await p.goto(adresse(basis, "website", "aussehen"))
    await expect(p.locator('[data-k="wk-website-aus"]')).to_be_visible()
    await p.screenshot(path=fotopfad("e-website-aus-1440.png"))
    ohne_fehler("Ausgeblendet")
    schritt("Website ausgeschaltet: Seitenleiste ohne Website und Briefkasten, kein „Veröffentlichen“, Übersicht nur Schreiben und Sicherung, Alle Texte ohne die Chips der Art und Status, Editor ohne Vorschau, Passwort und Website-Bausteine; eine Seite der Website sagt, dass sie aus ist; Netzbefehle 409; ohne Schlüssel des Briefkastens")

    await p.locator('[data-k="wk-website-einschalten"]').click()
    await expect(p.locator(".pb-toast")).to_contain_text("Die Website ist eingeschaltet.")
    await expect(nav.locator('[data-k="nav-website"]')).to_have_count(1)
    await expect(p.locator('[data-k="wk-website-aus"]')).to_have_count(0)
    r = await p.evaluate("() => Verbindung.befehl('webspace_lesen', {}).then(() => 'ok', f => f.code)")
    assert r == "ok", r
    await p.goto(adresse(basis, "einstellungen", "sicherung"))
    await expect(p.locator('[data-k="bk-schluessel"] [data-k="bk-wechseln"]')).to_be_visible()
    ohne_fehler("Einschalten")
    schritt("„Website einschalten“ bringt Seitenleiste, Seiten und Befehle zurück, auch den Schlüssel des Briefkastens unter Einstellungen › Sicherung und Schlüssel")
    await k.close()


TEILE = [einstellungen_050, protokoll_090, betrieb_090, sicherung_100, updates_100, anrede_100, website_aus_100]
