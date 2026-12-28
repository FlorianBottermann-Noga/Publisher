"""Navigation ab 0.25.0 (docs/ENTWURF-0.25.0.md E1 bis E5, E13, § 3 und § 4; ab 1.0.0 ohne Heute, Büro,
Konten und Zähler): Seitenleiste aus dem Navigationsregister (Schreibwerkstatt, Bibliothek, Website;
höchstens zwei Ebenen, Label öffnet die Standardseite, Pfeil klappt nur, aktive Gruppe offen, im Fuß
Einstellungen, Papierkorb und Hilfe), Brotkrumen (nur die Eltern der Seite), Seitentitel und Browser-Tab
für alle Orte des Registers, eingeklappte Leiste, Handy, Suche mit alten Begriffen; dazu die Seiten
„Nutzungsbedingungen“ (ab 0.20.0) und „Datenschutzhinweise“ (ab 1.0.0).

Jeder Teil in TEILE läuft in eigenen Browserkontexten mit den Beispieldaten der Attrappe
(`?neu`) und lässt sich einzeln starten: `python3 tests/oberflaeche/ablauf.py --nur <teil>`.
`eingeklappte_seitenleiste` braucht der Hauptablauf (`hauptablauf.py`) mit dessen Stand.
"""
from playwright.async_api import expect
from .gemeinsam import ZIELE_JS, adresse, bereit, einst_oeffnen, fotopfad, kasten, krumen_sind, nav_leiste, ohne_waagrecht, palette_oeffnen, schritt


def mitte(box):
    return box["x"] + box["width"] / 2, box["y"] + box["height"] / 2


async def kontext(b, breite=1440, hoehe=900, **kw):
    k = await b.new_context(viewport={"width": breite, "height": hoehe}, device_scale_factor=1, locale="de-DE", **kw)
    p = await k.new_page()
    fehler = []
    p.on("pageerror", lambda e: fehler.append("Skriptfehler: " + str(e)))
    p.on("console", lambda m: fehler.append("Konsole: " + m.text) if m.type == "error" else None)

    def ohne_fehler(wo):
        assert not fehler, "%s: %s" % (wo, fehler[:3])
    return k, p, ohne_fehler


# Der Stand der Brotkrumen, des Titels und des Tabs in einem Zug. `nav` sagt, ob es die Navigation gibt;
# `h1` ist der Titel der Seite ohne die Zahl dahinter, `oben` der Titel in der Kopfzeile (Handy, Editor).
KRUMEN_JS = """() => {
  const nav = document.querySelector('.pb-krumen nav[data-k="krumen"]'), h1 = document.querySelector('h1.pb-seitentitel'), oben = document.querySelector('.pb-kopf-titel');
  const zahl = h1 && h1.querySelector('.pb-seitentitel-zahl');
  return {
    nav: !!nav, label: nav && nav.getAttribute('aria-label'),
    segmente: nav ? [...nav.querySelectorAll('ol > li[data-nr]')].map(l => { const x = l.querySelector('.pb-krume'); return { text: x.textContent, href: x.getAttribute('href'),
      aktuell: x.getAttribute('aria-current'), k: x.dataset.k, tag: x.tagName, sichtbar: !l.hidden, titel: x.getAttribute('title') }; }) : [],
    tab: document.title, oben: oben && oben.textContent,
    h1: h1 && h1.textContent.slice(0, h1.textContent.length - (zahl ? zahl.textContent.length : 0)).trim()
  };
}"""


async def krumen(p):
    await bereit(p)
    return await p.evaluate(KRUMEN_JS)


# Das Register, wie die Oberfläche es in diesem Stand sieht (Kennung, Eltern, Titel, Adresse, Reiter).
REGISTER_JS = "() => P.nav.alle()"


def einst_abschnitt(x):
    """Ein Abschnitt der Einstellungen (einst-du …): ein Sprungziel auf ihrer Seite, kein eigener Ort."""
    return bool(x["route"]) and x["route"][0] == "einstellungen" and len(x["route"]) > 1


def erwartete_krumen(reg, k):
    """Wo ein Ort steht (E3, ab 1.0.0), aus den Angaben des Registers berechnet: (Eltern, Titel). Die Eltern
    sind die Kette über ihm als [(Text, Adresse)]. Ein Bereich ohne eigene Seite und ohne Einträge in der
    Seitenleiste ist derselbe Ort wie seine Standardseite und entfällt (Schreibwerkstatt); führt ein Glied
    zu genau diesem Ort, steht es ohne Adresse (Website auf Website › Seiten)."""
    nach = {x["id"]: x for x in reg}
    kette = []
    x = k
    while x:
        kette.insert(0, x)
        x = nach.get(x["eltern"]) if x["eltern"] else None
    hier = k["reiter"][0]["adresse"] if k["reiter"] else k["adresse"]
    ueber = kette if k["reiter"] else kette[:-1]
    ueber = [y for y in ueber if y["route"] or any(z["eltern"] == y["id"] and not z["versteckt"] for z in reg)]
    return [(y["titel"], None if y["adresse"] == hier else y["adresse"]) for y in ueber], (k["reiter"][0] if k["reiter"] else k)["titel"]


def erwarteter_tab(k, titel):
    """Browser-Tab nach E3: der Titel; mit Reiter auch der Ort davor; zuletzt „Publisher“."""
    return " · ".join([titel] + ([k["titel"]] if k["reiter"] else []) + ["Publisher"])


# ------------------------------------------------------------ Seitenleiste
async def leiste_0250(b, basis):
    """Seitenleiste nach E1 (ab 1.0.0 ohne Heute, Büro, Person und Glocke): Schreibwerkstatt, Bibliothek
    und Briefkasten als einzelne Einträge ohne Pfeil, nur Website mit Unterseiten; im Fuß Einstellungen
    und als Symbole der Papierkorb (Texte und Dateien) und die Hilfe; nirgends eine dritte Ebene. Ab 1.0.0 zuerst die Übersicht (die Startseite, statt des Logos), Label öffnet die Standardseite, Pfeil klappt
    nur, die Gruppe der aktiven Seite ist offen und der aktive Eintrag im Blick, keine Zähler, Tastatur im
    Baum mit einem Tabstopp."""
    k, p, ohne_fehler = await kontext(b)
    nav = p.locator("nav.pb-nav")
    await p.goto(adresse(basis) + "?neu")
    await expect(nav).to_be_visible()
    await bereit(p)
    leiste = await nav_leiste(p)
    assert leiste == {"uebersicht": [],
                      "schreibwerkstatt": [],
                      "bibliothek": [],
                      "website": ["website-seiten", "website-aussehen", "website-angaben", "website-webspace"],
                      "briefkasten": []}, leiste
    # Website auf: genau zwei Ebenen, die Namen nach E1.
    # Das Aufklappen zeichnet die Leiste neu: erst auf den geöffneten Zustand warten, dann die Namen
    # mit einer wartenden Prüfung lesen (sonst fehlten auf langsamen Läufern die Kinder der Website).
    if await nav.locator('[data-k="nav-website"]').get_attribute("aria-expanded") == "false":
        await nav.locator('[data-k="nav-website-klappe"]').click()
        await expect(nav.locator('[data-k="nav-website"]')).to_have_attribute("aria-expanded", "true")
    await expect(nav.locator(".pb-baum .pb-nav-eintrag .pb-nav-text > span:first-child")).to_have_text(["Übersicht", "Schreibwerkstatt",
        "Bibliothek", "Website", "Seiten", "Aussehen",
        "Angaben", "Webspace", "Briefkasten"])
    assert await nav.locator('.pb-baum [data-ebene="3"], .pb-baum ul ul ul').count() == 0, "keine dritte Ebene"
    assert await nav.locator('.pb-baum [role="treeitem"][tabindex="0"]').count() == 1, "ein Tabstopp"
    # Nur die Website hat einen Pfeil und einen Zustand auf/zu.
    assert await nav.locator('.pb-baum [role="treeitem"][aria-expanded]').evaluate_all("l => l.map(e => e.dataset.k)") == ["nav-website"]
    await expect(nav.locator('.pb-baum [data-k$="-klappe"]')).to_have_count(1)
    # Fuß: „Einstellungen“ füllt die Zeile, daneben Papierkorb und Hilfe als Symbole mit Namen (alle Links
    # zu ihrer Seite); keine Person, keine Glocke und keine Nutzungsbedingungen.
    einst = nav.locator('.pb-nav-fuss [data-k="nav-einst"]')
    await expect(einst).to_have_attribute("href", "/admin/einstellungen")
    await expect(einst).not_to_have_attribute("aria-expanded", "false")
    assert await einst.evaluate("e => e.tagName") == "A"
    hilfe = nav.locator('.pb-nav-fuss [data-k="nav-hilfe"]')
    await expect(hilfe).to_have_attribute("href", "/admin/hilfe")
    await expect(hilfe).to_have_accessible_name("Hilfe")
    korb = nav.locator('.pb-nav-fuss [data-k="nav-papierkorb"]')
    await expect(korb).to_have_attribute("href", "/admin/schreibwerkstatt/papierkorb")
    await expect(korb).to_have_accessible_name("Papierkorb")
    await expect(korb).to_have_attribute("title", "Papierkorb")
    assert await nav.locator(".pb-nav-fuss .pb-nav-eintrag").evaluate_all("l => l.map(e => e.dataset.k)") == ["nav-einst", "nav-papierkorb", "nav-hilfe"]
    eb, kb, hb, fb = await kasten(einst), await kasten(korb), await kasten(hilfe), await kasten(nav.locator(".pb-nav-fuss"))
    assert abs(eb["y"] - hb["y"]) <= 1 and abs(kb["y"] - hb["y"]) <= 1 and eb["x"] + eb["width"] <= kb["x"] + 0.5 and kb["x"] + kb["width"] <= hb["x"] + 0.5 \
        and hb["y"] + hb["height"] <= fb["y"] + fb["height"] + 0.5, ("Fuß in einer Zeile", eb, kb, hb, fb)
    await expect(nav.locator('[data-k="nav-konto"], [data-k="pb-glocke"], [data-k="nav-nutzung"], [data-k="nav-zurueck"]')).to_have_count(0)
    # Ab 1.0.0 ohne Logo: Der erste Eintrag führt zur Startseite (die Übersicht), im selben Tab.
    await expect(nav.locator('[data-k="nav-marke"], .pb-marke')).to_have_count(0)
    start = nav.locator('[data-k="nav-uebersicht"]')
    await expect(start).to_have_attribute("href", "/admin/")
    assert await start.get_attribute("target") is None
    # Ein einziger Zähler in der Leiste: die ungelesenen Briefe (ab 1.0.0, docs/UMBAU.md 12.3).
    await expect(nav.locator(".pb-zaehler")).to_have_count(1)
    await expect(nav.locator('.pb-zaehler[data-k="nav-briefkasten-zahl"]')).to_have_text("2")
    ohne_fehler("Aufbau")
    schritt("Seitenleiste: Schreibwerkstatt, Bibliothek und Briefkasten als einzelne Einträge, Website mit ihren Seiten, zwei Ebenen, ein Tabstopp, im Fuß Einstellungen, Papierkorb und Hilfe in einer Zeile, zuerst die Übersicht (Startseite), nur der Briefkasten mit Zähler")

    # Label öffnet die Standardseite, der Pfeil klappt nur. Die Startseite ist die Übersicht.
    await p.goto(adresse(basis))
    await expect(nav.locator('[data-k="nav-uebersicht"]')).to_have_attribute("aria-current", "page")
    website = nav.locator('[data-k="nav-website"]')
    if await website.get_attribute("aria-expanded") == "true":
        await nav.locator('[data-k="nav-website-klappe"]').click()
    await expect(website).to_have_attribute("aria-expanded", "false")
    await nav.locator('[data-k="nav-website-klappe"]').click()
    await expect(website).to_have_attribute("aria-expanded", "true")
    await expect(p).to_have_url(adresse(basis))
    await nav.locator('[data-k="nav-website-klappe"]').click()
    await expect(website).to_have_attribute("aria-expanded", "false")
    # Schreibwerkstatt und Bibliothek sind je eine Seite ohne Unterseiten (wie der Briefkasten); die
    # Schreibwerkstatt führt zu Alle Texte und bleibt auch in einem Text der aktive Eintrag.
    for g, ziel in (("bibliothek", "bibliothek"), ("schreibwerkstatt", "schreibwerkstatt/texte")):
        await nav.locator('[data-k="nav-%s"]' % g).click()
        await expect(p).to_have_url(adresse(basis, ziel))
        await expect(nav.locator('.pb-baum [aria-current="page"]')).to_have_count(1)
        await expect(nav.locator('[data-k="nav-%s"]' % g)).to_have_attribute("aria-current", "page")
        await expect(website).to_have_attribute("aria-expanded", "false")
    await p.evaluate("() => P.navigiere('text', 't-stadtklima')")
    await expect(p).to_have_url(adresse(basis, "schreibwerkstatt", "texte", "t-stadtklima"))
    await expect(nav.locator('[data-k="nav-schreibwerkstatt"]')).to_have_attribute("aria-current", "page")
    # Im Editor ist die Seitenleiste eingeklappt, bis man sie dort aufklappt.
    await expect(nav).to_have_attribute("data-zu", "1")
    await p.locator('[data-k="nav-klappe"]').click()
    await expect(nav.locator(".pb-baum")).to_be_visible()
    await website.click()
    await expect(p).to_have_url(adresse(basis, "website", "seiten"))
    await expect(website).to_have_attribute("aria-expanded", "true")
    await expect(nav.locator('[data-k="nav-website-seiten"]')).to_have_attribute("aria-current", "page")
    # Die aktive Gruppe lässt sich zuklappen; der nächste Seitenwechsel darin öffnet sie wieder.
    await nav.locator('[data-k="nav-website-klappe"]').click()
    await expect(nav.locator('[data-k="nav-website"]')).to_have_attribute("aria-expanded", "false")
    await p.evaluate("() => P.navigiere('website', 'aussehen')")
    await expect(nav.locator('[data-k="nav-website"]')).to_have_attribute("aria-expanded", "true")
    await expect(nav.locator('[data-k="nav-website-aussehen"]')).to_have_attribute("aria-current", "page")
    ohne_fehler("Klicken")
    schritt("Seitenleiste: Label öffnet die Seite (Alle Texte, Bibliothek) oder die Standardseite (Seiten), Pfeil klappt nur, aktive Gruppe offen")

    # Papierkorb: ein Klick im Fuß; kein Eintrag der Liste ist aktiv, sein Symbol zeigt den Ort. Die alte
    # Adresse der Bibliothek führt ebenfalls dorthin.
    await korb.click()
    await expect(p).to_have_url(adresse(basis, "schreibwerkstatt", "papierkorb"))
    await expect(p.locator(".pb-seitentitel")).to_contain_text("Papierkorb")
    await expect(korb).to_have_attribute("aria-current", "page")
    await expect(korb).to_have_attribute("data-an", "1")
    await expect(nav.locator('.pb-baum [aria-current="page"]')).to_have_count(0)
    await expect(nav.locator('[data-k="nav-einst"][data-an], [data-k="nav-hilfe"][data-an]')).to_have_count(0)
    await p.goto(adresse(basis, "bibliothek", "papierkorb"))
    await expect(p).to_have_url(adresse(basis, "schreibwerkstatt", "papierkorb"))
    await expect(korb).to_have_attribute("aria-current", "page")
    ohne_fehler("Papierkorb")
    schritt("Seitenleiste: der Papierkorb im Fuß öffnet die Seite für Texte und Dateien und zeigt den Ort, die alte Adresse der Bibliothek führt dorthin")

    # In den Einstellungen steht kein Eintrag der Leiste aktiv, der Knopf „Einstellungen“ zeigt den Ort.
    await p.goto(adresse(basis, "einstellungen", "updates"))
    await expect(p.locator(".pb-seitentitel")).to_contain_text("Einstellungen")
    await expect(nav.locator('.pb-baum [aria-current="page"]')).to_have_count(0)
    await expect(nav.locator('[data-k="nav-einst"]')).to_have_attribute("data-an", "1")
    await expect(nav.locator('[data-k="nav-einst"]')).to_have_attribute("aria-current", "page")
    ohne_fehler("Einstellungen")
    schritt("Seitenleiste: die Einstellungen markieren den Knopf im Fuß, kein Eintrag der Leiste ist aktiv")

    # Tastatur im Baum: ↓ ↑ wandern, → öffnet bzw. geht hinein, ← geht zum Bereich bzw. schließt, Leertaste klappt.
    await p.goto(adresse(basis, "website", "aussehen"))
    await bereit(p)
    # Der Briefkasten erscheint erst, wenn sein Stand geladen ist (briefkasten.js › sichtbar); „Ende“
    # muss ihn als letzten Eintrag treffen, nicht die Website davor.
    await expect(nav.locator('[data-k="nav-briefkasten"]')).to_be_visible()
    web = nav.locator('[data-k="nav-website"]')
    await nav.locator('[data-k="nav-website-seiten"]').focus()
    await p.keyboard.press("ArrowUp")
    await expect(web).to_be_focused()
    for _ in range(3):
        await p.keyboard.press("ArrowDown")
    await expect(nav.locator('[data-k="nav-website-angaben"]')).to_be_focused()
    await p.keyboard.press("ArrowLeft")
    await expect(web).to_be_focused()
    await p.keyboard.press("ArrowLeft")
    await expect(web).to_have_attribute("aria-expanded", "false")
    # Zu: ↑ geht zur Bibliothek und weiter zur Schreibwerkstatt; dort öffnen → und Leertaste nichts.
    await p.keyboard.press("ArrowUp")
    await p.keyboard.press("ArrowUp")
    werkstatt = nav.locator('[data-k="nav-schreibwerkstatt"]')
    await expect(werkstatt).to_be_focused()
    await p.keyboard.press("ArrowRight")
    await expect(werkstatt).to_be_focused()
    assert await werkstatt.get_attribute("aria-expanded") is None
    await web.focus()
    await p.keyboard.press("ArrowRight")
    await expect(web).to_have_attribute("aria-expanded", "true")
    await p.keyboard.press("ArrowRight")
    await expect(nav.locator('[data-k="nav-website-seiten"]')).to_be_focused()
    await p.keyboard.press("End")
    await expect(nav.locator('.pb-baum [role="treeitem"]').last).to_be_focused()
    # Pos1 führt zum ersten Eintrag, ab 1.0.0 die Übersicht.
    await p.keyboard.press("Home")
    await expect(nav.locator('[data-k="nav-uebersicht"]')).to_be_focused()
    await web.focus()
    vorher = await web.get_attribute("aria-expanded")
    await p.keyboard.press(" ")
    await expect(web).to_have_attribute("aria-expanded", "false" if vorher == "true" else "true")
    # Schreibwerkstatt und Bibliothek sind Blätter wie der Briefkasten: Enter öffnet sie.
    for g, ziel in (("bibliothek", "bibliothek"), ("schreibwerkstatt", "schreibwerkstatt/texte")):
        await nav.locator('[data-k="nav-%s"]' % g).focus()
        await p.keyboard.press("Enter")
        await expect(p).to_have_url(adresse(basis, ziel))
    # Aus dem Baum führt Tab in den Fuß: Einstellungen, Papierkorb, Hilfe; Enter öffnet auch dort.
    await nav.locator('[data-k="nav-schreibwerkstatt"]').focus()
    for f in ("nav-einst", "nav-papierkorb", "nav-hilfe"):
        await p.keyboard.press("Tab")
        await expect(nav.locator('[data-k="%s"]' % f)).to_be_focused()
    await p.keyboard.press("Shift+Tab")
    await p.keyboard.press("Enter")
    await expect(p).to_have_url(adresse(basis, "schreibwerkstatt", "papierkorb"))
    ohne_fehler("Tastatur")
    schritt("Seitenleiste: Tastatur im Baum (Pfeile, Pos1, Ende, Leertaste, Enter) und mit Tab durch den Fuß")

    # Der aktive Eintrag rückt in den Blick: ein so niedriges Fenster, dass die Liste rollt, die letzte Seite.
    await p.set_viewport_size({"width": 1280, "height": 300})
    await p.goto(adresse(basis, "website", "webspace"))
    aktiv = nav.locator('[data-k="nav-website-webspace"]')
    await expect(aktiv).to_have_attribute("aria-current", "page")
    await bereit(p)
    assert await nav.locator(".pb-nav-liste").evaluate("e => e.scrollHeight > e.clientHeight + 1"), "die Liste rollt"
    liste, a = await kasten(nav.locator(".pb-nav-liste")), await kasten(aktiv)
    assert a["y"] >= liste["y"] - 1 and a["y"] + a["height"] <= liste["y"] + liste["height"] + 1, ("aktiver Eintrag im Blick", liste, a)
    await p.set_viewport_size({"width": 1440, "height": 900})
    await p.screenshot(path=fotopfad("0250-leiste-1440.png"))
    ohne_fehler("Im Blick")
    schritt("Seitenleiste: der aktive Eintrag steht auch bei niedrigem Fenster im sichtbaren Bereich")
    await k.close()

    # Ohne Website-Funktion: Übersicht, Schreibwerkstatt, Bibliothek; der Fuß bleibt, wie er ist. Der
    # Papierkorb gehört nicht zur Website und bleibt erreichbar.
    k, p, ohne_fehler = await kontext(b)
    nav = p.locator("nav.pb-nav")
    await p.goto(adresse(basis) + "?neu")
    await bereit(p)
    await p.evaluate("() => Verbindung.werkstatt('werkstatt_website_funktion_setzen', { an: false })")
    await p.goto(adresse(basis, "schreibwerkstatt", "texte"))
    await bereit(p)
    assert not await p.evaluate("() => P.websiteAn()")
    leiste = await nav_leiste(p)
    assert leiste == {"uebersicht": [], "schreibwerkstatt": [], "bibliothek": []}, leiste
    await expect(nav.locator('.pb-baum [role="treeitem"][aria-expanded]')).to_have_count(0)
    assert await nav.locator(".pb-nav-fuss .pb-nav-eintrag").evaluate_all("l => l.map(e => e.dataset.k)") == ["nav-einst", "nav-papierkorb", "nav-hilfe"]
    await nav.locator('[data-k="nav-papierkorb"]').click()
    await expect(p).to_have_url(adresse(basis, "schreibwerkstatt", "papierkorb"))
    await expect(p.locator(".pb-seitentitel")).to_contain_text("Papierkorb")
    ohne_fehler("Ohne Website-Funktion")
    schritt("Seitenleiste ohne Website-Funktion: Übersicht, Schreibwerkstatt und Bibliothek, im Fuß unverändert Einstellungen, Papierkorb und Hilfe")
    await k.close()


# ------------------------------------------------------------ Brotkrumen, Titel, Tab
async def krumen_0250(b, basis):
    """Brotkrumen, Seitentitel und Browser-Tab für alle Orte des Registers (E3), automatisch aus dem
    Register berechnet und gegen die Seite geprüft: Die Brotkrumen nennen genau die Eltern (Links, Gruppen
    zur Standardseite, ohne aria-current), der Seitenkopf die Seite, der Tab „Seite · Publisher“ bzw. mit
    Liste. Die Abschnitte der Einstellungen sind Sprungziele auf derselben Seite, keine eigenen Orte. Dazu
    Objekte (Text, Ordner, Hilfe-Kapitel), lange Glieder mit Ellipse und „…“-Menü."""
    k, p, ohne_fehler = await kontext(b)
    await p.goto(adresse(basis) + "?neu")
    await bereit(p)
    reg = await p.evaluate(REGISTER_JS)
    # Teilt ein Ort seinen Weg mit einem Kind, gilt der Ort des Kinds. Die Kategorien sind ein Fenster in
    # Alle Texte und kein eigener Ort (geprüft in `kategorien_fenster`).
    assert [x["id"] for x in reg if x["fenster"]] == ["einordnung"]
    orte = [x for x in reg if x["route"] and not x["fenster"] and not einst_abschnitt(x) and not any(y["eltern"] == x["id"] and y["route"] == x["route"] for y in reg)]
    # Alle Texte, Papierkorb, Bibliothek, Übersicht, Website 4, Briefkasten, Einstellungen, Hilfe, Nutzungsbedingungen, Datenschutzhinweise.
    assert len(orte) >= 12 and "papierkorb" in [x["id"] for x in orte], [x["id"] for x in orte]
    geprueft = 0
    for x in orte:
        await p.evaluate("r => P.navigiere.apply(null, r)", x["route"])
        await bereit(p)
        # Reiter können erst mit der Seite kommen (die Seiten der Website): den Ort nach dem Laden neu lesen.
        x = await p.evaluate("id => P.nav.alle().find(k => k.id === id)", x["id"])
        soll, titel = erwartete_krumen(reg, x)
        tab = erwarteter_tab(x, titel)
        if x["id"] == "website-vorschau":
            # Die Vorschau zeigt ohne Wahl die Startseite als Objekt; sie selbst steht darüber.
            soll, titel, tab = soll + [(titel, None)], "Startseite", "Startseite · Vorschau · Publisher"
        try:
            await p.wait_for_function("n => document.querySelectorAll('.pb-krumen [data-k=\"krumen\"] li[data-nr]').length === n", arg=len(soll), timeout=5000)
        except Exception:
            pass  # die Abweichung zeigt der Vergleich darunter
        ist = await krumen(p)
        # Ohne Eltern gibt es keine leere Navigation.
        assert ist["nav"] == bool(soll) and (not soll or ist["label"] == "Brotkrumen"), (x["id"], ist)
        assert [(s["text"], s["href"]) for s in ist["segmente"]] == soll, (x["id"], ist["segmente"], soll)
        for i, s in enumerate(ist["segmente"]):
            assert s["k"] == "krume-%d" % i and s["aktuell"] is None and s["tag"] == ("A" if s["href"] else "SPAN"), (x["id"], i, s)
            assert s["titel"] == s["text"], ("Tooltip mit vollem Namen", s)
        assert ist["h1"] == titel, ("Der Seitenkopf nennt die Seite", x["id"], ist["h1"], titel)
        assert ist["oben"] is None, ("Der Titel steht nicht noch einmal in der Kopfzeile", x["id"], ist["oben"])
        assert ist["tab"] == tab, (x["id"], ist["tab"], tab)
        geprueft += 1
    ohne_fehler("Alle Orte")
    schritt("Brotkrumen: %d Orte des Registers mit ihren Eltern als Links, Seitentitel und Browser-Tab" % geprueft)

    # Ein Abschnitt der Einstellungen: derselbe Titel und derselbe Tab wie die Seite.
    await p.goto(adresse(basis, "einstellungen", "sicherung"))
    await expect(p.locator("#pe-sicherung-titel")).to_be_focused()
    ist = await krumen(p)
    assert not ist["nav"] and ist["h1"] == "Einstellungen" and ist["tab"] == "Einstellungen · Publisher", ist

    # Objekte: ein Text (über ihm Alle Texte), die Hilfe und ein Kapitel, die Rechtstexte.
    await p.goto(adresse(basis, "schreibwerkstatt", "texte", "t-stadtklima"))
    await krumen_sind(p, "Alle Texte", titel="Stadtklima im Quartier")
    ist = await krumen(p)
    assert ist["tab"] == "Stadtklima im Quartier · Alle Texte · Publisher", ist["tab"]
    await p.goto(adresse(basis, "hilfe"))
    await krumen_sind(p, titel="Hilfe")
    assert await p.title() == "Hilfe · Publisher", await p.title()
    await expect(p.locator(".pb-statusleiste")).to_have_count(0)
    zweites = p.locator("a.ph-kapitel-eintrag").nth(1)
    name = await zweites.inner_text()
    await zweites.click()
    await krumen_sind(p, "Hilfe", titel=name)
    assert await p.title() == name + " · Hilfe · Publisher", await p.title()
    # Die Krume führt zum Anfang der Hilfe.
    await p.locator('[data-k="krume-0"]').click()
    await expect(p).to_have_url(adresse(basis, "hilfe"))
    await krumen_sind(p, titel="Hilfe")
    await p.goto(adresse(basis, "nutzungsbedingungen"))
    await krumen_sind(p, titel="Nutzungsbedingungen")
    assert await p.title() == "Nutzungsbedingungen · Publisher", await p.title()
    ohne_fehler("Objekte")
    schritt("Brotkrumen: Text unter Alle Texte (auch im Tab), Hilfe und Kapitel, Nutzungsbedingungen ohne Eltern")

    # Lange Glieder: Ellipse mit Tooltip; zu wenig Platz: mittlere Glieder als „…“ mit Menü.
    lang = "Ein sehr langer Name für einen Ordner, der die Brotkrumen an ihre Grenzen bringt"
    kette = ["Messfahrten im Sommer", "Untersuchungsgebiet Bahnhofstraße", "Nachtaufnahmen mit Wärmebild", lang, "Juli"]
    ordner = await p.evaluate("""async namen => { const ids = []; for (const name of namen) ids.push((await Verbindung.befehl('bibliothek_ordner_anlegen', { name, eltern: ids[ids.length - 1] || null })).id); return ids; }""", kette)
    await p.set_viewport_size({"width": 700, "height": 800})
    await p.goto(adresse(basis, "bibliothek", "ordner", ordner[-1]))
    await krumen_sind(p, "Bibliothek", *kette[:-1], titel="Juli")
    await bereit(p)
    mehr = p.locator('[data-k="krumen-mehr"]')
    await expect(mehr).to_be_visible()
    await expect(p.locator('[data-k="krume-0"]')).to_be_visible()
    await expect(p.locator('[data-k="krume-4"]')).to_be_visible()
    await expect(p.locator('[data-k="krume-4"]')).to_have_attribute("title", lang)
    breite = await p.evaluate("() => { const ol = document.querySelector('.pb-krumen ol'), t = document.querySelector('[data-k=\"krume-4\"] .pb-krume-text'); return [ol.scrollWidth, ol.clientWidth, t.scrollWidth - t.clientWidth]; }")
    assert breite[0] <= breite[1] + 1 and breite[2] > 1, ("Brotkrumen in einer Zeile ohne Überlauf, das lange Glied mit Ellipse", breite)
    await mehr.click()
    await expect(mehr).to_have_attribute("aria-expanded", "true")
    menue = p.locator("#pb-krumen-menue > li:not([hidden])")
    sichtbar = [x.strip() for x in await menue.all_inner_texts()]
    versteckt = [s["text"] for s in (await krumen(p))["segmente"] if not s["sichtbar"]]
    assert len(sichtbar) >= 2 and sichtbar == versteckt == kette[:len(sichtbar)], (sichtbar, versteckt)
    # Das Menü beginnt unter seinem Knopf, jeder Eintrag steht in einer Zeile mit seinem Symbol.
    kb, mb = await kasten(mehr), await kasten(p.locator("#pb-krumen-menue"))
    assert mb["y"] >= kb["y"] + kb["height"] - 1 and mb["x"] + mb["width"] <= 700, ("Menü unter „…“", kb, mb)
    for i in range(len(sichtbar)):
        sb, tb = await kasten(menue.nth(i).locator("i")), await kasten(menue.nth(i).locator(".pb-krume-text"))
        assert abs(mitte(sb)[1] - mitte(tb)[1]) <= 2 and sb["x"] + sb["width"] <= tb["x"], ("Symbol vor dem Namen", sb, tb)
    await p.keyboard.press("Escape")
    await expect(mehr).to_have_attribute("aria-expanded", "false")
    await expect(mehr).to_be_focused()
    # Ein Eintrag des Menüs führt in seinen Ordner und schließt es.
    await mehr.click()
    await p.locator("#pb-krumen-menue a", has_text=kette[1]).click()
    await krumen_sind(p, "Bibliothek", kette[0], titel=kette[1])
    await expect(p.locator("#pb-krumen-menue")).to_have_count(0)
    await p.set_viewport_size({"width": 1440, "height": 900})
    ohne_fehler("Kürzen")
    schritt("Brotkrumen: lange Glieder mit Ellipse und Tooltip, mittlere als „…“ mit Menü darunter, erstes und letztes bleiben, Esc schließt")

    # Die Eltern nehmen Unterordner per Ziehen auf: erst in den Ordner darüber, dann ganz nach oben.
    eltern = "id => Verbindung.befehl('bibliothek_ordner').then(l => l.find(o => o.id === id).eltern)"
    kind = p.locator('[data-ordner="%s"]' % ordner[2])
    await kind.drag_to(p.locator('[data-k="krume-1"]'))
    await expect(kind).to_have_count(0)
    assert await p.evaluate(eltern, ordner[2]) == ordner[0]
    await p.locator('[data-k="krume-1"]').click()
    await krumen_sind(p, "Bibliothek", titel=kette[0])
    await kind.drag_to(p.locator('[data-k="krume-0"]'))
    await expect(kind).to_have_count(0)
    assert await p.evaluate(eltern, ordner[2]) is None
    ohne_fehler("Ziehen")
    schritt("Brotkrumen: Ein Unterordner lässt sich auf den Ordner darüber und auf „Bibliothek“ ziehen")
    await k.close()


# Die Orte der Oberfläche und was über ihnen steht, ausgeschrieben (nicht aus dem Register berechnet).
OHNE_ELTERN = [("", "Übersicht"), ("schreibwerkstatt/texte", "Alle Texte"), ("schreibwerkstatt/papierkorb", "Papierkorb"), ("bibliothek", "Bibliothek"), ("briefkasten", "Briefkasten"),
               ("einstellungen", "Einstellungen"), ("hilfe", "Hilfe"), ("nutzungsbedingungen", "Nutzungsbedingungen"), ("datenschutzhinweise", "Datenschutzhinweise")]
MIT_ELTERN = [("website/seiten", ["Website"], "Seiten"), ("website/aussehen", ["Website"], "Aussehen"), ("website/aussehen/farben", ["Website"], "Aussehen"), ("website/angaben", ["Website"], "Angaben"),
              ("website/webspace", ["Website"], "Webspace"), ("website/vorschau", ["Website", "Vorschau"], "Startseite"), ("schreibwerkstatt/texte/t-stadtklima", ["Alle Texte"], "Stadtklima im Quartier"),
              ("hilfe/website", ["Hilfe"], "Website")]


async def krumen_ohne_wiederholung(b, basis):
    """Kopfzeile ohne Wiederholung (ab 1.0.0): Keine Seite nennt in den Brotkrumen „Übersicht“ oder ihren
    eigenen Titel, am Desktop, auf dem Handy und in allen vier Sprachen; über den Hauptseiten steht nichts
    (dann fehlt die Navigation), die Pfeile bleiben. Der Editor zeigt „Alle Texte“ als Weg zurück und
    dahinter den Titel, weil er auf dem Blatt davonrollt. Ein Text, der wie die Liste heißt, ein Ordner
    „Bibliothek“ und ein Text ohne Inhalt (fehlt, im Papierkorb) behalten ihren Weg."""
    for breite in (1440, 390):
        k, p, ohne_fehler = await kontext(b, breite=breite, hoehe=900 if breite > 600 else 844, has_touch=breite < 600)
        await p.goto(adresse(basis) + "?neu")
        await bereit(p)
        for weg, eltern, titel in [(w, [], t) for w, t in OHNE_ELTERN] + MIT_ELTERN:
            await p.goto(basis + "/admin/" + weg)
            await krumen_sind(p, *eltern, titel=titel)
            await expect(p.locator('[data-k="kopf-zurueck"], [data-k="kopf-vor"]')).to_have_count(2 if breite > 600 else 0)
            # Auf dem Handy steht der Titel oben, die Brotkrumen sind nur für Vorlesende da.
            await expect(p.locator(".pb-kopf-titel")).to_have_count(1 if breite < 600 or "t-stadtklima" in weg else 0)
            if eltern:
                m = await kasten(p.get_by_role("navigation", name="Brotkrumen"))
                assert m["width"] > 40 if breite > 600 else m["width"] <= 1, (breite, weg, m)
        ohne_fehler("Orte bei %d px" % breite)
        await k.close()

    k, p, ohne_fehler = await kontext(b)
    await p.goto(adresse(basis) + "?neu")
    await bereit(p)
    for sprache, uebersicht in (("de", "Übersicht"), ("en", "Overview"), ("fr", "Vue d’ensemble"), ("es", "Resumen")):
        await p.evaluate("s => { localStorage.setItem('publisher.sprache', s); P.setze({ sprache: s }); }", sprache)
        assert await p.evaluate("P.nav.text(P.nav.knoten('uebersicht'))") == uebersicht, sprache
        for x in await p.evaluate(REGISTER_JS):
            if not x["adresse"] or x["fenster"]:
                continue
            await p.evaluate("a => { history.pushState(null, '', a); dispatchEvent(new PopStateEvent('popstate')); }", x["adresse"])
            ist = await krumen(p)
            texte = [s["text"] for s in ist["segmente"]]
            assert ist["h1"] and ist["h1"] not in texte and uebersicht not in texte and len(set(texte)) == len(texte), (sprache, x["id"], ist["h1"], texte)
    ohne_fehler("Sprachen")
    await k.close()
    schritt("Kopfzeile ohne Wiederholung: %d Seiten am Desktop und auf dem Handy, alle Orte des Registers in vier Sprachen; ohne Eltern keine Brotkrumen, die Pfeile bleiben" % (len(OHNE_ELTERN) + len(MIT_ELTERN)))

    # ------------------------------------------------ Editor
    k, p, ohne_fehler = await kontext(b)
    await p.goto(adresse(basis, "schreibwerkstatt", "texte", "t-stadtklima") + "?neu")
    await krumen_sind(p, "Alle Texte", titel="Stadtklima im Quartier")
    await bereit(p)
    # Gerollt steht der Titel des Blatts nicht mehr im Bild; die Kopfzeile nennt ihn weiter, dahinter das
    # Zeichen des Stands. Für Vorlesende ist er die eine Überschrift der Seite.
    await p.evaluate("() => { const f = document.querySelector('[data-flaeche]'); f.scrollTop = f.scrollHeight; }")
    await expect(p.locator(".ta-blatt .ta-titel")).not_to_be_in_viewport()
    oben = p.locator(".pb-kopf-titel")
    await expect(oben).to_be_in_viewport()
    await expect(oben).to_have_attribute("aria-hidden", "true")
    await expect(p.get_by_role("heading", level=1)).to_have_text("Stadtklima im Quartier")
    zurueck = p.get_by_role("navigation", name="Brotkrumen").get_by_role("link", name="Alle Texte")
    zb, ob, mb = await kasten(zurueck), await kasten(oben), await kasten(p.locator('[data-k="text-website-stand"]'))
    assert zb["x"] + zb["width"] < ob["x"] and ob["x"] + ob["width"] <= mb["x"] + 4 and abs(mitte(zb)[1] - mitte(ob)[1]) <= 1.5 and abs(mitte(ob)[1] - mitte(mb)[1]) <= 1.5, ("Alle Texte / Titel, Stand", zb, ob, mb)
    # Ein langer Titel kürzt sich vor „Veröffentlichen“, der Weg zurück bleibt ganz.
    lang = "Ein sehr langer Titel für einen Text, der die Kopfzeile an ihre Grenzen bringt und weit über jede Breite hinausgeht, auch auf einem großen Bildschirm"
    await p.set_viewport_size({"width": 700, "height": 800})
    await p.evaluate("t => window.__PUBLISHER_ATTRAPPE__.testAendern(z => { z.texte.find(x => x.id === 't-stadtklima').titel = t; })", lang)
    await p.goto(adresse(basis, "schreibwerkstatt", "texte", "t-stadtklima"))
    await krumen_sind(p, "Alle Texte", titel=lang)
    await bereit(p)
    await expect(oben).to_have_attribute("title", lang)
    m = await p.evaluate("""() => { const r = s => document.querySelector(s).getBoundingClientRect(), t = document.querySelector('.pb-kopf-titel'), z = document.querySelector('[data-k="krume-0"] .pb-krume-text');
      return { gekuerzt: t.scrollWidth - t.clientWidth, zurueck: z.scrollWidth - z.clientWidth, luecke: r('[data-k="veroeff-knopf"]').left - r('[data-k="text-website-stand"]').right, quer: document.documentElement.scrollWidth - innerWidth }; }""")
    assert m["gekuerzt"] > 1 and m["zurueck"] <= 0 and m["luecke"] >= 0 and m["quer"] <= 0, m
    await p.set_viewport_size({"width": 1440, "height": 900})
    # Der Weg zurück führt zur Liste.
    await zurueck.click()
    await expect(p).to_have_url(adresse(basis, "schreibwerkstatt", "texte"))
    await krumen_sind(p, titel="Alle Texte")
    ohne_fehler("Editor")
    schritt("Editor: „Alle Texte“ als Weg zurück, dahinter Titel und Stand, auch gerollt; ein langer Titel kürzt sich mit „…“")

    # ------------------------------------------------ Gleiche Namen, fehlende Texte
    await p.evaluate("() => window.__PUBLISHER_ATTRAPPE__.testAendern(z => { z.texte.find(x => x.id === 't-stadtklima').titel = 'Alle Texte'; })")
    await p.goto(adresse(basis, "schreibwerkstatt", "texte", "t-stadtklima"))
    await krumen_sind(p, "Alle Texte", titel="Alle Texte")
    await expect(p.locator(".ta-blatt .ta-titel")).to_have_text("Alle Texte")
    ordner = await p.evaluate("Verbindung.befehl('bibliothek_ordner_anlegen', { name: 'Bibliothek', eltern: null }).then(x => x.id)")
    await p.goto(adresse(basis, "bibliothek", "ordner", ordner))
    await krumen_sind(p, "Bibliothek", titel="Bibliothek")
    await expect(p.locator('[data-k="krume-0"]')).to_have_attribute("href", "/admin/bibliothek")
    await p.goto(adresse(basis, "schreibwerkstatt", "texte", "t-gibt-es-nicht"))
    await expect(p.locator(".ta-seite")).to_contain_text("Diesen Text gibt es nicht (mehr).")
    await krumen_sind(p, "Alle Texte", titel="Texte")
    await p.evaluate("Verbindung.befehl('text_loeschen', { id: 't-stadtklima' })")
    await p.goto(adresse(basis, "schreibwerkstatt", "texte", "t-stadtklima"))
    await expect(p.locator('[data-k="pk-im-korb"]')).to_be_visible()
    await krumen_sind(p, "Alle Texte", titel="Papierkorb")
    # Schmal stehen die beiden Knöpfe untereinander in der Mitte.
    await p.set_viewport_size({"width": 390, "height": 844})
    await bereit(p)
    for x in ("pk-im-korb-wiederherstellen", "pk-im-korb-zum-korb"):
        m = await kasten(p.locator('[data-k="%s"]' % x))
        assert abs(mitte(m)[0] - 195) <= 1, (x, m)
    ohne_fehler("Gleiche Namen")
    schritt("Kopfzeile: ein Text „Alle Texte“ und ein Ordner „Bibliothek“ behalten ihren Weg; ein fehlender Text und einer im Papierkorb stehen unter „Alle Texte“")
    await k.close()


# ------------------------------------------------------------ Eingeklappte Seitenleiste
async def eingeklappte_seitenleiste(k, p, basis, textId, foto, ohne_fehler):
    """Eingeklappte Seitenleiste: nur die Symbole der Bereiche mit Namen als Tooltip, oben nur der Knopf
    zum Ausklappen; ein Bereich mit Seiten öffnet ein kleines Menü mit ihnen (Klick, Tastatur,
    Überfahren); Esc und ← führen zum Symbol zurück; Ausklappen stellt den gewohnten Zustand her
    (gemerkt). Nur die Website hat Seiten; die übrigen Symbole führen direkt an ihren Ort."""
    nav = p.locator("nav.pb-nav")
    await p.goto(adresse(basis, "schreibwerkstatt", "texte"))
    klappe = nav.locator('[data-k="nav-klappe"]')
    await expect(klappe).to_have_attribute("aria-label", "Linke Seitenleiste einklappen")
    await klappe.click()
    await expect(nav).to_have_attribute("data-zu", "1")
    await expect(klappe).to_have_attribute("aria-label", "Linke Seitenleiste ausklappen")
    assert await p.evaluate("localStorage.getItem('publisher.leisteZu')") == "1"
    await expect(nav.locator(".pb-marke")).to_have_count(0)
    await expect(nav.locator(".pb-nav-liste > .pb-baum")).to_have_count(0)
    symbole = nav.locator(".pb-nav-liste > .pb-nav-eintrag")
    # Der Briefkasten nennt die Zahl der ungelesenen im Titel; eingeklappt zeigt ein Punkt, dass Post da ist.
    await expect(nav.locator('[data-k="nav-briefkasten"]')).to_have_attribute("data-zahl", "2")
    assert await symbole.evaluate_all("l => l.map(a => [a.dataset.k, a.getAttribute('title')])") == [
        ["nav-uebersicht", "Übersicht"], ["nav-schreibwerkstatt", "Schreibwerkstatt"], ["nav-bibliothek", "Bibliothek"], ["nav-website", "Website"], ["nav-briefkasten", "Briefkasten (2 ungelesen)"]]
    punkt = await nav.locator('[data-k="nav-briefkasten"]').evaluate("a => getComputedStyle(a, '::after').content")
    assert punkt not in ("none", "normal", ""), punkt
    await expect(nav.locator('[data-k="nav-schreibwerkstatt"]')).to_have_attribute("data-an", "1")
    # Klick öffnet das Menü des Bereichs mit seinen Seiten.
    await nav.locator('[data-k="nav-website"]').click()
    menue = nav.locator('#pb-nav-menue-website')
    await expect(menue).to_be_visible()
    namen = await menue.locator(".pb-nav-text > span:first-child").all_inner_texts()
    # Ab 1.0.0 steht die Übersicht als eigene Wurzel in der Leiste, nicht mehr unter Website.
    assert namen == ["Seiten", "Aussehen", "Angaben", "Webspace"], namen
    await expect(nav.locator('[data-k="nav-website"]')).to_have_attribute("aria-expanded", "true")
    if foto:
        await p.screenshot(path=fotopfad("0250-eingeklappt-menue.png"))
    await p.keyboard.press("Escape")
    await expect(menue).to_be_hidden()
    # Tastatur: Enter auf dem Symbol öffnet und setzt den Fokus in das Menü, ↓ wandert, ← zurück zum Symbol.
    await nav.locator('[data-k="nav-website"]').focus()
    await p.keyboard.press("Enter")
    erst = nav.locator('#pb-nav-menue-website [role="treeitem"]').first
    await expect(erst).to_be_focused()
    await p.keyboard.press("ArrowDown")
    await expect(nav.locator('#pb-nav-menue-website [role="treeitem"]').nth(1)).to_be_focused()
    await p.keyboard.press("ArrowLeft")
    await expect(nav.locator('[data-k="nav-website"]')).to_be_focused()
    await expect(nav.locator("#pb-nav-menue-website")).to_be_hidden()
    # Ein Eintrag im Menü navigiert und schließt es.
    await nav.locator('[data-k="nav-website"]').click()
    await expect(nav.locator('#pb-nav-menue-website [role="treeitem"]')).to_have_count(4)
    await nav.locator('#pb-nav-menue-website [data-k="nav-website-aussehen"]').click()
    await expect(p).to_have_url(adresse(basis, "website", "aussehen"))
    await expect(nav.locator("#pb-nav-menue-website")).to_be_hidden()
    await expect(nav.locator('[data-k="nav-website"]')).to_have_attribute("data-an", "1")
    # Überfahren öffnet das Menü kurz verzögert.
    await nav.locator('[data-k="nav-website"]').hover()
    await expect(nav.locator("#pb-nav-menue-website")).to_be_visible()
    await p.mouse.move(900, 500)
    await expect(nav.locator("#pb-nav-menue-website")).to_be_hidden()
    # Die Schreibwerkstatt hat kein Menü: Ein Klick auf ihr Symbol öffnet Alle Texte.
    await expect(nav.locator("#pb-nav-menue-schreibwerkstatt")).to_have_count(0)
    await nav.locator('[data-k="nav-schreibwerkstatt"]').click()
    await expect(p).to_have_url(adresse(basis, "schreibwerkstatt", "texte"))
    # Im Fuß stehen Einstellungen, Papierkorb und Hilfe untereinander, alle mit Namen und im Bild.
    fuss = nav.locator(".pb-nav-fuss .pb-nav-eintrag")
    assert await fuss.evaluate_all("l => l.map(a => [a.dataset.k, a.getAttribute('title'), a.getAttribute('aria-label')])") == [
        ["nav-einst", "Einstellungen", "Einstellungen"], ["nav-papierkorb", "Papierkorb", "Papierkorb"], ["nav-hilfe", "Hilfe", "Hilfe"]]
    ks = [await kasten(fuss.nth(i)) for i in range(3)]
    hoehe = p.viewport_size["height"]
    assert ks[0]["y"] + ks[0]["height"] <= ks[1]["y"] + 0.5 and ks[1]["y"] + ks[1]["height"] <= ks[2]["y"] + 0.5 and ks[2]["y"] + ks[2]["height"] <= hoehe, ("Fuß untereinander", ks)
    await fuss.nth(1).click()
    await expect(p).to_have_url(adresse(basis, "schreibwerkstatt", "papierkorb"))
    await expect(fuss.nth(1)).to_have_attribute("aria-current", "page")
    # Ausklappen: wieder der Baum.
    await klappe.click()
    await expect(nav).not_to_have_attribute("data-zu", "1")
    await expect(nav.locator(".pb-nav-liste > .pb-baum")).to_have_count(1)
    assert await p.evaluate("localStorage.getItem('publisher.leisteZu')") in (None, "")
    ohne_fehler("Eingeklappte Seitenleiste")
    schritt("Eingeklappte Seitenleiste: Symbole mit Tooltip, Menü der Website (Klick, Tastatur, Überfahren), die Schreibwerkstatt öffnet ihre Seite, Papierkorb im Fuß, Ausklappen gemerkt")


async def eingeklappt_0250(b, basis):
    k, p, ohne_fehler = await kontext(b, 1280, 800)
    await p.goto(adresse(basis) + "?neu")
    await bereit(p)
    await eingeklappte_seitenleiste(k, p, basis, None, True, ohne_fehler)
    await k.close()


# ------------------------------------------------------------ Handy und Tablet
async def handy_0250(b, basis, geraete):
    """Handy (390 px): Kopfzeile mit Menüknopf, Titel der Seite und Suche; der Menüknopf öffnet die
    Leiste als Schublade (modal, Fokusfalle), ein Eintrag navigiert und schließt sie, der Fokus kehrt
    zum Menüknopf zurück; die Brotkrumen sind nur für Vorlesende da. Tablet (800 px): die schmale Leiste,
    der Klappknopf legt die ganze Leiste über den Inhalt."""
    k = await b.new_context(**geraete["iPhone 13"], locale="de-DE")
    p = await k.new_page()
    fehler = []
    p.on("pageerror", lambda e: fehler.append(str(e)))
    await p.goto(adresse(basis, "schreibwerkstatt", "texte") + "?neu")
    menue = p.locator('[data-k="nav-menue"]')
    await expect(menue).to_be_visible()
    await expect(p.locator(".pb-kopf-titel")).to_have_text("Alle Texte")
    await expect(p.locator("nav.pb-nav")).to_be_hidden()
    await menue.click()
    schublade = p.locator(".pb-nav-schublade")
    await expect(schublade).to_be_visible()
    await expect(schublade).to_have_attribute("aria-modal", "true")
    await expect(schublade.locator('[data-k="nav-schreibwerkstatt"]')).to_have_attribute("aria-current", "page")
    # Der Fuß der Schublade: Papierkorb und Hilfe als Symbole neben „Einstellungen“, mit dem Finger zu treffen.
    for f in ("nav-einst", "nav-papierkorb", "nav-hilfe"):
        m = await kasten(schublade.locator('[data-k="%s"]' % f))
        assert m["width"] >= 43.5 and m["height"] >= 43.5, (f, m)
    await schublade.locator('[data-k="nav-bibliothek"]').click()
    await expect(p).to_have_url(adresse(basis, "bibliothek"))
    await expect(schublade).to_have_count(0)
    await expect(menue).to_be_focused()
    await expect(p.locator(".pb-kopf-titel")).to_have_text("Bibliothek")
    await ohne_waagrecht(p, 390, "Handy")
    await p.screenshot(path=fotopfad("0250-handy.png"))
    # Esc schließt die Schublade.
    await menue.click()
    await expect(schublade).to_be_visible()
    await p.keyboard.press("Escape")
    await expect(schublade).to_have_count(0)
    await expect(menue).to_be_focused()
    assert not fehler, fehler
    await k.close()
    k = await b.new_context(viewport={"width": 800, "height": 900}, device_scale_factor=1, locale="de-DE")
    p = await k.new_page()
    await p.goto(adresse(basis, "bibliothek") + "?neu")
    nav = p.locator(".pb-app > nav.pb-nav")
    await expect(nav).to_have_attribute("data-zu", "1")
    await nav.locator('[data-k="nav-klappe"]').click()
    ueber = p.locator('.pb-nav-schublade[data-modus="tablet"]')
    await expect(ueber).to_be_visible()
    await expect(ueber.locator('[data-k="nav-bibliothek"]')).to_have_attribute("aria-current", "page")
    await p.keyboard.press("Escape")
    await expect(ueber).to_have_count(0)
    await k.close()
    schritt("Handy und Tablet: Schublade mit Menüknopf, Navigation schließt sie, Esc, Titel in der Kopfzeile; Tablet: Leiste über dem Inhalt")


# ------------------------------------------------------------ Seitenkopf (E4) auf allen Seiten
# Lage der Kopfaktionen des Hauptkopfs: links Titel, Reiter oder Filter und Werkzeuge; rechts in fester
# Reihenfolge Umschalter (rechte Werkzeuge, Umschalter/Filter), Sekundäraktionen, „⋯“ und ganz außen die
# Primäraktion, danach höchstens der Speicherstand (ein Status). Je Zeile des Kopfs: die rechte Gruppe steht
# ohne Lücke rechtsbündig, nichts Bedienbares steht rechts der Primäraktion, „⋯“ direkt links von ihr, kein
# Element in der Mitte, kein Überlauf.
KOPF_E4_JS = """() => {
  const kopf = document.querySelector('.pb-panel .pb-seitenkopf:not([data-einzeilig])');
  if (!kopf) return null;
  const sicht = x => !!x && x.getClientRects().length > 0 && getComputedStyle(x).visibility !== 'hidden';
  const box = x => { const r = x.getBoundingClientRect(); return { l: r.left, r: r.right, o: r.top, u: r.bottom, m: (r.top + r.bottom) / 2 }; };
  const cs = getComputedStyle(kopf), kr = kopf.getBoundingClientRect();
  const innenRechts = kr.right - parseFloat(cs.paddingRight), innenLinks = kr.left + parseFloat(cs.paddingLeft);
  const teil = (sel, art) => [...kopf.querySelectorAll(sel)].filter(sicht).map(x => Object.assign(box(x), { art, k: x.dataset.k || x.className.split(' ')[0] }));
  // Die rechte Gruppe in ihrer Reihenfolge (E4); Sekundäraktionen einzeln (sie dürfen nicht auseinanderfallen).
  const rechts = [].concat(
    teil(':scope > .pb-werkzeuge > .pb-werkzeuge-rechts', 'umschalter'),
    teil(':scope > .pb-kopf-rechts', 'umschalter'),
    teil(':scope > .pb-seitenaktionen > *', 'aktion'),
    teil(':scope > .pb-seite-mehr', 'mehr'),
    teil(':scope > .pb-primaer', 'primaer'),
    teil(':scope > .pb-stand', 'stand'));
  const links = [].concat(teil(':scope > .pb-seitentitel', 'titel'), teil(':scope > .pb-reiter', 'reiter'), teil(':scope > .pb-seitenkontext', 'kontext'),
    teil(':scope > .pb-werkzeuge > .pb-werkzeuge-links', 'werkzeuge'));
  // Bedienbar ist nur, was zu sehen ist (was ein Vorfahr mit eigenem Überlauf abschneidet, zählt nicht).
  const sichtbarerTeil = x => { let b = box(x);
    for (let e = x.parentElement; e && e !== kopf; e = e.parentElement) {
      if (getComputedStyle(e).overflowX === 'visible') continue;
      const c = e.getBoundingClientRect(); b = Object.assign({}, b, { l: Math.max(b.l, c.left), r: Math.min(b.r, c.right) });
    }
    return b.r - b.l > 1 ? b : null; };
  const bedienbar = [...kopf.querySelectorAll('button, a[href], input, select')].filter(sicht).map(sichtbarerTeil).filter(Boolean);
  // Ab 0.25.1: Kein Reiter ist abgeschnitten, auch nicht unsichtbar gerollt (vorher endete „Künstliche Intelligenz“
  // in Einstellungen › Betrieb bei 1440 px unter den Aktionen).
  const reiter = [...kopf.querySelectorAll(':scope > .pb-reiter .pb-reiter-eintrag')].filter(sicht)
    .filter(x => { const b = box(x), s = sichtbarerTeil(x); return !s || s.l > b.l + 1 || s.r < b.r - 1 || b.r > innenRechts + 1; })
    .map(x => x.textContent.trim());
  return { rechts, links, bedienbar, reiter, innenRechts, innenLinks, ueberlauf: kopf.scrollWidth - kopf.clientWidth, stufe: kopf.getAttribute('data-stufe'), handy: !!kopf.getAttribute('data-handy'),
    versteckt: kr.width <= 1 && kr.height <= 1 };
}"""


def kopf_e4_fehler(m):
    """Verstöße gegen E4 in einer Messung von KOPF_E4_JS (leer: alles richtig)."""
    if m.get("versteckt"):
        # Ab Gestaltung 2 nennt auf dem Handy die obere Leiste die Seite; ein Kopf nur mit dem Titel bleibt
        # dann nur für Vorlesende da. Er darf nichts Bedienbares tragen.
        return ["versteckter Kopf mit Bedienbarem"] if m["bedienbar"] else []
    aus = []
    if m["ueberlauf"] > 1:
        aus.append("Kopf läuft über (%d px)" % m["ueberlauf"])
    if m.get("reiter"):
        aus.append("Reiter abgeschnitten: %s" % ", ".join(m["reiter"]))
    zeilen = []
    for x in m["rechts"]:
        z = next((z for z in zeilen if abs(z[0]["m"] - x["m"]) < 12), None)
        if z is None:
            zeilen.append([x])
        else:
            z.append(x)
    prim = [x for x in m["rechts"] if x["art"] == "primaer"]
    if len(prim) > 1:
        aus.append("mehr als eine Primäraktion")
    for z in zeilen:
        reihe = [x["k"] for x in z]
        # Reihenfolge in der Zeile wie in E4 (die DOM-Reihenfolge), von links nach rechts ohne Überschneidung.
        for a, b in zip(z, z[1:]):
            if b["l"] < a["r"] - 1:
                aus.append("Reihenfolge %s vor %s" % (a["k"], b["k"]))
            elif b["l"] - a["r"] > 24:
                aus.append("Lücke %d px zwischen %s und %s (Aktion in der Mitte)" % (b["l"] - a["r"], a["k"], b["k"]))
        if abs(z[-1]["r"] - m["innenRechts"]) > 2:
            aus.append("rechte Gruppe nicht rechtsbündig (%s endet %d px vor dem Rand)" % (reihe, m["innenRechts"] - z[-1]["r"]))
        # Links in derselben Zeile darf nichts in die rechte Gruppe ragen.
        for l in m["links"]:
            if abs(l["m"] - z[0]["m"]) < 12 and l["r"] > z[0]["l"] + 1:
                aus.append("%s ragt in die rechte Gruppe" % l["k"])
    for p in prim:
        # Rechts der Primäraktion steht höchstens der Speicherstand (ein Status, keine Aktion).
        danach = [x for x in m["rechts"] if abs(x["m"] - p["m"]) < 12 and x["l"] >= p["r"] - 1]
        if [x for x in danach if x["art"] != "stand"] or (not danach and abs(p["r"] - m["innenRechts"]) > 2):
            aus.append("Primäraktion nicht ganz außen (%d px vor dem Rand)" % (m["innenRechts"] - p["r"]))
        for x in m["bedienbar"]:
            if abs(x["m"] - p["m"]) < 12 and x["l"] >= p["r"] - 1:
                aus.append("Bedienelement rechts der Primäraktion")
        for x in m["rechts"]:
            if x["art"] == "mehr" and abs(x["m"] - p["m"]) < 12 and not (x["r"] <= p["l"] + 1 and p["l"] - x["r"] <= 24):
                aus.append("„⋯“ nicht direkt links der Primäraktion")
    return aus


async def kopf_e4_0250(b, basis):
    """Seitenkopf nach E4 auf jeder Seite des Registers bei 375, 768, 1024, 1280, 1440 und 1600 px: rechts
    in fester Reihenfolge Umschalter, Sekundäraktionen, „⋯“ und ganz außen die eine Primäraktion, ohne
    Lücke rechtsbündig in jeder Zeile, nichts in der Mitte, kein Überlauf, kein Reiter abgeschnitten (ab
    0.25.1). Dazu Alle Texte mit gewählten Chips."""
    gesamt = 0
    for breite in (375, 768, 1024, 1280, 1440, 1600):
        k, p, ohne_fehler = await kontext(b, breite=breite, hoehe=900, has_touch=breite < 600)
        await p.goto(adresse(basis) + "?neu")
        await bereit(p)
        reg = await p.evaluate(REGISTER_JS)
        wege = []
        for x in reg:
            if x["adresse"] and x["route"] and not einst_abschnitt(x):
                wege.append((x["id"], x["adresse"]))
                wege += [(x["id"] + "/" + r["id"], r["adresse"]) for r in (x.get("reiter") or []) if r.get("adresse")]
        gesehen, fehler = set(), []
        for ort, weg in wege:
            if weg.split("#")[0] in gesehen:
                continue
            gesehen.add(weg.split("#")[0])
            # Ohne Neuladen wie ein Klick auf einen Link (die Oberfläche folgt der Adresse).
            await p.evaluate("a => { history.pushState(null, '', a); dispatchEvent(new PopStateEvent('popstate')); }", weg)
            await bereit(p)
            m = await p.evaluate(KOPF_E4_JS)
            if m is None:
                continue
            f = kopf_e4_fehler(m)
            if f:
                # Unter Last kann die Messung einen Neuaufbau treffen: einmal neu messen, bevor es zählt.
                await bereit(p)
                f = kopf_e4_fehler(await p.evaluate(KOPF_E4_JS))
            if f:
                fehler.append((ort, f))
            gesamt += 1
        # Alle Texte mit gewählten Chips (Art und Kategorie in der Adresse): der breiteste Kopf der Seite.
        await p.goto(adresse(basis, "schreibwerkstatt", "texte") + "?art=beitraege&kategorie=k-news")
        await bereit(p)
        await expect(p.locator('[data-k="tx-art-beitraege"]')).to_have_attribute("aria-pressed", "true")
        await expect(p.locator('[data-k="tx-kategorie"]')).to_have_attribute("data-an", "1")
        f = kopf_e4_fehler(await p.evaluate(KOPF_E4_JS))
        if f:
            fehler.append(("texte (chips)", f))
        if breite in (375, 1280, 1600):
            await p.screenshot(path=fotopfad("kopf-e4-texte-%d.png" % breite))
        assert not fehler, (breite, fehler[:6])
        ohne_fehler("Seitenkopf E4 bei %d px" % breite)
        await k.close()
    schritt("Seitenkopf nach E4 auf %d Orten (alle Seiten und Reiter des Registers) bei 375, 768, 1024, 1280, 1440 und 1600 px: rechte Gruppe in fester Reihenfolge rechtsbündig ohne Lücke, „⋯“ links der Primäraktion, die ganz außen steht, kein Überlauf, kein Reiter abgeschnitten" % gesamt)

    # Ab Etappe 2d nennt der Kopf des Editors den Titel des Texts (bis dahin die Wahl des Projektteils). Ab
    # 1.0.0 hat der Editor keinen Seitenkopf: Auf dem Handy steht der Titel in der Kopfzeile, wenn nötig mit
    # „…“ gekürzt, dahinter das Zeichen des Stands; ganz zu lesen ist er als Titel auf dem Blatt.
    for breite in (280, 320, 390):
        k, p, ohne_fehler = await kontext(b, breite=breite, hoehe=800, has_touch=True)
        await p.goto(adresse(basis, "schreibwerkstatt", "texte", "t-stadtklima"))
        await bereit(p)
        await expect(p.locator(".ta-seite > .pb-seitenkopf")).to_have_count(0)
        await expect(p.locator(".pb-kopf-titel")).to_have_text("Stadtklima im Quartier")
        await expect(p.locator(".ta-blatt .ta-titel")).to_have_text("Stadtklima im Quartier")
        mass = await p.evaluate("""() => { const t = document.querySelector('.pb-kopf-titel'), m = document.querySelector('.pb-kopf-titelzeile .ei-marke').getBoundingClientRect(),
            s = document.querySelector('[data-k="kopf-suche"]').getBoundingClientRect();
          return { quer: document.documentElement.scrollWidth - innerWidth, marke: m.width, luecke: s.left - m.right, kuerzt: getComputedStyle(t).textOverflow }; }""")
        assert mass["quer"] <= 1 and mass["marke"] >= 43.5 and mass["luecke"] >= -0.5 and mass["kuerzt"] == "ellipsis", (breite, "Titel und Stand im Kopf", mass)
        ohne_fehler("Titel des Editors bei %d px" % breite)
        await k.close()
    schritt("Titel des Editors bei 280, 320 und 390 px in der Kopfzeile (gekürzt mit „…“, ganz auf dem Blatt), dahinter das Zeichen des Stands (44 px), ohne Überlauf")


# ------------------------------------------------------------ Suche
async def suche_0250(b, basis):
    """Suche (Strg + K) aus dem Register: Seiten, die Abschnitte der Einstellungen und Reiter; alte und
    andere Begriffe (Aliasse in navigation.js) finden die neuen Orte."""
    k, p, ohne_fehler = await kontext(b)
    await p.goto(adresse(basis) + "?neu")
    await bereit(p)
    feld = await palette_oeffnen(p)
    for frage, ziel in (("Mediathek", "/admin/bibliothek"), ("Schlagworte", "/admin/schreibwerkstatt/einordnung"), ("Schreiben", "/admin/schreibwerkstatt/texte"),
                        ("Anrede", "/admin/einstellungen/du"), ("Farben", "/admin/website/aussehen"), ("Menü", "/admin/website/seiten"), ("Startseite", "/admin/website/seiten"), ("Heute", "/admin/"),
                        ("Audit", "/admin/einstellungen/ueber"), ("Gelöschte Dateien", "/admin/schreibwerkstatt/papierkorb")):
        await feld.fill(frage)
        # Die Treffer zeichnen nach der Eingabe neu: wartend prüfen.
        await expect(p.locator('[data-suchgruppe="bereiche"] [data-suchziel="%s"]' % ziel).first).to_be_visible()
    await feld.fill("Anrede")
    await p.keyboard.press("Enter")
    await expect(p).to_have_url(adresse(basis, "einstellungen", "du"))
    await expect(p.locator("#pe-du-titel")).to_be_focused()
    ohne_fehler("Suche")
    schritt("Suche: alte Begriffe (Mediathek, Schlagworte, Schreiben, Heute, Audit, Gelöschte Dateien) und andere (Anrede, Farben) finden die neuen Orte und Abschnitte")
    await k.close()


# ------------------------------------------------------------ Nutzungsbedingungen
async def nutzungsbedingungen_0200(b, basis):
    """Seite „Nutzungsbedingungen“ (ab 0.20.0; ab Etappe 6 verlinkt unter Einstellungen › Über
    Publisher, ohne Brotkrumen): Fassung und Stand (ab 1.0.0 ohne Entwurfshinweis),
    Inhaltsverzeichnis mit Sprungmarken (`#veroeffentlichen` aus dem Verzeichnis, direkt aufgerufen und nach dem
    Neuladen), Abschnitte nur als Text in einer lesbaren Spalte (höchstens 760 px), Suche (Strg+K); in
    Englisch der Hinweis, dass der deutsche Text gilt; 390 px ohne waagrechtes Rollen mit Zielen
    ab 44 px."""
    k, p, ohne_fehler = await kontext(b)
    ziel = adresse(basis, "nutzungsbedingungen")
    await p.goto(adresse(basis) + "?neu")
    await einst_oeffnen(p, "ueber")
    eintrag = p.locator('#pe-ueber [data-k="pe-zu-nutzungsbedingungen"]')
    await expect(eintrag).to_have_text("Nutzungsbedingungen")
    await expect(eintrag).to_have_attribute("href", "/admin/nutzungsbedingungen")
    await eintrag.click()
    await expect(p).to_have_url(ziel)
    await expect(p.locator('[data-k="nb-text"]')).to_be_visible()
    await expect(p.locator('[data-k="nb-fassung"]')).not_to_be_empty()
    await expect(p.locator('[data-k="nb-hinweis"]')).to_have_count(0)
    spalte = await kasten(p.locator('[data-k="nb-text"]'))
    assert spalte["width"] <= 761, spalte
    # Sprungmarke aus dem Verzeichnis, direkt und nach dem Neuladen.
    await p.locator('[data-k="nb-zu-veroeffentlichen"]').click()
    await expect(p).to_have_url(ziel + "#veroeffentlichen")
    await expect(p.locator("#veroeffentlichen")).to_be_in_viewport()
    await p.reload()
    await expect(p.locator("#veroeffentlichen")).to_be_in_viewport()
    # Suche.
    feld = await palette_oeffnen(p)
    await feld.fill("Nutzungsbed")
    await expect(p.locator('[data-suchgruppe="bereiche"] [data-suchziel="/admin/nutzungsbedingungen"]')).to_have_count(1)
    await p.keyboard.press("Escape")
    ohne_fehler("Deutsch")
    # Englisch: Hinweis, dass der deutsche Text gilt.
    await p.evaluate("() => Verbindung.werkstatt('werkstatt_sprache_setzen', {sprache: 'en'})")
    await p.goto(ziel)
    await expect(p.locator('[data-k="nb-nur-deutsch"]')).to_be_visible()
    await krumen_sind(p, titel="Terms of use")
    await p.evaluate("() => Verbindung.werkstatt('werkstatt_sprache_setzen', {sprache: 'de'})")
    # Handy.
    await p.set_viewport_size({"width": 390, "height": 844})
    await p.goto(ziel)
    await expect(p.locator('[data-k="nb-text"]')).to_be_visible()
    await ohne_waagrecht(p, 390, "Nutzungsbedingungen auf dem Handy")
    zu_klein = await p.evaluate(ZIELE_JS, ".nb-inhaltsverzeichnis a")
    assert not zu_klein, zu_klein
    ohne_fehler("Handy")
    schritt("Nutzungsbedingungen: unter Über Publisher verlinkt, Fassung, Hinweis, Sprungmarken, Suche, Englisch, Handy")
    await k.close()


async def datenschutzhinweise_100(b, basis):
    """Seite „Datenschutzhinweise“ (ab 1.0.0, app/datenschutzhinweise_text.js): unter Einstellungen ›
    Über Publisher neben den Nutzungsbedingungen verlinkt, ohne Brotkrumen, Fassung und Stand,
    ohne Entwurfshinweis, Sprungmarke `#einrichtung` aus dem Verzeichnis und nach dem Neuladen, Suche
    (Strg+K); in Englisch der Hinweis, dass der deutsche Text gilt; 390 px ohne waagrechtes Rollen."""
    k, p, ohne_fehler = await kontext(b)
    ziel = adresse(basis, "datenschutzhinweise")
    await p.goto(adresse(basis) + "?neu")
    await einst_oeffnen(p, "ueber")
    eintrag = p.locator('#pe-ueber [data-k="pe-zu-datenschutzhinweise"]')
    await expect(eintrag).to_have_text("Datenschutzhinweise")
    await expect(eintrag).to_have_attribute("href", "/admin/datenschutzhinweise")
    await eintrag.click()
    await expect(p).to_have_url(ziel)
    await krumen_sind(p, titel="Datenschutzhinweise")
    text = p.locator('[data-k="dh-text"]')
    await expect(text).to_be_visible()
    await expect(p.locator('[data-k="dh-fassung"]')).not_to_be_empty()
    await expect(p.locator('[data-k="dh-hinweis"]')).to_have_count(0)
    await expect(p.locator('[data-k="nb-text"]')).to_have_count(0)
    # Was die Einrichtung speichert, steht in einem eigenen Abschnitt.
    await p.locator('[data-k="dh-zu-einrichtung"]').click()
    await expect(p).to_have_url(ziel + "#einrichtung")
    await expect(p.locator("#einrichtung")).to_be_in_viewport()
    await expect(p.locator('[data-k="dh-ab-einrichtung"]')).to_contain_text("den Nutzungsbedingungen zugestimmt")
    await p.reload()
    await expect(p.locator("#einrichtung")).to_be_in_viewport()
    feld = await palette_oeffnen(p)
    await feld.fill("Datenschutz")
    await expect(p.locator('[data-suchgruppe="bereiche"] [data-suchziel="/admin/datenschutzhinweise"]')).to_have_count(1)
    await p.keyboard.press("Escape")
    ohne_fehler("Deutsch")
    await p.evaluate("() => Verbindung.werkstatt('werkstatt_sprache_setzen', {sprache: 'en'})")
    await p.goto(ziel)
    await expect(p.locator('[data-k="dh-nur-deutsch"]')).to_be_visible()
    await krumen_sind(p, titel="Privacy notice")
    await p.evaluate("() => Verbindung.werkstatt('werkstatt_sprache_setzen', {sprache: 'de'})")
    await p.set_viewport_size({"width": 390, "height": 844})
    await p.goto(ziel)
    await expect(p.locator('[data-k="dh-text"]')).to_be_visible()
    await ohne_waagrecht(p, 390, "Datenschutzhinweise auf dem Handy")
    zu_klein = await p.evaluate(ZIELE_JS, ".nb-inhaltsverzeichnis a")
    assert not zu_klein, zu_klein
    ohne_fehler("Handy")
    schritt("Datenschutzhinweise: unter Über Publisher verlinkt, eigene Krume, Fassung, Hinweis, Sprungmarke, Suche, Englisch, Handy")
    await k.close()


async def hilfe_kapitel(b, basis):
    """Hilfe: Ab 900 px stehen Suche und Kapitelliste links neben dem Text und bleiben beim Rollen stehen
    (kein Knopf, keine rechte Leiste); die Lesespalte ist höchstens 760 px breit. Darunter (820, 390 px)
    klebt die Suche oben, „Kapitel“ klappt die Liste auf und nach der Wahl zu. Ein anderes Kapitel beginnt
    oben, die Adresse nennt es, die Suche durchsucht alle."""
    k, p, ohne_fehler = await kontext(b)
    await p.goto(adresse(basis) + "?neu")
    await p.goto(adresse(basis, "hilfe"))
    suche, knopf = p.locator('[data-k="hilfe-suche"]'), p.locator('[data-k="hilfe-liste-knopf"]')
    kapitel = p.get_by_role("navigation", name="Hilfethemen")
    eintraege = kapitel.locator("a.ph-kapitel-eintrag")
    titel = p.locator(".pb-seite h1")
    await expect(kapitel).to_be_visible()
    await expect(knopf).to_be_hidden()
    await expect(p.locator('.pb-kontextspalte, [data-k="hilfe-kontext-knopf"]')).to_have_count(0)
    await bereit(p)
    n = await eintraege.count()
    assert n >= 5, n
    await expect(eintraege.first).to_have_attribute("aria-current", "page")
    await expect(kapitel.locator("[aria-current]")).to_have_count(1)
    # Ohne Wahl heißt die Seite „Hilfe“ und zeigt das erste Kapitel.
    await krumen_sind(p, titel="Hilfe")
    lage = """() => { const r = s => { const x = document.querySelector(s).getBoundingClientRect(); return { l: x.left, r: x.right, t: x.top, b: x.bottom, w: x.width }; };
      const l = document.querySelector('.ph-kapitelliste');
      return { liste: r('.ph-kapitelliste'), suche: r('.ph-suche'), text: r('.ph-spalte'), seite: { t: B.scroller('hilfe').getBoundingClientRect().top }, gerollt: B.scroller('hilfe').scrollTop, h: innerHeight, rollt: l.scrollHeight - l.clientHeight, art: getComputedStyle(l).overflowY }; }"""
    m = await p.evaluate(lage)
    assert m["liste"]["r"] <= m["text"]["l"] and m["suche"]["r"] <= m["text"]["l"] and m["text"]["w"] <= 761, m
    # Suche und Text beginnen auf einer Höhe. Beim Rollen bleiben Suche und Liste, wo sie sind, ganz im Bild.
    assert abs(m["suche"]["t"] - m["text"]["t"]) <= 1, m
    await p.evaluate("() => { B.scroller('hilfe').scrollTop = 700; }")
    g = await p.evaluate(lage)
    assert g["gerollt"] >= 300 and g["suche"]["t"] >= g["seite"]["t"] and g["liste"]["t"] > g["suche"]["b"] and g["liste"]["b"] <= g["h"] + 1, g
    assert abs(g["suche"]["t"] - m["suche"]["t"]) <= 1 and abs(g["liste"]["t"] - m["liste"]["t"]) <= 1, (m, g)
    assert g["rollt"] <= 1 or g["art"] == "auto", ("Kapitel abgeschnitten", g)
    await p.screenshot(path=fotopfad("hilfe-gerollt-1440.png"))
    # Ein anderes Kapitel beginnt oben; die Liste bleibt stehen, die Wahl wandert mit.
    dritter = eintraege.nth(2)
    name = await dritter.inner_text()
    await dritter.click()
    await expect(p).to_have_url(basis + await dritter.get_attribute("href"))
    await krumen_sind(p, "Hilfe", titel=name)
    await expect(dritter).to_have_attribute("aria-current", "page")
    await expect(kapitel.locator("[aria-current]")).to_have_count(1)
    await p.wait_for_function("() => B.scroller('hilfe').scrollTop === 0")
    # Tastatur: ein Tab von Kapitel zu Kapitel, Enter öffnet.
    await dritter.focus()
    await p.keyboard.press("Tab")
    await expect(eintraege.nth(3)).to_be_focused()
    vierter = await eintraege.nth(3).inner_text()
    await p.keyboard.press("Enter")
    await expect(titel).to_have_text(vierter)
    # „Weiter“ am Ende führt ins nächste Kapitel, zurück in das vorige.
    await p.locator('[data-k="hilfe-weiter"]').click()
    await expect(eintraege.nth(4)).to_have_attribute("aria-current", "page")
    await p.go_back()
    await expect(titel).to_have_text(vierter)
    # Die Suche geht durch alle Kapitel; Esc leert sie und zeigt wieder das Kapitel.
    await suche.fill("Papierkorb")
    await krumen_sind(p, "Hilfe", titel="Suchergebnisse")
    await expect(p.locator(".ph-spalte [role=status]")).to_contain_text("Papierkorb")
    assert await p.locator(".ph-spalte .ph-block").count() >= 2
    await expect(kapitel).to_be_visible()
    await expect(kapitel.locator("[aria-current]")).to_have_count(0)
    await suche.press("Escape")
    await expect(suche).to_have_value("")
    await expect(titel).to_have_text(vierter)
    await p.screenshot(path=fotopfad("hilfe-kapitel-1440.png"))
    ohne_fehler("Hilfe 1440")
    schritt("Hilfe ab 900 px: Suche und Kapitelliste stehen links und bleiben beim Rollen, Lesespalte höchstens 760 px; ein Kapitel beginnt oben und steht in der Adresse, Tastatur, „Weiter“, Zurück, Suche über alle Kapitel")

    for breite, hoehe in ((820, 1180), (390, 844)):
        await p.set_viewport_size({"width": breite, "height": hoehe})
        await p.goto(adresse(basis, "hilfe"))
        await bereit(p)
        await expect(kapitel).to_be_hidden()
        await expect(knopf).to_be_visible()
        await expect(knopf).to_have_attribute("aria-expanded", "false")
        await expect(knopf).to_have_attribute("aria-controls", "ph-kapitelliste")
        await ohne_waagrecht(p, breite, "Hilfe %d px" % breite)
        # Beim Rollen klebt die Zeile mit Suche und „Kapitel“ oben.
        await p.evaluate("() => { B.scroller('hilfe').scrollTop = 500; }")
        m = await p.evaluate("() => { const r = s => document.querySelector(s).getBoundingClientRect(); return { leiste: r('.ph-leiste').top, seite: B.scroller('hilfe').getBoundingClientRect().top, gerollt: B.scroller('hilfe').scrollTop }; }")
        assert m["gerollt"] >= 300 and abs(m["leiste"] - m["seite"]) <= 1, (breite, m)
        await knopf.click()
        await expect(knopf).to_have_attribute("aria-expanded", "true")
        await expect(eintraege).to_have_count(n)
        await expect(kapitel).to_be_visible()
        await p.keyboard.press("Escape")
        await expect(kapitel).to_be_hidden()
        await expect(knopf).to_be_focused()
        await p.keyboard.press("Enter")
        await expect(kapitel).to_be_visible()
        weg = await eintraege.nth(2).get_attribute("href")
        await eintraege.nth(2).click()
        await expect(p).to_have_url(basis + weg)
        await expect(kapitel).to_be_hidden()
        await expect(knopf).to_be_focused()
        await p.wait_for_function("() => B.scroller('hilfe').scrollTop === 0")
        # Wer sucht, sieht die Treffer: Die aufgeklappte Liste weicht.
        await knopf.click()
        await expect(kapitel).to_be_visible()
        await suche.fill("Papierkorb")
        await krumen_sind(p, "Hilfe", titel="Suchergebnisse")
        await expect(kapitel).to_be_hidden()
        await expect(p.locator(".ph-spalte .ph-block").first).to_be_in_viewport()
        ohne_fehler("Hilfe %d" % breite)
    schritt("Hilfe bei 820 und 390 px: Suche und „Kapitel“ kleben oben; die Liste klappt auf, Esc und die Wahl klappen zu, der Fokus kehrt an den Knopf zurück")
    await k.close()


TEILE = [leiste_0250, krumen_0250, krumen_ohne_wiederholung, eingeklappt_0250, handy_0250, kopf_e4_0250, suche_0250, hilfe_kapitel, nutzungsbedingungen_0200,
         datenschutzhinweise_100]
