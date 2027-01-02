"""Schreiben: Texte, Editor (auch Handy), Einordnung, Papierkorb und Website › Übersicht (ab 1.0.0 die
Startseite /admin/). Ab 1.0.0 ohne Quellen, Sprachfassungen, Freigeben und Heute.

Jeder Teil in TEILE läuft in eigenen Browserkontexten mit den Beispieldaten der Attrappe
(`?neu`) und lässt sich einzeln starten: `python3 tests/oberflaeche/ablauf.py --nur <teil>`.
"""
import json, re
from playwright.async_api import expect
from .gemeinsam import (angaben_oeffnen, baustein_einfuegen, bereit, formatvorlage, leiste_messen, leiste_pruefen_breite, versionen_oeffnen, warte_bis, werkzeug, palette_oeffnen, krumen_sind, nav_leiste, TASTATUR_JS, TEXTKONTRAST_JS, ZIELE_JS, adresse, fotopfad, kasten,
    ohne_waagrecht, ruhig, schritt, text_von, texte_ansicht, texte_ansichten,
    ueberlappung, warte_auf, zustand)


# Seitenkopf der Listen (ab 0.3.2; ab 0.8.2 der gemeinsame Seitenkopf von B.seite): Titel, Reiter neben
# dem Titel (.pb-reiter, bausteine.js reiterLeiste), Werkzeuge, Hauptaktion und der Tabellenkopf darunter.
# Bis 1.0.0 fragte die Messung die Klassen der Leisten vor 0.8.2 ab, die es nicht mehr gibt.
KOPF_JS = """() => {
  const k = el => { const r = el.getBoundingClientRect(); return { l: r.left, t: r.top, r: r.right, b: r.bottom, w: r.width, h: r.height }; };
  const sichtbar = el => el && el.getClientRects().length > 0 && getComputedStyle(el).visibility !== 'hidden';
  const fl = document.querySelector('.pb-seite > .pb-seitenkopf');
  const inh = document.querySelector('.pb-seite .pb-seiteninhalt');
  const aus = { vw: innerWidth, doc: document.documentElement.scrollWidth, inhaltQuer: inh.scrollWidth - inh.clientWidth };
  // Die Ursache bis 0.3.1: Ein Kind der scrollenden Flex-Spalte wurde kleiner als sein Inhalt.
  aus.gestaucht = [...inh.querySelectorAll('*')].filter(e => {
    const cs = getComputedStyle(e);
    return (e.parentElement === inh || cs.position === 'sticky') && cs.overflowY === 'visible' && cs.display !== 'contents' && e.clientHeight > 0 && e.scrollHeight > e.clientHeight + 2;
  }).map(e => e.className);
  if (!fl) return aus;
  aus.leiste = Object.assign(k(fl), { ch: fl.clientHeight, sh: fl.scrollHeight });
  const teile = [];
  // Handy (ab 1.0.0, B.seite mit titelOben): Der Titel steht nur in der Kopfzeile des Rahmens; die h1
  // bleibt für Vorlesende (1 px) und ist kein sichtbarer Teil des Seitenkopfs.
  const oben = fl.hasAttribute('data-titel-oben'), ot = document.querySelector('.pb-kopf-titel');
  if (oben) aus.titelOben = { h1: k(fl.querySelector('.pb-seitentitel')), text: ot ? ot.textContent.trim() : '', sichtbar: sichtbar(ot), abgeschnitten: !!ot && ot.scrollWidth > ot.clientWidth + 1 };
  fl.querySelectorAll(':is(.pb-seitentitel, [role=status], .btn, .pb-umschalter, select, input)').forEach(x => {
    if (oben && x.matches('.pb-seitentitel')) return;
    if (sichtbar(x) && !x.parentElement.closest('.btn, .pb-umschalter, .pb-reiter')) teile.push(Object.assign({ name: (x.getAttribute('aria-label') || x.textContent || x.className).trim().slice(0, 30) }, k(x)));
  });
  aus.teile = teile;
  // Kein Reiter steht im Inhalt: Sie gehören neben den Titel (rollt die Zeile, steht der gewählte im Bild).
  aus.imKopf = inh.querySelectorAll('.pb-reiter').length;
  const nav = fl.querySelector('.pb-reiter');
  const reg = nav ? [...nav.querySelectorAll('.pb-reiter-eintrag')].filter(sichtbar) : [];
  const an = b => b.getAttribute('aria-current') === 'page' || b.getAttribute('aria-pressed') === 'true';
  aus.register = reg.map(b => Object.assign({ name: b.textContent.trim(), an: an(b), abgeschnitten: b.scrollWidth > b.clientWidth + 1 }, k(b)));
  if (nav) { const n = k(nav), a = reg.find(an); aus.registerleiste = n; aus.aktivImBild = !a || (k(a).l >= n.l - 0.5 && k(a).r <= n.r + 0.5); }
  const kopf = [...document.querySelectorAll('.pb-seite .pb-tabelle thead')].find(x => sichtbar(x) && getComputedStyle(x).position !== 'absolute');
  if (kopf) {
    aus.kopf = k(kopf);
    aus.spalten = [...kopf.querySelectorAll('th')].filter(sichtbar).filter(x => x.textContent.trim()).map(x => Object.assign({ name: x.textContent.trim(), abgeschnitten: x.scrollWidth > x.clientWidth + 1 }, k(x)));
  }
  const danach = fl.nextElementSibling;
  if (danach && sichtbar(danach)) aus.danach = Object.assign({ name: danach.className }, k(danach));
  return aus;
}"""


def kopf_pruefen(m, wo, gescrollt=False):
    """Prüft eine Messung von KOPF_JS: nichts gestaucht, nichts überdeckt, nichts abgeschnitten.
    Gescrollt liegen Tabellenkopf und Inhalt gewollt unter der klebenden Leiste."""
    assert not m["gestaucht"], (wo, "gestaucht", m["gestaucht"])
    assert m["doc"] <= m["vw"] + 1 and m["inhaltQuer"] <= 1, (wo, "waagrecht", m["doc"], m["inhaltQuer"])
    l = m["leiste"]
    assert l["sh"] <= l["ch"] + 1, (wo, "Leiste kleiner als ihr Inhalt", l)
    teile = m["teile"]
    for x in teile:
        assert x["l"] >= l["l"] - 0.5 and x["r"] <= l["r"] + 0.5 and x["t"] >= l["t"] - 0.5 and x["b"] <= l["b"] + 0.5, (wo, "ragt aus der Leiste", x["name"], x, l)
    for i, a in enumerate(teile):
        for b in teile[i + 1:]:
            assert ueberlappung(a, b) <= 0.5, (wo, "überdeckt", a["name"], b["name"], a, b)
    assert not m["imKopf"], (wo, "Register im Inhaltskopf")
    if m["vw"] < 600:
        # Handy: Der Titel steht einmal da, oben in der Kopfzeile, ganz lesbar.
        o = m.get("titelOben")
        assert o and o["h1"]["w"] <= 1 and o["h1"]["h"] <= 1 and o["sichtbar"] and o["text"] and not o["abgeschnitten"], (wo, "Titel auf dem Handy nur in der Kopfzeile", o)
    else:
        assert "titelOben" not in m, (wo, "Titel fehlt im Seitenkopf", m["titelOben"])
    if m.get("register"):
        assert sum(1 for x in m["register"] if x["an"]) == 1, (wo, "genau ein Register aktuell", m["register"])
        assert m["aktivImBild"], (wo, "das aktive Register steht nicht ganz im Bild", m["register"])
        for i, a in enumerate(m["register"]):
            assert not a["abgeschnitten"], (wo, "Register abgeschnitten", a["name"])
            for c in m["register"][i + 1:]:
                assert ueberlappung(a, c) <= 0.5, (wo, "Register überdecken sich", a["name"], c["name"])
    if m.get("kopf") and not gescrollt:
        assert m["kopf"]["t"] >= l["b"] - 0.5, (wo, "Tabellenkopf unter der Leiste", m["kopf"], l)
        sp = m["spalten"]
        for s in sp:
            assert not s["abgeschnitten"], (wo, "Spaltenkopf abgeschnitten", s["name"])
        for i, a in enumerate(sp):
            for b in sp[i + 1:]:
                assert ueberlappung(a, b) <= 0.5, (wo, "Spaltenköpfe überdecken sich", a["name"], b["name"])
    if m.get("danach") and not gescrollt:
        assert m["danach"]["t"] >= l["b"] - 0.5, (wo, "Inhalt unter der Leiste", m["danach"], l)


TEXTE_KOPF_JS = """() => {
  const k = el => { const r = el.getBoundingClientRect(); return { l: r.left, t: r.top, r: r.right, b: r.bottom, w: r.width, h: r.height }; };
  const sichtbar = el => el && el.getClientRects().length > 0 && getComputedStyle(el).visibility !== 'hidden';
  const name = x => (x.getAttribute('aria-label') || x.textContent || x.className).trim().replace(/\\s+/g, ' ').slice(0, 40);
  const seite = document.querySelector('.tx-seite'), kopf = seite.querySelector(':scope > .pb-seitenkopf');
  const inh = seite.querySelector('.pb-seiteninhalt');
  const aus = { vw: innerWidth, doc: document.documentElement.scrollWidth, inhaltQuer: inh.scrollWidth - inh.clientWidth, leiste: Object.assign(k(kopf), { sw: kopf.scrollWidth, cw: kopf.clientWidth }) };
  // Teile des Seitenkopfs (ab 1.0.0): Titel, die Chip-Zeile (Alle · Texte · Seiten · Beiträge · Kategorie, schmal dazu Sortieren), Neuer Text.
  // Handy (ab 1.0.0): Der Titel steht nur in der Kopfzeile des Rahmens, samt Anzahl; die h1 bleibt für Vorlesende (1 px).
  const oben = kopf.hasAttribute('data-titel-oben'), h1 = kopf.querySelector('.pb-seitentitel'), ot = document.querySelector('.pb-kopf-titel');
  aus.titel = { oben, h1: Object.assign({ text: h1.textContent.trim() }, k(h1)), kopfzeile: ot && sichtbar(ot) ? { text: ot.textContent.trim(), zahl: ot.getAttribute('data-zahl'), abgeschnitten: ot.scrollWidth > ot.clientWidth + 1 } : null };
  aus.teile = [...kopf.querySelectorAll('.pb-seitentitel, .pb-reiter, .pb-primaer')].filter(sichtbar).filter(x => !(oben && x === h1)).map(x => Object.assign({ name: x.className.split(' ').pop() || x.tagName, abgeschnitten: x.scrollWidth > x.clientWidth + 1 && !x.matches('.pb-reiter') }, k(x)));
  aus.register = [...kopf.querySelectorAll('[data-k^="tx-art-"]')].map(b => Object.assign({ name: b.textContent.trim(), an: b.getAttribute('aria-pressed') === 'true', abgeschnitten: b.scrollWidth > b.clientWidth + 1 }, k(b)));
  // Alle Chips der Zeile, auch „Kategorie“ und schmal „Sortieren“.
  aus.chips = [...kopf.querySelectorAll('.pb-reiter :is([data-k^="tx-art-"], [data-k="tx-kategorie"], [data-k="tx-sortieren"])')].filter(sichtbar).map(b => Object.assign({ name: name(b), abgeschnitten: b.scrollWidth > b.clientWidth + 1 }, k(b)));
  const rahmen = seite.querySelector('[data-k="tx-tabelle"]');
  if (rahmen) {
    aus.tabelle = Object.assign(k(rahmen), { sw: rahmen.scrollWidth, cw: rahmen.clientWidth });
    aus.spalten = [...rahmen.querySelectorAll('thead th')].filter(sichtbar).filter(x => x.textContent.trim()).map(x => Object.assign({ name: x.textContent.trim(), abgeschnitten: x.scrollWidth > x.clientWidth + 1 }, k(x)));
    aus.gestapelt = getComputedStyle(rahmen.querySelector('thead')).position === 'absolute';
  }
  return aus;
}"""


def texte_kopf_pruefen(m, wo):
    """Prüft TEXTE_KOPF_JS: nichts überdeckt, nichts abgeschnitten, nichts ragt heraus, kein waagrechtes Scrollen."""
    assert m["doc"] <= m["vw"] + 1 and m["inhaltQuer"] <= 1, (wo, "waagrecht", m["doc"], m["inhaltQuer"])
    l = m["leiste"]
    handy = m["vw"] < 600
    # Der Kopf rollt nie, alles steht in ihm (auf dem Handy brechen die Chips um, statt sich wischen zu lassen).
    assert l["sw"] <= l["cw"] + 1, (wo, "Seitenkopf breiter als die Seite", l)
    for x in m["teile"]:
        assert x["l"] >= l["l"] - 0.5 and x["r"] <= l["r"] + 0.5 and x["t"] >= l["t"] - 0.5 and x["b"] <= l["b"] + 0.5, (wo, "ragt aus dem Kopf", x["name"], x, l)
    ti = m["titel"]
    if handy:
        # Der Titel steht einmal da: oben in der Kopfzeile des Rahmens, mit derselben Anzahl wie die h1.
        kz = ti["kopfzeile"]
        assert ti["oben"] and ti["h1"]["w"] <= 1 and ti["h1"]["h"] <= 1, (wo, "Titel doppelt auf dem Handy", ti)
        assert kz and kz["zahl"] and not kz["abgeschnitten"] and ti["h1"]["text"] == "%s (%s)" % (kz["text"], kz["zahl"]), (wo, "Titel in der Kopfzeile", ti)
    else:
        assert not ti["oben"] and "pb-seitentitel" in [x["name"] for x in m["teile"]], (wo, "Titel im Seitenkopf", ti, m["teile"])
    for i, a in enumerate(m["teile"]):
        assert not a["abgeschnitten"], (wo, "abgeschnitten", a["name"])
        for c in m["teile"][i + 1:]:
            assert ueberlappung(a, c) <= 0.5, (wo, "überdeckt", a["name"], c["name"], a, c)
    assert sum(1 for x in m["register"] if x["an"]) == 1, (wo, "genau ein Filter gewählt", m["register"])
    for i, a in enumerate(m["register"]):
        assert not a["abgeschnitten"], (wo, "Filter abgeschnitten", a["name"])
        for c in m["register"][i + 1:]:
            assert ueberlappung(a, c) <= 0.5, (wo, "Filter überdecken sich", a["name"], c["name"])
    assert len(m["chips"]) >= len(m["register"]) + 1, (wo, "Chip „Kategorie“ fehlt", m["chips"])
    for i, a in enumerate(m["chips"]):
        assert not a["abgeschnitten"], (wo, "Chip abgeschnitten", a["name"])
        # Jeder Chip steht ganz im Kopf, keiner hinter dem Rand.
        assert a["l"] >= l["l"] - 0.5 and a["r"] <= l["r"] + 0.5 and a["t"] >= l["t"] - 0.5 and a["b"] <= l["b"] + 0.5, (wo, "Chip ragt aus dem Kopf", a["name"], a, l)
        if not handy:
            # Auf einer Achse: „Sortieren“ ist ein Symbolknopf und höher als die Chips. Auf dem Handy brechen sie um.
            assert abs((a["t"] + a["b"]) - (m["chips"][0]["t"] + m["chips"][0]["b"])) <= 2, (wo, "Chips in einer Zeile", a["name"], m["chips"])
        for c in m["chips"][i + 1:]:
            assert ueberlappung(a, c) <= 0.5, (wo, "Chips überdecken sich", a["name"], c["name"])
    if m.get("tabelle"):
        assert m["tabelle"]["sw"] <= m["tabelle"]["cw"] + 1, (wo, "Tabelle breiter als der Inhalt", m["tabelle"])
        for s in m["spalten"]:
            assert not s["abgeschnitten"], (wo, "Spaltenkopf abgeschnitten", s["name"])
        for i, a in enumerate(m["spalten"]):
            for c in m["spalten"][i + 1:]:
                assert ueberlappung(a, c) <= 0.5, (wo, "Spaltenköpfe überdecken sich", a["name"], c["name"])


async def texte_kopf_032(b, basis):
    """Kopf der Texte ohne Überlappung (ab 0.3.2; ab 0.25.0 Seitenkopf nach E4; ab 1.0.0: Titel mit Anzahl,
    daneben eine Chip-Zeile „Alle · Texte · Seiten · Beiträge · Kategorie ▾“, schmal dazu „Sortieren“, rechts
    „Neuer Text“; darunter die Tabelle). Geprüft über Bounding-Boxen: nichts überdeckt, nichts ragt aus dem
    Kopf, nichts ist abgeschnitten, die Tabelle ist nicht breiter als der Inhalt, keine waagrechte
    Bildlaufleiste. Breiten 1920 bis 320 px, ausgeklappte und eingeklappte Seitenleiste, Zoom 200 %, jede Art,
    Kategorie gewählt, vier Sprachen; dieselbe Prüfung für Bibliothek und Hilfe."""
    k = await b.new_context(viewport={"width": 1440, "height": 700}, device_scale_factor=1, locale="de-DE")
    p = await k.new_page()
    fehler = []
    p.on("pageerror", lambda e: fehler.append("Skriptfehler: " + str(e)))
    p.on("console", lambda m: fehler.append("Konsole: " + m.text) if m.type == "error" else None)

    def foto(name):
        return p.screenshot(path=fotopfad("texte-kopf-" + name + ".png"))

    def ohne_fehler(wo):
        assert not fehler, "%s: %s" % (wo, fehler[:3])

    await p.goto(adresse(basis) + "?neu")
    await expect(p.locator("nav.pb-nav")).to_be_visible()
    leiste = p.locator(".pb-seite > .pb-seitenkopf")  # Bibliothek und Hilfe: der gemeinsame Seitenkopf

    async def messen(wo, foto_name=None):
        await expect(p.locator(".tx-seite .pb-seitenkopf")).to_be_visible()
        await bereit(p)
        m = await p.evaluate(TEXTE_KOPF_JS)
        texte_kopf_pruefen(m, wo)
        if foto_name:
            await foto(foto_name)
        return m

    async def messen_kopf(wo):
        await expect(leiste).to_be_visible()
        await bereit(p)
        m = await p.evaluate(KOPF_JS)
        assert m.get("leiste") and (m["teile"] or m.get("titelOben")), (wo, "Seitenkopf nicht gefunden", m)
        kopf_pruefen(m, wo)

    BREITEN = (1920, 1440, 1280, 1024, 900, 768, 600, 390, 320)
    for zu in ("", "1"):
        await p.evaluate("z => localStorage.setItem('publisher.leisteZu', z)", zu)
        for breite in BREITEN:
            if zu and breite < 1024:
                continue  # Tablet und Handy kennen die eingeklappte Leiste des Desktops nicht.
            await p.set_viewport_size({"width": breite, "height": 700})
            await p.goto(adresse(basis, "schreibwerkstatt", "texte"))
            await expect(p.locator(".tx-zeile").first).to_be_visible()
            wo = "Texte %d px%s" % (breite, " eingeklappt" if zu else "")
            m = await messen(wo, "%d%s" % (breite, "-zu" if zu else ""))
            # Die Chips neben dem Titel: „Alle“ zuerst, dann die Arten; „Alle Texte“ steht nur einmal da,
            # als Titel.
            assert [x["name"] for x in m["register"]] == ["Alle", "Texte", "Seiten", "Beiträge"], (wo, m["register"])
            if breite >= 1024:
                # Ein Kopf in einer Zeile (E4, kein Umbruch); die Tabelle mit allen Spaltenköpfen.
                assert m["leiste"]["h"] <= 64, (wo, "Seitenkopf in einer Zeile", m["leiste"])
            if breite >= 600:
                assert [s["name"] for s in m["spalten"]][:1] == ["Titel"], (wo, m["spalten"])
    await p.evaluate("localStorage.setItem('publisher.leisteZu', '')")
    ohne_fehler("Texte-Kopf: Breiten")
    schritt("Texte: Seitenkopf ohne Überlappung bei 1920, 1440, 1280, 1024, 900, 768, 600, 390 und 320 px, ausgeklappt und eingeklappt (Chips „Alle · Texte · Seiten · Beiträge · Kategorie“ neben dem Titel, ab 1024 px in einer Zeile; Tabelle nie breiter als der Inhalt, nichts abgeschnitten)")

    # ------------------------------------------------ Zoom 200 % (1440 px Bildschirm: 720 CSS-Pixel)
    await p.set_viewport_size({"width": 720, "height": 450})
    await p.goto(adresse(basis, "schreibwerkstatt", "texte"))
    await expect(p.locator(".tx-zeile").first).to_be_visible()
    await messen("Zoom 200 %", "zoom200")
    ohne_fehler("Texte-Kopf: Zoom")
    schritt("Texte bei Zoom 200 % ohne Überlappung")

    # ------------------------------------------------ Jede Art, Kategorie gewählt
    ANSICHTEN = ["beitraege", "seiten", "texte", "alle"]
    for breite in (1440, 1024, 390):
        await p.set_viewport_size({"width": breite, "height": 700})
        await p.goto(adresse(basis, "schreibwerkstatt", "texte"))
        await expect(p.locator(".tx-zeile").first).to_be_visible()
        # Kein Filterknopf, keine Filterzeile, kein Umschalter Liste/Kacheln: eine Liste, eine Chip-Zeile.
        await expect(p.locator('[data-k="texte-kontext-knopf"], .tx-filterzeile, [data-k="tx-kacheln"], [data-k="tx-liste"]')).to_have_count(0)
        for x in ANSICHTEN:
            await texte_ansicht(p, x)
            await expect(p.locator(".tx-zeile").first).to_be_visible()
            await messen("Ansicht „%s“ %d px" % (x, breite))
        # Eine Kategorie gewählt, dann zwei: Der Chip nennt die Wahl („Kategorie: …“, „Kategorie · 2“).
        kat = p.locator('[data-k="tx-kategorie"]')
        await kat.click()
        eintraege = p.get_by_role("menu", name="Kategorien").get_by_role("menuitemcheckbox")
        await eintraege.first.click()
        await expect(kat).to_have_attribute("data-an", "1")
        await expect(kat).to_have_text(re.compile("^Kategorie: "))
        await p.keyboard.press("Escape")
        await expect(p.get_by_role("menu")).to_have_count(0)
        await expect(kat).to_be_focused()
        await messen("Kategorie %d px" % breite, "filter-%d" % breite)
        await kat.click()
        await eintraege.nth(1).click()
        await expect(kat).to_have_text("Kategorie · 2")
        await p.keyboard.press("Escape")
        await messen("Zwei Kategorien %d px" % breite)
        await kat.click()
        await p.get_by_role("menu", name="Kategorien").get_by_role("menuitem", name="Alle Kategorien").click()
        await expect(kat).not_to_have_attribute("data-an", "1")
        await expect(kat).to_have_text("Kategorie")
        await texte_ansicht(p, "alle")
    # Suche: ab 0.8.0 die globale Suche (Strg+K, Gruppe „Passende Texte“) statt eines eigenen Felds der
    # Texte; Titel und Kurzbeschreibung, ohne Treffer ein Satz; Esc schließt.
    await p.set_viewport_size({"width": 1440, "height": 700})
    await p.goto(adresse(basis, "schreibwerkstatt", "texte"))
    suche = await palette_oeffnen(p)
    texte = p.get_by_role("group", name="Passende Texte")
    await suche.fill("kühl")
    await expect(texte.locator(".pb-palette-eintrag", has_text="Höfe, die kühlen")).to_have_count(1)
    await expect(suche).to_be_focused()
    await suche.fill("wärmeinsel")
    await expect(texte.locator(".pb-palette-eintrag", has_text="Stadtklima im Quartier")).to_have_count(1)
    await suche.fill("gibt es nicht")
    # Ohne Treffer entfallen die Gruppen; die Palette sagt es einmal.
    await expect(texte).to_have_count(0)
    await expect(p.locator('[data-k="palette-leer"]')).to_have_text("Nichts gefunden für „gibt es nicht“.")
    await suche.press("Escape")
    await expect(suche).to_have_count(0)
    # Der Fokus kehrt nach dem nächsten Zeichnen zum Suchknopf zurück; erst danach weiter, sonst
    # nimmt diese Rückgabe dem folgenden Schritt den Fokus (in der CI mit Chromium 141 gesehen).
    await expect(p.locator('[data-k="nav-suche"]')).to_be_focused()
    # Acht Beispieltexte und ab Etappe 2c die sechs Seiten der Website (Seiten sind Texte).
    await expect(p.locator(".tx-zeile")).to_have_count(14)
    # Mit der Tastatur: Chips erreichbar, der Fokus sichtbar; Titel ist ein Link (Enter, Leertaste).
    await p.locator('[data-k="tx-art-alle"]').focus()
    await p.keyboard.press("Tab")
    await expect(p.locator('[data-k="tx-art-texte"]')).to_be_focused()
    # Der sichtbare Fokus zeichnet sich einen Augenblick nach dem Fokus selbst: warten, nicht sofort
    # ablesen (in der CI mit Chromium 141 einmal „none“ gesehen).
    await expect(p.locator('[data-k="tx-art-texte"]')).to_have_css("outline-style", re.compile(r"^(?!none$).+$"))
    await p.keyboard.press("Enter")
    await expect(p.locator('[data-k="tx-art-texte"]')).to_have_attribute("aria-pressed", "true")
    await expect(p.locator('[data-k="tx-art-texte"]')).to_be_focused()
    nur_texte = await p.evaluate("() => Verbindung.befehl('texte_liste', {}).then(l => l.filter(x => x.ort !== 'seite' && x.ort !== 'beitrag').length)")
    assert 0 < nur_texte < 8, nur_texte
    await expect(p.locator(".tx-zeile")).to_have_count(nur_texte)
    await p.locator('[data-k="tx-art-alle"]').focus()
    await p.keyboard.press("Enter")
    await expect(p.locator('[data-k="tx-art-alle"]')).to_have_attribute("aria-pressed", "true")
    await expect(p.locator(".tx-zeile")).to_have_count(14)
    await p.locator('[data-k="tx-oeffnen-t-stadtklima"]').focus()
    await p.keyboard.press(" ")
    await expect(p).to_have_url(adresse(basis, "schreibwerkstatt", "texte", "t-stadtklima"))
    await p.goto(adresse(basis, "schreibwerkstatt", "texte"))
    # Ein Klick in die Zeile (nicht auf ein Bedienelement) öffnet den Text.
    await p.locator(".tx-zeile", has_text="Glossar Stadtklima").locator('[data-spalte="bearbeitet"]').click()
    await expect(p).to_have_url(re.compile(r"/admin/schreibwerkstatt/texte/t-glossar$"))
    ohne_fehler("Texte: Arten, Kategorie, Suche")
    schritt("Texte: jede Art (Alle, Texte, Seiten, Beiträge), „Kategorie ▾“ mit einer und zwei gewählten Kategorien und „Alle Kategorien“ (1440, 1024, 390 px); kein Filterknopf, keine Filterzeile, keine Kacheln; globale Suche über Titel und Kurzbeschreibung; Chips mit Tastatur, Titel als Link, Klick in die Zeile")

    # ------------------------------------------------ Vier Sprachen
    for sprache in ("en", "fr", "es", "de"):
        # Die Sprache gilt für die Werkstatt (werkstatt.json), nicht für diesen Browser.
        await p.evaluate("l => Verbindung.werkstatt('werkstatt_sprache_setzen', {sprache: l})", sprache)
        for breite in (1440, 1024, 768, 390):
            await p.set_viewport_size({"width": breite, "height": 700})
            await p.goto(adresse(basis, "schreibwerkstatt", "texte"))
            await expect(p.locator(".tx-zeile").first).to_be_visible()
            await messen("Texte %s %d px" % (sprache, breite))
    ohne_fehler("Texte-Kopf: Sprachen")
    schritt("Texte auf Englisch, Französisch, Spanisch und Deutsch ohne Überlappung (1440, 1024, 768, 390 px)")

    # ------------------------------------------------ Dieselbe Ursache anderswo: Bibliothek und Hilfe
    # Ab 0.8.2 trägt die gemeinsame Funktionsleiste (Seitenkopf) Bezeichnung, Ansicht, Filter und
    # Hauptaktion; bis 0.8.1 standen sie in einer eigenen Leiste (.bib-leiste, Werkzeugleiste der Hilfe).
    LEISTE_JS = """() => {
      const k = el => { const r = el.getBoundingClientRect(); return { l: r.left, t: r.top, r: r.right, b: r.bottom, w: r.width, h: r.height }; };
      const l = document.querySelector('.pb-seite .pb-seitenkopf'), inh = document.querySelector('.pb-seite .pb-seiteninhalt');
      const teile = [...l.querySelectorAll(':is(.btn, .pb-seitentitel, .pb-umschalter, select, input)')]
        .filter(x => x.getClientRects().length && !x.parentElement.closest('.btn, .pb-umschalter') && !(x.matches('.pb-seitentitel') && l.hasAttribute('data-titel-oben')))
        .map(x => Object.assign({ name: (x.getAttribute('aria-label') || x.textContent || x.className).trim().slice(0, 30) }, k(x)));
      const gestaucht = [...inh.querySelectorAll('*')].filter(e => {
        const cs = getComputedStyle(e);
        return (e.parentElement === inh || cs.position === 'sticky') && cs.overflowY === 'visible' && cs.display !== 'contents' && e.clientHeight > 0 && e.scrollHeight > e.clientHeight + 2;
      }).map(e => e.className);
      return { doc: document.documentElement.scrollWidth, inhaltQuer: inh.scrollWidth - inh.clientWidth, gestaucht,
        leiste: Object.assign(k(l), { ch: l.clientHeight, sh: l.scrollHeight }), teile, danach: k(inh) };
    }"""

    def leiste_pruefen(m, wo, breite):
        assert not m["gestaucht"] and m["doc"] <= breite + 1 and m["inhaltQuer"] <= 1, (wo, m)
        assert m["leiste"]["sh"] <= m["leiste"]["ch"] + 1, (wo, m["leiste"])
        for i, a in enumerate(m["teile"]):
            assert a["l"] >= m["leiste"]["l"] - 0.5 and a["r"] <= m["leiste"]["r"] + 0.5, (wo, "ragt heraus", a)
            for c in m["teile"][i + 1:]:
                assert ueberlappung(a, c) <= 0.5, (wo, "überdeckt", a["name"], c["name"])
        assert m["danach"]["t"] >= m["leiste"]["b"] - 0.5, (wo, m)

    for zu in ("", "1"):
        await p.evaluate("z => localStorage.setItem('publisher.leisteZu', z)", zu)
        for breite in BREITEN:
            if zu and breite < 1024:
                continue
            await p.set_viewport_size({"width": breite, "height": 700})
            wo = "Bibliothek %d px%s" % (breite, " eingeklappt" if zu else "")
            await p.goto(adresse(basis, "bibliothek"))
            await expect(p.locator('[data-k="bib-tabelle"], .bib-raster').first).to_be_visible()
            await bereit(p)
            leiste_pruefen(await p.evaluate(LEISTE_JS), wo, breite)
            await messen_kopf(wo)
            if breite in (1440, 1024):
                await p.screenshot(path=fotopfad("texte-kopf-bibliothek-%d%s.png" % (breite, "-zu" if zu else "")))
            # Die Suche der Hilfe steht über ihrer Kapitelliste (schmal in einer Zeile mit „Kapitel“).
            wo = "Hilfe %d px%s" % (breite, " eingeklappt" if zu else "")
            await p.goto(adresse(basis, "hilfe"))
            await expect(p.locator('[data-k="hilfe-suche"]')).to_be_visible()
            await bereit(p)
            leiste_pruefen(await p.evaluate(LEISTE_JS), wo, breite)
            await messen_kopf(wo)
    await p.evaluate("localStorage.setItem('publisher.leisteZu', '')")
    ohne_fehler("Bibliothek und Hilfe")
    schritt("Dieselbe Prüfung in Bibliothek und Hilfe (Funktionsleiste so hoch wie ihr Inhalt, nichts überdeckt oder herausragend, keine waagrechte Bildlaufleiste)")
    await k.close()


async def editor_handy_032(b, basis):
    """Editor auf Handy und Tablet (ab 0.3.2; eigene Browserkontexte mit Finger, Beispieldaten). Handy (390
    und 320 px): Das Blatt hat die volle Breite und fließt in Lesegröße; unten steht genau eine
    Werkzeugleiste (ab 1.0.0; bis dahin oben „+ Baustein“, unten die Formatierung), darunter die
    Statusleiste mit dem Speicherstand und dem Knopf der rechten Seitenleiste. Bausteine einfügen (Galerie
    im ganzen Bild, der neue Block hat den Fokus), der Griff des Blocks in der Leiste, Angaben als Schublade
    von rechts, Versionen unter „Mehr“, Vorschau als Umschalter. Mit Tastatur und mit dem Finger (jedes Ziel
    mindestens 44 px). Nachgestellte Bildschirmtastatur (Leiste direkt über ihr, Cursor im Blick). Tablet
    (768 und 1023 px): Blatt in Seitenbreite, die Leiste oben. Zoom 200 %, Hochkontrast, reduzierte
    Bewegung, vier Sprachen, keine waagrechte Bildlaufleiste."""
    k = await b.new_context(viewport={"width": 390, "height": 844}, device_scale_factor=2, has_touch=True, is_mobile=True, locale="de-DE")
    await k.add_init_script(TASTATUR_JS)
    p = await k.new_page()
    fehler = []
    p.on("pageerror", lambda e: fehler.append("Skriptfehler: " + str(e)))
    p.on("console", lambda m: fehler.append("Konsole: " + m.text) if m.type == "error" and "403" not in m.text and "404" not in m.text else None)

    def foto(name):
        return p.screenshot(path=fotopfad("editor-" + name + ".png"))

    def ohne_fehler(wo):
        assert not fehler, "%s: %s" % (wo, fehler[:3])

    async def ziele(wo, *sel):
        # Erst messen, wenn nichts mehr lädt: Ein drehendes Ladesymbol wird beim Drehen breiter.
        await expect(p.locator(".pb-laden")).to_have_count(0)
        await bereit(p)
        klein = await p.evaluate(ZIELE_JS, ", ".join(sel))
        assert not klein, (wo, "Ziele unter 44 px", klein[:6])
        # Auch innen keine waagrechte Bildlaufleiste (nur der Graph rollt gewollt).
        quer = await p.evaluate("""sel => [...document.querySelectorAll(sel)].flatMap(w => [w, ...w.querySelectorAll('*')]).filter(x => x.getClientRects().length && !x.closest('.qg-flaeche, .pb-werkzeuge') && /(auto|scroll)/.test(getComputedStyle(x).overflowX) && x.scrollWidth > x.clientWidth + 1)
          .map(x => { const r = x.getBoundingClientRect(); const zu = [...x.querySelectorAll('*')].filter(y => y.getBoundingClientRect().right > r.right + 1).slice(-3).map(y => String(y.className || y.tagName).slice(0, 30) + ' ' + Math.round(y.getBoundingClientRect().right)); return String(x.className).slice(0, 40) + ' ' + x.scrollWidth + '>' + x.clientWidth + ' ' + zu.join(' | '); })""", ", ".join(sel))
        assert not quer, (wo, "waagrecht", quer)

    async def box(sel):
        return await kasten(p.locator(sel).first)

    baustein = p.locator('[data-k="text-baustein"]')
    galerie = p.get_by_role("dialog", name="Einfügen")
    leiste = p.locator('[data-k="text-band"]')

    async def angaben(auf):
        """Die rechte Seitenleiste „Angaben“ öffnen oder schließen; auf dem Handy eine Schublade von rechts."""
        feld = p.locator('[data-k="text-angaben-feld"]')
        knopf = p.locator('[data-k="text-kontext-knopf"]')
        if (await knopf.get_attribute("aria-expanded") == "true") != auf:
            await knopf.tap()
        if auf:
            await expect(feld).to_be_visible()
        else:
            await expect(feld).to_have_count(0)

    await p.goto(adresse(basis) + "?neu")
    await expect(p.locator(".pb-krumen")).to_be_visible()

    for breite, hoehe in ((390, 844), (320, 640)):
        await p.set_viewport_size({"width": breite, "height": hoehe})
        await p.goto(adresse(basis, "schreibwerkstatt", "texte", "t-stadtklima"))
        await expect(leiste).to_be_visible()
        await bereit(p)

        # ------------------------------------------------ Blatt in voller Breite, in Lesegröße
        blatt = await box(".ta-blatt")
        assert blatt["x"] <= 0.5 and blatt["width"] >= breite - 1, (breite, "Blatt in voller Breite", blatt)
        assert await p.locator(".ta-blatt").evaluate("x => getComputedStyle(x).transform") == "none", "Blatt nicht verkleinert"
        assert await p.locator(".ta-blatt .ta-p").first.evaluate("x => getComputedStyle(x).fontSize") == "15px"
        await expect(p.locator(".ta-aside, .ta-mobil, .ta-werkzeuge")).to_have_count(0)
        # Ab 0.7.0 steht die Statusleiste des Editors auch auf dem Handy unten.
        await expect(p.locator(".ta-seite .pb-statusleiste")).to_be_visible()
        # Fließtext (ab Etappe 2d auf jeder Breite): ein Blatt ohne Seiten, Seitenzahl und Ansichtswahl.
        await expect(p.locator("[data-blatt]")).to_have_count(1)
        await expect(p.locator("[data-fluss], [data-papier], .ta-seitenzahl, .ta-seitenansicht")).to_have_count(0)
        await ohne_waagrecht(p, breite, "Editor %d px" % breite)
        # Eine Werkzeugleiste, unten über der Statusleiste. Sie bleibt gleich, ob ein Absatz den Fokus hat oder
        # nicht (nichts springt unter dem Finger), rollt nicht und führt zu jeder Funktion.
        await expect(p.get_by_role("toolbar")).to_have_count(1)
        lb = await kasten(leiste)
        sb = await kasten(p.locator(".ta-seite .pb-statusleiste"))
        assert abs(sb["y"] + sb["height"] - hoehe) <= 2 and abs(lb["y"] + lb["height"] - sb["y"]) <= 2, ("Leiste unten über der Statusleiste", lb, sb)
        ruhend = await leiste_messen(p, "Editor %d px" % breite)
        assert ruhend[-3:] == ["text-baustein", "text-griff", "text-band-mehr"], (breite, ruhend)
        await expect(p.locator('[data-k="text-griff"]')).to_be_disabled()
        await p.locator("[data-blatt] .ta-p").first.focus()
        gewaehlt = await leiste_pruefen_breite(p, "Editor %d px, im Absatz" % breite, handy=True)
        assert [x if not x.startswith("text-griff") else "text-griff" for x in gewaehlt] == ruhend and gewaehlt[-2].startswith("text-griff-"), (breite, ruhend, gewaehlt)
        await p.locator("[data-blatt] .ta-p").first.blur()
        # Ohne Seitenkopf und Werkzeugzeile: In der Statusleiste stehen der Speicherstand und ganz rechts der
        # Klappknopf der rechten Seitenleiste; Rückgängig und Vollbild sind in der Werkzeugleiste.
        await expect(p.locator(".ta-seite > .pb-werkzeuge, .ta-seite > .pb-seitenkopf, aside.pb-rleiste")).to_have_count(0)
        reihe = await p.locator(".ta-seite .pb-statusleiste button").evaluate_all("l => l.filter(x => x.getClientRects().length).map(x => x.dataset.k)")
        assert reihe == ["text-speichern", "text-kontext-knopf"], (breite, reihe)
        await expect(baustein).to_have_accessible_name("Einfügen")
        await foto("handy-%d-blatt" % breite)
        # Kopfzeile: im Editor der Titel des Texts, für Vorlesende dazu der Weg zurück (Alle Texte).
        await expect(p.locator(".pb-kopf-titel")).to_have_text("Stadtklima im Quartier")
        await krumen_sind(p, "Alle Texte", titel="Stadtklima im Quartier")
        await expect(p.locator('.pb-kopf-titelzeile [data-k="text-website-stand"]')).to_be_visible()
        # Die Krumen sind auf dem Handy nur für Vorlesende da (optisch verborgen, ohne Tab-Halt); gemessen
        # wird, was man sieht: Titelzeile mit dem Zeichen des Stands, Suche, „Veröffentlichen“.
        await ziele("Kopf und Leisten %d px" % breite, ".pb-kopf-titelzeile", ".ta-seite .pb-statusleiste", ".ta-leiste")
        for sel in ('[data-k="nav-menue"]', '[data-k="kopf-suche"]', '[data-k="veroeff-knopf"]'):
            kb = await kasten(p.locator(".pb-krumen " + sel))
            assert kb["width"] >= 43.5 and kb["height"] >= 43.5 and kb["x"] >= -0.5 and kb["x"] + kb["width"] <= breite + 0.5, (sel, kb)
        # Speichern bleibt auch am Handy direkt erreichbar (die Dateiausgabe entfällt ab 1.0.0).
        await expect(p.locator('[data-k="text-speichern"]')).to_have_accessible_name("Gespeichert")

        # Formatierung mit dem Finger: Überschrift über die Formatvorlage, Rückgängig.
        absatz = p.locator(".ta-blatt .ta-p", has_text="Untersuchungsgebiet")
        await absatz.tap()
        await expect(absatz).to_be_focused()
        await formatvorlage(p, "h2")
        await expect(p.locator(".ta-blatt .ta-h2", has_text="Untersuchungsgebiet")).to_have_count(1)
        await werkzeug(p, "text-band-rueck")
        await expect(p.locator(".ta-blatt .ta-h2", has_text="Untersuchungsgebiet")).to_have_count(0)
        ohne_fehler("Blatt %d px" % breite)
        schritt("Editor %d px: Blatt in voller Breite und Lesegröße, unten genau eine Werkzeugleiste (44-px-Ziele, rollt nicht, führt zu jeder Funktion, mit und ohne Fokus gleich), darunter die Statusleiste mit Speicherstand und dem Knopf der rechten Seitenleiste; Formatvorlage und Rückgängig mit dem Finger; Titel mit dem Zeichen des Stands im Kopf" % breite)

        # ------------------------------------------------ Bausteine mit dem Finger und mit der Tastatur
        tabellen = await p.locator(".ta-blatt .ta-tabelle").count()
        await baustein.tap()
        await expect(galerie).to_be_visible()
        await ruhig(galerie)
        # Auf dem Handy füllt die Galerie das Bild; fünf Gruppen (ab Etappe 2d vier, ab 1.0.0 dazu „Vorlagen“).
        bb = await kasten(galerie)
        assert bb["x"] >= -0.5 and bb["x"] + bb["width"] <= breite + 0.5 and bb["y"] + bb["height"] <= hoehe + 0.5, ("Galerie im Bild", bb)
        await expect(galerie.get_by_role("tab")).to_have_text(["Text", "Bilder", "Gestaltung", "Abschnitte der Website", "Vorlagen"])
        await galerie.locator('[data-k="text-palette-tab-text"]').tap()
        await ziele("Galerie %d px" % breite, ".abs-fenster")
        await foto("handy-%d-bausteine" % breite)
        await galerie.locator('[data-k="text-baustein-tabelle"]').tap()
        await expect(galerie).to_have_count(0)
        await expect(p.locator(".ta-blatt .ta-tabelle")).to_have_count(tabellen + 1)
        assert await p.evaluate("() => !!document.activeElement.closest('.ta-tabelle')"), "Fokus im neuen Block"
        # Der Griff des neuen Blocks steht in der Leiste (der Text hat auf dem Handy keinen Rand dafür).
        griff = leiste.locator('[data-k^="text-griff-"]').first
        await griff.tap()
        await expect(p.get_by_role("menu").get_by_role("menuitem", name="Löschen")).to_be_visible()
        await p.keyboard.press("Escape")
        await expect(griff).to_be_focused()
        await werkzeug(p, "text-band-rueck")
        await expect(p.locator(".ta-blatt .ta-tabelle")).to_have_count(tabellen)
        # Mit der Tastatur: Enter öffnet (Fokus auf der gewählten Gruppe), Pfeile wählen Gruppe und Karte, Esc schließt.
        await baustein.focus()
        await p.keyboard.press("Enter")
        await expect(galerie.locator('[data-k="text-palette-tab-text"]')).to_be_focused()
        await p.keyboard.press("Tab")
        await expect(galerie.locator(".abs-muster").first).to_be_focused()
        await p.keyboard.press("ArrowRight")
        await expect(galerie.locator(".abs-muster").nth(1)).to_be_focused()
        await p.keyboard.press("Escape")
        await expect(galerie).to_have_count(0)
        await expect(baustein).to_be_focused()
        ohne_fehler("Bausteine %d px" % breite)
        schritt("Einfügen %d px: „Einfügen“ öffnet die Galerie im Bild (fünf Gruppen, Ziele 44 px), Antippen fügt ein (Galerie zu, Fokus im Block), der Griff des Blocks steht in der Leiste; mit der Tastatur Enter, Pfeile, Esc mit Fokus zurück" % breite)

        # ------------------------------------------------ Seitenfeld „Angaben“ (ab Etappe 2d)
        await angaben(True)
        # Alle Karten sind anfangs zu und nennen in einer Zeile, was gilt.
        klappen = p.locator('[data-k="text-angaben-feld"] .ta-ang-klappe')
        if breite == 390:
            assert set(await klappen.evaluate_all("l => l.map(x => x.getAttribute('aria-expanded'))")) == {"false"}, "Karten anfangs zu"
            await expect(p.locator('[data-k="text-ang-ort-klappe"] .ta-ang-wert')).to_have_text("Beitrag im Blog")
        await angaben_oeffnen(p, "ort", "einordnung")
        chip = p.locator('[data-k="text-angaben-feld"] .ta-chip').first
        vorher = await chip.get_attribute("aria-pressed")
        await chip.tap()
        await expect(chip).not_to_have_attribute("aria-pressed", vorher)
        await chip.tap()
        await expect(chip).to_have_attribute("aria-pressed", vorher)
        await expect(p.locator('[data-k="ei-ort"]')).to_be_visible()
        spalte = p.locator('aside.pb-rleiste[data-ueber="handy"]')
        await expect(spalte).to_have_attribute("aria-modal", "true")
        sp = await kasten(spalte)
        assert abs(sp["x"] + sp["width"] - breite) <= 1 and sp["width"] <= breite * 0.88 + 1, ("Schublade von rechts", sp)
        await ziele("Angaben %d px" % breite, ".pb-rleiste")
        await ohne_waagrecht(p, breite, "Angaben %d px" % breite)
        await foto("handy-%d-angaben" % breite)
        await angaben(False)
        await expect(p.locator('[data-k="text-kontext-knopf"]')).to_be_focused()
        ohne_fehler("Angaben %d px" % breite)
        schritt("Rechte Seitenleiste %d px als Schublade von rechts (Karten zum Aufklappen mit ihrem Stand, Ort, Kategorien als Chips, Ziele 44 px), Schließen gibt den Fokus zurück" % breite)

        # ------------------------------------------------ Versionen, Vorschau, Status
        # Die Versionen stehen unter „Mehr“.
        await versionen_oeffnen(p)
        version = p.locator(".ta-version").nth(1)
        await version.get_by_role("button", name="Ansehen").tap()
        dlg = p.locator(".pb-modal")
        await expect(dlg).to_be_visible()
        await ruhig(p.locator(".pb-modal-schleier"))
        db = await kasten(dlg)
        assert db["x"] >= -0.5 and db["x"] + db["width"] <= breite + 0.5 and db["y"] + db["height"] <= hoehe + 0.5, ("Version", db)
        await ziele("Version %d px" % breite, ".pb-modal")
        await foto("handy-%d-dialog-version" % breite)
        # Esc führt zurück in das Fenster „Versionen“, ein zweites schließt es.
        await p.keyboard.press("Escape")
        await expect(p.locator(".text-version-lese")).to_have_count(0)
        await expect(p.locator('[data-k="text-versionen"]')).to_be_visible()
        await p.keyboard.press("Escape")
        await expect(dlg).to_have_count(0)
        # „Vorschau“ (ab 1.0.0 ein Umschalter im Editor; bis dahin der Weg zu Website › Vorschau): statt des
        # Blatts die Seite, die der Kern zeichnet (die Attrappe liefert eine Seite unter der Adresse).
        await werkzeug(p, "text-vorschau")
        await expect(p.locator('[data-k="text-vorschau"][aria-pressed="true"]')).to_be_visible()
        await expect(p.locator(".ta-blatt")).to_have_count(0)
        await expect(p.locator('[data-k="text-webvorschau-handy"]')).to_have_attribute("aria-pressed", "true")
        rahmen = p.locator("[data-vorschau-platz]")
        await expect(rahmen).to_have_attribute("data-vorschau-platz", re.compile(r"/_entwurf/beitraege/stadtklima-im-quartier/$"))
        await bereit(p)
        await ohne_waagrecht(p, breite, "Vorschau %d px" % breite)
        await foto("handy-%d-website-vorschau-text" % breite)
        await p.locator('[data-k="text-vorschau"]').tap()
        await expect(p.locator(".ta-blatt")).to_be_visible()
        await expect(p).to_have_url(adresse(basis, "schreibwerkstatt", "texte", "t-stadtklima"))
        # Ab 1.0.0 steht der Stand als Zeichen hinter dem Titel; der ganze Verlauf kommt aus dem Fenster
        # „Versionen“ (bis dahin aus dem Symbol im Seitenfeld).
        await expect(p.locator('.pb-kopf-titelzeile [data-k="text-website-stand"]')).to_have_accessible_name(re.compile("Website"))
        await versionen_oeffnen(p)
        await p.locator('[data-k="text-herkunft-verlauf"]').tap()
        verlauf = p.get_by_role("dialog", name=re.compile("^Verlauf"))
        await expect(verlauf).to_be_visible()
        await ruhig(p.locator(".pb-modal-schleier"))
        vb = await kasten(verlauf)
        assert vb["x"] >= -0.5 and vb["x"] + vb["width"] <= breite + 0.5, ("Verlauf", vb)
        await ziele("Verlauf %d px" % breite, ".pb-modal")
        await foto("handy-%d-dialog-status" % breite)
        await p.keyboard.press("Escape")
        await expect(verlauf).to_have_count(0)
        await expect(p.locator('[data-k="text-band-mehr"]')).to_be_focused()
        ohne_fehler("Versionen %d px" % breite)
        schritt("Versionen (Fenster aus „Mehr“), „Vorschau“ als Umschalter mit dem Gerät Handy, Verlauf (Dialog) %d px: in voller Breite, Ziele 44 px" % breite)

        # ------------------------------------------------ Bildschirmtastatur (nachgestellt)
        await p.goto(adresse(basis, "schreibwerkstatt", "texte", "t-stadtklima"))
        tast = 330 if hoehe > 700 else 260
        absatz = p.locator(".ta-blatt .ta-p").nth(5)
        await absatz.tap()
        await p.evaluate("px => __tastatur(px)", tast)
        await expect(p.locator("html")).to_have_attribute("data-tastatur", "1")
        await bereit(p)
        sichtbar = hoehe - tast
        app = await box(".pb-app")
        assert app["y"] + app["height"] <= sichtbar + 0.5, ("App über der Tastatur", app, sichtbar)
        lb = await kasten(leiste)
        assert sichtbar - 1 <= lb["y"] + lb["height"] <= sichtbar + 0.5, ("Leiste direkt über der Tastatur", lb, sichtbar)
        await expect(p.locator(".pb-krumen")).to_be_hidden()
        await p.keyboard.type(" Unterwegs ergänzt.")
        await expect(absatz).to_contain_text("Unterwegs ergänzt.")
        cur = await p.evaluate("() => { const r = getSelection().getRangeAt(0).getBoundingClientRect(); return [r.top, r.bottom]; }")
        # Oben begrenzt nichts mehr: Die Kopfzeile weicht der Tastatur, einen Seitenkopf hat der Editor ab
        # 1.0.0 nicht (bis dahin mit den Bausteinen, davor eine Werkzeugzeile).
        await expect(p.locator(".ta-seite > .pb-seitenkopf")).to_have_count(0)
        oben = 0
        assert cur[0] >= oben - 0.5 and cur[1] <= lb["y"] + 0.5, ("Cursor im Blick", cur, oben, lb)
        await foto("handy-%d-tastatur" % breite)
        await p.evaluate("__tastatur(0)")
        await expect(p.locator("html")).not_to_have_attribute("data-tastatur", "1")
        await expect(p.locator(".pb-krumen")).to_be_visible()
        ohne_fehler("Bildschirmtastatur %d px" % breite)
        schritt("Bildschirmtastatur %d px (nachgestellt über visualViewport): App im sichtbaren Ausschnitt, Werkzeugleiste direkt über der Tastatur, Kopfzeile weicht, Cursor zwischen den Leisten" % breite)

    # ------------------------------------------------ Hochkontrast, reduzierte Bewegung, Zoom 200 %
    await p.goto(adresse(basis, "schreibwerkstatt", "texte", "t-stadtklima"))
    # Die Galerie ist ein Fenster wie jedes andere; mit reduzierter Bewegung blendet nichts ein, im
    # Hochkontrast hat sie einen Rand.
    await p.emulate_media(reduced_motion="reduce", forced_colors="active")
    await baustein.tap()
    await expect(galerie).to_be_visible()
    assert await galerie.evaluate("x => getComputedStyle(x).animationName") == "none", "reduzierte Bewegung"
    assert await galerie.evaluate("x => getComputedStyle(x).borderTopStyle") == "solid", "Hochkontrast: Rand"
    await foto("handy-390-hochkontrast")
    await p.keyboard.press("Escape")
    await p.emulate_media(reduced_motion="no-preference", forced_colors="none")
    await p.set_viewport_size({"width": 720, "height": 450})
    await p.goto(adresse(basis, "schreibwerkstatt", "texte", "t-stadtklima"))
    await expect(baustein).to_be_visible()
    fl, bl = await box(".ta-flaeche"), await box(".ta-blatt-rahmen")
    assert bl["width"] >= fl["width"] - 60, ("Zoom 200 %: Blatt füllt die Breite", fl, bl)
    await ohne_waagrecht(p, 720, "Editor Zoom 200 %")
    await leiste_pruefen_breite(p, "Zoom 200 %")
    await baustein.click()
    await ruhig(galerie)
    eb = await kasten(galerie)
    assert eb["y"] >= 0 and eb["y"] + eb["height"] <= 450.5, ("Zoom 200 %: Galerie", eb)
    await foto("zoom200")
    await p.keyboard.press("Escape")
    ohne_fehler("Hochkontrast, Bewegung, Zoom")
    schritt("Galerie mit reduzierter Bewegung ohne Einblenden, im Hochkontrast mit Rand; Zoom 200 % ohne waagrechte Bildlaufleiste, die Werkzeugleiste mit jeder Funktion")

    # ------------------------------------------------ Vier Sprachen
    # Der Knopf heißt wie das Fenster; der Knopf der rechten Seitenleiste steht rechts in der Statusleiste.
    for sprache, flaeche, uebersicht in (("en", "Insert", "Expand right sidebar"), ("fr", "Insérer", "Développer la barre latérale droite"),
                                         ("es", "Insertar", "Expandir barra lateral derecha"), ("de", "Einfügen", "Rechte Seitenleiste ausklappen")):
        await p.evaluate("l => P.setze({ sprache: l })", sprache)
        await p.set_viewport_size({"width": 390, "height": 844})
        await expect(baustein).to_have_accessible_name(flaeche)
        await expect(p.locator('[data-k="text-kontext-knopf"]')).to_have_attribute("aria-label", uebersicht)
        await baustein.tap()
        await expect(p.get_by_role("dialog", name=flaeche, exact=True)).to_be_visible()
        assert not await p.evaluate("() => /\\b(textMobil|textSeite|band|wl|ang|abs|gal)\\.[a-z]/.test(document.body.innerText)"), sprache
        await p.keyboard.press("Escape")
    ohne_fehler("Sprachen")
    schritt("Knopf und Galerie „Einfügen“ und der Knopf der rechten Seitenleiste auf Englisch, Französisch, Spanisch und Deutsch")
    await k.close()

    # ------------------------------------------------ Tablet: Seitenbreite, Teile im Baum über dem Inhalt
    k = await b.new_context(viewport={"width": 768, "height": 1024}, device_scale_factor=1, has_touch=True, locale="de-DE")
    p = await k.new_page()
    p.on("pageerror", lambda e: fehler.append("Skriptfehler: " + str(e)))
    p.on("console", lambda m: fehler.append("Konsole: " + m.text) if m.type == "error" else None)
    await p.goto(adresse(basis) + "?neu")
    await expect(p.locator(".pb-krumen")).to_be_visible()
    for breite, hoehe in ((768, 1024), (1023, 768)):
        await p.set_viewport_size({"width": breite, "height": hoehe})
        await p.goto(adresse(basis, "schreibwerkstatt", "texte", "t-stadtklima"))
        await expect(p.locator('[data-k="text-baustein"]')).to_be_visible()
        await bereit(p)
        await expect(p.locator(".ta-aside, .ta-mobil")).to_have_count(0)
        await expect(p.locator(".ta-seite .pb-statusleiste")).to_be_visible()
        # Fließtext (ab Etappe 2d): Die Spalte füllt die Breite bis zur Blattbreite (794 px), ohne Zoom.
        fl, bl = await kasten(p.locator(".ta-flaeche")), await kasten(p.locator(".ta-blatt-rahmen"))
        assert min(794, fl["width"] - 60) - 1 <= bl["width"] <= 795, ("Fließtext füllt die Breite", fl, bl)
        await expect(p.locator("[data-zoomwert]")).to_have_count(0)
        # Druckansicht: das Blatt in Seitenbreite.
        await p.locator('[data-k="text-ansicht-einzeln"]').click()
        await expect(p.locator("[data-zoomwert]")).to_have_attribute("aria-label", re.compile("Seitenbreite einpassen"))
        zoom = int((await p.locator("[data-zoomwert]").text_content()).split()[0])
        assert zoom >= 75, ("Tablet: Blatt in Seitenbreite", breite, zoom)
        await p.locator('[data-k="text-ansicht-fliessend"]').click()
        await expect(p.locator("[data-zoomwert]")).to_have_count(0)
        # Ab 1.0.0 die eine Werkzeugleiste über dem Blatt (davor schwebte die Formatierung an der Markierung).
        await expect(p.locator(".ta-seite > .pb-werkzeuge, .ta-seite > .pb-seitenkopf")).to_have_count(0)
        lb = await kasten(p.locator('[data-k="text-band"]'))
        assert lb["y"] + lb["height"] <= fl["y"] + 0.5, ("Tablet: Leiste über dem Blatt", lb, fl)
        await expect(p.get_by_role("toolbar")).to_have_count(1)
        await leiste_pruefen_breite(p, "Tablet %d px" % breite)
        await ohne_waagrecht(p, breite, "Tablet %d px" % breite)
        await ziele("Tablet-Leisten %d px" % breite, ".pb-rleiste", ".ta-seite .pb-statusleiste", ".ta-leiste")
        await p.screenshot(path=fotopfad("editor-tablet-%d.png" % breite))
        # Ab Etappe 2d legt sich die rechte Seitenleiste (das Seitenfeld „Angaben“) auf dem Tablet über das Blatt.
        await p.locator('[data-k="text-kontext-knopf"]').click()
        feld = p.locator('[data-k="text-angaben-feld"]')
        await expect(feld).to_be_visible()
        await p.screenshot(path=fotopfad("editor-tablet-%d-angaben.png" % breite))
        await p.keyboard.press("Escape")
        await expect(feld).to_have_count(0)
        await expect(p.locator('[data-k="text-kontext-knopf"]')).to_be_focused()
    ohne_fehler("Tablet")
    schritt("Tablet (768 und 1023 px): Fließtext in voller Breite, das Drucklayout in Seitenbreite (mindestens 75 %), die Werkzeugleiste über dem Blatt mit jeder Funktion, Ziele 44 px; die Seitenleiste geöffnet über dem Blatt, Esc schließt sie")

    # ------------------------------------------------ Desktop
    for breite in (1024, 1440):
        await p.set_viewport_size({"width": breite, "height": 900})
        await p.goto(adresse(basis, "schreibwerkstatt", "texte", "t-stadtklima"))
        await expect(p.locator('[data-k="text-band"] [data-k="text-baustein"]')).to_be_visible()
        await expect(p.locator(".ta-seite > .pb-werkzeuge, .ta-seite > .pb-seitenkopf")).to_have_count(0)
        await expect(p.locator(".ta-aside, .ta-mobil")).to_have_count(0)
        # Beim ersten Öffnen sind beide Seitenleisten zu, bei jeder Breite (gemerkt wird erst ein Klick).
        await expect(p.locator("aside.pb-rleiste")).to_have_attribute("data-zu", "1")
        await expect(p.locator('nav.pb-nav[data-zu="1"]')).to_be_visible()
        lb, fl = await kasten(p.locator('[data-k="text-band"]')), await kasten(p.locator(".ta-flaeche"))
        assert lb["y"] + lb["height"] <= fl["y"] + 0.5, ("Desktop: Leiste über dem Blatt", lb, fl)
        # Ab 1.0.0 zeigen die Krumen im Editor nur den Weg zurück; dahinter steht der Titel.
        await krumen_sind(p, "Alle Texte", titel="Stadtklima im Quartier")
        await expect(p.locator('[data-k="text-speichern"]')).to_have_accessible_name("Gespeichert")
        # Der Editor hält Version 48 (bis 0.29 über P.textInfo, das mit dem Gastzugang entfiel): Das Fenster
        # „Versionen“ (ab Etappe 2d; bis dahin ein eigener Teil) vergleicht mit dem geladenen Text und
        # markiert genau Version 48 als aktuelle Version.
        await versionen_oeffnen(p)
        aktuell = p.locator('[data-k="text-versionen"] tr[data-aktuell="1"]')
        await expect(aktuell).to_have_count(1)
        await expect(aktuell).to_have_attribute("data-k", "text-version-48")
        await expect(aktuell).to_contain_text("aktuelle Version")
        await p.keyboard.press("Escape")
        await expect(p.locator('[data-k="text-band-mehr"]')).to_be_focused()
        # Alte Wege der Teile führen in den Editor.
        await p.goto(adresse(basis, "schreibwerkstatt", "texte", "t-stadtklima", "einordnung"))
        await expect(p).to_have_url(adresse(basis, "schreibwerkstatt", "texte", "t-stadtklima"))
        await krumen_sind(p, "Alle Texte", titel="Stadtklima im Quartier")
    ohne_fehler("Desktop")
    schritt("Desktop (1024 und 1440 px): die Werkzeugleiste über dem Blatt, beide Seitenleisten anfangs zu; Krume „Alle Texte“ und dahinter der Titel, Versionen als Fenster aus „Mehr“, alte Wege der Teile führen in den Editor, Speicherstand in der Statusleiste")
    await k.close()


async def einordnung_und_medienfilter(b, basis):
    """Ab 0.1.7: Kategorien direkt in der Textübersicht (Auswahlfenster am Feld,
    Suche, Mehrfachauswahl, Tastatur, sofort gespeichert, Fehler und Konflikt ohne vorgetäuschtes
    Speichern, Kacheln, Platzhalter, 390 px) und der Medientypfilter der Bibliothek (im Server, alle
    Bereiche, Liste und Raster, Suche, null Treffer, Sitzung). Das Fenster „Quelle hinzufügen“ des
    Editors entfällt ab 1.0.0 mit den Quellen. Eigener Browserkontext mit den Beispieldaten."""
    k = await b.new_context(viewport={"width": 1440, "height": 900}, device_scale_factor=1, locale="de-DE")
    p = await k.new_page()
    fehler = []
    p.on("pageerror", lambda e: fehler.append("Skriptfehler: " + str(e)))
    p.on("console", lambda m: fehler.append("Konsole: " + m.text) if m.type == "error" else None)

    def foto(name, **o):
        return p.screenshot(path=fotopfad(name + ".png"), **o)

    def ohne_fehler(wo):
        assert not fehler, "%s: %s" % (wo, fehler[:3])

    async def stadtklima():
        return text_von(await zustand(p), "Stadtklima im Quartier")

    # Jeder Befehl an die Attrappe wird mitgeschrieben (Name und Argumente), damit der Test sieht,
    # was die Oberfläche wirklich schickt. Die Hülle setzt das Laden nach jedem Neuladen neu.
    mitschrift = """() => { const A = window.__PUBLISHER_ATTRAPPE__; if (A.__mit) return; A.__mit = true; window.__aufrufe = [];
        const alt = A.befehl; A.befehl = function (n, a) { if (typeof a !== 'function') window.__aufrufe.push([n, JSON.parse(JSON.stringify(a || {}))]); return alt.apply(this, arguments); }; }"""

    await p.goto(adresse(basis) + "?neu")
    await expect(p.locator(".pb-nav")).to_be_visible()
    await p.goto(adresse(basis, "schreibwerkstatt", "texte"))
    await p.evaluate(mitschrift)
    # Ab 0.25.0 fünf Spalten (Titel, Kategorie, Status, Wörter, Zuletzt bearbeitet).
    liste = p.locator('[data-k="tx-tabelle"]')
    await expect(liste.locator("thead [data-spalte]")).to_have_text(["Titel", "Kategorie", "Status", "Wörter", "Zuletzt bearbeitet"])
    zeile = liste.locator(".tx-zeile", has_text="Stadtklima im Quartier")
    kat = zeile.locator('[data-k="tx-ein-kategorien-t-stadtklima"]')
    fenster = p.get_by_role("dialog", name="Kategorien von „Stadtklima im Quartier“")
    suche = p.locator('[data-k="tx-ein-suche"]')
    await expect(kat).to_have_text("Fachtext")
    await expect(kat).to_have_attribute("aria-haspopup", "dialog")
    await expect(kat).to_have_attribute("aria-expanded", "false")

    # ------------------------------------------------ Öffnen per Klick (nicht beim Überfahren), Fokus im Suchfeld
    await kat.hover()
    await p.wait_for_timeout(300)
    await expect(fenster).to_have_count(0)
    await kat.click()
    await expect(fenster).to_be_visible()
    await expect(suche).to_be_focused()
    await expect(kat).to_have_attribute("aria-expanded", "true")
    await expect(fenster.get_by_role("checkbox", name="Fachtext")).to_have_attribute("aria-checked", "true")
    await expect(fenster.get_by_role("checkbox", name="Essay")).to_have_attribute("aria-checked", "false")
    await expect(fenster).to_contain_text("1 zugeordnet")
    # Am Feld: das Fenster steht direkt darüber oder darunter und ganz im Fenster des Browsers.
    f, a = await kasten(fenster), await kasten(kat)
    assert f["x"] >= 0 and f["y"] >= 0 and f["x"] + f["width"] <= 1440 and f["y"] + f["height"] <= 900, (f, a)
    assert abs(f["y"] - (a["y"] + a["height"])) < 12 or abs(f["y"] + f["height"] - a["y"]) < 12, (f, a)
    await bereit(p)
    await foto("einordnung-popover-offen")

    # ------------------------------------------------ Tastatur: Pfeile wählen, Leertaste schaltet, sofort gespeichert
    vorher = (await stadtklima())["revision"]
    await p.keyboard.press("ArrowDown")
    await expect(fenster.get_by_role("checkbox", name="Antrag")).to_be_focused()
    await p.keyboard.press("ArrowDown")
    await expect(fenster.get_by_role("checkbox", name="Essay")).to_be_focused()
    await p.keyboard.press("Space")
    await expect(fenster.get_by_role("checkbox", name="Essay")).to_have_attribute("aria-checked", "true")
    await expect(fenster.get_by_role("status")).to_have_text("Gespeichert.")
    await expect(kat.locator(".pb-begriffslabel")).to_have_text(["Fachtext", "Essay"])
    await warte_auf(p, "a[0] === JSON.stringify(z.texte.find(t => t.id === 't-stadtklima').kategorien)", json.dumps(["k-fach", "k-essay"], separators=(",", ":")))
    t = await stadtklima()
    assert t["revision"] == vorher + 1 and "tags" not in t, t
    gesendet = [x for x in await p.evaluate("window.__aufrufe") if x[0] == "text_speichern"]
    assert gesendet == [["text_speichern", {"id": "t-stadtklima", "revision": vorher, "kategorien": ["k-fach", "k-essay"]}]], gesendet
    # Enter auf einem Eintrag schaltet ebenso; Pfeil hoch vom ersten führt ins Suchfeld zurück.
    await p.keyboard.press("Enter")
    await expect(fenster.get_by_role("checkbox", name="Essay")).to_have_attribute("aria-checked", "false")
    await expect(kat).to_have_text("Fachtext")
    await p.keyboard.press("Home")
    await p.keyboard.press("ArrowUp")
    await expect(suche).to_be_focused()

    # ------------------------------------------------ Suche filtert während der Eingabe; Enter schaltet den ersten Treffer
    await p.keyboard.type("lehr")
    await expect(fenster.get_by_role("checkbox")).to_have_count(1)
    await expect(fenster.get_by_role("checkbox", name="Lehre")).to_be_visible()
    await bereit(p)
    await foto("einordnung-popover-suche")
    await p.keyboard.press("Enter")
    await expect(fenster.get_by_role("checkbox", name="Lehre")).to_have_attribute("aria-checked", "true")
    await expect(kat.locator(".pb-begriffslabel")).to_have_text(["Fachtext", "Lehre"])
    await suche.fill("xyz")
    await expect(fenster).to_contain_text("Nichts passt zu „xyz“.")
    await suche.fill("")
    await expect(fenster.get_by_role("checkbox")).to_have_count(5)
    # Weitertippen auf einem Eintrag landet im Suchfeld.
    await fenster.get_by_role("checkbox", name="Antrag").focus()
    await p.keyboard.type("ess")
    await expect(suche).to_have_value("ess")
    await expect(fenster.get_by_role("checkbox")).to_have_count(1)
    # Esc schließt und gibt den Fokus an das Feld zurück.
    await p.keyboard.press("Escape")
    await expect(fenster).to_have_count(0)
    await expect(kat).to_be_focused()
    # Mehrere Klicks bleiben offen, ein Klick daneben schließt; der Fokus geht ans Feld.
    await kat.click()
    await fenster.get_by_role("checkbox", name="Lehre").click()
    await fenster.get_by_role("checkbox", name="Antrag").click()
    await expect(fenster).to_be_visible()
    await expect(fenster.get_by_role("status")).to_have_text("Gespeichert.")
    await expect(kat.locator(".pb-begriffslabel")).to_have_text(["Fachtext", "Antrag"])
    await warte_auf(p, "a[0] === JSON.stringify(z.texte.find(t => t.id === 't-stadtklima').kategorien)", json.dumps(["k-fach", "k-antrag"], separators=(",", ":")))
    await p.mouse.click(1300, 860)
    await expect(fenster).to_have_count(0)
    await expect(kat).to_be_focused()
    ohne_fehler("Einordnung: Auswahlfenster")
    schritt("Einordnung in der Übersicht: Auswahlfenster am Feld per Klick, Suche, Mehrfachauswahl, Tastatur (Pfeile, Leertaste, Enter, Esc mit Fokus zurück), sofort mit text_speichern {id, revision, kategorien} gespeichert")

    # ------------------------------------------------ Eine zweite Zeile (die Kategorie als Feld, „Fertig“) und Kategorie ohne Ersatztext
    nl = liste.locator(".tx-zeile", has_text="Newsletter November")
    nkat = nl.locator('[data-k="tx-ein-kategorien-t-newsletter"]')
    await expect(nkat).to_have_text("Newsletter")
    # Ab Etappe 7 gibt es keine Schlagworte mehr; ab 1.0.0 auch keine Kacheln.
    await expect(p.locator('.tx-kachel, .tx-tags, [data-k^="tx-ein-tags-"], [data-k="tx-kacheln"]')).to_have_count(0)
    await nkat.click()
    nfenster = p.get_by_role("dialog", name="Kategorien von „Newsletter November“")
    await expect(nfenster).to_be_visible()
    await expect(suche).to_be_focused()
    await expect(suche).to_have_attribute("placeholder", "Kategorien durchsuchen")
    await nfenster.get_by_role("checkbox", name="Essay").click()
    await expect(nfenster.get_by_role("status")).to_have_text("Gespeichert.")
    await expect(nkat.locator(".pb-begriffslabel")).to_have_text(["Newsletter", "Essay"])
    await nfenster.get_by_role("button", name="Fertig").click()
    await expect(nfenster).to_have_count(0)
    await expect(nkat).to_be_focused()
    sem = liste.locator(".tx-zeile", has_text="Seminar Stadtökologie")
    skat = sem.locator('[data-k="tx-ein-kategorien-t-seminar"]')
    await skat.click()
    await p.get_by_role("dialog", name="Kategorien von „Seminar Stadtökologie“").get_by_role("checkbox", name="Lehre").click()
    # Ab 0.25.0 (E11) steht ohne Kategorie „Ohne Kategorie“; der zugängliche Name sagt „keine“.
    await expect(skat).to_have_text("Ohne Kategorie")
    await expect(skat).to_have_attribute("aria-label", "Kategorien von „Seminar Stadtökologie“ bearbeiten: keine")
    await p.keyboard.press("Escape")
    await skat.click()
    await expect(p.get_by_role("dialog", name="Kategorien von „Seminar Stadtökologie“")).to_be_visible()
    await p.get_by_role("dialog", name="Kategorien von „Seminar Stadtökologie“").get_by_role("checkbox", name="Lehre").click()
    await expect(skat).to_have_text("Lehre")
    await p.keyboard.press("Escape")
    ohne_fehler("Einordnung: Kacheln")
    schritt("Einordnung: die Kategorie in der Kachel als Feld (keine Schlagworte), Kategorie leer als „Ohne Kategorie“, „Fertig“ schließt mit Fokus zurück")

    # ------------------------------------------------ Fehler: nichts vorgetäuscht, die Zeile zeigt den gespeicherten Stand
    stoerung = """(an) => { const A = window.__PUBLISHER_ATTRAPPE__; if (!A.__echt) A.__echt = A.befehl;
        A.befehl = an ? function (n, a) { if (n === 'text_speichern') return A.warte(400).then(() => { throw A.fehler('netz', 'Der Server ist gerade nicht erreichbar.', null, 0); }); return A.__echt.apply(this, arguments); } : A.__echt; }"""
    vorher = await stadtklima()
    await p.evaluate(stoerung, True)
    await kat.click()
    await fenster.get_by_role("checkbox", name="Newsletter").click()
    await expect(fenster.get_by_role("alert")).to_have_text("Änderung konnte nicht gespeichert werden. Bitte erneut versuchen.")
    await expect(fenster.get_by_role("checkbox", name="Newsletter")).to_have_attribute("aria-checked", "false")
    await expect(kat.locator(".pb-begriffslabel")).to_have_text(["Fachtext", "Antrag"])
    nachher = await stadtklima()
    assert (nachher["kategorien"], nachher["revision"]) == (vorher["kategorien"], vorher["revision"]), nachher
    await bereit(p)
    await foto("einordnung-popover-fehler")
    # Geschlossen: dieselbe Aussage als Hinweis.
    await fenster.get_by_role("checkbox", name="Essay").click()
    await p.keyboard.press("Escape")
    await expect(p.locator(".pb-toast")).to_contain_text("„Stadtklima im Quartier“: Änderung konnte nicht gespeichert werden. Bitte erneut versuchen.")
    await expect(kat.locator(".pb-begriffslabel")).to_have_text(["Fachtext", "Antrag"])
    await p.evaluate(stoerung, False)
    # Nach dem Fehler klappt es beim nächsten Versuch.
    await kat.click()
    await fenster.get_by_role("checkbox", name="Antrag").click()
    await expect(kat).to_have_text("Fachtext")
    await p.keyboard.press("Escape")

    # ------------------------------------------------ Konflikt: ein anderer Tab speichert dazwischen; nichts wird überschrieben
    rev = (await stadtklima())["revision"]
    neu = await p.evaluate("(r) => Verbindung.befehl('text_speichern', {id: 't-stadtklima', revision: r, kategorien: ['k-fach', 'k-antrag']}).then(x => x.revision)", rev)
    assert neu == rev + 1, neu
    await kat.click()
    await fenster.get_by_role("checkbox", name="Essay").click()
    await expect(fenster.get_by_role("alert")).to_contain_text("Der Text wurde inzwischen an anderer Stelle geändert.")
    await expect(fenster.get_by_role("checkbox", name="Essay")).to_have_attribute("aria-checked", "false")
    t = await stadtklima()
    assert (t["kategorien"], t["revision"]) == (["k-fach", "k-antrag"], neu), t
    # Mit dem neu gelesenen Stand geht es weiter (erst wenn die Oberfläche ihn hat, sonst
    # schickte sie noch einmal die alte Revision).
    await bereit(p)
    await fenster.get_by_role("checkbox", name="Essay").click()
    await expect(fenster.get_by_role("status")).to_have_text("Gespeichert.")
    await warte_auf(p, "z.texte.find(t => t.id === 't-stadtklima').revision === a[0]", neu + 1)
    await p.keyboard.press("Escape")
    ohne_fehler("Einordnung: Fehler und Konflikt")
    schritt("Einordnung: Speicherfehler mit Meldung (im Fenster und als Hinweis), Zeile bleibt beim gespeicherten Stand; Konflikt liest neu und überschreibt nichts")

    # ------------------------------------------------ Auswahl bleibt stehen, schmal
    # Nach dem Konflikt zeigt die Zeile den neu gelesenen Stand (die Kategorie des anderen).
    await expect(p.locator('[data-k="tx-ein-kategorien-t-stadtklima"]').locator(".pb-begriffslabel")).to_have_text(["Fachtext", "Antrag", "Essay"])
    # Ein Text, der nicht mehr zur Auswahl passt, bleibt stehen, solange sein Fenster offen ist.
    # Die Auswahl steht ab 1.0.0 im Chip „Kategorie ▾“ neben dem Titel (bis dahin „Filter“ in der Kontextspalte).
    await p.locator('[data-k="tx-kategorie"]').click()
    await p.get_by_role("menu", name="Kategorien").get_by_role("menuitemcheckbox", name=re.compile("^Lehre")).click()
    await p.keyboard.press("Escape")
    await expect(p.get_by_role("menu")).to_have_count(0)
    await expect(liste.locator(".tx-zeile")).to_have_count(2)
    await skat.click()
    await p.get_by_role("dialog", name="Kategorien von „Seminar Stadtökologie“").get_by_role("checkbox", name="Lehre").click()
    await expect(skat).to_have_text("Ohne Kategorie")
    await expect(sem).to_be_visible()
    await p.keyboard.press("Escape")
    await expect(sem).to_have_count(0)
    await p.locator('[data-k="tx-kategorie"]').click()
    await p.get_by_role("menu", name="Kategorien").get_by_role("menuitem", name="Alle Kategorien").click()
    await expect(p.locator('[data-k="tx-kategorie"]')).to_have_text("Kategorie")
    await expect(p.locator('[data-k="texte-kontext-knopf"], .tx-filter')).to_have_count(0)
    await p.set_viewport_size({"width": 390, "height": 844})
    await kat.click()
    await expect(fenster).to_be_visible()
    f = await kasten(fenster)
    assert f["x"] >= 0 and f["x"] + f["width"] <= 390, f
    await foto("einordnung-popover-390")
    await p.keyboard.press("Escape")
    await p.set_viewport_size({"width": 1440, "height": 900})
    ohne_fehler("Einordnung: Kacheln, schmal")
    schritt("Einordnung: Kacheln mit dem neu gelesenen Stand, offener Text bleibt im Filter stehen, 390 px")

    # ------------------------------------------------ Bibliothek: Medientypfilter
    # Ab 0.8.0 öffnet „Filter“ eine Kontextspalte mit den Medientypen (Symbol und Zahl je Typ) statt
    # einer Auswahl in der Werkzeugleiste. Die eigene Suche der Bibliothek entfiel mit 0.8.0 (die
    # globale Suche findet Dateiinhalte), ebenso die Zähler im Baum; die Wurzel zeigt Ordner.
    await p.goto(adresse(basis, "bibliothek"))
    await p.evaluate(mitschrift)
    register = p.locator("nav.pb-nav")
    spalte = p.locator('[data-k="bib-filter-spalte"]')

    def typ(name):
        return spalte.locator(".pb-check", has=p.locator(".bib-filter-name", has_text=re.compile("^%s$" % name)))

    async def filter_oeffnen():
        """Die Spalte merkt sich, ob sie offen ist; erst wenn der Knopf steht, gilt sein Zustand."""
        knopf = p.locator('[data-k="bib-kontext-knopf"]')
        await expect(knopf).to_be_visible()
        if await knopf.get_attribute("aria-pressed") != "true":
            await knopf.click()
        await expect(spalte).to_be_visible()

    await filter_oeffnen()
    await expect(typ("Alle Medien")).to_have_attribute("aria-checked", "true")
    # Die Zahlen kommen mit der Liste der Dateien; erst wenn alle stehen, wird gelesen (die Spalte zeichnet sie
    # vorher mit 0).
    erwartet = {"Alle Medien": "12", "Bilder": "4", "PDFs": "2", "Audio": "1", "Video": "1", "Weitere Dokumente": "3", "Sonstige Dateien": "1"}
    for n, z in erwartet.items():
        await expect(typ(n).locator(".pb-check-zahl")).to_have_text(z)
    zahlen = {n: await typ(n).locator(".pb-check-zahl").inner_text() for n in erwartet}
    assert zahlen == erwartet, zahlen
    await expect(p.locator(".bib-ordner")).to_have_count(4)
    await typ("Bilder").click()
    await expect(typ("Bilder")).to_have_attribute("aria-checked", "true")
    aufrufe = await p.evaluate("window.__aufrufe")
    # Gelöschte Dateien stehen im Papierkorb der Schreibwerkstatt; die Bibliothek fragt nur nach den übrigen.
    # Ab 1.0.0 fragt sie seitenweise (höchstens 5000 auf einmal, „Weitere laden“).
    assert ["bibliothek_liste", {"papierkorb": False, "anzahl": 5000, "typgruppe": "bild"}] in aufrufe, aufrufe
    assert not [a for a in aufrufe if a[0] == "bibliothek_liste" and a[1].get("papierkorb")], aufrufe
    # Mit Filter nur Ordner mit Treffern; die Zahlen der Typen bleiben die aller Dateien.
    await expect(p.locator(".bib-ordner")).to_have_count(2)
    await expect(p.locator(".bib-ordner", has_text="Fotos")).to_contain_text("3 Dateien")
    await expect(p.locator(".bib-zeile")).to_have_count(0)
    await expect(typ("Alle Medien").locator(".pb-check-zahl")).to_have_text("12")
    await foto("bibliothek-filter-liste")
    await p.locator('[data-k="bib-raster"]').click()
    await expect(p.locator(".bib-kachel, .bib-ordner")).to_have_count(2)
    await filter_oeffnen()
    await expect(typ("Bilder")).to_have_attribute("aria-checked", "true")
    await foto("bibliothek-filter-raster")
    await p.locator('[data-k="bib-liste"]').click()
    # Bleibt beim Wechsel von Ordner und Ansicht.
    await p.locator(".bib-ordner-link", has_text="Fotos").click()
    await expect(p.locator(".bib-zeile")).to_have_count(3)
    await filter_oeffnen()
    await expect(typ("Bilder")).to_have_attribute("aria-checked", "true")
    # Null Treffer: „Filter zurücksetzen“ im leeren Zustand (Video im Ordner Fotos).
    await typ("Video").click()
    leer = p.locator(".mtf-leer")
    await expect(leer).to_contain_text("Keine Medien gefunden, die den Filtern entsprechen.")
    await foto("bibliothek-filter-null")
    await leer.get_by_role("button", name="Filter zurücksetzen").click()
    await filter_oeffnen()
    await expect(typ("Alle Medien")).to_have_attribute("aria-checked", "true")
    await expect(p.locator(".bib-zeile")).to_have_count(3)
    # Oben nur der Ordner mit dem Video.
    await register.locator('[data-k="nav-bibliothek"]').click()
    await filter_oeffnen()
    await typ("Video").click()
    await expect(p.locator(".bib-ordner")).to_have_count(1)
    await expect(p.locator(".bib-ordner")).to_contain_text("Messkampagne")
    await p.locator(".bib-ordner-link", has_text="Messkampagne").click()
    await expect(p.locator(".bib-zeile")).to_have_count(1)
    await expect(p.locator(".bib-zeile")).to_contain_text("Messfahrt_Zeitraffer.mp4")
    # In der Sitzung: über andere Seiten und Neuladen hinweg; „Alle Medien“ setzt zurück.
    await register.locator('[data-k="nav-bibliothek"]').click()
    await filter_oeffnen()
    await typ("PDFs").click()
    await p.goto(adresse(basis, "schreibwerkstatt", "texte"))
    await p.goto(adresse(basis, "bibliothek"))
    await expect(p.locator(".bib-ordner")).to_have_count(1)
    await expect(p.locator(".bib-ordner")).to_contain_text("Literatur")
    await p.reload()
    await filter_oeffnen()
    await expect(typ("PDFs")).to_have_attribute("aria-checked", "true")
    await typ("Alle Medien").click()
    await expect(typ("Alle Medien")).to_have_attribute("aria-checked", "true")
    await expect(p.locator(".bib-ordner")).to_have_count(4)
    assert await p.evaluate("sessionStorage.getItem('publisher.medientyp.bibliothek')") is None
    # Unbekannte Gruppen lehnt die Attrappe ab wie der Server.
    assert await p.evaluate("() => Verbindung.befehl('bibliothek_liste', {typgruppe: 'exe'}).then(() => 'ok', f => f.code)") == "ungueltig"
    ohne_fehler("Bibliothek: Medientypfilter")
    schritt("Bibliothek: Medientypfilter in der Kontextspalte (typgruppe im Server, Zahl je Typ), Liste und Raster, Ordner, null Treffer mit „Filter zurücksetzen“, bleibt in der Sitzung")
    await k.close()


# Website › Übersicht (ab 0.25.0; bis 0.24.0 Heute › Website, seiten/website_uebersicht.js). Ab 1.0.0 ist
# sie die Startseite (/admin/); Heute entfällt.
WEBSITE_UEBERSICHT_JS = """() => {
  const r = el => { if (!el) return null; const b = el.getBoundingClientRect(); return { l: b.left, t: b.top, r: b.right, b: b.bottom, w: b.width, h: b.height }; };
  const h1 = document.querySelector('.pb-seitentitel');
  return { titel: h1 ? h1.textContent : null, stand: r(document.querySelector('[data-k="wu-stand"]')), doc: document.documentElement.scrollWidth, vw: innerWidth };
}"""


async def website_uebersicht_050(b, basis):
    """Website › Übersicht (bis 0.24.0 Heute › Website; ab 0.25.0 nach E12, ausführlich in website.py
    website_uebersicht_0250; ab 1.0.0 die Startseite /admin/): „Veröffentlichen · n“ oben rechts (ab
    Etappe 1 auf jeder Seite) öffnet das Fenster mit den Änderungen seit der letzten Veröffentlichung,
    „Zur Website“ im neuen Tab, veröffentlichen; 1024, 820 und 390 px ohne waagrechtes Scrollen."""
    k = await b.new_context(viewport={"width": 1440, "height": 900}, device_scale_factor=1, locale="de-DE")
    p = await k.new_page()
    fehler = []
    p.on("pageerror", lambda e: fehler.append("Skriptfehler: " + str(e)))
    p.on("console", lambda m: fehler.append("Konsole: " + m.text) if m.type == "error" else None)

    def foto(name, seite=None):
        return (seite or p).screenshot(path=fotopfad("website-uebersicht-050-" + name + ".png"))

    def ohne_fehler(wo):
        assert not fehler, "%s: %s" % (wo, fehler[:3])

    nav = p.locator("nav.pb-nav")
    await p.goto(adresse(basis) + "?neu")
    await expect(nav).to_be_visible()
    # Die Startseite (/admin/) ist die Übersicht (ab 1.0.0 eigene Wurzel; bis 0.29 Heute).
    await krumen_sind(p, titel="Übersicht")
    await expect(p.locator('[data-k="wu-stand"]')).to_be_visible()

    # ------------------------------------------------ Website › Übersicht: „Veröffentlichen · n“
    await p.evaluate("() => window.__PUBLISHER_ATTRAPPE__.testAendern(z => { const t = z.texte.find(x => x.ort === 'seite'); t.titel = t.titel + ' (neu)'; t.revision += 1; })")
    await p.goto(adresse(basis, "website"))
    knopf = p.locator('[data-k="veroeff-knopf"]')
    await expect(knopf).to_be_visible()
    await krumen_sind(p, titel="Übersicht")
    # Die Seitenleiste hat ab 1.0.0 keine Zähler; die Zahl der Änderungen steht am Knopf.
    await expect(knopf).to_have_text(re.compile(r"Veröffentlichen\s*·\s*\d+$"))
    await expect(nav.locator('[data-k="nav-website"] .pb-zaehler, [data-k="nav-uebersicht"] .pb-zaehler')).to_have_count(0)
    # Unter „Zu tun“ steht die wartende Änderung mit „Veröffentlichen“; „Schreiben“ bietet „Neuer Text“.
    await expect(p.locator('[data-k="wu-tun-aenderungen"]')).to_be_visible()
    await expect(p.locator('[data-k="wu-schreiben"] [data-k="wu-neuer-text"]')).to_be_visible()
    zw = p.locator('[data-k="wu-zur-website"]')
    assert await zw.get_attribute("href") == "/" and await zw.get_attribute("target") == "_blank"
    await foto("1440")
    # Der Knopf öffnet das Fenster mit den Änderungen; dort geht es mit einem Klick.
    await knopf.click()
    await expect(p.locator('[data-k="vf"]')).to_contain_text("(neu)")
    await p.locator('[data-k="web-veroeffentlichen"]').click()
    await expect(p.get_by_text(re.compile("^Veröffentlicht[.,] "))).to_be_visible()
    await p.goto(adresse(basis, "website"))
    await expect(p.locator('[data-k="wu-stand"]')).to_contain_text("Alles ist veröffentlicht.")
    await expect(knopf).to_have_text("Veröffentlichen")
    ohne_fehler("Website")
    schritt("Übersicht (bis 0.24.0 Heute › Website): „Veröffentlichen · n“ oben rechts öffnet das Fenster mit den Änderungen seit der letzten Veröffentlichung, „Website ansehen“ im neuen Tab; dort mit einem Klick veröffentlicht")
    await k.close()

    # ------------------------------------------------ 1024, 820 und 390 px
    for breite, hoehe in ((1024, 768), (820, 1180), (390, 844)):
        kb = await b.new_context(viewport={"width": breite, "height": hoehe}, device_scale_factor=1, has_touch=breite < 600, is_mobile=breite < 600, locale="de-DE")
        q = await kb.new_page()
        q.on("pageerror", lambda x: fehler.append("Skriptfehler: " + str(x)))
        await q.goto(adresse(basis) + "?neu")
        await q.goto(adresse(basis, "website"))
        await expect(q.locator(".pb-seitenkopf h1")).to_be_visible()
        await expect(q.locator('[data-k="wu-stand"]')).to_be_visible()
        await bereit(q)
        await ohne_waagrecht(q, breite, "Website › Übersicht %d px" % breite)
        m = await q.evaluate(WEBSITE_UEBERSICHT_JS)
        assert m["titel"] == "Übersicht" and m["stand"], m
        if breite < 600:
            schlecht = await q.evaluate(TEXTKONTRAST_JS)
            assert not schlecht, ("Kontrast", schlecht[:5])
        await foto("%d" % breite, q)
        await kb.close()
    ohne_fehler("Breiten")
    schritt("Website › Übersicht bei 1024, 820 und 390 px ohne waagrechtes Scrollen, auf dem Handy Kontrast ≥ 4,5 : 1")


# Die Knöpfe der Werkzeugleiste bei 1440 px, von links nach rechts (docs/OBERFLAECHE.md › Ein Text).
LEISTE_1440 = ["text-band-" + x for x in ("rueck", "vor", "vorlage", "fett", "kursiv", "link", "liste", "nummeriert", "absatz", "neu-abbildung", "neu-tabelle")] + [
    "text-baustein", "text-gestalten", "text-vorschau", "text-band-export", "text-band-mehr"]


async def angaben_karten_und_gliederung(p, basis, spalte, knopf):
    """Ab 1.0.0: Jede Angabe ist ein Abschnitt (Symbol, Name, Pfeil), anfangs zu; ein Klick klappt ihn auf und
    zu, sein Wert steht immer in der Zeile darunter, der Browser merkt sich den Zustand. Die Gliederung hat
    einen Schalter „Auf der Website zeigen“ (aus als Vorgabe), an „Über dem Text“ oder „Links neben dem
    Text“; die Sprungliste im Editor bleibt. Einstellungen › Du legt fest, bei welchen Arten von Texten der
    Schalter erscheint. Zuletzt gilt wieder die Vorgabe."""
    teile = spalte.locator("section.ta-ang-teil")
    await expect(teile).to_have_count(7)
    for i in range(7):
        await expect(teile.nth(i).locator(":scope > h3 > button.ta-ang-klappe")).to_have_attribute("aria-expanded", "false")
    # Zu nennt jede Karte in einer Zeile, was gilt.
    werte = await teile.evaluate_all("l => l.map(x => [x.querySelector('.ta-ang-name > span').textContent, (x.querySelector('.ta-ang-wert') || {}).textContent || ''])")
    assert werte == [["Veröffentlichung", "Beitrag im Blog"], ["Kurzbeschreibung", "Nächtliche Wärmeinseln in der Innenstadt"], ["Titelbild", "Keins"], ["Kategorien", "Fachtext"],
                     ["Passwort", "Nicht verschlüsselt"], ["Weitere Angaben", "Keine"], ["Gliederung", "4 Überschriften"]], werte
    await angaben_oeffnen(p)
    # Seitenleisten-Standard (S1, S6 in docs/OBERFLAECHE.md): keine Karten in der Leiste; ein Abschnitt ist
    # flach wie ein Bereich links, sein Inhalt hängt an der Führungslinie unter dem Symbol.
    stil = await spalte.evaluate("""s => { const c = s.querySelector('.ta-ang-teil'), a = getComputedStyle(c), r = c.querySelector('.ta-ang-rumpf');
        return [a.backgroundColor, a.borderTopStyle, a.boxShadow, r ? getComputedStyle(r).borderLeftStyle : null, r ? getComputedStyle(r).borderLeftWidth : null]; }""")
    assert stil[:3] == ["rgba(0, 0, 0, 0)", "none", "none"] and stil[3:] == ["solid", "1px"], ("Abschnitte", stil)
    kurz = p.locator('[data-k="text-ang-kurz-klappe"]')
    await kurz.click()
    await expect(kurz).to_have_attribute("aria-expanded", "false")
    await expect(kurz).to_be_focused()
    await expect(p.locator('[data-k="text-ang-kurz"]')).to_have_attribute("data-zu", "1")
    await expect(p.locator('[data-k="text-beschreibung"]')).to_have_count(0)
    await p.reload()
    await expect(kurz).to_have_attribute("aria-expanded", "false")
    await kurz.click()
    await expect(p.locator('[data-k="text-beschreibung"]')).to_be_visible()
    await expect(p.locator('[data-k="text-ang-kurz"]')).not_to_have_attribute("data-zu", "1")

    gl = p.locator('[data-k="text-ang-gliederung"]')
    schalter, wert = gl.locator('[data-k="text-gliederung-schalter"]'), gl.locator(".ta-ang-klappe .ta-ang-wert")
    await expect(schalter).to_have_attribute("role", "switch")
    await expect(schalter).to_have_attribute("aria-checked", "false")
    await expect(schalter).to_have_accessible_name("Auf der Website zeigen")
    await expect(wert).to_have_text("4 Überschriften")
    await expect(gl.locator(".ta-glied-wahl")).to_have_count(0)
    await expect(gl.locator('[data-k="text-gliederung"]')).to_be_attached()
    await schalter.click()
    await expect(schalter).to_have_attribute("aria-checked", "true")
    await expect(gl.locator('[data-k="text-gliederung-oben"]')).to_be_checked()
    await expect(wert).to_have_text("Auf der Website: Über dem Text")
    await warte_auf(p, "z.texte.find(t => t.id === 't-stadtklima').gliederung === 'oben'")
    await gl.locator('[data-k="text-gliederung-links"]').check()
    await expect(wert).to_have_text("Auf der Website: Links neben dem Text")
    await warte_auf(p, "z.texte.find(t => t.id === 't-stadtklima').gliederung === 'links'")
    # Zugeklappt nennt die Karte dieselbe Wahl.
    gk = p.locator('[data-k="text-ang-gliederung-klappe"]')
    await gk.click()
    await expect(schalter).to_have_count(0)
    await expect(gk.locator(".ta-ang-wert")).to_have_text("Auf der Website: Links neben dem Text")
    await gk.click()
    await expect(schalter).to_be_visible()
    await p.screenshot(path=fotopfad("schreiben-manuskript-1440-gliederung.png"))
    await schalter.click()
    await expect(schalter).to_have_attribute("aria-checked", "false")
    await expect(wert).to_have_text("4 Überschriften")
    await warte_auf(p, "z.texte.find(t => t.id === 't-stadtklima').gliederung === null")

    # Einstellungen: ohne Blogbeiträge erscheint der Schalter bei diesem Beitrag nicht mehr.
    await p.goto(adresse(basis, "einstellungen"))
    # „Gliederung auf der Website“ steht ab 1.0.0 unter „Erweitert“ (Du und Publisher), eingeklappt.
    erweitert = p.locator('[data-k="pe-erweitert-du"]')
    await expect(erweitert).to_have_attribute("aria-expanded", "false")
    await erweitert.click()
    await expect(erweitert).to_have_attribute("aria-expanded", "true")
    beitrag = p.locator('[data-k="pe-gliederung-beitrag"] [role="checkbox"]')
    await expect(beitrag).to_have_attribute("aria-checked", "true")
    for x in ("hier", "seite"):
        await expect(p.locator('[data-k="pe-gliederung-%s"] [role="checkbox"]' % x)).to_have_attribute("aria-checked", "true")
    await beitrag.click()
    await expect(beitrag).to_have_attribute("aria-checked", "false")
    await p.goto(adresse(basis, "schreibwerkstatt", "texte", "t-stadtklima"))
    await expect(knopf).to_have_attribute("aria-expanded", "true")
    await expect(gl.locator('[data-k="text-gliederung-schalter"]')).to_have_count(0)
    await expect(wert).to_have_text("4 Überschriften")
    await expect(gl.locator('[data-k="text-gliederung"]')).to_be_attached()
    await p.goto(adresse(basis, "einstellungen"))
    # „Erweitert“ ist nach jedem Betreten der Einstellungen wieder zu.
    await expect(erweitert).to_have_attribute("aria-expanded", "false")
    await erweitert.click()
    await beitrag.click()
    await expect(beitrag).to_have_attribute("aria-checked", "true")
    await p.goto(adresse(basis, "schreibwerkstatt", "texte", "t-stadtklima"))
    await expect(gl.locator('[data-k="text-gliederung-schalter"]')).to_have_attribute("aria-checked", "false")


# Messung des Editors nach der Bildvorlage „Text › Manuskript“ (ab 0.5.0, Paket S). Ab 1.0.0 ohne Seitenkopf:
# Titel und Stand stehen in den Krumen, die Werkzeuge in der rechten Seitenleiste (`ort` nennt, wo ein Knopf steht).
EDITOR_050_JS = """() => {
  const k = el => { if (!el) return null; const r = el.getBoundingClientRect(); return { l: r.left, t: r.top, r: r.right, b: r.bottom, w: r.width, h: r.height }; };
  const q = s => document.querySelector(s);
  const sicht = el => !!el && el.getClientRects().length > 0 && getComputedStyle(el).visibility !== 'hidden';
  const seite = q('.ta-seite'), kopf = seite.querySelector(':scope > .pb-seitenkopf'), wz = seite.querySelector(':scope > .pb-werkzeuge'), st = seite.querySelector('.pb-statusleiste');
  const rl = q('aside.pb-rleiste'), nav = q('nav.pb-nav'), h1 = seite.querySelector('h1');
  const ort = e => e.closest('[data-k="text-band"]') ? 'leiste' : e.closest('.pb-rleiste-kopf') ? 'rkopf' : e.closest('.pb-rleiste-liste') ? 'rliste' : e.closest('.pb-rleiste-fuss') ? 'rfuss' : e.closest('.pb-rleiste-status') ? 'rstatus'
    : e.closest('.pb-krumen') ? 'krumen' : e.closest('.pb-status-links') ? 'status-links' : e.closest('.pb-status-rechts') ? 'status-rechts' : e.closest('.pb-seitenkopf') ? 'seitenkopf' : '?';
  const kopfK = {};
  // Ab 1.0.0 ohne Freigeben, Aufgabe und Dateiausgabe, ohne Werkzeuge in der rechten Seitenleiste; sie stehen hier, damit der Ablauf ihr Fehlen prüft.
  ['text-bereiche', 'text-teilen', 'af-aus-text', 'text-website-stand', 'text-baustein', 'text-rueckgaengig', 'text-wiederholen', 'text-verlauf', 'text-vorschau', 'text-vollbild', 'text-speichern', 'text-ausgabe', 'text-mehr', 'text-kontext-knopf'].forEach(x => {
    const e = [...document.querySelectorAll('[data-k="' + x + '"]')].find(sicht);
    kopfK[x] = e ? Object.assign({ text: e.textContent.trim().replace(/\\s+/g, ' '), name: e.getAttribute('aria-label') || '', ort: ort(e) }, k(e)) : null;
  });
  const blatt = q('.ta-blatt'), rahmen = q('.ta-blatt-rahmen'), fl = q('.ta-flaeche'), titel = q('.ta-blatt .ta-titel');
  const liste = q('.pb-rleiste-liste');
  return {
    vw: innerWidth, doc: document.documentElement.scrollWidth,
    krumen: k(q('.pb-krumen')), kopf: k(kopf), wz: k(wz), status: k(st), main: k(q('main.pb-main')),
    h1: { text: h1 ? h1.textContent.trim() : '', breit: h1 ? h1.getBoundingClientRect().width : 0 },
    kopfK, rleiste: k(rl), rleisteZu: !!rl && rl.hasAttribute('data-zu'), rkopf: k(q('.pb-rleiste-kopf')), rfuss: k(q('.pb-rleiste-fuss')),
    ersterEintrag: liste ? (([...liste.querySelectorAll('button, a[href], input, select, textarea')].find(sicht) || {}).dataset || {}).k || '' : '',
    schiene: rl && rl.hasAttribute('data-zu') ? [...rl.querySelectorAll('button')].filter(sicht).map(e => Object.assign({ k: e.dataset.k }, k(e))) : [],
    nav: k(nav), navKopf: k(q('.pb-nav-kopf')), flaecheR: rl ? getComputedStyle(rl).backgroundColor : '', flaecheL: nav ? getComputedStyle(nav).backgroundColor : '',
    leiste: k(q('[data-k="text-band"]')), blatt: k(blatt), rahmen: k(rahmen), flaeche: k(fl), blattSchrift: titel ? getComputedStyle(titel).fontFamily : '', uiSchrift: getComputedStyle(q('.pb-krumen')).fontFamily,
    statusErster: st ? ((st.querySelector('.pb-status-links button') || {}).dataset || {}).k || '' : '',
    statusLinks: st ? st.querySelector('.pb-status-links').innerText.trim() : '', statusRechts: st ? st.querySelector('.pb-status-rechts').innerText.trim() : '',
    seiteVon: k(q('[data-seitenstand]')), zoom: k(q('.ta-zoomgruppe')), datum: k(q('.pb-status-datum')),
    ebene: !!q('[data-k="text-werkzeuge"]'), kontext: k(q('aside.pb-kontextspalte'))
  };
}"""


async def schreiben_050(b, basis, geraete=None):
    """Schreiben ab 0.5.0 (Paket S; eigene Browserkontexte, Beispieldaten): der Editor bei 1440 px (Krumen
    Schreibwerkstatt / Alle Texte / Titel mit dem Stand dahinter, ab 1.0.0 ohne Seitenkopf, über dem Blatt
    die eine Werkzeugleiste, beide Seitenleisten anfangs zu, die rechte als Spiegelbild der linken mit den
    Angaben; Blatt in der Serifenschrift, Statusleiste mit Wörtern, Ansicht, Zoom und Speicherstand);
    Versionen als Fenster; Texte mit Ansichten, Suche, Filter; Einordnung als eine Seite; Tablet 820 px und
    Handy (iPhone 13: Leiste unten, Speicherstand in der Statusleiste); Fotos aller Seiten bei 1440, 1024,
    820 und 390 px und das Foto zum Vergleich mit der Vorlage. Ab 1.0.0 ohne Sprachwahl, „+ Fassung“,
    Freigeben, Dateiausgabe, Quellen, Schreibprüfung, KI-Kennzeichnung und externe Prüfung."""
    fehler = []

    def beobachten(seite):
        seite.on("pageerror", lambda e: fehler.append("Skriptfehler: " + str(e)))
        seite.on("console", lambda m: fehler.append("Konsole: " + m.text) if m.type == "error" else None)

    def ohne_fehler(wo):
        assert not fehler, "%s: %s" % (wo, fehler[:3])

    def foto(seite, name):
        return seite.screenshot(path=fotopfad("schreiben-" + name + ".png"))

    def eine_zeile(teile, wo, toleranz=4):
        mitten = [(x["t"] + x["b"]) / 2 for x in teile]
        assert max(mitten) - min(mitten) <= toleranz, (wo, "nicht in einer Zeile", teile)

    k = await b.new_context(viewport={"width": 1440, "height": 900}, device_scale_factor=1, locale="de-DE")
    p = await k.new_page()
    beobachten(p)
    nav = p.locator("nav.pb-nav")
    krumen = p.get_by_role("navigation", name="Brotkrumen")
    e = lambda kennung: nav.locator('[data-k="nav-%s"]' % kennung)
    await p.goto(adresse(basis) + "?neu")
    await expect(nav).to_be_visible()

    # ------------------------------------------------ Editor nach der Vorlage (1440 px)
    await p.goto(adresse(basis, "schreibwerkstatt", "texte", "t-stadtklima"))
    await expect(p.locator(".ta-blatt")).to_be_visible()
    # Ab 1.0.0 ist „Alle Texte“ die einzige Krume, der Weg zurück; dahinter nennt die Kopfzeile den Titel,
    # denn auf dem Blatt rollt er davon. In der Leiste ist „Schreibwerkstatt“ aktiv.
    await krumen_sind(p, "Alle Texte", titel="Stadtklima im Quartier")
    await expect(krumen.locator("a.pb-krume")).to_have_attribute("href", "/admin/schreibwerkstatt/texte")
    oben = p.locator(".pb-krumen .pb-kopf-titel")
    await expect(oben).to_have_text("Stadtklima im Quartier")
    # Ruhiger Start (ab 1.0.0): Im Editor ist auch die Navigation zu; ihr Eintrag trägt die Auswahl.
    await expect(nav).to_have_attribute("data-zu", "1")
    await expect(e("schreibwerkstatt")).to_have_attribute("aria-current", "page")
    await expect(nav.locator("[aria-current]")).to_have_count(1)
    await expect(nav.locator('[data-k*="t-stadtklima"]')).to_have_count(0)
    # Ab Etappe 2d hat ein Text eine Seite: keine Bereichswahl mehr.
    await expect(p.locator('[data-k="text-bereiche"]')).to_have_count(0)
    await expect(p.locator(".ta-seite .pb-statusleiste")).to_be_visible()
    await expect(p.locator('[data-k="text-speichern"]')).to_have_text("Gespeichert")
    m = await p.evaluate(EDITOR_050_JS)
    wo = "Editor 1440 px"
    # Rahmen nach ENTWURF §1: Kopfzeile 48; ab 1.0.0 ohne Seitenkopf und Werkzeugleiste (bis dahin der Kopf
    # mit Titel und Werkzeugen). Die Statusleiste des Editors ist ab 1.0.0 48 px hoch (wie der Fuß der Seitenleisten).
    assert abs(m["krumen"]["h"] - 48) <= 1 and m["kopf"] is None and m["wz"] is None and abs(m["status"]["h"] - 48) <= 1, (wo, m["krumen"], m["kopf"], m["wz"], m["status"])
    assert abs(m["status"]["b"] - m["main"]["b"]) <= 1 and m["doc"] <= m["vw"] + 1, (wo, m["status"], m["doc"])
    # Der Titel steht in der Kopfzeile; als Überschrift der Seite bleibt er für Vorlesende (unsichtbar).
    kk = m["kopfK"]
    assert m["h1"]["text"] == "Stadtklima im Quartier" and m["h1"]["breit"] <= 2, (wo, m["h1"])
    weg = ["text-bereiche", "text-teilen", "af-aus-text", "text-ausgabe", "text-mehr"]
    assert all(kk[x] is None for x in weg), (wo, "entfallen", {x: kk[x] for x in weg})
    # Dahinter der Stand auf der Website als Zeichen (ab 1.0.0 statt eines Etiketts neben dem Titel): grün,
    # weil der Text veröffentlicht ist; sein Name sagt den Stand.
    st = kk["text-website-stand"]
    letzte = await kasten(oben)
    assert st and st["ort"] == "krumen" and st["name"] == "Auf Website veröffentlicht" and 0 <= st["l"] - (letzte["x"] + letzte["width"]) <= 16, (wo, "Stand hinter dem Titel", letzte, st)
    await expect(p.locator('[data-k="text-website-stand"]')).to_have_attribute("data-wert", "online")
    await expect(p.locator('[data-k="text-website-stand"]')).to_have_css("color", "rgb(31, 138, 91)")
    # Ruhiger Start (ab 1.0.0): beide Seitenleisten zu, je eine Schiene von 56 px (S2 in docs/OBERFLAECHE.md),
    # dieselbe Fläche, gleich hoch, das Blatt dazwischen in der Mitte des Fensters.
    rl = m["rleiste"]
    assert rl and m["rleisteZu"] and abs(rl["w"] - 56) <= 1 and abs(m["nav"]["w"] - 56) <= 1 and abs(rl["r"] - m["vw"]) <= 1 and m["main"]["r"] <= rl["l"] + 0.5, (wo, "beide Leisten zu", rl, m["nav"], m["main"])
    assert m["flaecheR"] == m["flaecheL"] and abs(rl["t"] - m["nav"]["t"]) <= 0.5 and abs(rl["b"] - m["nav"]["b"]) <= 0.5, (wo, "Spiegelbild", rl, m["nav"])
    assert [x["k"] for x in m["schiene"]] == ["text-kontext-knopf"], (wo, "in der Schiene nur der Klappknopf", m["schiene"])
    # Eine Werkzeugleiste über dem Blatt; sie rollt nicht und führt zu jeder Funktion.
    assert m["leiste"] and m["leiste"]["b"] <= m["flaeche"]["t"] + 0.5 and m["leiste"]["h"] <= 56, (wo, "Leiste über dem Blatt", m["leiste"], m["flaeche"])
    weg = ["text-rueckgaengig", "text-wiederholen", "text-verlauf"]
    assert all(kk[x] is None for x in weg), (wo, "jedes Werkzeug nur in der Leiste", {x: kk[x] for x in weg})
    await expect(p.locator('[data-k="text-band-vorlage"]')).to_be_disabled()
    assert await leiste_messen(p, wo) == LEISTE_1440, (wo, "Knöpfe ohne Schreibmarke")
    assert await leiste_pruefen_breite(p, wo) == LEISTE_1440, (wo, "Knöpfe")
    assert kk["text-baustein"]["ort"] == "leiste" and kk["text-baustein"]["text"] == "Einfügen", (wo, kk["text-baustein"])
    assert kk["text-vorschau"]["ort"] == "leiste" and kk["text-vorschau"]["text"] == "Vorschau", (wo, kk["text-vorschau"])
    # Der Speicherstand steht rechts in der Statusleiste, Vollbild unter „Mehr“.
    assert kk["text-speichern"]["ort"] == "status-rechts" and kk["text-speichern"]["text"] == "Gespeichert" and kk["text-vollbild"] is None, (wo, kk["text-speichern"], kk["text-vollbild"])
    # Blatt: Titel in der Serifenschrift (nur im Blatt), mittig in der Fläche; der Rahmen ohne Serifen.
    assert "Serif" in m["blattSchrift"] and "Serif" not in m["uiSchrift"], (wo, m["blattSchrift"], m["uiSchrift"])
    links, rechts = m["rahmen"]["l"] - m["flaeche"]["l"], m["flaeche"]["r"] - m["rahmen"]["r"]
    assert links >= 16 and abs(links - rechts) <= 18, (wo, "Blatt mittig", m["rahmen"], m["flaeche"])
    # Ab Etappe 2d (V9) fließt der Text: eine Spalte in Blattbreite ohne Seiten und Zoom. Statusleiste links
    # die Wörter, rechts die Ansicht (Weblayout, Drucklayout; die Doppelseite gibt es ab 1.0.0 nicht mehr);
    # ab 0.8.1 ohne Tagesdatum.
    assert min(794, m["flaeche"]["w"] - 60) - 1 <= m["rahmen"]["w"] <= 795 and m["seiteVon"] is None and m["zoom"] is None and m["datum"] is None, (wo, m["rahmen"], m["seiteVon"], m["zoom"], m["datum"])
    assert re.fullmatch(r"\d+ Wörter", m["statusLinks"]) and not re.search(r"\d+ %|\d{2}\.\d{2}\.\d{4}", m["statusLinks"] + m["statusRechts"]), (wo, m["statusLinks"], m["statusRechts"])
    await expect(p.locator('[data-k="text-ansicht-fliessend"]')).to_have_attribute("aria-pressed", "true")
    await expect(p.locator('[data-k="text-ansicht-doppelt"]')).to_have_count(0)
    await expect(p.locator("[data-fluss], [data-papier]")).to_have_count(0)
    # Druckansicht auf Wunsch: das A4-Blatt eingepasst und mittig, links Seite x von y, rechts Zoom.
    await p.locator('[data-k="text-ansicht-einzeln"]').click()
    await p.wait_for_function("() => { const r = document.querySelector('.ta-blatt-rahmen'), f = document.querySelector('.ta-flaeche');"
                              " return r && !r.hasAttribute('data-fliessend') && document.querySelector('.ta-zoomgruppe') && r.getBoundingClientRect().width <= f.getBoundingClientRect().width; }")
    d = await p.evaluate(EDITOR_050_JS)
    links, rechts = d["rahmen"]["l"] - d["flaeche"]["l"], d["flaeche"]["r"] - d["rahmen"]["r"]
    assert links >= 16 and abs(links - rechts) <= 18, (wo, "Druckansicht: Blatt mittig", d["rahmen"], d["flaeche"])
    assert re.search(r"Seite 1 von \d+", d["statusLinks"]), (wo, d["statusLinks"])
    assert re.search(r"\d+ %", d["statusRechts"]), (wo, d["statusRechts"])
    assert d["seiteVon"]["r"] < d["zoom"]["l"], (wo, d["seiteVon"], d["zoom"])
    await foto(p, "manuskript-1440-druckansicht")
    # Das Drucklayout ist ein Fluss auf dem Papier (kein zweiter Baum zum Messen).
    await expect(p.locator("[data-papier] > [data-fluss]")).to_have_count(1)
    await expect(p.locator("[data-messung], .ta-messung")).to_have_count(0)
    await p.locator('[data-k="text-ansicht-fliessend"]').click()
    await expect(p.locator("[data-fluss], .ta-zoomgruppe")).to_have_count(0)
    assert not m["ebene"], (wo, "Werkzeug-Ebene gibt es ab 0.5.0 nicht mehr")
    await p.mouse.move(5, 895)
    await foto(p, "manuskript-1440")
    # Die Leiste zeigt, was für die Schreibmarke gilt, und nimmt den Fokus nicht aus dem Text. Es gibt sie nur
    # einmal: An der Markierung schwebt nichts.
    band = p.locator('[data-k="text-band"]')
    absatz = p.locator("[data-blatt] .ta-p").first
    await absatz.dblclick()
    markiert = await p.evaluate("() => getSelection().toString()")
    assert markiert.strip(), (wo, "Markierung")
    await expect(p.get_by_role("toolbar")).to_have_count(1)
    await expect(band.locator('[data-k="text-band-vorlage"]')).to_be_enabled()
    await expect(band.locator('[data-k="text-band-vorlage"]')).to_have_accessible_name("Formatvorlage: Standard")
    fett = band.locator('[data-k="text-band-fett"]')
    await expect(fett).to_have_attribute("aria-pressed", "false")
    await fett.click()
    await expect(fett).to_have_attribute("aria-pressed", "true")
    await expect(absatz.locator("strong, b, .ta-fett").first).to_have_text(markiert.strip())
    assert await p.evaluate("() => getSelection().toString()") == markiert, (wo, "Markierung bleibt nach Fett")
    await werkzeug(p, "text-band-rueck")
    await expect(fett).to_have_attribute("aria-pressed", "false")
    await absatz.dblclick()
    await foto(p, "manuskript-1440-formatleiste")
    # Mit der Tastatur ein Halt: Alt+F10 führt hinein, Pfeile, Pos1 und Ende darin, Esc zurück zur Markierung.
    await p.keyboard.press("Alt+F10")
    im_band = "() => { const e = document.activeElement; return e.closest('[data-k=\"text-band\"]') ? e.dataset.k : ''; }"
    await warte_bis(lambda: p.evaluate("() => !!document.activeElement.closest('[data-k=\"text-band\"]')"), True)
    await p.keyboard.press("Home")
    folge = [await p.evaluate(im_band)]
    for _ in range(20):
        await p.keyboard.press("ArrowRight")
        x = await p.evaluate(im_band)
        if x == folge[0]:
            break
        folge.append(x)
    aus = await band.locator("button:disabled").evaluate_all("l => l.map(x => x.dataset.k)")
    assert folge == [x for x in LEISTE_1440 if x not in aus], (wo, "Pfeiltasten", folge, aus)
    await p.keyboard.press("End")
    assert await p.evaluate(im_band) == "text-band-mehr", (wo, "Ende")
    await p.keyboard.press("Escape")
    await expect(absatz).to_be_focused()
    assert await p.evaluate("() => getSelection().toString().trim().length > 0"), (wo, "Markierung nach Esc")
    await absatz.blur()
    # Die rechte Seitenleiste „Angaben“ (ab 1.0.0 das Spiegelbild der linken Leiste). Ihr Klappknopf steht
    # oben außen und sagt, was er tut.
    knopf = p.locator('[data-k="text-kontext-knopf"]')
    spalte = p.locator("aside.pb-rleiste")
    await expect(spalte).to_have_attribute("aria-label", "Angaben")
    await expect(knopf).to_have_attribute("aria-expanded", "false")
    await expect(knopf).to_have_accessible_name("Rechte Seitenleiste ausklappen")
    await knopf.click()
    await expect(knopf).to_have_attribute("aria-expanded", "true")
    await expect(knopf).to_have_accessible_name("Rechte Seitenleiste einklappen")
    await expect(knopf).to_be_focused()
    await expect(spalte.locator('.pb-rleiste-kopf [data-k="text-kontext-knopf"]')).to_have_count(1)
    await expect(p.locator("aside.pb-kontextspalte")).to_have_count(0)
    await bereit(p)
    mo = await p.evaluate(EDITOR_050_JS)
    assert abs(mo["rleiste"]["w"] - 320) <= 1 and abs(mo["rleiste"]["r"] - mo["vw"]) <= 1 and mo["main"]["r"] <= mo["rleiste"]["l"] + 0.5 and mo["rahmen"]["r"] <= mo["rleiste"]["l"], (wo, "Leiste rechts offen", mo["rleiste"], mo["main"])
    assert abs(mo["rkopf"]["h"] - mo["navKopf"]["h"]) <= 0.5, (wo, "Kopfhöhe", mo["rkopf"], mo["navKopf"])
    await leiste_pruefen_breite(p, wo + " mit offener Seitenleiste")
    # Alles außer dem Inhalt an einer Stelle: Ort, Kurzbeschreibung, Titelbild, Kategorien, Passwort,
    # weitere Angaben, Gliederung. Zu nennt jede Karte ihren Stand, aufgeklappt stehen die Felder da.
    await angaben_karten_und_gliederung(p, basis, spalte, knopf)
    # Veröffentlicht wird an einer Stelle, oben rechts: kein zweiter Knopf in der Leiste.
    await expect(p.get_by_role("button", name=re.compile("^Veröffentlichen"))).to_have_count(1)
    await expect(spalte.locator('[data-k="text-tags"]')).to_have_count(0)
    for s in ('[data-k="ei-ort"]', '[data-k="text-beschreibung"]', '[data-k="text-titelbild"]', '[data-k="text-kategorien"]',
              '[data-k="text-tax-verwalten"]', '[data-k="text-ang-passwort"]', '[data-k="text-angaben"]', '[data-k="text-gliederung"]'):
        await expect(spalte.locator(s).first).to_be_attached()
    await ohne_waagrecht(p, 1440, "Seitenfeld Angaben")
    await foto(p, "manuskript-1440-angaben")
    # Eingeklappt bleibt eine Schiene von 56 px wie links (S2) mit dem Klappknopf; das merkt sich der Browser.
    await knopf.click()
    await expect(spalte).to_have_attribute("data-zu", "1")
    await expect(knopf).to_be_focused()
    await expect(knopf).to_have_accessible_name("Rechte Seitenleiste ausklappen")
    await expect(p.locator('[data-k="text-angaben-feld"]')).to_have_count(0)
    m3 = await p.evaluate(EDITOR_050_JS)
    assert abs(m3["rleiste"]["w"] - 56) <= 1 and abs(m3["rleiste"]["r"] - m3["vw"]) <= 1, (wo, "Leiste zu", m3["rleiste"])
    await foto(p, "manuskript-1440-leiste-zu")
    ohne_fehler("Editor nach der Vorlage")
    schritt("Schreiben: Editor (1440 px) mit Krumen Schreibwerkstatt / Alle Texte / Titel und dem Stand als grünem Zeichen dahinter, ohne Seitenkopf; beide Seitenleisten anfangs zu, das Blatt mittig; eine Werkzeugleiste (ein Tabstopp, Alt+F10 hinein, Pfeile, Pos1, Ende, Esc zurück; Fett lässt die Markierung stehen), Speicherstand in der Statusleiste; rechte Seitenleiste „Angaben“ als Spiegelbild der linken mit Karten, die ihren Stand nennen, Gliederung mit Schalter und Platz, Angebot in den Einstellungen, kein zweiter Veröffentlichen-Knopf; Blatt in Serifenschrift, Fließtext als Vorgabe und Drucklayout mit Seiten und Zoom auf Wunsch, Statusleiste ohne Datum")

    # ------------------------------------------------ Versionen und Verlauf (Fenster)
    await versionen_oeffnen(p)
    await expect(p.locator('[data-k="text-herkunft-verlauf"]')).to_be_visible()
    await foto(p, "versionen-1440")
    # „Ansehen“ öffnet die Version (an Stelle des Fensters); Esc führt zurück ins Fenster (Fokus auf
    # „Ansehen“), ein zweites Esc schließt es (Fokus auf „Mehr“).
    ansehen = p.locator('[data-k^="text-version-ansehen-"]').first
    await ansehen.click()
    await expect(p.locator(".text-version-lese")).to_be_visible()
    await p.keyboard.press("Escape")
    await expect(p.locator(".text-version-lese")).to_have_count(0)
    await expect(ansehen).to_be_focused()
    await p.keyboard.press("Escape")
    await expect(p.get_by_role("dialog")).to_have_count(0)
    await expect(p.locator('[data-k="text-band-mehr"]')).to_be_focused()
    ohne_fehler("Versionen und Verlauf")
    schritt("Schreiben: „Versionen“ als Fenster aus „Mehr“ (Tabelle mit „Ansehen“, ganzer Verlauf), Esc schließt")

    # ------------------------------------------------ Texte: Ansichten, Suche, Filter, Statusleiste
    await p.goto(adresse(basis, "schreibwerkstatt", "texte"))
    tabelle = p.locator('[data-k="tx-tabelle"]')
    await expect(tabelle.locator(".tx-zeile").first).to_be_visible()
    await expect(texte_ansichten(p)).to_have_text(["Alle", "Texte", "Seiten", "Beiträge", "Kategorie"])
    await expect(p.locator('[data-k="tx-art-alle"]')).to_have_attribute("aria-pressed", "true")
    # Ab 0.25.0 (E11) fünf Spalten; die Zahl steht in der Überschrift (bis 0.8.0 in der
    # Statusleiste, die ohne Inhalt ab 0.8.1 ganz entfällt).
    kopf = [x.strip() for x in await tabelle.locator("thead th[data-spalte]").all_inner_texts() if x.strip()]
    assert kopf == ["Titel", "Kategorie", "Status", "Wörter", "Zuletzt bearbeitet"], kopf
    alle = await tabelle.locator(".tx-zeile").count()
    await expect(p.locator(".tx-seite .pb-seitentitel")).to_have_text("Alle Texte (%d)" % alle)
    await expect(p.locator(".tx-seite .pb-statusleiste")).to_have_count(0)
    # Kopf: „Neuer Text“ als Hauptaktion (wie „Zuletzt bearbeitet“).
    await expect(p.locator('.tx-seite .pb-seitenkopf [data-k="tx-neu"]')).to_be_visible()
    await foto(p, "texte-1440")
    # Die eigene Suche der Textliste entfällt ab 0.8.0 (NEUERUNGEN 0.8.0: die globale Suche findet Texte);
    # dieselbe Abfrage über die Suchpalette.
    feld = await palette_oeffnen(p)
    await feld.fill("Seminar")
    await expect(p.locator(".pb-palette-eintrag", has_text="Seminar").first).to_be_visible()
    await p.keyboard.press("Escape")
    await expect(tabelle.locator(".tx-zeile")).to_have_count(alle)
    kategorie = p.locator('[data-k="tx-kategorie"]')
    await kategorie.click()
    await p.get_by_role("menu", name="Kategorien").get_by_role("menuitemcheckbox", name=re.compile("^Lehre")).click()
    await expect(kategorie).to_have_text("Kategorie: Lehre")
    await p.keyboard.press("Escape")
    await expect(kategorie).to_be_focused()
    await expect(p).to_have_url(adresse(basis, "schreibwerkstatt", "texte") + "?kategorie=k-lehre")
    lehre = await tabelle.locator(".tx-zeile").count()
    assert 0 < lehre < alle, (lehre, alle)
    for z in await tabelle.locator(".tx-zeile").all():
        await expect(z).to_contain_text("Lehre")
    await foto(p, "texte-1440-filter")
    await kategorie.click()
    await p.get_by_role("menu", name="Kategorien").get_by_role("menuitem", name="Alle Kategorien").click()
    await expect(tabelle.locator(".tx-zeile")).to_have_count(alle)
    await expect(p).to_have_url(adresse(basis, "schreibwerkstatt", "texte"))
    await expect(p.locator('[data-k="texte-kontext-knopf"], .tx-filter, .pb-filterchip')).to_have_count(0)
    for bereich, name in (("beitraege", "Beiträge"), ("texte", "Texte"), ("alle", "Alle")):
        await texte_ansicht(p, bereich)
        await expect(p.locator('[data-k="tx-art-%s"]' % bereich)).to_have_attribute("aria-pressed", "true")
        await expect(p.locator('[data-k="tx-art-%s"]' % bereich)).to_have_text(name)
        await ohne_waagrecht(p, 1440, "Texte „%s“" % name)
    ohne_fehler("Texte")
    schritt("Schreiben: Texte mit „Neuer Text“, Chips „Alle · Texte · Seiten · Beiträge · Kategorie“ neben dem Titel, Tabelle (Titel, Kategorie, Status, Wörter, Zuletzt bearbeitet) mit der Zahl in der Überschrift, Suche über die Palette, Kategorie über den Chip (Auswahl in der Adresse) und „Alle Kategorien“")

    # ------------------------------------------------ Kategorien: ein Fenster
    # Bis 1.0.0 eine Seite unter Schreibwerkstatt; jetzt unten im Menü des Chips (im Einzelnen geprüft in
    # schreibwerkstatt.py › kategorien_fenster).
    await kategorie.click()
    await p.locator('[data-k="tx-kategorie-verwalten"]').click()
    fenster = p.locator('[data-k="tax-fenster"]')
    await expect(fenster).to_be_visible()
    await expect(p).to_have_url(adresse(basis, "schreibwerkstatt", "texte"))
    await krumen_sind(p, titel="Alle Texte")
    await expect(fenster.locator('[data-k="tax-neu-kategorie"]')).to_be_focused()
    await expect(p.locator('[data-k="tax-neu-tag"], [data-k^="reiter-"], #schlagworte')).to_have_count(0)
    await expect(p.locator("nav.pb-register")).to_have_count(0)
    await foto(p, "kategorien-1440")
    await p.keyboard.press("Escape")
    await expect(fenster).to_have_count(0)
    await expect(kategorie).to_be_focused()
    ohne_fehler("Kategorien")
    schritt("Schreibwerkstatt: „Kategorien verwalten …“ öffnet ein Fenster über Alle Texte (Feld zum Anlegen im Fokus), ohne Schlagworte, Reiter und Registerleiste; Esc führt zum Chip zurück")

    # ------------------------------------------------ Ohne Freigeben: Menü ⋯ der Liste, Versionen im Fenster
    # Bis 0.29 nur bei ausgeschaltetem externen Teilen; ab 1.0.0 gibt es kein Freigeben mehr.
    await p.goto(adresse(basis, "schreibwerkstatt", "texte"))
    await expect(texte_ansichten(p)).to_have_text(["Alle", "Texte", "Seiten", "Beiträge", "Kategorie"])
    await p.locator('[data-k="tx-mehr-t-stadtklima"]').click()
    await expect(p.get_by_role("menu").get_by_role("menuitem")).to_have_text(["Öffnen", "Umbenennen", "Angaben", "Verlauf", "Duplizieren", "In den Papierkorb"])
    await p.keyboard.press("Escape")
    # Der alte Weg der Einstellungen führt ab Etappe 2d in den Editor; die Versionen öffnet das Fenster.
    await p.goto(adresse(basis, "schreibwerkstatt", "texte", "t-stadtklima", "einstellungen"))
    await expect(p).to_have_url(adresse(basis, "schreibwerkstatt", "texte", "t-stadtklima"))
    await versionen_oeffnen(p)
    await foto(p, "versionen-fenster-1440")
    await p.keyboard.press("Escape")
    ohne_fehler("Ohne Freigeben")
    schritt("Ohne Freigeben: Menü ⋯ der Liste mit Öffnen, Umbenennen, Angaben, Verlauf, Duplizieren und Papierkorb; der alte Weg der Einstellungen öffnet den Editor, Versionen im Fenster")

    await k.close()

    # ------------------------------------------------ Foto zum Vergleich mit der Vorlage (Größe der Vorlage, frischer Baum)
    k = await b.new_context(viewport={"width": 1556, "height": 992}, device_scale_factor=1, locale="de-DE")
    p = await k.new_page()
    beobachten(p)
    await p.goto(adresse(basis) + "?neu")
    await p.goto(adresse(basis, "schreibwerkstatt", "texte"))
    await p.locator('[data-k="tx-neu"]').click()
    await expect(p.locator(".ta-blatt .ta-titel")).to_be_focused()
    await p.keyboard.type("Was wäre wenn …")
    await expect(p.locator(".ta-blatt .ta-titel")).to_have_text("Was wäre wenn …")
    # Ab 1.4.0 sichert Publisher nebenher, gespeichert hat erst, wer es sagt (Strg+S).
    await expect(p.locator(".ta-speicher-aktionen")).to_have_attribute("data-zustand", "gespeichert")
    await expect(p.locator('[data-k="text-speichern"]')).to_have_text("Speichern")
    await p.keyboard.press("Control+s")
    await expect(p.locator('[data-k="text-speichern"]')).to_have_text("Gespeichert")
    await expect(p.locator(".pb-toast")).to_have_count(0, timeout=15000)
    await p.mouse.move(5, 985)
    await bereit(p)
    await foto(p, "vorlage-manuskript-1556")
    await k.close()

    # ------------------------------------------------ Fotos aller Seiten bei 1440, 1024, 820 und 390 px
    # Ab 1.0.0 ohne Quellen und nur unter den Wegen der Seitenleiste (die alten Adressen /admin/text/…
    # und /admin/taxonomie leitet nichts mehr um).
    # Ab Etappe 2d hat ein Text nur noch den Editor (bis dahin Einordnung, Versionen, Veröffentlichung).
    wege = [("texte", ("schreibwerkstatt", "texte")), ("manuskript", ("schreibwerkstatt", "texte", "t-stadtklima")),
            ("kategorien", ("schreibwerkstatt", "einordnung"))]
    for breite, hoehe in ((1440, 900), (1024, 768), (820, 1180)):
        kf = await b.new_context(viewport={"width": breite, "height": hoehe}, device_scale_factor=1, locale="de-DE", has_touch=breite < 1024)
        q = await kf.new_page()
        beobachten(q)
        await q.goto(adresse(basis) + "?neu")
        await expect(q.locator(".pb-main")).to_be_visible()
        for name, weg in wege:
            await q.goto(adresse(basis, *weg))
            await expect(q.locator(".pb-seitentitel")).to_be_visible()
            await expect(q.locator(".pb-laden")).to_have_count(0)
            await bereit(q)
            await ohne_waagrecht(q, breite, "%s %d px" % (name, breite))
            await q.screenshot(path=fotopfad("schreiben-%s-%d.png" % (name, breite)))
        await kf.close()
    ohne_fehler("Fotos")

    # ------------------------------------------------ Tablet 820 px: Formatierung oben, Seitenfeld über dem Blatt
    k = await b.new_context(viewport={"width": 820, "height": 1180}, device_scale_factor=1, has_touch=True, locale="de-DE")
    p = await k.new_page()
    beobachten(p)
    await p.goto(adresse(basis) + "?neu")
    await p.goto(adresse(basis, "schreibwerkstatt", "texte", "t-stadtklima"))
    await expect(p.locator('[data-k="text-baustein"]')).to_be_visible()
    m = await p.evaluate(EDITOR_050_JS)
    assert m["wz"] is None and m["kopf"] is None and m["status"] and abs(m["status"]["b"] - m["main"]["b"]) <= 1, ("Tablet: ohne Seitenkopf, Statusleiste unten", m["kopf"], m["status"])
    assert not m["ebene"] and m["doc"] <= 821, ("Tablet", m["ebene"], m["doc"])
    # Unter 1024 px steht die rechte Seitenleiste eingeklappt am Rand (ab 1.0.0 56 px wie links) und legt
    # sich geöffnet über das Blatt (ab Etappe 2d das Seitenfeld „Angaben“); Esc schließt, der Fokus geht
    # zum Knopf.
    assert m["rleisteZu"] and abs(m["rleiste"]["w"] - 56) <= 1 and m["rahmen"]["r"] <= m["rleiste"]["l"], ("Tablet: Leiste zu am Rand", m["rleiste"], m["rahmen"])
    await p.locator('[data-k="text-kontext-knopf"]').click()
    spalte = p.locator('aside.pb-rleiste[data-ueber]')
    await expect(spalte).to_be_visible()
    await expect(spalte).to_have_attribute("aria-modal", "true")
    await angaben_oeffnen(p, "einordnung")
    await expect(spalte.locator('[data-k="text-kategorien"]')).to_be_visible()
    await expect(p.locator("main.pb-main")).to_have_attribute("inert", "")
    await foto(p, "tablet-820-angaben")
    await p.keyboard.press("Escape")
    await expect(spalte).to_have_count(0)
    await expect(p.locator('[data-k="text-kontext-knopf"]')).to_be_focused()
    await p.goto(adresse(basis, "schreibwerkstatt", "texte"))
    await expect(p.locator(".tx-zeile").first).to_be_visible()
    await ohne_waagrecht(p, 820, "Texte 820 px")
    await k.close()
    ohne_fehler("Tablet")
    schritt("Schreiben: Tablet 820 px: ohne Seitenkopf, Statusleiste unten, rechte Seitenleiste eingeklappt am Rand und geöffnet über dem Blatt (Rest inert, Esc, Fokus zurück), Texte ohne waagrechtes Scrollen")

    # ------------------------------------------------ Handy (iPhone 13): Menü „…“, Formatierung unten, Schublade
    # iPhone 13 aus playwright.devices (der Hauptablauf reicht die Liste durch; einzeln dieselben Maße).
    handy = dict(geraete["iPhone 13"]) if geraete else {"viewport": {"width": 390, "height": 664}, "screen": {"width": 390, "height": 844}, "device_scale_factor": 3, "is_mobile": True, "has_touch": True}
    handy.pop("default_browser_type", None)
    k = await b.new_context(**handy, locale="de-DE")
    p = await k.new_page()
    beobachten(p)
    await p.goto(adresse(basis) + "?neu")
    await p.goto(adresse(basis, "schreibwerkstatt", "texte", "t-stadtklima"))
    await expect(p.locator(".ta-seite .pb-statusleiste")).to_be_visible()
    await expect(p.locator(".ta-seite > .pb-seitenkopf")).to_have_count(0)
    await expect(p.locator(".pb-kopf-titel")).to_have_text("Stadtklima im Quartier")
    # Hinter dem Titel im Kopf das Zeichen des Stands.
    await expect(p.locator('.pb-kopf-titelzeile [data-k="text-website-stand"]')).to_be_visible()
    await expect(p.locator('[data-k="text-werkzeuge"]')).to_have_count(0)
    leiste = p.locator(".ta-leiste")
    await expect(leiste).to_be_visible()
    lb = await kasten(leiste)
    sb = await kasten(p.locator(".ta-seite .pb-statusleiste"))
    # Ab 0.7.0 steht die Statusleiste unten, die Werkzeugleiste direkt darüber.
    assert sb["y"] + sb["height"] >= 664 - 2 and abs(lb["y"] + lb["height"] - sb["y"]) <= 2, ("Handy: Leiste unten über der Statusleiste", lb, sb)
    await ohne_waagrecht(p, 390, "Editor Handy")
    await foto(p, "manuskript-390")
    # Ab 1.0.0 trägt die Werkzeugleiste alles, Vollbild und Versionen stehen unter ihrem „Mehr“; in der
    # Statusleiste bleiben der Speicherstand und der Knopf der rechten Seitenleiste. Kein zweites Menü.
    await expect(p.locator('[data-k="text-mehr"], .ta-seite [data-k="kopf-mehr"]')).to_have_count(0)
    await expect(p.locator('[data-k="af-aus-text"], [data-k="af-aus-text-menue"], [data-k="text-teilen"]')).to_have_count(0)
    await expect(p.locator('[data-k="text-vollbild-menue"], .ta-seite .pb-statusleiste [data-k="text-vollbild"]')).to_have_count(0)
    await expect(p.locator('[data-k="text-mehr-info"]')).to_have_count(0)
    await expect(p.locator('.ta-seite .pb-statusleiste [data-k="text-speichern"]')).to_have_accessible_name("Gespeichert")
    await expect(p.locator('.pb-rleiste-status [data-k="text-verlauf"]')).to_have_count(0)
    await leiste.locator('[data-k="text-band-mehr"]').tap()
    await expect(p.get_by_role("menu", name="Mehr").locator('[data-k="text-vollbild"]')).to_be_visible()
    await p.locator('[data-k="text-band-versionen"]').tap()
    await expect(p.locator('[data-k="text-versionen"]')).to_be_visible()
    await foto(p, "manuskript-390-versionen")
    await ohne_waagrecht(p, 390, "Versionen Handy")
    await p.keyboard.press("Escape")
    await expect(p.locator('[data-k="text-versionen"]')).to_have_count(0)
    for name, weg in wege:
        if name == "manuskript":
            continue
        await p.goto(adresse(basis, *weg))
        await expect(p.locator(".pb-seitenkopf")).to_be_visible()
        await expect(p.locator(".pb-laden")).to_have_count(0)
        await bereit(p)
        await ohne_waagrecht(p, 390, "%s 390 px" % name)
        await foto(p, "%s-390" % name)
    await p.goto(adresse(basis, "schreibwerkstatt", "texte"))
    await expect(p.locator('[data-k="tx-art-beitraege"]')).to_be_attached()
    await k.close()
    ohne_fehler("Handy")
    schritt("Schreiben: Handy 390 px mit direktem Speichern und Speicherstand in der Statusleiste, einer Werkzeugleiste unten, Vollbild und Versionen unter ihrem „Mehr“, keine Aufgabe; ohne waagrechtes Scrollen")


async def textkacheln_051(b, basis):
    """Der Titel einer Zeile öffnet den Text zum Bearbeiten, das Menü ⋯ bündelt die Aktionen. Bis 0.8.0
    trug jede Kachel „Weiterschreiben“ bzw. „Ansehen“; ab 0.8.1 öffnet der Titel den Text (NEUERUNGEN
    0.8.1). Ab 1.0.0 ohne „Freigeben“, ohne weitere Konten (nur eine Person schreibt) und ohne Kacheln:
    Dieselbe Prüfung gilt der Zeile der Liste."""
    k = await b.new_context(viewport={"width": 1440, "height": 900}, locale="de-DE")
    p = await k.new_page()
    fehler = []
    p.on("pageerror", lambda f: fehler.append(str(f)))
    try:
        await p.goto(adresse(basis) + "?neu")
        await expect(p.locator(".pb-seitentitel")).to_be_visible()
        await p.goto(adresse(basis, "schreibwerkstatt", "texte"))
        await expect(p.locator('[data-k="tx-kacheln"], .tx-kachel')).to_have_count(0)
        karte = p.locator('[data-k="tx-zeile-t-stadtklima"]')
        aktion = karte.locator('[data-k="tx-oeffnen-t-stadtklima"]')
        zahnrad = karte.locator('[data-k="tx-mehr-t-stadtklima"]')
        await expect(aktion).to_have_attribute("href", "/admin/schreibwerkstatt/texte/t-stadtklima")
        await zahnrad.click()
        await expect(p.get_by_role("menuitem")).to_contain_text(["Öffnen", "Umbenennen", "Angaben"])
        # Esc schließt das Menü (0.8.0: einheitlich), der Fokus bleibt am Zahnrad.
        await p.keyboard.press("Escape")
        await expect(p.get_by_role("menuitem")).to_have_count(0)
        await expect(zahnrad).to_be_focused()
        await aktion.click()
        await expect(p.locator('.ta-blatt [contenteditable]').first).to_be_visible()
        await versionen_oeffnen(p)
        knopf = p.locator('[data-k^="text-version-ansehen-"]').first
        await expect(knopf).to_be_visible()
        # Im Fenster „Versionen“ (ab Etappe 2d) ist die Tabelle schmal: „Ansehen“ steht als Symbol
        # mit Namen, mindestens 36 px groß. Gemessen am Knopf, der gerade da ist (nach dem Laden neu gezeichnet).
        await p.wait_for_function("""() => { const e = document.querySelector('[data-k^="text-version-ansehen-"]'); if (!e) return false;
          const r = e.getBoundingClientRect(); return r.height >= 36 && r.width >= 36 && e.textContent.trim() === 'Ansehen'; }""")
        await knopf.click()
        await expect(p.get_by_role("dialog")).to_be_visible()
        lese = p.locator(".text-version-lese")
        await expect(lese).to_be_visible()
        for breite, innen in ((1440, 24), (390, 16)):
            await p.set_viewport_size({"width": breite, "height": 900})
            # Nach dem Größenwechsel zeichnet die Oberfläche den Dialog neu; die Erwartungen
            # wiederholen sich, bis das neue Element steht (sonst misst man das alte: NaN).
            await expect(lese).to_be_visible()
            for seite in ("top", "right", "bottom", "left"):
                await expect(lese).to_have_css("padding-" + seite, "%dpx" % innen)
        await p.set_viewport_size({"width": 1440, "height": 900})
        await p.keyboard.press("Escape")
        await expect(knopf).to_be_focused()
        assert not fehler, fehler
    finally:
        await k.close()
    schritt("Textkacheln: der Titel öffnet den bearbeitbaren Text, das Zahnrad die Aktionen (Esc, Fokus zurück); Versionsknopf im Fenster mindestens 36 px mit Namen, behält Dialog-/Esc-Funktion")


async def einordnung_beim_speichern(b, basis):
    """Ab 0.15.1: Kategorien, die während einer laufenden Speicherung umgeschaltet werden, bleiben (gefunden über den
    wackligen Ablauf editor_handy_032): Bisher ersetzte die Antwort der laufenden Speicherung den Kopf
    des Texts samt Kategorien, die Umschaltung verschwand und auch die nächste Speicherung schickte den
    alten Stand. Die Attrappe beantwortet die erste Speicherung absichtlich erst 2,5 s später."""
    k = await b.new_context(viewport={"width": 1280, "height": 900}, device_scale_factor=1, locale="de-DE")
    p = await k.new_page()
    fehler = []
    p.on("pageerror", lambda e: fehler.append("Skriptfehler: " + str(e)))
    p.on("console", lambda m: fehler.append("Konsole: " + m.text) if m.type == "error" else None)
    await p.goto(adresse(basis) + "?neu")
    await expect(p.locator(".pb-nav")).to_be_visible()
    await p.goto(adresse(basis, "schreibwerkstatt", "texte", "t-stadtklima"))
    await angaben_oeffnen(p, "einordnung")
    kategorien = p.locator('[data-k="text-kategorien"]')
    antrag, essay, fach = (kategorien.locator(".ta-chip", has_text=n) for n in ("Antrag", "Essay", "Fachtext"))
    await expect(fach).to_have_attribute("aria-pressed", "true")
    await expect(antrag).to_have_attribute("aria-pressed", "false")
    await expect(essay).to_have_attribute("aria-pressed", "false")
    await p.evaluate("__PUBLISHER_ATTRAPPE__.testVerzoegern('text_speichern', 2500)")
    await antrag.click()
    await expect(antrag).to_have_attribute("aria-pressed", "true")
    # Die Speicherung hat die Attrappe erreicht (etwa 1,5 s nach dem Klick), ihre Antwort steht noch aus.
    await warte_auf(p, "z.texte.find(t => t.id === 't-stadtklima').kategorien.indexOf('k-antrag') >= 0")
    await essay.click()
    await expect(essay).to_have_attribute("aria-pressed", "true")
    # Nach der Antwort der ersten und der zweiten Speicherung: beide bleiben, auch im Bestand.
    await warte_auf(p, "(t => t.kategorien.indexOf('k-essay') >= 0 && t.kategorien.indexOf('k-antrag') >= 0)(z.texte.find(t => t.id === 't-stadtklima'))")
    await expect(p.locator(".ta-speicher-aktionen")).to_have_attribute("data-zustand", "gespeichert", timeout=10000)
    for chip in (fach, antrag, essay):
        await expect(chip).to_have_attribute("aria-pressed", "true")
    await p.reload()
    for chip in (fach, antrag, essay):
        await expect(chip).to_have_attribute("aria-pressed", "true")
    assert not fehler, fehler[:3]
    schritt("Einordnung während einer laufenden Speicherung: Die Antwort der älteren Speicherung nimmt eine eben umgeschaltete Kategorie nicht zurück; beide Umschaltungen sind gespeichert (auch nach dem Neuladen)")
    await k.close()


async def papierkorb_0190(b, basis):
    """Ab 0.19.0: Papierkorb der Texte (docs/OBERFLAECHE.md › Papierkorb der Texte ab 0.19.0). „In den
    Papierkorb“ mit Rückgängig, Schreiben › Papierkorb als letzter Eintrag unter Schreiben,
    Wiederherstellen mit „Öffnen“, die Textseite eines Texts im Papierkorb, Endgültig löschen und
    Leeren mit Rückfrage, Leerzustand mit Fokus, Handy ohne waagrechtes Rollen, Englisch. Ab Etappe 6
    ein Papierkorb für Texte und Dateien der Bibliothek mit fester Frist von 30 Tagen: Eine Datei kommt
    in die Bibliothek zurück („Öffnen“ zeigt sie dort), Leeren löscht sie mit."""
    k = await b.new_context(viewport={"width": 1440, "height": 900}, device_scale_factor=1, locale="de-DE")
    p = await k.new_page()
    fehler = []
    p.on("pageerror", lambda e: fehler.append("Skriptfehler: " + str(e)))
    p.on("console", lambda m: fehler.append("Konsole: " + m.text) if m.type == "error" and "404" not in m.text else None)
    toast = p.locator(".pb-toast")
    im_korb = "(z.papierkorb || []).map(e => e.text.id)"

    async def in_den_papierkorb(tid, titel):
        await p.locator('[data-k="tx-mehr-%s"]' % tid).click()
        eintrag = p.locator('[data-k="tx-papierkorb-%s"]' % tid)
        await expect(eintrag).to_have_text("In den Papierkorb")
        await expect(eintrag).not_to_have_attribute("data-gefahr", "1")
        await eintrag.click()
        # Ab 1.0.0 ohne Rückfrage (der Papierkorb ist die Sicherung; wie die Dateien der Bibliothek): Die
        # Meldung bietet „Rückgängig“. Von 0.25.0 bis dahin fragte ein Dialog nach.
        await expect(toast).to_contain_text("„%s“ liegt im Papierkorb." % titel)
        await expect(toast.get_by_role("button", name="Rückgängig")).to_be_visible()
        await expect(p.get_by_role("dialog")).to_have_count(0)
        await expect(p.locator('[data-k="tx-mehr-%s"]' % tid)).to_have_count(0)
        await warte_auf(p, im_korb + ".indexOf(a[0]) >= 0", tid)

    await p.goto(adresse(basis) + "?neu")
    await expect(p.locator(".pb-nav")).to_be_visible()
    # Seitenleiste: Der Papierkorb steht als Symbol im Fuß, nicht mehr unter Schreibwerkstatt.
    assert (await nav_leiste(p))["schreibwerkstatt"] == []
    await expect(p.locator('.pb-nav-fuss [data-k="nav-papierkorb"]')).to_have_accessible_name("Papierkorb")

    # In den Papierkorb und Rückgängig (Liste „Alle Texte“).
    await p.goto(adresse(basis, "schreibwerkstatt", "texte"))
    await in_den_papierkorb("t-stadtklima", "Stadtklima im Quartier")
    await toast.get_by_role("button", name="Rückgängig").click()
    await expect(toast).to_contain_text("„Stadtklima im Quartier“ wiederhergestellt.")
    await expect(p.locator('[data-k="pk-toast-oeffnen"]')).to_have_text("Öffnen")
    await expect(p.locator('[data-k="tx-mehr-t-stadtklima"]')).to_be_visible()
    await warte_auf(p, im_korb + ".length === 0")
    for tid, titel in (("t-stadtklima", "Stadtklima im Quartier"), ("t-hofgruen", "Höfe, die kühlen")):
        await in_den_papierkorb(tid, titel)
    assert not fehler, fehler[:3]
    schritt("Papierkorb 0.19.0: „In den Papierkorb“ im Menü ⋯ mit sanfter Rückfrage (eigene Frist), Meldung mit Rückgängig und „Öffnen“; der Papierkorb steht als Symbol im Fuß der Seitenleiste")

    # Papierkorb: Seite, Krumen, aktives Symbol im Fuß, Zeilen.
    await p.locator('[data-k="nav-papierkorb"]').click()
    await expect(p).to_have_url(re.compile(r"/admin/schreibwerkstatt/papierkorb$"))
    await expect(p.locator(".pb-seitentitel")).to_have_text("Papierkorb (3)")
    await expect(p.locator('[data-k="nav-papierkorb"]')).to_have_attribute("aria-current", "page")
    await krumen_sind(p, titel="Papierkorb")
    # Ab 1.0.0 ohne Konten: Der Hinweis nennt die eine Frist (bis 0.29 „Was du löschst, bleibt …“ neben den
    # Fristen anderer Konten; ab Etappe 6 fest und auch für Dateien), die Zeile wann gelöscht wurde (nicht mehr von wem).
    await expect(p.locator('[data-k="pk-intro"]')).to_contain_text("Gelöschte Texte und Dateien bleiben hier 30 Tage; dann löscht Publisher sie automatisch endgültig.")
    await expect(p.locator('[data-k="pk-frist"]')).to_have_count(0)
    await expect(p.locator('[data-k="pk-intro"]')).not_to_contain_text("andere Konten")
    zeile = p.locator('[data-k="pk-zeile-t-stadtklima"]')
    await expect(zeile).to_contain_text("Stadtklima im Quartier")
    # Ab 1.0.0 das eine Format der Listen (P.zeit, Art „kurz“): „25.12.2026, 19:53“.
    await expect(zeile.locator("time")).to_have_text(re.compile(r"^\d{2}\.\d{2}\.\d{4}, \d{2}:\d{2}$"))
    await expect(zeile).not_to_contain_text("von dir")
    await expect(zeile).to_contain_text("Noch online")
    await expect(p.locator('[data-k="pk-rest-t-stadtklima"]')).to_contain_text("in 30 Tagen")
    # Die Datei aus der Bibliothek (seit 30 Stunden im Papierkorb) mit ihrem Symbol und ihrer Restzeit.
    datei = p.locator('[data-k="pk-zeile-m-alt"]')
    await expect(datei).to_contain_text("Alter_Entwurf_Plakat.png")
    await expect(datei.locator(".pk-zelle-titel")).to_have_attribute("data-art", "datei")
    await expect(p.locator('[data-k="pk-rest-m-alt"]')).to_contain_text("in 29 Tagen")
    await expect(datei).not_to_contain_text("Noch online")
    # Zuletzt gelöscht zuerst.
    reihe = await p.locator(".pk-zeile").evaluate_all("l => l.map(x => x.getAttribute('data-k'))")
    assert reihe == ["pk-zeile-t-hofgruen", "pk-zeile-t-stadtklima", "pk-zeile-m-alt"], reihe
    await p.screenshot(path=fotopfad("papierkorb-0190-desktop.png"))
    # Die Liste aller Texte zeigt sie nicht mehr.
    await p.locator('[data-k="nav-schreibwerkstatt"]').click()
    await expect(p.locator('[data-k^="tx-mehr-"]').first).to_be_visible()
    await expect(p.locator('[data-k="tx-mehr-t-stadtklima"], [data-k="tx-mehr-t-hofgruen"]')).to_have_count(0)
    schritt("Papierkorb: eigene Seite mit Krumen und aktivem Symbol im Fuß, feste Frist im Hinweis, je Eintrag gelöscht am und Restzeit, bei Texten der Stand der Website, dazu die gelöschte Datei der Bibliothek; Alle Texte ohne sie")

    # Ein Text im Papierkorb auf seiner Textseite: Hinweis, Zum Papierkorb, Wiederherstellen.
    await p.goto(adresse(basis, "schreibwerkstatt", "texte", "t-hofgruen"))
    await expect(p.locator('[data-k="pk-im-korb"]')).to_contain_text("Dieser Text liegt im Papierkorb")
    await p.locator('[data-k="pk-im-korb-zum-korb"]').click()
    await expect(p).to_have_url(re.compile(r"/admin/schreibwerkstatt/papierkorb$"))
    await expect(p.locator('[data-k="pk-zeile-t-hofgruen"]')).to_be_visible()
    await p.go_back()
    await p.locator('[data-k="pk-im-korb-wiederherstellen"]').click()
    await expect(p.locator('.ta-blatt [contenteditable]').first).to_be_visible()
    await expect(toast).to_contain_text("„Höfe, die kühlen“ wiederhergestellt.")
    await warte_auf(p, im_korb + ".indexOf('t-hofgruen') < 0")
    # Wiederherstellen auf der Seite, „Öffnen“ in der Meldung.
    await p.goto(adresse(basis, "schreibwerkstatt", "papierkorb"))
    await expect(p.locator('[data-k="pk-zeile-t-hofgruen"]')).to_have_count(0)
    await p.locator('[data-k="pk-wiederherstellen-t-stadtklima"]').click()
    await expect(toast).to_contain_text("„Stadtklima im Quartier“ wiederhergestellt.")
    await expect(p.locator('[data-k="pk-wiederherstellen-m-alt"]')).to_be_focused()
    await p.locator('[data-k="pk-toast-oeffnen"]').click()
    await expect(p).to_have_url(re.compile(r"/admin/schreibwerkstatt/texte/t-stadtklima$"))
    await expect(p.locator('.ta-blatt [contenteditable]').first).to_be_visible()
    # Eine Datei kommt in die Bibliothek zurück; „Öffnen“ zeigt sie dort.
    await p.goto(adresse(basis, "schreibwerkstatt", "papierkorb"))
    await p.get_by_role("button", name="Wiederherstellen: Alter_Entwurf_Plakat.png").click()
    await expect(toast).to_contain_text("„Alter_Entwurf_Plakat.png“ wiederhergestellt.")
    await expect(p.locator('[data-k="pk-zu-allen"]')).to_be_focused()
    await warte_auf(p, "!z.medien.dateien.find(x => x.id === 'm-alt').papierkorb")
    await p.locator('[data-k="pk-toast-oeffnen"]').click()
    await expect(p).to_have_url(re.compile(r"/admin/bibliothek$"))
    await expect(p.get_by_role("dialog", name="Bild", exact=True).locator('[data-k="bib-name"]')).to_have_value("Alter_Entwurf_Plakat.png")
    await p.keyboard.press("Escape")
    schritt("Text im Papierkorb: Textseite mit „Dieser Text liegt im Papierkorb“, Zum Papierkorb und Wiederherstellen (lädt den Editor); Wiederherstellen in der Liste mit „Öffnen“, Fokus bleibt auf der Seite; eine Datei kommt in die Bibliothek zurück und öffnet sich dort")

    # Endgültig löschen (Rückfrage, Abbrechen ändert nichts) und Leeren.
    await p.goto(adresse(basis, "schreibwerkstatt", "texte"))
    for tid, titel in (("t-stadtklima", "Stadtklima im Quartier"), ("t-hofgruen", "Höfe, die kühlen"), ("t-seminar", "Seminar Stadtökologie")):
        await in_den_papierkorb(tid, titel)
    await p.goto(adresse(basis, "schreibwerkstatt", "papierkorb"))
    await expect(p.locator(".pb-seitentitel")).to_have_text("Papierkorb (3)")
    await p.locator('[data-k="pk-mehr-t-stadtklima"]').click()
    await p.locator('[data-k="pk-endgueltig-t-stadtklima"]').click()
    dialog = p.get_by_role("dialog")
    await expect(dialog).to_contain_text("„Stadtklima im Quartier“ endgültig löschen?")
    await expect(dialog).to_contain_text("Das lässt sich nicht rückgängig machen.")
    await p.keyboard.press("Escape")
    await expect(dialog).to_have_count(0)
    await expect(p.locator('[data-k="pk-zeile-t-stadtklima"]')).to_be_visible()
    await expect(p.locator('[data-k="pk-mehr-t-stadtklima"]')).to_be_focused()
    await p.locator('[data-k="pk-mehr-t-stadtklima"]').click()
    await p.locator('[data-k="pk-endgueltig-t-stadtklima"]').click()
    await p.locator('[data-k="pk-loeschen-ja"]').click()
    await expect(toast).to_contain_text("„Stadtklima im Quartier“ endgültig gelöscht.")
    await expect(p.locator('[data-k="pk-zeile-t-stadtklima"]')).to_have_count(0)
    await warte_auf(p, im_korb + ".indexOf('t-stadtklima') < 0 && !z.texte.some(t => t.id === 't-stadtklima')")
    await expect(p.locator(".pb-seitentitel")).to_have_text("Papierkorb (2)")
    # Endgültig Gelöschtes gibt es auch auf der Textseite nicht mehr.
    await p.goto(adresse(basis, "schreibwerkstatt", "texte", "t-stadtklima"))
    await expect(p.locator("main")).to_contain_text("Diesen Text gibt es nicht (mehr).")
    await expect(p.locator('[data-k="pk-im-korb"]')).to_have_count(0)
    # Eine Datei im Papierkorb leert „Papierkorb leeren“ mit.
    await p.evaluate("() => Verbindung.befehl('bibliothek_papierkorb', { id: 'm-alt', papierkorb: true })")
    # Handy: keine waagrechte Rollbewegung, „Papierkorb leeren“ im Menü „…“.
    await p.set_viewport_size({"width": 390, "height": 844})
    await p.goto(adresse(basis, "schreibwerkstatt", "papierkorb"))
    await expect(p.locator('[data-k="pk-zeile-t-seminar"]')).to_be_visible()
    await ohne_waagrecht(p, 390, "Papierkorb auf dem Handy")
    await expect(p.locator('[data-k="pk-wiederherstellen-t-seminar"]')).to_be_visible()
    await p.screenshot(path=fotopfad("papierkorb-0190-handy.png"))
    await p.locator('[data-k="papierkorb-mehr"]').click()
    await p.locator('[data-k="pk-leeren-menue"]').click()
    dialog = p.get_by_role("dialog")
    await expect(dialog).to_contain_text("Papierkorb leeren?")
    await expect(dialog).to_contain_text("Die 3 Einträge im Papierkorb werden endgültig gelöscht")
    await p.locator('[data-k="pk-leeren-frage-ja"]').click()
    await expect(toast).to_contain_text("3 Einträge endgültig gelöscht.")
    await expect(p.locator('[data-k="pk-leer"]')).to_contain_text("Der Papierkorb ist leer")
    await expect(p.locator('[data-k="pk-zu-allen"]')).to_be_focused()
    await expect(p.locator('[data-k="pk-leeren"], [data-k="papierkorb-mehr"]')).to_have_count(0)
    await warte_auf(p, im_korb + ".length === 0 && !z.medien.dateien.some(x => x.id === 'm-alt')")
    await ohne_waagrecht(p, 390, "leerer Papierkorb auf dem Handy")
    await p.set_viewport_size({"width": 1440, "height": 900})
    assert not fehler, fehler[:3]
    schritt("Endgültig löschen mit Rückfrage (Esc bricht ab), danach auch auf der Textseite fort; Leeren aus dem Menü „…“ auf dem Handy mit Anzahl (Texte und eine Datei), Leerzustand mit Fokus auf „Zu allen Texten“, ohne waagrechtes Rollen")

    # Die Frist ist fest (ab Etappe 6): kein Knopf, keine Einstellung und kein Befehl dafür.
    await p.goto(adresse(basis, "schreibwerkstatt", "texte"))
    await in_den_papierkorb("t-antrag", "Förderantrag 2027")
    await p.goto(adresse(basis, "schreibwerkstatt", "papierkorb"))
    await expect(p.locator('[data-k="pk-rest-t-antrag"]')).to_contain_text("in 30 Tagen")
    antwort = await p.evaluate("() => Verbindung.befehl('papierkorb_frist_setzen', { tage: 7 }).then(() => 'ok', f => f.code)")
    assert antwort == "unbekannt", antwort
    assert (await p.evaluate("() => Verbindung.befehl('texte_papierkorb', {})"))["tage"] == 30
    await p.goto(adresse(basis, "einstellungen"))
    await expect(p.locator("#pe-du")).to_be_visible()
    await expect(p.locator('[data-k="pe-papierkorb"]')).to_have_count(0)
    await p.goto(adresse(basis, "schreibwerkstatt", "papierkorb"))
    await bereit(p)
    schritt("Feste Frist von 30 Tagen: kein Knopf und keine Einstellung dafür, den Befehl zum Setzen gibt es nicht mehr")

    # Englisch: Symbol im Fuß der Seitenleiste, Seite.
    await p.evaluate("() => P.setze({ sprache: 'en' })")
    await expect(p.locator('[data-k="nav-papierkorb"]')).to_have_accessible_name("Bin")
    await expect(p.locator('[data-k="nav-papierkorb"]')).to_have_attribute("title", "Bin")
    await expect(p.locator(".pb-seitentitel")).to_have_text("Bin (1)")
    await expect(p.locator('[data-k="pk-wiederherstellen-t-antrag"]')).to_contain_text("Restore")
    await expect(p.locator('[data-k="pk-intro"]')).to_contain_text("Deleted texts and files stay here for 30 days; then Publisher deletes them permanently.")
    await p.evaluate("() => P.setze({ sprache: 'de' })")
    assert not fehler, fehler[:3]
    await k.close()
    schritt("Papierkorb auf Englisch: „Bin“ in Seitenleiste und Titel, „Restore“, die feste Frist im Hinweis")


async def word_100(b, basis):
    """Die Werkzeugleiste und das Dokument (ab 1.0.0): Ausrichtung und Formatvorlagen aus der Leiste und mit
    den Tastenkürzeln von Word, „Seite einrichten“ unter „Mehr“ (A4 quer und die Ränder ändern Papier und
    Satzspiegel, der Schalter „Seitenzahlen“ bleibt), kein Lineal und keine Doppelseite mehr, Wortzahl in
    der Statusleiste; „Exportieren“ als Word mit den Seitenangaben samt Seitenzahlen und als PDF mit den
    Maßen des Blatts (den Druckbogen selbst prüft der Bereich „druck“). Ohne Dialog des Systems sagt eine Meldung, dass es im
    Programmfenster geht."""
    fehler = []
    k = await b.new_context(viewport={"width": 1440, "height": 900}, device_scale_factor=1, locale="de-DE")
    p = await k.new_page()
    p.on("pageerror", lambda e: fehler.append("Skriptfehler: " + str(e)))
    await p.goto(adresse(basis) + "?neu")
    await p.goto(adresse(basis, "schreibwerkstatt", "texte", "t-stadtklima"))
    await expect(p.locator(".ta-blatt")).to_be_visible()
    await bereit(p)
    band = p.locator('[data-k="text-band"]')
    # Kein Menüband mehr: keine Registerkarten, keine benannten Gruppen, eine Zeile.
    await expect(band.get_by_role("tab")).to_have_count(0)
    await expect(p.locator('[data-k="text-woerter"]')).to_have_text(re.compile(r"^\d[\d.]* Wörter$"))

    absatz = p.locator("[data-blatt] .ta-p").first
    await absatz.click()
    bid = await absatz.evaluate("e => e.closest('[data-bid]').dataset.bid")
    zeile = p.locator('[data-blatt] [data-bid="%s"] .ta-ed' % bid).first
    richtung, vorlage = band.locator('[data-k="text-band-absatz"]'), band.locator('[data-k="text-band-vorlage"]')
    await expect(richtung).to_have_accessible_name("Ausrichtung des Absatzes: Linksbündig")
    await richtung.click()
    menue = p.get_by_role("menu")
    # Die Auswahl zeigt, was gilt, daneben die Tasten; das Menü öffnet mit dem Fokus darauf.
    await expect(menue.get_by_role("menuitemradio", name="Linksbündig")).to_be_focused()
    await expect(menue.get_by_role("menuitemradio", name="Linksbündig")).to_have_attribute("aria-checked", "true")
    assert await menue.locator("kbd").all_inner_texts() == ["Strg + L", "Strg + E", "Strg + J"], await menue.locator("kbd").all_inner_texts()
    await menue.get_by_role("menuitemradio", name="Zentriert").click()
    await expect(zeile).to_have_css("text-align", "center")
    await expect(richtung).to_have_accessible_name("Ausrichtung des Absatzes: Zentriert")
    await expect(zeile).to_be_focused()
    await p.keyboard.press("Control+j")
    await expect(zeile).to_have_css("text-align", "justify")
    await p.keyboard.press("Control+l")
    await expect(zeile).to_have_css("text-align", "start")
    await formatvorlage(p, "h2")
    await expect(p.locator('[data-blatt] [data-bid="%s"] .ta-h2' % bid)).to_be_visible()
    await expect(vorlage).to_have_text("Überschrift 2")
    await expect(p.locator('[data-blatt] [data-bid="%s"] .ta-ed' % bid).first).to_be_focused()
    await p.keyboard.press("Control+Alt+1")
    await expect(p.locator('[data-blatt] [data-bid="%s"] .ta-h1' % bid)).to_be_visible()
    await expect(vorlage).to_have_text("Überschrift 1")
    await p.keyboard.press("Control+Shift+N")
    await expect(p.locator('[data-blatt] [data-bid="%s"] .ta-p' % bid)).to_be_visible()
    await expect(vorlage).to_have_text("Standard")
    liste = band.locator('[data-k="text-band-liste"]')
    await expect(liste).to_have_attribute("title", "Aufzählung (Strg + Umschalt + L)")
    await p.keyboard.press("Control+Shift+L")
    await expect(liste).to_have_attribute("aria-pressed", "true")
    await p.keyboard.press("Control+z")
    await expect(liste).to_have_attribute("aria-pressed", "false")
    schritt("Werkzeugleiste: Ausrichtung und Formatvorlagen als Auswahl mit Haken und Tasten, dazu Strg+E, J, L, Strg+Alt+1, Strg+Umschalt+N und L; der Fokus bleibt im Text; Wortzahl in der Statusleiste")

    await p.locator('[data-k="text-ansicht-einzeln"]').click()
    # Doppelseite und Lineal gibt es ab 1.0.0 nicht mehr: Das Drucklayout zeigt ein Blatt in Papiergröße.
    for name in ("Lineal", "Doppelseite"):
        await expect(p.get_by_role("button", name=name)).to_have_count(0)
    await expect(p.locator("[data-lineal], .ta-lineal")).to_have_count(0)
    # Das Papier ist das Blatt der ersten Seite; alle Blätter stehen untereinander hinter einem einzigen Textfluss.
    papier, fluss = p.locator('[data-seitenblatt="1"]'), p.locator("[data-fluss]")
    await expect(papier).to_have_attribute("style", "top:0px;width:210mm;height:297mm")
    # A4 mit normalen Rändern (25, 25, 20, 25 mm): Satzspiegel 453,6 × 714,35 pt, in px auf 1/64 px.
    await expect(fluss).to_have_attribute("style", re.compile(r"^left:70\.85pt;top:70\.85pt;width:604\.796875px;column-width:604\.796875px;height:auto;column-wrap:wrap;column-height:952\.46875px;column-gap:0px;row-gap:194\.0\d*px"))
    # „Seite einrichten“ ist ein Fenster unter „Mehr“; jede Wahl gilt sofort, das Blatt dahinter folgt.
    einrichten = p.get_by_role("dialog", name="Seite einrichten")
    await werkzeug(p, "text-band-seite")
    await expect(einrichten).to_be_visible()
    await einrichten.get_by_label("Ausrichtung").select_option("quer")
    await expect(papier).to_have_attribute("style", "top:0px;width:297mm;height:210mm")
    await einrichten.get_by_label("Seitenränder").select_option("schmal")
    # Querformat mit schmalen Rändern (12,7 mm rundum): Der Satzspiegel ist das Papier ohne die Ränder.
    await expect(fluss).to_have_attribute("style", re.compile(r"^left:36pt;top:36pt;width:1026\.53125px;column-width:1026\.53125px;height:auto;column-wrap:wrap;column-height:697\.734375px;column-gap:0px;row-gap:120px"))
    await bereit(p)
    kasten_papier, kasten_fluss = await kasten(papier), await kasten(fluss)
    sc = kasten_papier["width"] / (297 * 96 / 25.4)
    assert abs(kasten_papier["height"] / sc - 210 * 96 / 25.4) < 0.5, kasten_papier
    assert abs((kasten_fluss["x"] - kasten_papier["x"]) / sc - 48) < 0.5 and abs((kasten_fluss["y"] - kasten_papier["y"]) / sc - 48) < 0.5, (kasten_papier, kasten_fluss, sc)
    # Seitenzahlen: unten in der Mitte, abschaltbar; die Wahl bleibt wie die übrige Seiteneinrichtung.
    zahl, schalter = p.locator('[data-seitenblatt="1"] [data-seitenzahl]'), p.locator('[data-k="text-band-seitenzahlen"]')
    await expect(zahl).to_have_text("1")
    await expect(schalter).to_have_attribute("aria-checked", "true")
    await expect(schalter).to_have_accessible_name("Seitenzahlen")
    await schalter.click()
    await expect(zahl).to_have_count(0)
    await expect(schalter).to_have_attribute("aria-checked", "false")
    await p.keyboard.press("Escape")
    await expect(einrichten).to_have_count(0)
    await expect(band.locator('[data-k="text-band-mehr"]')).to_be_focused()
    await p.reload(); await expect(papier).to_be_visible()
    await expect(papier).to_have_attribute("style", "top:0px;width:297mm;height:210mm")
    await expect(zahl).to_have_count(0)
    await p.screenshot(path=fotopfad("word-drucklayout.png"))
    schritt("Seite einrichten (Fenster unter „Mehr“): A4 quer mit schmalen Rändern ändert Papier und Satzspiegel, Seitenzahlen abschaltbar und gemerkt; kein Lineal, keine Doppelseite")

    async def exportieren(k_):
        await band.locator('[data-k="text-band-export"]').click()
        await expect(p.get_by_role("menu", name="Exportieren").get_by_role("menuitem")).to_have_text([re.compile("^Als Word speichern …"), re.compile("^Als PDF speichern …"), re.compile("^Drucken …")])
        await p.locator('[data-k="%s"]' % k_).click()

    await exportieren("text-band-docx")
    await expect(p.locator(".pb-toast")).to_contain_text("Das geht im Programmfenster von Publisher.")
    # Das PDF macht die Hülle aus dem Druckbogen: Sie bekommt die Maße des Blatts (hier A4 quer), nicht mehr die Seitenangaben.
    await p.evaluate("() => window.__PUBLISHER_ATTRAPPE__.werkstattAendern(w => { w.dialog = true; w.pdfDirekt = true; w.dialogWahl = { speichern: '/home/alex/Dokumente/Stadtklima im Quartier.pdf' }; })")
    await exportieren("text-band-pdf")
    await expect(p.locator(".pb-toast")).to_contain_text("Gespeichert: Stadtklima im Quartier.pdf")
    w = await p.evaluate("() => window.__PUBLISHER_ATTRAPPE__.werkstattLesen().dokument")
    assert w == {"id": "t-stadtklima", "format": "pdf", "breiteMm": 297, "hoeheMm": 210, "pfad": "/home/alex/Dokumente/Stadtklima im Quartier.pdf"}, w
    await expect(p.locator("[data-druckbogen]")).to_have_count(0)
    await exportieren("text-band-docx")
    await expect(p.locator(".pb-toast")).to_contain_text("Gespeichert: Stadtklima im Quartier.docx")
    dokument = "() => window.__PUBLISHER_ATTRAPPE__.werkstattLesen().dokument"
    w = await p.evaluate(dokument)
    assert w["format"] == "docx" and w["seite"] == {"format": "a4", "ausrichtung": "quer", "raender": "schmal", "seitenzahlen": False}, w
    # Mit eingeschalteten Seitenzahlen geht auch das ins Word-Dokument; F12 ist derselbe Weg.
    await werkzeug(p, "text-band-seite")
    await schalter.click()
    await expect(zahl).to_have_text("1")
    await p.keyboard.press("Escape")
    await expect(einrichten).to_have_count(0)
    await p.keyboard.press("F12")
    await warte_bis(lambda: p.evaluate("() => (window.__PUBLISHER_ATTRAPPE__.werkstattLesen().dokument.seite || {}).seitenzahlen"), True)
    w = await p.evaluate(dokument)
    assert w["format"] == "docx" and w["seite"] == {"format": "a4", "ausrichtung": "quer", "raender": "schmal", "seitenzahlen": True}, w
    schritt("Exportieren: PDF mit den Maßen des Blatts (aus dem Druckbogen), Word mit Format, Ausrichtung, Rändern und Seitenzahlen (an und aus, auch mit F12); ohne Dialog des Systems eine Meldung")

    assert not fehler, fehler[:3]
    await k.close()


async def dokumente_oeffnen_130(b, basis):
    """Dokumente öffnen (ab 1.3.0; app/dokumente.js): „Dokument öffnen …“ unter „Mehr“ und Dokumente, die
    das System übergibt („Öffnen mit“, Doppelklick). Jedes wird ein Text im Editor; dann fragt ein Fenster,
    ob das Original auch in die Bibliothek soll, und nennt darin, was nicht mitkam. „Nein“ und Esc nehmen
    nichts auf, dieselbe Datei öffnet ihren Text ohne neue Frage, und was nicht aufging, steht mit Grund da."""
    fehler = []
    k = await b.new_context(viewport={"width": 1440, "height": 900}, device_scale_factor=1, locale="de-DE")
    p = await k.new_page()
    p.on("pageerror", lambda e: fehler.append("Skriptfehler: " + str(e)))
    await p.goto(adresse(basis) + "?neu")
    await p.goto(adresse(basis, "schreibwerkstatt", "texte", "t-stadtklima"))
    await expect(p.locator(".ta-blatt")).to_be_visible()
    await bereit(p)
    frage = p.get_by_role("dialog", name="Auch in die Bibliothek aufnehmen?")
    toast = p.locator(".pb-toast")
    aufgenommen = "() => window.__PUBLISHER_ATTRAPPE__.werkstattLesen().aufgenommen || null"

    async def vorbereiten(feld, wert):
        await p.evaluate("([f, v]) => window.__PUBLISHER_ATTRAPPE__.werkstattAendern(w => { w.dialog = true; if (f === 'dialog') w.dialogWahl = { dokument: v }; else w.dokumente = v; })", [feld, wert])

    async def melden():
        # So meldet die Hülle, dass ein zweiter Start Dokumente übergeben hat.
        await p.evaluate("() => window.dispatchEvent(new Event('publisher-dokumente'))")

    brief = {"name": "Brief an Kim.docx", "titel": "Brief an Kim", "hinweise": [{"code": "kopf_fuss"}, {"code": "grafiken", "anzahl": 2}], "bloecke": [
        {"art": "ueberschrift", "text": "Liebe Kim", "daten": {"ebene": 1}}, {"art": "absatz", "text": "Herzliche Grüße von Alex Beispiel"}]}
    await werkzeug(p, "text-band-oeffnen")
    await expect(toast).to_contain_text("Das geht im Programmfenster von Publisher.")
    await vorbereiten("dialog", brief)
    await werkzeug(p, "text-band-oeffnen")
    await expect(frage).to_be_visible()
    await expect(frage).to_contain_text("„Brief an Kim.docx“ ist jetzt ein Text in Publisher. Die Datei selbst bleibt unverändert.")
    await expect(frage.locator("li")).to_have_text(["Kopf- und Fußzeilen.", re.compile("^2 Grafiken")])
    await expect(frage.get_by_role("button", name="Ja, aufnehmen")).to_be_focused()
    # Hinter der Frage steht der Text schon im Editor.
    await krumen_sind(p, "Alle Texte", titel="Brief an Kim")
    await expect(p.locator("[data-blatt] .ta-h1").first).to_have_text("Liebe Kim")
    await p.screenshot(path=fotopfad("dokument-frage.png"))
    await frage.get_by_role("button", name="Ja, aufnehmen").click()
    await expect(frage).to_have_count(0)
    await expect(toast).to_contain_text("Das Original liegt in der Bibliothek.")
    assert await p.evaluate(aufgenommen) == ["Brief an Kim.docx"]
    schritt("Dokument öffnen: ein neuer Text im Editor, dann die Frage nach der Bibliothek mit dem, was nicht mitkam; „Ja, aufnehmen“ nimmt das Original auf")

    # Vom System übergeben: von jeder Seite aus, auch wenn sie gerade erst lädt.
    notiz = {"name": "Notiz.odt", "titel": "Notiz", "bloecke": [{"art": "absatz", "text": "Nur eine Zeile."}]}
    await p.goto(adresse(basis, "bibliothek"))
    await expect(p.locator("h1.pb-seitentitel")).to_contain_text("Bibliothek")
    await vorbereiten("aussen", [notiz])
    await melden()
    await expect(frage).to_contain_text("„Notiz.odt“ ist jetzt ein Text in Publisher.")
    await expect(frage.locator("li")).to_have_count(0)
    await krumen_sind(p, "Alle Texte", titel="Notiz")
    await p.keyboard.press("Escape")
    await expect(frage).to_have_count(0)
    await vorbereiten("aussen", [brief])
    await p.goto(adresse(basis))
    await expect(toast).to_contain_text("„Brief an Kim.docx“ war schon geöffnet. Hier ist dein Text dazu.")
    await krumen_sind(p, "Alle Texte", titel="Brief an Kim")
    await expect(p.get_by_role("dialog")).to_have_count(0)
    schritt("Vom System übergeben: beim Start und im laufenden Publisher; eine bekannte Datei öffnet ihren Text ohne neue Frage, Esc nimmt nichts auf")

    grund = "Das Dokument ließ sich nicht lesen. Gibt es die Datei noch, und darfst du sie öffnen?"
    kaputt = [{"name": n, "fehler": grund} for n in ("Fort.docx", "Alt.doc")]
    await vorbereiten("aussen", kaputt[:1])
    await melden()
    await expect(toast).to_have_attribute("role", "alert")
    await expect(toast).to_contain_text("„Fort.docx“: Das Dokument ließ sich nicht lesen.")
    await vorbereiten("aussen", kaputt)
    await melden()
    nicht = p.get_by_role("dialog", name="Nicht geöffnet")
    await expect(nicht.locator("li")).to_have_text([re.compile("^„Fort.docx“: Das Dokument"), re.compile("^„Alt.doc“: Das Dokument")])
    await expect(nicht.get_by_role("button")).to_have_count(1)
    await p.keyboard.press("Escape")
    await expect(nicht).to_have_count(0)
    drei = [dict(brief, name="Eins.docx", titel="Eins"), dict(notiz, name="Zwei.rtf", titel="Zwei"), kaputt[0]]
    await vorbereiten("aussen", drei[:1])
    await melden()
    await expect(frage).to_contain_text("„Eins.docx“ ist jetzt ein Text in Publisher.")
    await expect(frage.locator("li").first).to_have_text("Kopf- und Fußzeilen.")
    await vorbereiten("aussen", drei[1:])
    await melden()
    await expect(frage).to_contain_text("2 Dokumente stehen jetzt unter „Alle Texte“.")
    await expect(frage.locator("li")).to_have_text(["„Eins.docx“: Kopf- und Fußzeilen.", re.compile("^„Eins.docx“: 2 Grafiken"), re.compile("^„Fort.docx“: Das Dokument")])
    await krumen_sind(p, "Alle Texte", titel="Zwei")
    await p.evaluate("() => P.setze({ anrede: 'sie' })")
    await expect(frage).to_contain_text("Möchten Sie die Originale auch in die Bibliothek legen?")
    await frage.get_by_role("button", name="Ja, aufnehmen").click()
    await expect(toast).to_contain_text("2 Originale liegen in der Bibliothek.")
    assert await p.evaluate(aufgenommen) == ["Eins.docx", "Zwei.rtf"]
    await p.goto(adresse(basis, "schreibwerkstatt", "texte"))
    for titel in ("Eins", "Zwei", "Notiz"):
        await expect(p.get_by_role("link", name=titel, exact=True).first).to_be_visible()
    schritt("Mehrere, auch nacheinander bei offener Frage: eine Frage für alle, was fehlt oder nicht aufging, mit dem Dateinamen")
    assert not fehler, fehler[:3]
    await k.close()


async def lesemodus_100(b, basis):
    """Mehr › Lesemodus (ab 1.0.0): nur der Text in einer Spalte, ohne Werkzeugleiste,
    Seitenleisten, Statusleiste und Knöpfe; nichts ist bearbeitbar. Schriftgröße und Seitenfarbe bleiben
    nach dem Neuladen. Esc führt zurück in den Editor, der Fokus steht auf „Mehr“. Bei 1024 px
    läuft nichts seitlich über."""
    fehler = []
    k = await b.new_context(viewport={"width": 1440, "height": 900}, device_scale_factor=1, locale="de-DE")
    p = await k.new_page()
    p.on("pageerror", lambda e: fehler.append("Skriptfehler: " + str(e)))
    await p.goto(adresse(basis) + "?neu")
    await p.evaluate("() => { localStorage.removeItem('publisher.editor.leseStufe'); localStorage.removeItem('publisher.editor.leseFarbe'); }")
    await p.goto(adresse(basis, "schreibwerkstatt", "texte", "t-stadtklima"))
    await expect(p.locator(".ta-blatt")).to_be_visible()
    await bereit(p)
    knopf = p.locator('[data-k="text-band-mehr"]')
    await werkzeug(p, "text-band-lesen")
    lese = p.locator('[data-k="text-lesemodus"]')
    await expect(lese).to_be_visible()
    await expect(p.locator('[data-k="text-lese-spalte"]')).to_be_focused()
    for weg in ('[data-k="text-band"]', ".ta-blatt", ".pb-statusleiste", ".pb-krumen", "#pb-nav", '[data-k="text-angaben-spalte"]', ".ta-plus", ".ta-griff", "[data-blockleiste]"):
        assert await p.locator(weg).count() == 0 or not await p.locator(weg).first.is_visible(), weg
    assert await lese.locator("[contenteditable='true']").count() == 0
    titel = await lese.locator("h1").inner_text()
    assert titel.strip(), "Titel fehlt"
    assert await lese.locator(".ta-p").count() > 0
    await expect(p.locator('[data-k="text-lese-dauer"]')).to_have_text(re.compile(r"^[\d.]+ Wörter · etwa \d+ Min\. Lesezeit$"))
    spalte = p.locator('[data-k="text-lese-spalte"]')
    vorher = await spalte.evaluate("e => getComputedStyle(e).zoom")
    await p.locator('[data-k="text-lese-groesser"]').click()
    await p.locator('[data-k="text-lese-farbe-sepia"]').click()
    await expect(p.locator('[data-k="text-lese-farbe-sepia"]')).to_have_attribute("aria-pressed", "true")
    await expect(p.locator(".ta-lese-flaeche")).to_have_attribute("data-lese-farbe", "sepia")
    schritt("Lesemodus: nur der Text, ohne Leisten und Knöpfe; Lesezeit, Schrift größer, Sepia")
    nachher = await spalte.evaluate("e => getComputedStyle(e).zoom")
    assert float(nachher) > float(vorher), (vorher, nachher)
    await p.screenshot(path=fotopfad("lesemodus-sepia-1440.png"))
    await p.locator('[data-k="text-lese-farbe-dunkel"]').click()
    await expect(p.locator(".ta-lese-flaeche")).to_have_attribute("data-lese-farbe", "dunkel")
    await p.screenshot(path=fotopfad("lesemodus-dunkel-1440.png"))
    await p.set_viewport_size({"width": 1024, "height": 768})
    ueber = await p.evaluate("() => [...document.querySelectorAll('[data-scroll]')].some(e => e.scrollWidth > e.clientWidth + 1) || document.documentElement.scrollWidth > innerWidth")
    assert not ueber, "Seitlicher Überlauf bei 1024 px"
    await p.screenshot(path=fotopfad("lesemodus-dunkel-1024.png"))
    schritt("Lesemodus dunkel, bei 1024 px ohne seitlichen Überlauf")
    await spalte.focus()
    await p.keyboard.press("Escape")
    await expect(lese).to_have_count(0)
    await expect(p.locator(".ta-blatt")).to_be_visible()
    await expect(knopf).to_be_focused()
    await expect(p.locator(".pb-krumen")).to_be_visible()
    # Größe und Farbe bleiben (je Gerät)
    await werkzeug(p, "text-band-lesen")
    await expect(p.locator(".ta-lese-flaeche")).to_have_attribute("data-lese-farbe", "dunkel")
    assert await spalte.evaluate("e => getComputedStyle(e).zoom") == nachher
    await p.locator('[data-k="text-lese-aus"]').click()
    await expect(lese).to_have_count(0)
    await expect(knopf).to_be_focused()
    assert not fehler, fehler[:3]
    await k.close()
    schritt("Esc und „Lesemodus beenden“ führen zurück in den Editor; Größe und Farbe bleiben")


async def werkzeugleiste_100(b, basis):
    """Die eine Werkzeugleiste (ab 1.0.0) bei 1440, 1280, 1024 und 390 px, für einen Beitrag, einen Text nur in
    der Schreibwerkstatt und eine Seite der Website, mit und ohne offene Seitenleisten, in vier Sprachen: Sie
    rollt nie (scrollWidth = clientWidth), und jede Funktion ist erreichbar, in der Leiste, in ihren Menüs,
    unter „Mehr“ oder in der Galerie. Eine Seite der Website zeigt nichts vom Druck; die Vorschau gibt es nur
    für Texte auf der Website. Was unter „Mehr“ gewandert ist, wirkt dort genauso."""
    fehler = []
    k = await b.new_context(viewport={"width": 1440, "height": 900}, device_scale_factor=1, locale="de-DE")
    p = await k.new_page()
    p.on("pageerror", lambda e: fehler.append("Skriptfehler: " + str(e)))
    p.on("console", lambda m: fehler.append("Konsole: " + m.text) if m.type == "error" else None)
    await p.goto(adresse(basis) + "?neu")
    await expect(p.locator(".pb-krumen")).to_be_visible()
    seite = await p.evaluate("() => Verbindung.befehl('texte_liste', {}).then(l => l.find(x => x.ort === 'seite').id)")
    hier = await p.evaluate("() => Verbindung.befehl('texte_liste', {}).then(l => l.find(x => x.ort !== 'seite' && x.ort !== 'beitrag').id)")

    async def oeffnen(tid):
        await p.goto(adresse(basis, "schreibwerkstatt", "texte", tid))
        await expect(p.locator(".ta-blatt")).to_be_visible()

    zahl = {}
    for breite, hoehe in ((1440, 900), (1280, 800), (1024, 768), (390, 844)):
        await p.set_viewport_size({"width": breite, "height": hoehe})
        handy = breite < 768
        for tid, art in (("t-stadtklima", "Beitrag"), (hier, "Text"), (seite, "Seite")):
            await oeffnen(tid)
            await p.locator("[data-blatt] .ta-p").first.focus()
            da = await leiste_pruefen_breite(p, "%s %d px" % (art, breite), seite=art == "Seite", handy=handy)
            zahl[(breite, art)] = len(da)
            if not handy:
                assert ("text-vorschau" in da) == (art != "Text"), (breite, art, "Vorschau", da)
            await expect(p.locator('[data-k="text-ansicht-einzeln"]')).to_have_count(0 if handy or art == "Seite" else 1)
            await ohne_waagrecht(p, breite, "%s %d px" % (art, breite))
    # Am Computer stehen alle Knöpfe da, auch bei 1024 px (dort ohne die Wörter daneben).
    assert all(zahl[(x, "Beitrag")] == len(LEISTE_1440) for x in (1440, 1280, 1024)), zahl

    # Lädt bei offenem Menü eine Schrift, misst die Leiste sich neu. Das Menü zählt dabei nicht mit, sonst
    # räumte sie alles nach „Mehr“ und bliebe so.
    for breite, hoehe in ((1280, 800), (390, 844)):
        await p.set_viewport_size({"width": breite, "height": hoehe})
        await oeffnen("t-stadtklima")
        vorher = await leiste_messen(p, "%d px vor dem Menü" % breite)
        await p.locator('[data-k="text-band-mehr"]').click()
        await expect(p.locator('.pb-menue [data-k="text-band-lesen"]')).to_be_visible()
        await p.evaluate("() => { Object.defineProperty(document.fonts, 'status', { value: 'probe', configurable: true }); P.planen(); }")
        assert await leiste_messen(p, "%d px, Menü offen" % breite) == vorher, (breite, "Leiste räumt sich leer", vorher)
        await p.keyboard.press("Escape")
        await expect(p.locator(".pb-menue:visible")).to_have_count(0)
        assert await leiste_messen(p, "%d px, Menü zu" % breite) == vorher, (breite, "Leiste bleibt leer", vorher)
        await p.evaluate("() => { delete document.fonts.status; }")
    schritt("Werkzeugleiste bei 1440, 1280, 1024 und 390 px (Beitrag, Text, Seite der Website): rollt nicht, nichts überdeckt, jede Funktion erreichbar, Menüs im Bild, auch wenn bei offenem Menü eine Schrift lädt; bei Seiten nichts vom Druck, Vorschau nur für Texte auf der Website")

    # Beide Seitenleisten offen: Die Leiste wird schmaler und gibt Knöpfe nach „Mehr“ ab, dort wirken sie.
    for breite in (1280, 1024):
        await p.set_viewport_size({"width": breite, "height": 800})
        await oeffnen("t-stadtklima")
        for klappe in ("nav-klappe", "text-kontext-knopf"):
            x = p.locator('[data-k="%s"]' % klappe)
            if await x.get_attribute("aria-expanded") == "false":
                await x.click()
        absatz = p.locator("[data-blatt] .ta-p").first
        if breite == 1280:
            await absatz.click()
            await leiste_pruefen_breite(p, "1280 px, beide Seitenleisten offen")
            await absatz.click()
            await werkzeug(p, "text-band-unterstrichen")
            await expect(absatz).to_be_focused()
        else:
            await leiste_pruefen_breite(p, "1024 px, beide Seitenleisten offen")
    for sprache in ("en", "fr", "es", "de"):
        await p.evaluate("l => P.setze({ sprache: l })", sprache)
        # Beim Wechsel der Breite zeichnet die Leiste sich neu; ihre Namen stehen in jeder Sprache da.
        for breite in (1440, 1024, 390):
            await p.set_viewport_size({"width": breite, "height": 800})
            await bereit(p)
            m = await p.locator('[data-k="text-band"]').evaluate("l => [l.scrollWidth, l.clientWidth, Math.max(...[...l.querySelectorAll('button')].filter(x => x.getClientRects().length).map(x => x.getBoundingClientRect().right)), innerWidth, l.innerText]")
            assert m[0] == m[1] and m[2] <= m[3] + 0.5 and not re.search(r"\b(wl|band|text)\.[a-z]", m[4]), (sprache, breite, m)
    assert not fehler, fehler[:3]
    schritt("Werkzeugleiste mit beiden offenen Seitenleisten (1280 und 1024 px) und in vier Sprachen (1440, 1024, 390 px): rollt nicht; was unter „Mehr“ steht, wirkt dort genauso")
    await k.close()


async def ruhiger_start_100(b, basis):
    """Ruhiger Start (ab 1.0.0): Beim ersten Öffnen sind im Editor beide Seitenleisten zu; was man aufklappt,
    merkt sich das Gerät, und außerhalb des Editors steht die Navigation wie immer. Ein neuer Text ist ein
    Titel und ein leerer Absatz, darunter sagt eine leise Zeile, wo er erscheint. Ein geleerter Titel wird
    gespeichert (als „Ohne Titel“, denn jeder Text braucht im Kern einen Namen) und kommt nicht zurück."""
    fehler = []
    k = await b.new_context(viewport={"width": 1440, "height": 900}, device_scale_factor=1, locale="de-DE")
    p = await k.new_page()
    p.on("pageerror", lambda e: fehler.append("Skriptfehler: " + str(e)))
    await p.goto(adresse(basis) + "?neu")
    nav, angaben = p.locator("nav.pb-nav"), p.locator("aside.pb-rleiste")
    klappe, knopf = p.locator('[data-k="nav-klappe"]'), p.locator('[data-k="text-kontext-knopf"]')
    await p.goto(adresse(basis, "schreibwerkstatt", "texte"))
    await expect(p.locator(".tx-zeile").first).to_be_visible()
    await expect(nav).not_to_have_attribute("data-zu", "1")
    await p.locator('[data-k="tx-oeffnen-t-stadtklima"]').click()
    await expect(p.locator(".ta-blatt")).to_be_visible()
    await expect(nav).to_have_attribute("data-zu", "1")
    await expect(angaben).to_have_attribute("data-zu", "1")
    # Das Blatt steht in der Mitte des Fensters.
    bl = await kasten(p.locator(".ta-blatt-rahmen"))
    assert abs(bl["x"] + bl["width"] / 2 - 720) <= 10, ("Blatt mittig", bl)
    # Wer den Editor verlässt, findet die Navigation wie zuvor.
    await p.goto(adresse(basis, "schreibwerkstatt", "texte"))
    await expect(nav).not_to_have_attribute("data-zu", "1")
    await p.goto(adresse(basis, "schreibwerkstatt", "texte", "t-stadtklima"))
    await expect(nav).to_have_attribute("data-zu", "1")
    # Aufgeklappt bleibt aufgeklappt, auch nach dem Neuladen und bei einem anderen Text.
    await knopf.click()
    await expect(angaben).not_to_have_attribute("data-zu", "1")
    await klappe.click()
    await expect(nav).not_to_have_attribute("data-zu", "1")
    await p.reload()
    await expect(p.locator(".ta-blatt")).to_be_visible()
    await expect(nav).not_to_have_attribute("data-zu", "1")
    await expect(angaben).not_to_have_attribute("data-zu", "1")
    await p.goto(adresse(basis, "schreibwerkstatt", "texte", "t-glossar"))
    await expect(p.locator(".ta-blatt")).to_be_visible()
    await expect(nav).not_to_have_attribute("data-zu", "1")
    await expect(angaben).not_to_have_attribute("data-zu", "1")
    await knopf.click()
    await expect(angaben).to_have_attribute("data-zu", "1")
    await p.reload()
    await expect(p.locator(".ta-blatt")).to_be_visible()
    await expect(angaben).to_have_attribute("data-zu", "1")
    schritt("Ruhiger Start: beide Seitenleisten im Editor beim ersten Öffnen zu, das Blatt mittig; aufgeklappt und wieder zugeklappt merkt sich das Gerät, außerhalb des Editors bleibt die Navigation offen")

    await p.goto(adresse(basis, "schreibwerkstatt", "texte"))
    await p.locator('[data-k="tx-neu"]').click()
    titel = p.locator(".ta-blatt .ta-titel")
    await expect(titel).to_be_focused()
    await expect(p.locator("[data-blatt] [data-bid]")).to_have_count(1)
    await expect(p.locator("[data-blatt] .ta-p")).to_have_count(1)
    ort = p.locator('[data-k="text-ort"]')
    await expect(ort).to_have_text("Nur in der SchreibwerkstattÄndern")
    # „Ohne Titel“ ist kein geschriebenes Wort.
    await expect(p.locator('[data-k="text-woerter"]')).to_have_text("0 Wörter")
    await p.keyboard.type("Innenhof")
    await expect(p.locator('[data-k="text-woerter"]')).to_have_text("1 Wort")
    # Der Titel steht im Blatt und in der Kopfzeile, sonst nirgends.
    await expect(p.locator(".pb-krumen .pb-kopf-titel")).to_have_text("Innenhof")
    await warte_auf(p, "z.texte.some(t => t.titel === 'Innenhof')")
    tid = await p.evaluate("() => location.pathname.split('/').pop()")
    # Enter im Titel führt in den Absatz.
    await p.keyboard.press("Enter")
    await expect(p.locator("[data-blatt] .ta-p").first).to_be_focused()
    # Die leise Zeile öffnet die Karte „Veröffentlichung“ in der rechten Seitenleiste.
    await ort.click()
    await expect(p.locator('[data-k="text-ang-ort-klappe"]')).to_have_attribute("aria-expanded", "true")
    await expect(p.locator('[data-k="ei-ort"]')).to_be_visible()
    # Geleert: gespeichert als „Ohne Titel“, der alte Titel kommt nicht zurück.
    await titel.click()
    await p.keyboard.press("Control+a")
    await p.keyboard.press("Delete")
    await expect(titel).to_have_text("")
    await warte_auf(p, "z.texte.find(t => t.id === '%s').titel !== 'Innenhof'" % tid)
    assert (await p.evaluate("id => Verbindung.befehl('text_lesen', { id }).then(x => x.titel)", tid)) == "Ohne Titel"
    await expect(p.locator(".ta-speicher-aktionen")).to_have_attribute("data-zustand", "gespeichert")
    await expect(p.locator('[data-k="text-speichern"]')).to_have_text("Speichern")
    await expect(titel).to_have_text("")
    await p.reload()
    await expect(p.locator(".ta-blatt")).to_be_visible()
    await expect(p.locator(".pb-krumen .pb-kopf-titel")).to_have_text("Ohne Titel")
    assert "Innenhof" not in await p.locator("main").inner_text(), "der alte Titel kam zurück"
    assert not fehler, fehler[:3]
    schritt("Neuer Text: Titel (Fokus) und ein leerer Absatz, darunter leise der Ort (öffnet „Veröffentlichung“); ein geleerter Titel wird gespeichert und kommt nicht zurück")
    await k.close()


async def einfuegen_100(b, basis):
    """Ein Weg zum Einfügen (ab 1.0.0): „/“ am Anfang eines leeren Absatzes öffnet die Liste an der
    Schreibmarke. „/tab“ filtert auf die Tabelle, Enter fügt sie an die Stelle des Absatzes ein, der Fokus
    steht in ihr. Pfeile wählen, Esc schließt und lässt den Text stehen, ein Klick fügt ebenso ein; ein „/“
    mitten im Text öffnet nichts. „+“ und „Einfügen“ öffnen dieselbe Galerie, jeder Eintrag steht einmal da."""
    fehler = []
    k = await b.new_context(viewport={"width": 1280, "height": 800}, device_scale_factor=1, locale="de-DE")
    p = await k.new_page()
    p.on("pageerror", lambda e: fehler.append("Skriptfehler: " + str(e)))
    await p.goto(adresse(basis) + "?neu")
    await p.goto(adresse(basis, "schreibwerkstatt", "texte"))
    await p.locator('[data-k="tx-neu"]').click()
    await expect(p.locator(".ta-blatt .ta-titel")).to_be_focused()
    await p.keyboard.type("Einfügen")
    await p.keyboard.press("Enter")
    absatz, liste = p.locator("[data-blatt] .ta-p"), p.locator("#ta-schnell")
    await expect(absatz.first).to_be_focused()
    await p.keyboard.type("/")
    await expect(liste).to_be_visible()
    alle = await liste.get_by_role("option").count()
    assert alle > 10, alle
    # Die Liste steht an der Schreibmarke im Bild, der Fokus bleibt im Absatz.
    await expect(absatz.first).to_be_focused()
    kb, ab = await kasten(liste), await kasten(absatz.first)
    assert kb["y"] >= ab["y"] and kb["y"] + kb["height"] <= 800 and kb["x"] >= ab["x"] - 24, ("Liste an der Schreibmarke", kb, ab)
    await expect(liste.locator('[aria-selected="true"]')).to_have_count(1)
    await p.keyboard.type("tab")
    await expect(liste.get_by_role("option")).to_have_text(["Tabelle"])
    await p.screenshot(path=fotopfad("einfuegen-liste.png"))
    await p.keyboard.press("Enter")
    await expect(liste).to_have_count(0)
    await expect(p.locator("[data-blatt] .ta-tabelle")).to_have_count(1)
    await expect(absatz).to_have_count(0)
    assert await p.evaluate("() => !!document.activeElement.closest('.ta-tabelle')"), "Fokus in der Tabelle"
    assert "/tab" not in await p.locator("[data-blatt]").inner_text()
    schritt("„/“ öffnet die Liste an der Schreibmarke, „/tab“ filtert auf die Tabelle, Enter fügt sie an die Stelle des Absatzes ein (Fokus darin)")

    # Ein Absatz unter dem Baustein (Strg+Enter in einem Baustein); Pfeile und Esc.
    await p.keyboard.press("Control+Enter")
    await expect(absatz).to_have_count(1)
    await expect(absatz.first).to_be_focused()
    await p.keyboard.type("/")
    gewaehlt = liste.locator('[aria-selected="true"]')
    erster = await gewaehlt.inner_text()
    await p.keyboard.press("ArrowDown")
    await expect(gewaehlt).not_to_have_text(erster)
    await p.keyboard.press("ArrowUp")
    await expect(gewaehlt).to_have_text(erster)
    await p.keyboard.type("bil")
    await expect(gewaehlt).to_have_text("Bild")
    await p.keyboard.press("Escape")
    await expect(liste).to_have_count(0)
    await expect(absatz.first).to_have_text("/bil")
    await expect(absatz.first).to_be_focused()
    # Weiterschreiben öffnet sie nicht wieder; ein „/“ mitten im Text auch nicht.
    await p.keyboard.type("der und/oder")
    await expect(liste).to_have_count(0)
    await expect(absatz.first).to_have_text("/bilder und/oder")
    # Passt nichts, verschwindet die Liste, und Enter bleibt Enter.
    await p.keyboard.press("Enter")
    await expect(absatz).to_have_count(2)
    await p.keyboard.type("/zzz")
    await expect(liste.locator("[role=option]")).to_have_count(0)
    await p.keyboard.press("Enter")
    await expect(absatz).to_have_count(3)
    # Ein Klick fügt ebenso ein.
    await p.keyboard.type("/zit")
    await liste.get_by_role("option").first.click()
    await expect(p.locator('[data-blatt] [data-art="zitat"]')).to_have_count(1)
    schritt("„/“-Liste: Pfeile wählen, Esc lässt den Text stehen, ohne Treffer bleibt Enter Enter, ein „/“ mitten im Text öffnet nichts, ein Klick fügt ein")

    # Dieselbe Galerie aus der Leiste und mit „+“; jeder Eintrag steht einmal darin.
    await p.keyboard.press("Enter")
    plus = p.locator('[data-k^="text-plus-"]:visible').first
    await plus.click()
    galerie = p.get_by_role("dialog", name="Einfügen")
    await expect(galerie).to_be_visible()
    eintraege = []
    for reiter in await galerie.get_by_role("tab").all():
        await reiter.click()
        await expect(reiter).to_have_attribute("aria-selected", "true")
        await expect(galerie.locator(".abs-muster").first).to_be_visible()
        eintraege += await galerie.locator(".abs-muster").evaluate_all("l => l.map(x => x.dataset.k)")
    assert len(eintraege) == len(set(eintraege)) and len(eintraege) >= alle, (len(eintraege), alle)
    await p.keyboard.press("Escape")
    await expect(galerie).to_have_count(0)
    await p.locator('[data-k="text-baustein"]').click()
    await expect(galerie).to_be_visible()
    await p.locator('[data-k="text-palette-tab-text"]').click()
    vorher = await absatz.count()
    await p.locator('[data-k="text-baustein-infokasten"]').click()
    await expect(p.locator('[data-blatt] [data-art="infokasten"]')).to_have_count(1)
    # Der leere Absatz ist durch den Infokasten ersetzt.
    await expect(absatz).to_have_count(vorher - 1)
    assert not fehler, fehler[:3]
    schritt("„+“ und „Einfügen“ öffnen dieselbe Galerie, jeder Eintrag steht einmal darin; der gewählte Baustein ersetzt den leeren Absatz")
    await k.close()


TEILE = [texte_kopf_032, editor_handy_032, einordnung_und_medienfilter, einordnung_beim_speichern, website_uebersicht_050, schreiben_050, textkacheln_051, papierkorb_0190, werkzeugleiste_100, ruhiger_start_100, einfuegen_100, word_100, dokumente_oeffnen_130, lesemodus_100]
