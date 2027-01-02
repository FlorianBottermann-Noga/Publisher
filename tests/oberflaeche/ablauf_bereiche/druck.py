"""Bereich „druck“: Das Drucklayout der Schreibwerkstatt ist der Satz, der gedruckt wird (ab 1.0.0).

Vier Nachweise an einem langen Text (Absätze über mehrere Seiten, Überschriften, Liste, Tabelle, Bild,
Zitat, erzwungener Seitenumbruch), mit der Attrappe statt des Kerns:

1. Ein Absatz, der über das Seitenende reicht, läuft zeilengenau auf der nächsten Seite weiter
   (`drucklayout_satz_100`), dazu die Umbruchregeln (`umbruchregeln_100`).
2. Der Druckbogen hat so viele Blätter wie die Ansicht Seiten, und unter `media="print"` steht jedes
   Wort auf demselben Blatt an derselben Stelle wie in der Seitenansicht bei 100 % (`druckbogen_100`).
3. Das PDF der Engine (`page.pdf` mit der Papiergröße aus dem CSS) hat so viele Seiten wie die Ansicht
   (`druckbogen_100`).
4. Kein Bedienelement ändert eine Höhe: Seitenzahl und Lage aller Wörter sind gleich, welcher Block
   auch gewählt ist (`bloecke_ohne_bedienelemente_100`).

Gemessen wird in Chromium. Die Maße (Punkt, Papier, Ränder) stehen in docs/EDITOR.md („Satzspiegel“).
Jeder Teil läuft in eigenen Browserkontexten: `python3 tests/oberflaeche/ablauf.py --nur druck`.
"""
import re
from playwright.async_api import expect
from .gemeinsam import adresse, angaben_oeffnen, bereit, fotopfad, schritt, werkzeug

# 1 pt = 4/3 px; A4 = 210 × 297 mm; normale Ränder 70,85 pt (oben, links, rechts) und 56,7 pt (unten).
MM = 96 / 25.4
A4 = (210 * MM, 297 * MM)
RAND_OBEN = RAND_LINKS = 70.85 * 4 / 3
SPIEGEL_B, SPIEGEL_H = 604.796875, 952.46875
ZEILE = 22  # 16,5 pt

SATZ = ("Die Messreihe im Quartier zeigt, wie stark Bäume, Wasserflächen und helle Dächer die Nächte kühlen, und sie belegt zugleich, "
        "dass einzelne Straßenzüge die Wärme des Tages bis weit in die Morgenstunden halten. ")


def langes_dokument():
    """Ein Text über mehrere Seiten mit allen Blockarten des Auftrags; die Namen sind erfunden."""
    l = []

    def b(art, text, daten=None):
        l.append({"art": art, "text": text, "daten": daten or {}})
    b("ueberschrift", "1 Einleitung", {"ebene": 1})
    for i in range(4):
        b("absatz", ("Absatz %d. " % (i + 1)) + SATZ * 5)
    b("ueberschrift", "2 Methode", {"ebene": 2})
    b("liste", "Vierzehn Sensoren im Zehn-Minuten-Takt, verteilt auf Parks, Plätze und enge Straßen des Quartiers, dazu zwei Stationen im Umland als Vergleich")
    b("liste", "Mobile Messfahrten in drei Strahlungsnächten")
    b("zitat", "Kaum erträglich waren die Nächte im Juli; wir haben die Fenster geschlossen gehalten und trotzdem kaum geschlafen.", {"von": "Kim Beispiel, Bahnhofstraße"})
    b("tabelle", "Ort\tTemperatur\tAbweichung\nStadtpark\t18,2 °C\t−3,1 K\nMarktplatz\t21,3 °C\t0 K\nBahnhofstraße\t22,0 °C\t+0,7 K")
    b("abbildung", "Karte des Messnetzes mit vierzehn Stationen", {"medien": "m-karte", "alt": "Karte des Messnetzes"})
    for i in range(5):
        b("absatz", ("Absatz %d. " % (i + 5)) + SATZ * 6)
    b("umbruch", "")
    b("ueberschrift", "3 Ergebnisse", {"ebene": 2})
    b("infokasten", "Parks mit mehr als zwei Hektar Fläche kühlen in den Messnächten deutlich schneller ab als dicht bebaute Quartiere.")
    b("bild_text", "Der Stadtpark am frühen Morgen: Hier lag die Temperatur im Mittel 3,1 K unter dem Wert am Marktplatz.", {"medien": "m-karte", "alt": "Stadtpark"})
    b("spalten", "Links stehen die Werte der Parks und Plätze.", {"rechts": "Rechts stehen die Werte der engen Straßen."})
    for i in range(6):
        b("absatz", ("Absatz %d. " % (i + 10)) + SATZ * 4)
    b("ueberschrift", "4 Ausblick", {"ebene": 3})
    b("abbildung", "", {})
    b("absatz", "Sam Beispiel wertet die Reihe im Winter erneut aus.")
    b("absatz", "")
    return l


def regel_dokument():
    """Ein Text, der die Umbruchregeln gezielt trifft: eine Überschrift, die mit zwei Zeilen ihres Absatzes
    nicht mehr auf die Seite passt, eine Tabelle über das Seitenende, ein Bild und ein Kasten, die nicht
    mehr passen, und ein erzwungener Seitenumbruch. Einzeilige Absätze („Zeile n.“) füllen die Seiten:
    Jeder ist 16,5 pt hoch und hat 6 pt Abstand danach."""
    l = []

    def b(art, text, daten=None):
        l.append({"art": art, "text": text, "daten": daten or {}})

    def zeilen(n, name):
        for i in range(n):
            b("absatz", "%s %d." % (name, i + 1))
    zeilen(27, "Zeile")
    b("ueberschrift", "Überschrift am Seitenende", {"ebene": 2})
    b("absatz", "Der Absatz zur Überschrift. " + SATZ * 2)
    b("tabelle", "Nr.\tOrt\tWert\n" + "\n".join("%d\tStation %d\t%d,5 °C" % (i, i, 17 + i % 6) for i in range(1, 30)))
    zeilen(18, "Füllzeile")
    b("abbildung", "Ein Bild, das nicht mehr auf die Seite passt", {"medien": "m-karte", "alt": "Karte"})
    b("absatz", "Nach dem Bild.")
    b("umbruch", "")
    b("ueberschrift", "Nach dem Seitenumbruch", {"ebene": 1})
    zeilen(26, "Schlusszeile")
    b("infokasten", "Ein Kasten, der als Ganzes auf die nächste Seite rückt. " + SATZ * 2)
    b("absatz", "Ende.")
    return l


LANGWORT = "Quartiersklimamessreihenauswertungsprotokollsammelband"


def abstand_dokument():
    """Ein Text, dessen Seiten bis auf weniger als den Abstand nach dem letzten Block gefüllt sind. Der Titel
    braucht 54 px, jeder einzeilige Absatz 22 px und 8 px Abstand danach; der Absatz aus acht langen Wörtern
    (zwei passen nie in eine Zeile) hat genau acht Zeilen. Seite 1 endet so 2,47 px, Seite 2 und 3 enden
    0,47 px vor dem Ende des Satzspiegels (952,47 px)."""
    l = []

    def b(art, text):
        l.append({"art": art, "text": text, "daten": {}})
    for i in range(24):
        b("absatz", "Zeile %d." % (i + 1))
    b("absatz", " ".join([LANGWORT] * 8))
    for i in range(32):
        b("absatz", "Folgezeile %d." % (i + 1))
    b("umbruch", "")
    for i in range(32):
        b("absatz", "Schlusszeile %d." % (i + 1))
    return l


# Wörter mit Seite und Lage relativ zum Blatt. schirm(): aus dem Fluss der Seitenansicht, gemessen am weißen
# Blatt dahinter (die Seiten stehen untereinander, im Ersatzweg alter Engines nebeneinander); druck(): aus den Blättern des Druckbogens, je Blatt nur, was im Blatt liegt. bloecke(): die
# Teilstücke jedes Blocks je Seite, relativ zum Satzspiegel.
MESS_JS = """() => {
  function woerter(wurzel, fn) {
    const w = document.createTreeWalker(wurzel, NodeFilter.SHOW_TEXT);
    for (let n = w.nextNode(); n; n = w.nextNode()) {
      if (n.parentElement.closest('[data-bedien], button, select, option, .ta-seitenzahl')) continue;
      const re = /\\S+/g; let m;
      while ((m = re.exec(n.data))) {
        const r = document.createRange(); r.setStart(n, m.index); r.setEnd(n, m.index + m[0].length);
        const l = r.getClientRects();
        if (l.length) fn(m[0], l[0]);
      }
    }
  }
  function fluss() {
    const f = document.querySelector('[data-fluss]'), papier = f.parentNode, fr = f.getBoundingClientRect(), quer = papier.dataset.stapel === 'quer';
    const sc = new DOMMatrix(getComputedStyle(papier).transform).a, b = [...papier.querySelectorAll('[data-seitenblatt]')].map(x => x.getBoundingClientRect());
    const weite = b.length > 1 ? (quer ? b[1].left - b[0].left : b[1].top - b[0].top) : 1e9;
    return { f, papier, sc, b, ml: fr.left - b[0].left, mt: fr.top - b[0].top, seite: r => Math.max(0, Math.floor(((quer ? r.left - fr.left : r.top - fr.top) + 20 * sc) / weite)) };
  }
  window.__mess = {
    schirm() {
      const m = fluss(), l = [];
      woerter(m.f, (wort, r) => { const c = m.seite(r); l.push([c + 1, wort, (r.left - m.b[c].left) / m.sc, (r.top - m.b[c].top) / m.sc]); });
      const zahlen = m.b.map((b, i) => { const z = m.papier.querySelector('[data-seitenblatt="' + (i + 1) + '"] [data-seitenzahl]'), zr = z && z.getBoundingClientRect(); return z ? [z.textContent, (zr.left - b.left + zr.width / 2) / m.sc, (zr.top - b.top) / m.sc] : null; });
      return { seiten: +m.papier.dataset.seiten, blaetter: m.b.length, seite: +m.papier.dataset.seite, sc: m.sc, woerter: l, papier: [m.b[0].width / m.sc, m.b[0].height / m.sc], luecke: m.b.length > 1 ? (m.b[1].top - m.b[0].bottom) / m.sc : 0, zahlen, zahl: zahlen[0] };
    },
    druck() {
      const blaetter = [...document.querySelectorAll('[data-druckbogen] [data-druckblatt]')], l = [], masse = [], zahlen = [];
      blaetter.forEach((b, i) => {
        const br = b.getBoundingClientRect(); masse.push([br.width, br.height]);
        woerter(b.querySelector('.ta-fluss'), (wort, r) => { if (r.left >= br.left - 0.5 && r.right <= br.right + 0.5) l.push([i + 1, wort, r.left - br.left, r.top - br.top]); });
        const z = b.querySelector('.ta-seitenzahl'); if (z) { const zr = z.getBoundingClientRect(); zahlen.push([z.textContent, zr.left - br.left + zr.width / 2, zr.top - br.top]); }
      });
      const bogen = document.querySelector('[data-druckbogen]'), app = document.querySelector('#app'), cs = e => getComputedStyle(e);
      return { seiten: blaetter.length, woerter: l, masse, zahlen,
        bedien: bogen.querySelectorAll('[data-bedien], [contenteditable], [id], [data-k], [data-bid], [spellcheck], .ta-griffe, .ta-umbruch, .ta-blockleiste').length,
        appAus: cs(app).display, bogenAn: cs(bogen).display, rand: [cs(document.body).margin, cs(document.body).padding, cs(document.documentElement).margin, cs(document.documentElement).padding],
        breit: document.documentElement.scrollWidth, platzhalter: [...bogen.querySelectorAll('.ta-ed:empty')].map(e => getComputedStyle(e, '::before').content),
        seitenregel: [...document.head.querySelectorAll('style')].map(s => s.textContent).filter(x => x.includes('@page')) };
    },
    bloecke() {
      const m = fluss(), aus = [];
      const teile = e => [...e.getClientRects()].map(r => { const c = m.seite(r), oben = m.b[c].top + m.mt; return [c + 1, (r.top - oben) / m.sc, (r.bottom - oben) / m.sc]; });
      [...m.f.children].forEach(e => {
        if (!e.matches('.ta-titel, .ta-zeile')) return;
        aus.push({ id: e.dataset.bid || 'titel', art: e.dataset.art || 'titel', text: e.textContent.trim().slice(0, 40), teile: teile(e), nach: parseFloat(getComputedStyle(e).marginBottom),
          reihen: [...e.querySelectorAll('.ta-tzeile')].map(teile) });
      });
      return aus;
    },
    absatz(id) {
      const m = fluss(), e = m.f.querySelector('[data-bid="' + id + '"] .ta-ed'), l = [];
      woerter(e, (wort, r) => { const c = m.seite(r), oben = m.b[c].top + m.mt; l.push([wort, c + 1, (r.top - oben) / m.sc, (r.bottom - oben) / m.sc]); });
      return { text: e.textContent, woerter: l };
    },
    seiteVon(sel) { const m = fluss(), e = document.querySelector(sel), r = e && e.getClientRects()[0]; return r ? m.seite(r) + 1 : 0; },
    // Die Seite der Schreibmarke und ob sie in der Fläche zu sehen ist. An einem weichen Zeilenende gilt die obere
    // Zeile, mit `unten` die Zeile, in der das nächste Zeichen steht.
    marke(unten) {
      const m = fluss(), s = getSelection(), r = document.createRange(), n = s.focusNode, f = document.querySelector('[data-flaeche]').getBoundingClientRect();
      r.setStart(n, s.focusOffset); r.collapse(true);
      if (unten && n.nodeType === 3 && s.focusOffset < n.length) r.setEnd(n, s.focusOffset + 1);
      const l = r.getClientRects()[0] || document.activeElement.getClientRects()[0];
      return [m.seite(l) + 1, l.top >= f.top - 1 && l.bottom <= f.bottom + 1];
    }
  };
}"""


async def oeffnen(b, basis, bloecke, titel, ansicht="einzeln", breite=1440, hoehe=900):
    """Legt den Text an und öffnet ihn im Editor (Drucklayout); gibt Kontext, Seite, Kennung und die Liste der Skriptfehler zurück."""
    fehler = []
    k = await b.new_context(viewport={"width": breite, "height": hoehe}, device_scale_factor=1, locale="de-DE")
    p = await k.new_page()
    p.on("pageerror", lambda e: fehler.append("Skriptfehler: " + str(e)))
    p.on("console", lambda m: fehler.append("Konsole: " + m.text) if m.type == "error" else None)
    await p.goto(adresse(basis) + "?neu")
    await expect(p.locator(".pb-app")).to_be_visible()
    tid = await p.evaluate("async (a) => (await Verbindung.befehl('text_anlegen', { titel: a[0], bloecke: a[1] })).id", [titel, bloecke])
    await p.evaluate("a => localStorage.setItem('publisher.editor.ansicht', a)", ansicht)
    await p.goto(adresse(basis, "schreibwerkstatt", "texte", tid))
    await expect(p.locator("[data-blatt]")).to_be_visible()
    await p.evaluate("() => document.fonts.ready.then(() => true)")
    await bereit(p)
    await p.evaluate(MESS_JS)
    return k, p, tid, fehler


async def hundert(p):
    """Zoom 100 %: Minus und Plus rechnen vom angezeigten Zoom aus auf volle Zehner."""
    wert = p.locator('[data-k="text-zoom-wert"]')
    for _ in range(12):
        ist = await wert.inner_text()
        if ist == "100 %" and "scale(1)" in await p.locator("[data-papier]").get_attribute("style"):
            break
        # Über 100 % (auch eingepasst auf 100 bis 104 %) erst kleiner, sonst größer; jeder Schritt landet auf einem vollen Zehner.
        await p.locator('[data-k="text-zoom-%s"]' % ("raus" if int(ist.split()[0]) >= 100 else "rein")).click()
        await expect(wert).not_to_have_text(ist)
    await expect(wert).to_have_text("100 %")
    await expect(p.locator("[data-papier]")).to_have_attribute("style", re.compile(r"scale\(1\)"))


async def zur_seite(p, n):
    """Rollt zur Seite n: Ihr Blatt steht in der Mitte der Fläche, und die Statusleiste nennt sie."""
    await p.evaluate("n => document.querySelector('[data-seitenblatt=\"' + n + '\"]').scrollIntoView({ block: 'center', inline: 'center' })", n)
    await expect(p.locator("[data-papier]")).to_have_attribute("data-seite", str(n))


async def marke_auf(p, n, unten=False):
    """Die Schreibmarke steht auf Seite n und ist zu sehen."""
    try:
        await p.wait_for_function("a => { const m = __mess.marke(a[1]); return m[0] === a[0] && m[1]; }", arg=[n, unten], timeout=5000)
    except Exception:
        raise AssertionError(("Schreibmarke auf Seite %d im Blick" % n, await p.evaluate("u => __mess.marke(u)", unten)))


async def zur_seite_von(p, sel):
    n = await p.evaluate("s => __mess.seiteVon(s)", sel)
    assert n >= 1, ("nicht im Fluss", sel)
    await zur_seite(p, n)
    return n


def gleich(a, b, grenze, wo):
    """Zwei Messungen: dieselben Wörter auf denselben Seiten an denselben Stellen (Abstand höchstens grenze px)."""
    assert len(a) == len(b), (wo, "Zahl der Wörter", len(a), len(b))
    weit = 0.0
    for x, y in zip(a, b):
        assert x[0] == y[0] and x[1] == y[1], (wo, "anderes Wort oder andere Seite", x, y)
        abstand = max(abs(x[2] - y[2]), abs(x[3] - y[3]))
        assert abstand <= grenze, (wo, "andere Stelle", x, y)
        weit = max(weit, abstand)
    return weit


def pdf_seiten(pdf):
    return len(re.findall(rb"/Type\s*/Page(?![a-zA-Z])", pdf))


def pdf_blatt(pdf):
    m = re.search(rb"/MediaBox\s*\[\s*([\d.]+)\s+([\d.]+)\s+([\d.]+)\s+([\d.]+)\s*\]", pdf)
    return (float(m.group(3)) - float(m.group(1)), float(m.group(4)) - float(m.group(2)))


# ------------------------------------------------------------ Nachweis 1: der Satz der Seitenansicht
async def drucklayout_satz_100(b, basis):
    """Das Drucklayout ist ein Mehrspaltenfluss auf dem Papier: Papier und Satzspiegel in echter Größe,
    Typografie in Punkt, ein Absatz über das Seitenende läuft zeilengenau weiter, die Seitenzahl steht unten
    in der Mitte. Alle Seiten stehen wie in Word untereinander und lassen sich durchrollen; die Fläche folgt der
    Schreibmarke ohne Neuaufbau, die Gliederung springt zur Überschrift, der Zoom ändert den Umbruch nicht."""
    k, p, tid, fehler = await oeffnen(b, basis, langes_dokument(), "Stadtklima im Quartier, lange Fassung")
    await hundert(p)
    papier, fluss, stand = p.locator("[data-papier]"), p.locator("[data-fluss]"), p.locator("[data-seitenstand]")
    await expect(p.locator("[data-papier] > [data-fluss]")).to_have_count(1)
    await expect(p.locator("[data-messung], .ta-messung, [data-lineal]")).to_have_count(0)
    kp, kf = await p.locator('[data-seitenblatt="1"]').bounding_box(), await fluss.bounding_box()
    assert abs(kp["width"] - A4[0]) < 0.05 and abs(kp["height"] - A4[1]) < 0.05, ("Papier A4", kp)
    assert abs(kf["x"] - kp["x"] - RAND_LINKS) < 0.05 and abs(kf["y"] - kp["y"] - RAND_OBEN) < 0.05, ("Ränder", kp, kf)
    hoch = await fluss.evaluate("e => { const c = getComputedStyle(e); return parseFloat(c.columnHeight) || parseFloat(c.height); }")
    assert abs(kf["width"] - SPIEGEL_B) < 0.01 and abs(hoch - SPIEGEL_H) < 0.01, ("Satzspiegel", kf, hoch)
    farbe = await papier.evaluate("e => [getComputedStyle(e.querySelector('.ta-seitenblatt')).backgroundColor, getComputedStyle(e.querySelector('.ta-p')).color]")
    assert farbe == ["rgb(255, 255, 255)", "rgb(27, 38, 41)"], farbe
    # Typografie in Punkt (1 pt = 4/3 px), kein Ausgleich und keine Trennung durch die Engine. Die Schrift ist die
    # des Word-Dokuments (dieselben statischen Dateien) und wirklich geladen, kein Ersatz.
    schnitte = await p.evaluate("""() => [...document.fonts].filter(f => f.family.replace(/"/g, '') === 'Source Serif 4 Dokument' && f.status === 'loaded').map(f => f.weight + ' ' + f.style).sort()""")
    assert {"400 normal", "400 italic", "600 normal"} <= set(schnitte), ("Schnitte der Dokumentschrift geladen", schnitte)
    soll = {".ta-titel": ("32px", "600", "38px"), ".ta-h1": ("26.6667px", "600", "35px"), ".ta-h2": ("21.3333px", "600", "28px"), ".ta-h3": ("17.3333px", "600", "24px"),
            ".ta-p": ("14.6667px", "400", "22px"), ".ta-zitat": ("16px", "400", "24px"), ".ta-quelle": ("12px", "400", "18px"), ".ta-kasten-text": ("13.3333px", "400", "20px"),
            ".ta-tzeile:nth-child(2) .ta-zelltext": ("13.3333px", "400", "20px"), ".ta-tzeile:first-child .ta-zelltext": ("13.3333px", "600", "20px"), ".ta-unterschrift": ("12px", "400", "18px"), ".ta-seitenzahl": ("12px", "400", "18px")}
    ist = await p.evaluate("""l => Object.fromEntries(l.map(s => { const e = document.querySelector('[data-papier] ' + s), c = getComputedStyle(e);
      return [s, [c.fontSize, c.fontWeight, c.lineHeight, c.fontFamily.split(',')[0].replace(/"/g, ''), c.hyphens, c.textWrapMode || c.textWrap, c.textWrapStyle || 'auto']]; }))""", list(soll))
    for sel, (groesse, gewicht, zeile) in soll.items():
        assert ist[sel][:3] == [groesse, gewicht, zeile] and ist[sel][3] == "Source Serif 4 Dokument", (sel, ist[sel])
        assert ist[sel][4] == "manual" and ist[sel][5] == "wrap" and ist[sel][6] == "auto", (sel, "Trennung und Ausgleich", ist[sel])
    assert await p.locator("[data-papier] .ta-zitat").evaluate("e => getComputedStyle(e).fontStyle") == "italic"
    schritt("Papier A4 und Satzspiegel in echter Größe (Ränder 70,85 pt), Schrift Source Serif 4 in Punkt (11/16,5 pt im Absatz), ohne Silbentrennung und Ausgleich der Engine")

    m = await p.evaluate("() => __mess.schirm()")
    seiten = m["seiten"]
    assert seiten >= 6 and max(w[0] for w in m["woerter"]) == seiten == m["blaetter"], (seiten, m["blaetter"], max(w[0] for w in m["woerter"]))
    assert abs(m["luecke"] - 24) < 0.1, ("Lücke zwischen den Blättern", m["luecke"])
    await expect(stand).to_have_text("Seite 1 von %d" % seiten)
    bl = await p.evaluate("() => __mess.bloecke()")
    geteilt = [x for x in bl if x["art"] == "absatz" and len(x["teile"]) == 2]
    assert len(geteilt) >= 3, ("Absätze über ein Seitenende", [x["text"] for x in geteilt])
    for x in geteilt:
        (s1, o1, u1), (s2, o2, u2) = x["teile"]
        # Das Teilstück vor dem Umbruch reicht bis zum Ende des Satzspiegels, die Fortsetzung beginnt oben auf der nächsten Seite.
        assert s2 == s1 + 1 and abs(u1 - SPIEGEL_H) < 0.02 and abs(o2) < 0.02, ("Fortsetzung oben am Satzspiegel", x)
        w = await p.evaluate("id => __mess.absatz(id)", x["id"])
        # Kein Wort fehlt oder steht doppelt, jede Zeile ist ganz zu sehen.
        assert [y[0] for y in w["woerter"]] == w["text"].split(), ("Wörter des geteilten Absatzes", x["text"])
        for wort, seite, oben, unten in w["woerter"]:
            assert seite in (s1, s2) and oben >= -0.5 and unten <= SPIEGEL_H + 0.5, ("Zeile ganz im Satzspiegel", wort, seite, oben, unten)
        # Die Zeilen stehen im Raster von 16,5 pt; nach dem Umbruch beginnt das Raster oben neu.
        zeilen = sorted({(y[1], round(y[2], 2)) for y in w["woerter"]})
        vor, nach = [z for z in zeilen if z[0] == s1], [z for z in zeilen if z[0] == s2]
        for gruppe in (vor, nach):
            for (_, t1), (_, t2) in zip(gruppe, gruppe[1:]):
                assert abs(t2 - t1 - ZEILE) < 0.02, ("Zeilenraster", x["text"], t1, t2)
        # Wo die Schrift in ihrer Zeile steht, zeigt die erste Zeile der Fortsetzung (sie beginnt am oberen Rand).
        versatz = nach[0][1]
        assert 0 <= versatz < 4, versatz
        assert len(vor) >= 2 and len(nach) >= 2, ("mindestens zwei Zeilen auf jeder Seite", x["text"], len(vor), len(nach))
        # Zeilengenau: Unter der letzten Zeile ist weniger als eine Zeile frei (zwei, wenn die Engine eine Zeile
        # mitnimmt, damit auf der neuen Seite nicht eine allein steht).
        rest = SPIEGEL_H - (vor[-1][1] - versatz + ZEILE)
        assert -0.02 <= rest < ZEILE or (len(nach) == 2 and rest < 2 * ZEILE), ("Seite bis zur letzten Zeile gefüllt", x["text"], rest, len(nach))
        assert abs(u2 - len(nach) * ZEILE) < 0.02, ("Fortsetzung: ganze Zeilen", x)
        x["zeilen"] = (len(vor), len(nach))
    erster = geteilt[0]
    await zur_seite(p, erster["teile"][0][0])
    await p.screenshot(path=fotopfad("druck-absatz-seitenende.png"))
    await zur_seite(p, erster["teile"][1][0])
    await p.screenshot(path=fotopfad("druck-absatz-fortsetzung.png"))
    await zur_seite(p, 1)
    schritt("Nachweis 1: %d Absätze reichen über ein Seitenende und laufen zeilengenau oben auf der nächsten Seite weiter (ganze Zeilen im Raster von 16,5 pt, kein Wort fehlt), %d Seiten" % (len(geteilt), seiten))

    # Seitenzahl: unten in der Mitte im unteren Rand (9 pt, Zeile 13,5 pt), auf jedem Blatt.
    assert len(m["zahlen"]) == seiten, m["zahlen"]
    for n, z in enumerate(m["zahlen"], 1):
        assert z[0] == str(n) and abs(z[1] - A4[0] / 2) < 0.5 and abs(z[2] - (A4[1] - (56.7 / 2 + 6.75) * 4 / 3)) < 0.5, ("Seitenzahl", n, z)
    # Wie in Word rollt das Mausrad durch das ganze Dokument, und „Seite n von m“ geht mit. Knöpfe zum Blättern gibt es nicht.
    await expect(p.locator('[data-k="text-seite-vor"], [data-k="text-seite-zurueck"], .ta-blaettern')).to_have_count(0)
    flaeche = p.locator("[data-flaeche]")
    await flaeche.evaluate("e => { e.scrollTop = 0; }")
    await expect(stand).to_have_text("Seite 1 von %d" % seiten)
    k_f = await flaeche.bounding_box()
    await p.mouse.move(k_f["x"] + k_f["width"] / 2, k_f["y"] + k_f["height"] / 2)
    gesehen = ["1"]
    for _ in range(60):
        await p.mouse.wheel(0, 500)
        await bereit(p)
        ist = await papier.get_attribute("data-seite")
        if ist != gesehen[-1]:
            gesehen.append(ist)
        if await flaeche.evaluate("e => e.scrollTop + e.clientHeight >= e.scrollHeight - 1"):
            break
    assert gesehen == [str(n + 1) for n in range(seiten)], ("Rollen führt durch jede Seite", gesehen)
    await expect(stand).to_have_text("Seite %d von %d" % (seiten, seiten))
    # Zwischen zwei Blättern ist beides zu sehen: das Ende der einen und der Anfang der nächsten Seite.
    await p.evaluate("""() => { const f = document.querySelector('[data-flaeche]'), r = f.getBoundingClientRect(), b = document.querySelector('[data-seitenblatt="2"]').getBoundingClientRect(); f.scrollTop += b.top - r.top - r.height / 2; }""")
    await p.screenshot(path=fotopfad("druck-seiten-untereinander.png"))
    await expect(p.locator('[data-seitenblatt="1"]')).to_be_in_viewport()
    await expect(p.locator('[data-seitenblatt="2"]')).to_be_in_viewport()
    schritt("Seitenzahl unten mittig im unteren Rand auf jedem Blatt; alle %d Seiten stehen untereinander, das Mausrad rollt hindurch, „Seite n von m“ geht mit" % seiten)

    # Bild ab und Bild auf: Im Text nehmen sie die Schreibmarke mit, im Titel rollen sie nur.
    await zur_seite(p, 1)
    await p.locator("[data-blatt] .ta-titel").click()
    await p.keyboard.press("PageDown")
    assert await flaeche.evaluate("e => e.scrollTop") > 300, "Bild ab rollt"
    erstes = p.locator("[data-blatt] .ta-p").first
    await erstes.click(position={"x": 30, "y": 8})
    for _ in range(4):
        await p.keyboard.press("PageDown")
        await bereit(p)
    wo = await p.evaluate("() => __mess.marke()")
    assert wo[0] >= 2 and wo[1], ("Bild ab nimmt die Schreibmarke mit", wo)
    for _ in range(4):
        await p.keyboard.press("PageUp")
        await bereit(p)
    await marke_auf(p, 1)
    # Ganze Seite: Ein Blatt passt in die Fläche; der Umbruch bleibt derselbe, und die Mitte des Blicks bleibt, wo sie war.
    await zur_seite(p, 4)
    await p.locator('[data-k="text-einpassen"]').click()
    await expect(p.locator('[data-k="text-einpassen"]')).to_have_attribute("aria-pressed", "true")
    await p.wait_for_function("() => document.querySelector('[data-seitenblatt]').getBoundingClientRect().height <= document.querySelector('[data-flaeche]').clientHeight")
    await expect(papier).to_have_attribute("data-seite", "4")
    await expect(p.locator('[data-seitenblatt="4"]')).to_be_in_viewport(ratio=0.9)
    klein = await p.evaluate("() => __mess.schirm()")
    assert klein["sc"] < 0.9 and klein["seiten"] == seiten, (klein["sc"], klein["seiten"])
    weit = gleich(m["woerter"], klein["woerter"], 0.05, "Ganze Seite")
    await p.locator('[data-k="text-zoom-rein"]').click()
    await p.locator('[data-k="text-zoom-rein"]').click()
    await expect(papier).to_have_attribute("data-seite", "4")
    # Strg und das Mausrad vergrößern wie in Word.
    await p.mouse.move(k_f["x"] + k_f["width"] / 2, k_f["y"] + k_f["height"] / 2)
    vorher = (await p.evaluate("() => __mess.schirm()"))["sc"]
    await p.keyboard.down("Control")
    await p.mouse.wheel(0, -120)
    await p.keyboard.up("Control")
    await p.wait_for_function("v => __mess.schirm().sc > v + 0.05", arg=vorher)
    await expect(papier).to_have_attribute("data-seite", "4")
    gross = await p.evaluate("() => __mess.schirm()")
    assert gross["seiten"] == seiten, gross["seiten"]
    weit = max(weit, gleich(m["woerter"], gross["woerter"], 0.05, "vergrößert"))
    await hundert(p)
    schritt("Bild ab und Bild auf; der Zoom (%d %% bis %d %%, auch mit Strg und Mausrad) bleibt auf der gezeigten Seite und ändert weder Seitenzahl noch Umbruch (Wörter höchstens %.3f px verschoben, auf 100 %% gerechnet)" % (round(klein["sc"] * 100), round(gross["sc"] * 100), weit))

    # Die Fläche folgt der Schreibmarke, ohne neu aufzubauen und ohne den Fokus zu nehmen.
    s1 = erster["teile"][0][0]
    feld = p.locator('[data-blatt] [data-bid="%s"] .ta-ed' % erster["id"])

    async def ins_feld():
        """Ein Klick in die erste Zeile des Absatzes, der über das Seitenende läuft."""
        await feld.evaluate("""e => { const f = document.querySelector('[data-flaeche]'), r = f.getBoundingClientRect(); f.scrollTop += e.getClientRects()[0].top - r.top - r.height / 2; }""")
        r = await feld.evaluate("e => { const r = e.getClientRects()[0]; return [r.left, r.top]; }")
        await p.mouse.click(r[0] + 30, r[1] + 8)
        await expect(feld).to_be_focused()
    await ins_feld()
    await feld.evaluate("e => { e.__probe = 1; }")
    await marke_auf(p, s1)
    # Strg+Ende führt ans Ende des Texts (ab 1.4.0, wie in Word), Strg+Pos1 an seinen Anfang.
    await p.keyboard.press("Control+End")
    await marke_auf(p, seiten)
    await p.keyboard.press("Control+Home")
    await marke_auf(p, 1)
    # Ans Ende des eigenen Absatzes, auf der nächsten Seite.
    await ins_feld()
    await feld.evaluate("e => getSelection().collapse(e, e.childNodes.length)")
    await p.keyboard.press("End")
    await marke_auf(p, s1 + 1)
    assert await p.evaluate("() => document.activeElement.__probe === 1"), "Fokus bleibt im selben Feld"
    await p.keyboard.type(" Nachtrag.")
    await expect(feld).to_have_text(re.compile(r" Nachtrag\.$"))
    await marke_auf(p, s1 + 1)
    assert await p.evaluate("() => document.activeElement.__probe === 1"), "Fokus bleibt beim Tippen"
    await feld.evaluate("e => getSelection().collapse(e, 0)")
    await p.keyboard.press("Home")
    await marke_auf(p, s1)
    # Zeile für Zeile nach unten: Am Seitenende geht es auf der nächsten Seite weiter.
    zeilen_oben = erster["zeilen"][0]
    for _ in range(zeilen_oben - 1):
        await p.keyboard.press("ArrowDown")
    await marke_auf(p, s1, True)
    await p.keyboard.press("ArrowDown")
    await marke_auf(p, s1 + 1, True)
    await p.keyboard.press("ArrowUp")
    await marke_auf(p, s1, True)
    # „Ende“ in der letzten Zeile der Seite bleibt auf ihr; ein Zeichen weiter beginnt die nächste.
    await p.keyboard.press("End")
    await marke_auf(p, s1)
    await p.keyboard.press("ArrowRight")
    await marke_auf(p, s1 + 1, True)
    await p.keyboard.press("ArrowLeft")
    await p.keyboard.press("ArrowLeft")
    await marke_auf(p, s1)
    # Tippen am Seitenende schiebt die Marke auf die nächste Seite: Die Fläche geht mit.
    await p.keyboard.press("End")
    await p.keyboard.type(" " + "weiter und " * 14)
    await marke_auf(p, s1 + 1, True)
    assert await p.evaluate("() => document.activeElement.__probe === 1"), "Fokus bleibt beim Seitenwechsel"
    await expect(feld).to_be_focused()
    # Wer rollt, bleibt, wo er ist, auch wenn die Schreibmarke woanders im Text steht.
    await zur_seite(p, seiten)
    await bereit(p)
    await p.wait_for_timeout(700)
    await expect(papier).to_have_attribute("data-seite", str(seiten))
    for _ in range(40):
        await p.keyboard.press("Control+z")
    schritt("Die Fläche folgt der Schreibmarke (Strg+Ende, Pfeiltasten, Tippen über das Seitenende) ohne Neuaufbau und mit Fokus; wer rollt, bleibt stehen")

    # Die Gliederung nennt die Seite jeder Überschrift und springt dorthin. Erst das Speichern abwarten:
    # Es beginnt von selbst 1,5 s nach dem letzten Strg+Z und baut die Seite neu auf, mit neuen Knöpfen.
    await expect(p.locator(".ta-speicher-aktionen")).to_have_attribute("data-zustand", "gespeichert")
    await bereit(p)
    await angaben_oeffnen(p, "gliederung")
    await bereit(p)
    eintrag = p.locator('[data-k="text-gliederung"] nav button', has_text="3 Ergebnisse")
    await eintrag.scroll_into_view_if_needed()
    bl = await p.evaluate("() => __mess.bloecke()")
    ziel = next(x for x in bl if x["text"] == "3 Ergebnisse")
    await expect(eintrag.locator(".ta-gliederung-seite")).to_have_text(str(ziel["teile"][0][0]))
    await zur_seite(p, 1)
    await eintrag.click()
    await expect(p.locator('[data-blatt] [data-bid="%s"] .ta-ed' % ziel["id"])).to_be_focused()
    await marke_auf(p, ziel["teile"][0][0])
    await expect(p.locator('[data-blatt] [data-bid="%s"]' % ziel["id"])).to_be_in_viewport()
    assert not fehler, fehler[:3]
    await k.close()
    schritt("Die Gliederung nennt die Seite jeder Überschrift und springt zu ihr")


# ------------------------------------------------------------ Hilfen für den Druckbogen
DRUCK_ATTRAPPE_JS = """() => {
  // window.print() öffnet im Test keinen Dialog: Es zählt nur mit, was die Hülle bis dahin bekam.
  window.__druck = [];
  window.print = () => { window.__druck.push(JSON.stringify(window.__PUBLISHER_ATTRAPPE__.werkstattLesen().gedruckt || [])); };
  const alt = Verbindung.werkstatt;
  window.__bogenBeimPdf = [];
  Verbindung.werkstatt = function (name) { if (name === 'werkstatt_text_pdf') window.__bogenBeimPdf.push(document.querySelectorAll('[data-druckbogen] [data-druckblatt]').length); return alt.apply(Verbindung, arguments); };
}"""


async def bogen_messen(p, blatt):
    """Der Druckbogen unter media=print: Blätter in Papiergröße (1 px niedriger), nichts außer dem Bogen, nichts breiter als das Papier."""
    await p.emulate_media(media="print")
    d = await p.evaluate("() => __mess.druck()")
    await p.emulate_media(media="null")
    assert d["appAus"] == "none" and d["bogenAn"] == "block", (d["appAus"], d["bogenAn"])
    assert d["rand"] == ["0px", "0px", "0px", "0px"], d["rand"]
    assert d["bedien"] == 0, ("Bedienelemente, Kennungen oder editierbare Felder im Druckbogen", d["bedien"])
    for breite, hoehe in d["masse"]:
        assert abs(breite - blatt[0]) < 0.05 and abs(hoehe - (blatt[1] - 1)) < 0.05, ("Blatt in Papiergröße, 1 px niedriger", breite, hoehe, blatt)
    assert d["breit"] <= max(1440, blatt[0] + 0.5), ("nichts breiter als das Papier", d["breit"])
    return d


# ------------------------------------------------------------ Umbruchregeln
async def umbruchregeln_100(b, basis):
    """Überschriften bleiben beim folgenden Absatz, Tabellen brechen nur zwischen Zeilen, Bilder und Kästen
    werden nicht geteilt, der Baustein „Seitenumbruch“ erzwingt eine neue Seite und nimmt keinen Platz."""
    k, p, tid, fehler = await oeffnen(b, basis, regel_dokument(), "Umbruchregeln")
    await hundert(p)
    bl = await p.evaluate("() => __mess.bloecke()")

    def frei(seite):
        """Platz unter dem letzten Block der Seite, nach dessen Abstand."""
        return SPIEGEL_H - max(x["teile"][-1][2] + x["nach"] for x in bl if x["teile"][-1][0] == seite)
    nach = {x["text"][:20]: i for i, x in enumerate(bl)}
    # Überschrift: Sie hätte auf Seite 1 noch Platz gehabt, ihr Absatz mit zwei Zeilen nicht; beide stehen auf Seite 2.
    u = bl[nach["Überschrift am Seite"]]
    absatz = bl[nach["Überschrift am Seite"] + 1]
    hoehe_u = u["teile"][0][2] - u["teile"][0][1] + u["nach"]
    assert len(u["teile"]) == 1 and u["teile"][0][0] == 2 and abs(u["teile"][0][1]) < 0.02, ("Überschrift oben auf Seite 2", u)
    assert absatz["teile"][0][0] == 2 and abs(absatz["teile"][0][1] - u["teile"][0][2] - u["nach"]) < 0.02, ("Absatz direkt darunter", absatz)
    # 15 pt davor, eine Zeile von 21 pt, 4,5 pt danach = 54 px.
    assert abs(hoehe_u - 54) < 0.01 and hoehe_u < frei(1) < hoehe_u + 2 * ZEILE, ("Die Überschrift hätte allein noch gepasst", frei(1), hoehe_u)
    for x in bl:
        if x["art"] == "ueberschrift":
            naechster = bl[bl.index(x) + 1]
            assert len(x["teile"]) == 1 and naechster["teile"][0][0] == x["teile"][0][0], ("Überschrift nie allein am Seitenende", x, naechster)
    schritt("Eine Überschrift, die noch gepasst hätte, rückt mit ihrem Absatz auf die nächste Seite (frei blieben %.1f px, die Überschrift braucht %d)" % (frei(1), hoehe_u))

    # Tabelle: über zwei Seiten, aber nur zwischen den Zeilen; jede Zeile ganz im Satzspiegel.
    tab = next(x for x in bl if x["art"] == "tabelle")
    assert len(tab["teile"]) == 2 and len(tab["reihen"]) == 30, (tab["teile"], len(tab["reihen"]))
    for r in tab["reihen"]:
        assert len(r) == 1 and r[0][1] >= -0.02 and r[0][2] <= SPIEGEL_H + 0.02, ("Zeile der Tabelle ungeteilt", r)
    seiten_reihen = [r[0][0] for r in tab["reihen"]]
    assert seiten_reihen == sorted(seiten_reihen) and len(set(seiten_reihen)) == 2 and seiten_reihen[0] == seiten_reihen[1], seiten_reihen
    # Bild: Es passt nicht mehr und rückt als Ganzes auf die nächste Seite.
    bild = next(x for x in bl if x["art"] == "abbildung")
    hoehe_b = bild["teile"][0][2] - bild["teile"][0][1]
    s_bild = bild["teile"][0][0]
    assert len(bild["teile"]) == 1 and abs(bild["teile"][0][1]) < 0.02 and hoehe_b <= SPIEGEL_H, ("Bild ungeteilt oben auf der Seite", bild)
    assert 2 * ZEILE < frei(s_bild - 1) < hoehe_b, ("Das Bild hätte nicht mehr gepasst", frei(s_bild - 1), hoehe_b)
    assert await p.locator('[data-blatt] .ta-zeile[data-art="abbildung"] img').evaluate("e => e.complete && e.naturalWidth > 0"), "Bild geladen"
    # Seitenumbruch: Der Baustein ist 0 hoch, der nächste Block beginnt oben auf der folgenden Seite, obwohl viel Platz war.
    um = next(x for x in bl if x["art"] == "umbruch")
    danach = bl[bl.index(um) + 1]
    assert um["teile"][0][2] - um["teile"][0][1] == 0, um
    assert danach["teile"][0][0] == um["teile"][0][0] + 1 and abs(danach["teile"][0][1]) < 0.02, ("neue Seite nach dem Umbruch", um, danach)
    assert frei(um["teile"][0][0]) > 300, frei(um["teile"][0][0])
    marke = p.locator('[data-blatt] .ta-zeile[data-art="umbruch"] .ta-umbruch')
    await zur_seite(p, um["teile"][0][0])
    await expect(marke).to_be_visible()
    await expect(marke).to_have_text("Umbruch")
    assert await marke.evaluate("e => getComputedStyle(e).position") == "absolute" and await marke.get_attribute("data-bedien") == "1"
    # Kasten: ungeteilt auf die nächste Seite.
    kasten = next(x for x in bl if x["art"] == "infokasten")
    hoehe_k = kasten["teile"][0][2] - kasten["teile"][0][1]
    assert len(kasten["teile"]) == 1 and abs(kasten["teile"][0][1]) < 0.02, ("Kasten ungeteilt", kasten)
    assert 2 * ZEILE < frei(kasten["teile"][0][0] - 1) < hoehe_k, ("Der Kasten hätte nicht mehr gepasst", frei(kasten["teile"][0][0] - 1), hoehe_k)
    await p.screenshot(path=fotopfad("druck-umbruchregeln.png"))
    assert not fehler, fehler[:3]
    await k.close()
    schritt("Tabelle bricht nur zwischen Zeilen (30 Zeilen auf 2 Seiten), Bild und Kasten rücken ungeteilt weiter, der Seitenumbruch erzwingt die neue Seite und ist 0 hoch")

    # Der Abstand nach einem Block zählt am Seitenende nicht: Passt der Text, bleibt er auf der Seite, und es entsteht keine leere Seite.
    k, p, tid, fehler = await oeffnen(b, basis, abstand_dokument(), "Abstand am Seitenende")
    await hundert(p)
    bl = await p.evaluate("() => __mess.bloecke()")
    seiten = (await p.evaluate("() => __mess.schirm()"))["seiten"]
    lang = next(x for x in bl if x["text"].startswith(LANGWORT[:40]))
    w = await p.evaluate("id => __mess.absatz(id)", lang["id"])
    assert len({round(y[2], 1) for y in w["woerter"]}) == 8, "acht Zeilen"
    # Acht Zeilen enden 2,47 px vor dem Ende des Satzspiegels: Mit ihrem Abstand (8 px) passten sie nicht, ohne ihn schon.
    assert lang["teile"] == [[1, 774, 950]] and lang["nach"] == 8, ("Der Absatz bleibt ganz auf Seite 1", lang)
    folge = bl[bl.index(lang) + 1]
    assert folge["teile"] == [[2, 0, 22]], ("Der nächste Absatz beginnt oben auf Seite 2", folge)
    um = next(x for x in bl if x["art"] == "umbruch")
    davor, danach = bl[bl.index(um) - 1], bl[bl.index(um) + 1]
    assert davor["teile"] == [[2, 930, 952]] and davor["nach"] == 0 and um["teile"][0][0] == 2 and danach["teile"] == [[3, 0, 22]], ("Seitenumbruch nach voller Seite ohne leere Seite", davor, um, danach)
    assert bl[-1]["teile"] == [[3, 930, 952]] and bl[-1]["nach"] == 0 and seiten == 3, ("Kein leeres Blatt nach voller letzter Seite", bl[-1], seiten)
    await expect(p.locator("[data-seitenstand]")).to_have_text("Seite 1 von 3")
    # Der Druckbogen folgt: drei Blätter, dieselben Wörter an derselben Stelle.
    s = await p.evaluate("() => __mess.schirm()")
    await p.evaluate(DRUCK_ATTRAPPE_JS)
    await p.locator("[data-blatt] .ta-p").first.click()
    await p.keyboard.press("Control+p")
    await p.wait_for_function("() => window.__druck.length === 1")
    d = await bogen_messen(p, A4)
    assert d["seiten"] == 3, d["seiten"]
    weit = gleich(s["woerter"], d["woerter"], 1, "Druckbogen bei vollen Seiten")
    await p.emulate_media(media="print")
    pdf = await p.pdf(prefer_css_page_size=True, print_background=True)
    await p.emulate_media(media="null")
    assert pdf_seiten(pdf) == 3, pdf_seiten(pdf)
    assert not fehler, fehler[:3]
    await k.close()
    schritt("Seiten, die bis auf weniger als den Abstand nach dem letzten Block gefüllt sind: Der Absatz bleibt auf der Seite, weder Seitenumbruch noch Textende öffnen eine leere Seite (3 Seiten, 3 Blätter, 3 PDF-Seiten, größter Abstand %.3f px)" % weit)


# ------------------------------------------------------------ Nachweise 2 und 3: Druckbogen und PDF
async def exportieren(p, wie):
    """Exportieren › Drucken oder PDF in der Werkzeugleiste."""
    await p.locator('[data-k="text-band-export"]').click()
    await p.locator('[data-k="text-band-%s"]' % wie).click()


async def druckbogen_100(b, basis):
    """„Drucken“ und „PDF“ gehen über einen Druckbogen aus festen Blättern in Papiergröße, der den Satz der
    Seitenansicht wiederholt: gleich viele Blätter, jedes Wort auf demselben Blatt an derselben Stelle, das
    PDF der Engine mit gleich vielen Seiten; die Hülle bekommt zuerst die Maße des Blatts."""
    k, p, tid, fehler = await oeffnen(b, basis, langes_dokument(), "Stadtklima im Quartier, lange Fassung")
    await p.evaluate(DRUCK_ATTRAPPE_JS)
    await hundert(p)
    papier, bogen = p.locator("[data-papier]"), p.locator("[data-druckbogen]")
    s = await p.evaluate("() => __mess.schirm()")
    seiten = s["seiten"]
    assert seiten >= 6 and len(s["woerter"]) > 2000, (seiten, len(s["woerter"]))
    await zur_seite(p, 2)
    await p.locator('[data-seitenblatt="2"]').screenshot(path=fotopfad("druck-blatt-bildschirm-seite-2.png"))
    # Gedruckt wird bei anderem Zoom und mit einem gewählten Block: Beides ändert den Bogen nicht.
    await p.locator('[data-k="text-zoom-rein"]').click()
    await p.locator('[data-k="text-zoom-rein"]').click()
    await zur_seite(p, 1)
    await p.locator("[data-blatt] .ta-p").first.click()
    await expect(bogen).to_have_count(0)
    await p.keyboard.press("Control+p")
    await p.wait_for_function("() => window.__druck.length === 1")
    # Zuerst die Hülle mit den Maßen des Blatts; erst nach „gedruckt: false“ window.print().
    assert await p.evaluate("() => window.__druck") == ['[{"breiteMm":210,"hoeheMm":297}]'], await p.evaluate("() => window.__druck")
    await expect(p.locator("[data-blatt] .ta-p").first).to_be_focused()
    await expect(bogen).to_have_attribute("data-seiten", str(seiten))
    assert await bogen.evaluate("e => e.parentNode === document.body && !document.querySelector('#app').contains(e) && getComputedStyle(e).display") == "none", "am Bildschirm unsichtbar neben #app"
    d = await bogen_messen(p, A4)
    assert d["seiten"] == seiten, ("Blätter und Seiten", d["seiten"], seiten)
    assert d["seitenregel"] == ["@page { size: 210mm 297mm; margin: 0; }"], d["seitenregel"]
    weit = gleich(s["woerter"], d["woerter"], 1, "Druckbogen")
    assert d["zahlen"] == [[str(n + 1), d["zahlen"][0][1], d["zahlen"][0][2]] for n in range(seiten)], d["zahlen"][:3]
    assert abs(d["zahlen"][0][1] - s["zahl"][1]) <= 0.5 and abs(d["zahlen"][0][2] - s["zahl"][2]) <= 0.5, ("Seitenzahl an derselben Stelle", d["zahlen"][0], s["zahl"])
    # Der Platzhalter des leeren Absatzes druckt nicht (ein Zeichen ohne Breite hält die Zeile).
    assert d["platzhalter"] and all(x in ('"\u200b"', '"\\200b"') for x in d["platzhalter"]), d["platzhalter"]
    schritt("Nachweis 2: Druckbogen mit %d Blättern wie %d Seiten; alle %d Wörter auf demselben Blatt an derselben Stelle (größter Abstand %.3f px, erlaubt 1 px); die Hülle bekam zuerst 210 × 297 mm" % (d["seiten"], seiten, len(s["woerter"]), weit))

    await p.emulate_media(media="print")
    await p.locator('[data-druckblatt="2"]').screenshot(path=fotopfad("druck-blatt-druckbogen-seite-2.png"))
    # Die Engine druckt den Bogen (hier als PDF) und meldet danach „afterprint“.
    pdf = await p.pdf(prefer_css_page_size=True, print_background=True)
    await p.emulate_media(media="null")
    with open(fotopfad("druck-bogen.pdf"), "wb") as f:
        f.write(pdf)
    breite, hoehe = pdf_blatt(pdf)
    assert pdf_seiten(pdf) == seiten, ("Seiten im PDF", pdf_seiten(pdf), seiten)
    assert abs(breite - 595.3) < 0.6 and abs(hoehe - 841.9) < 0.6, ("Papiergröße des PDF in pt", breite, hoehe)
    schritt("Nachweis 3: Das PDF der Engine hat %d Seiten wie die Ansicht, Papier %.1f × %.1f pt (A4)" % (pdf_seiten(pdf), breite, hoehe))

    # Nach dem Druck („afterprint“ der Engine) räumt die Oberfläche auf.
    await expect(bogen).to_have_count(0)
    assert await p.evaluate("() => !document.body.classList.contains('ta-druckt') && ![...document.head.querySelectorAll('style')].some(s => s.textContent.includes('@page { size'))"), "Klasse und @page-Regel entfernt"
    # Druckt jemand über das Menü des Browsers (ohne den Knopf), entsteht der Bogen im letzten Augenblick („beforeprint“).
    pdf = await p.pdf(prefer_css_page_size=True, print_background=True)
    assert pdf_seiten(pdf) == seiten and abs(pdf_blatt(pdf)[0] - 595.3) < 0.6, ("Druck über den Browser", pdf_seiten(pdf), pdf_blatt(pdf))
    await expect(bogen).to_have_count(0)
    # Druckt die Hülle selbst (macOS: gedruckt true), ruft die Oberfläche window.print() nicht; die nächste Änderung räumt den Bogen ab.
    await p.evaluate("() => window.__PUBLISHER_ATTRAPPE__.werkstattAendern(w => { w.druckHuelle = true; })")
    await exportieren(p, "drucken")
    await p.wait_for_function("() => (window.__PUBLISHER_ATTRAPPE__.werkstattLesen().gedruckt || []).length === 2")
    await expect(bogen).to_have_attribute("data-seiten", str(seiten))
    await bereit(p)
    assert await p.evaluate("() => window.__druck.length") == 1, "window.print() nur, wenn die Hülle nicht druckt"
    await p.locator("[data-blatt] .ta-p").first.click()
    await expect(bogen).to_have_count(1)
    await p.keyboard.type("x")
    await expect(bogen).to_have_count(0)
    await p.keyboard.press("Backspace")
    await p.evaluate("() => window.__PUBLISHER_ATTRAPPE__.werkstattAendern(w => { w.druckHuelle = false; })")
    schritt("Aufräumen nach „afterprint“; Exportieren › Drucken geht denselben Weg; druckt die Hülle selbst, bleibt window.print() aus")

    # PDF: Ohne direktes Speichern (macOS, Browser) erklärt ein Hinweis den Druckdialog, dann derselbe Druckweg.
    await exportieren(p, "pdf")
    await expect(p.locator(".pb-toast")).to_contain_text("Wähle im Druckdialog „Als PDF speichern“.")
    await p.wait_for_function("() => window.__druck.length === 2")
    assert await p.evaluate("() => [window.__bogenBeimPdf, JSON.parse(window.__druck[1]).length]") == [[seiten], 3], "Bogen steht beim Befehl, danach Hülle und Druckdialog"
    await expect(bogen).to_have_attribute("data-seiten", str(seiten))
    await p.evaluate("() => window.dispatchEvent(new Event('afterprint'))")
    await expect(bogen).to_have_count(0)
    # Mit direktem Speichern (Windows, Linux): Die Hülle bekommt Kennung und Maße, der Bogen steht bis zur Antwort.
    await p.evaluate("() => window.__PUBLISHER_ATTRAPPE__.werkstattAendern(w => { w.pdfDirekt = true; w.dialogWahl = { speichern: '/home/alex/Dokumente/Stadtklima.pdf' }; })")
    await exportieren(p, "pdf")
    await expect(p.locator(".pb-toast")).to_contain_text("Gespeichert: Stadtklima.pdf")
    await expect(bogen).to_have_count(0)
    w = await p.evaluate("() => [window.__PUBLISHER_ATTRAPPE__.werkstattLesen().dokument, window.__bogenBeimPdf, window.__druck.length]")
    assert w == [{"id": tid, "format": "pdf", "breiteMm": 210, "hoeheMm": 297, "pfad": "/home/alex/Dokumente/Stadtklima.pdf"}, [seiten, seiten], 2], w
    # Abgebrochen: nichts melden, aufräumen.
    await p.evaluate("() => { window.__PUBLISHER_ATTRAPPE__.werkstattAendern(w => { w.dialogWahl = {}; }); document.querySelectorAll('.pb-toast').forEach(x => x.remove()); }")
    await exportieren(p, "pdf")
    await p.wait_for_function("() => window.__bogenBeimPdf.length === 3")
    await expect(bogen).to_have_count(0)
    await bereit(p)
    await expect(p.locator(".pb-toast")).to_have_count(0)
    schritt("PDF: mit direktem Speichern Kennung und Maße an die Hülle und „Gespeichert: …“, abgebrochen ohne Meldung, sonst Hinweis und Druckdialog; der Bogen steht bis zur Antwort")

    # Aus dem Weblayout: Der Bogen ist derselbe, danach steht wieder das Weblayout.
    await p.locator('[data-k="text-ansicht-fliessend"]').click()
    await expect(p.locator("[data-fluss]")).to_have_count(0)
    await p.locator("[data-blatt] .ta-p").first.click()
    await p.keyboard.press("Control+p")
    await p.wait_for_function("() => window.__druck.length === 3")
    await expect(p.locator(".ta-blatt-rahmen[data-fliessend]")).to_be_visible()
    await expect(p.locator("[data-fluss]")).to_have_count(0)
    d2 = await bogen_messen(p, A4)
    assert d2["seiten"] == seiten, d2["seiten"]
    gleich(s["woerter"], d2["woerter"], 1, "Druckbogen aus dem Weblayout")
    await p.evaluate("() => window.dispatchEvent(new Event('afterprint'))")
    await expect(bogen).to_have_count(0)
    schritt("Drucken aus dem Weblayout: derselbe Bogen (%d Blätter, Wörter an derselben Stelle), danach wieder das Weblayout" % d2["seiten"])

    # A5 quer mit schmalen Rändern, ohne Seitenzahlen: Die Hülle bekommt Breite > Höhe, Bogen und PDF folgen.
    await p.locator('[data-k="text-ansicht-einzeln"]').click()
    await werkzeug(p, "text-band-seite")
    einrichten = p.get_by_role("dialog", name="Seite einrichten")
    for feld, wert in (("Format", "A5"), ("Ausrichtung", "Querformat"), ("Seitenränder", "Schmal")):
        await einrichten.get_by_role("combobox", name=feld, exact=True).select_option(label=wert)
    await einrichten.locator('[data-k="text-band-seitenzahlen"]').click()
    await p.keyboard.press("Escape")
    await expect(einrichten).to_have_count(0)
    await expect(p.locator('[data-seitenblatt="1"]')).to_have_attribute("style", "top:0px;width:210mm;height:148mm")
    await expect(p.locator("[data-seitenzahl]")).to_have_count(0)
    await hundert(p)
    await bereit(p)
    q = await p.evaluate("() => __mess.schirm()")
    assert q["seiten"] > seiten and q["zahl"] is None, (q["seiten"], q["zahl"])
    await p.keyboard.press("Control+p")
    await p.wait_for_function("() => window.__druck.length === 4")
    assert await p.evaluate("() => JSON.parse(window.__druck[3]).pop()") == {"breiteMm": 210, "hoeheMm": 148}
    quer = (210 * MM, 148 * MM)
    d3 = await bogen_messen(p, quer)
    assert d3["seiten"] == q["seiten"] and d3["zahlen"] == [] and d3["seitenregel"] == ["@page { size: 210mm 148mm; margin: 0; }"], (d3["seiten"], d3["zahlen"], d3["seitenregel"])
    weit = gleich(q["woerter"], d3["woerter"], 1, "Druckbogen A5 quer")
    await p.emulate_media(media="print")
    pdf = await p.pdf(prefer_css_page_size=True, print_background=True)
    await p.emulate_media(media="null")
    breite, hoehe = pdf_blatt(pdf)
    assert pdf_seiten(pdf) == q["seiten"] and abs(breite - 595.3) < 0.6 and abs(hoehe - 419.5) < 0.6, (pdf_seiten(pdf), breite, hoehe)
    assert not fehler, fehler[:3]
    await k.close()
    schritt("A5 quer, schmale Ränder, ohne Seitenzahlen: %d Seiten, Bogen und PDF gleich (größter Abstand %.3f px), die Hülle bekam 210 × 148 mm" % (q["seiten"], weit))


# ------------------------------------------------------------ Nachweis 4: Bedienelemente ändern keine Höhe
async def bloecke_ohne_bedienelemente_100(b, basis):
    """Kein Bedienelement steht im Textfluss: ein Griff je Block (nur mit Zeiger oder Fokus sichtbar) mit
    Menü, die Einstellungen des gewählten Blocks als schwebende Leiste, der leere Bildblock ein ruhiger
    Platzhalter. Seitenzahl und Lage aller Wörter sind gleich, welcher Block auch gewählt ist."""
    k, p, tid, fehler = await oeffnen(b, basis, langes_dokument(), "Stadtklima im Quartier, lange Fassung")
    await hundert(p)
    papier, leiste = p.locator("[data-papier]"), p.locator("[data-blockleiste]")
    basis_mess = await p.evaluate("() => __mess.schirm()")
    seiten = basis_mess["seiten"]
    ids = await p.evaluate("() => [...document.querySelectorAll('[data-fluss] > .ta-zeile')].map(z => [z.dataset.bid, z.dataset.art])")
    assert len(ids) == len(langes_dokument()), len(ids)
    # Nichts von früher: kein Papierkorb, keine Rückfrage, kein „¶“, keine Knopfzeilen im Text.
    await expect(p.locator("[data-blatt] :is(.ta-weg, .ta-loeschfrage, .ta-block-weiter, .ta-bildaktionen, .ta-klein, .ta-marken, .bl-leiste, .ta-abschnitt-leiste)")).to_have_count(0)
    # Jedes Bedienelement im Blatt liegt außerhalb des Flusses, der Griff ist ohne Zeiger und Fokus unsichtbar.
    stand = await p.evaluate("""() => ({ imFluss: [...document.querySelectorAll('[data-fluss] [data-bedien]')].filter(e => getComputedStyle(e).position !== 'absolute').length,
      griffe: document.querySelectorAll('[data-fluss] > .ta-zeile > .ta-griffe .ta-griff').length,
      sichtbar: [...document.querySelectorAll('[data-fluss] .ta-griffe')].filter(e => getComputedStyle(e).opacity !== '0' || getComputedStyle(e).pointerEvents !== 'none').length })""")
    assert stand == {"imFluss": 0, "griffe": len(ids), "sichtbar": 0}, stand
    weit, leisten = 0.0, []
    for bid, art in ids:
        zeile = '[data-blatt] [data-bid="%s"]' % bid
        await zur_seite_von(p, zeile)
        ziel = p.locator(zeile + " :is(.ta-ed, input, textarea, .ta-umbruch, .ta-trennlinie)").first
        await ziel.click()
        await bereit(p)
        if art != "umbruch":
            assert await p.evaluate("s => document.querySelector(s).contains(document.activeElement)", zeile), ("Fokus im Block", art)
            await expect(p.locator(zeile + " > .ta-griffe")).to_have_css("opacity", "1")
        if await leiste.count():
            assert await leiste.get_attribute("data-fuer") == bid and await leiste.get_attribute("data-gesetzt") == "1", art
            assert await leiste.evaluate("e => !e.closest('[data-blatt]') && !e.closest('[data-papier]') && getComputedStyle(e).position") == "absolute", "Leiste schwebt über der Fläche"
            leisten.append(art)
        m = await p.evaluate("() => __mess.schirm()")
        assert m["seiten"] == seiten, (art, m["seiten"], seiten)
        weit = max(weit, gleich(basis_mess["woerter"], m["woerter"], 0.01, "gewählt: " + art))
    assert sorted(set(leisten)) == ["abbildung", "bild_text", "spalten", "tabelle"], leisten
    schritt("Nachweis 4: %d Blöcke nacheinander gewählt, immer %d Seiten und alle %d Wörter an derselben Stelle (größter Abstand %.4f px); Leisten nur bei Bild, Bild und Text, Spalten und Tabelle, schwebend" % (len(ids), seiten, len(basis_mess["woerter"]), weit))

    # Der Griff: mit dem Zeiger sichtbar, sein Menü ändert nichts am Satz.
    await zur_seite(p, 1)
    absaetze = [x[0] for x in ids if x[1] == "absatz"]
    z2 = p.locator('[data-blatt] [data-bid="%s"]' % absaetze[1])
    await p.locator("[data-blatt] .ta-titel").click()
    await z2.hover()
    griff = z2.locator(".ta-griff")
    await expect(griff).to_be_visible()
    kg, kz = await griff.bounding_box(), await z2.locator(".ta-zinhalt").bounding_box()
    assert kg["x"] + kg["width"] <= kz["x"] and abs(kg["y"] - kz["y"]) <= 1 and kg["x"] >= (await papier.bounding_box())["x"], ("Griff links neben dem Block im Rand", kg, kz)
    await expect(griff).to_have_attribute("aria-label", "Aktionen für diesen Baustein")
    await griff.click()
    menue = p.locator(".pb-menue[role=menu]")
    await expect(menue.get_by_role("menuitem")).to_have_text(["Absatz darunter", "Nach oben", "Nach unten", "Duplizieren", "Löschen"])
    await expect(menue.get_by_role("menuitem", name="Absatz darunter")).to_be_focused()
    m = await p.evaluate("() => __mess.schirm()")
    gleich(basis_mess["woerter"], m["woerter"], 0.01, "Menü offen")
    await p.screenshot(path=fotopfad("druck-griff-menue.png"))
    await p.keyboard.press("Escape")
    await expect(menue).to_have_count(0)
    await expect(griff).to_be_focused()
    # Erster und letzter Block: ohne „Nach oben“ und ohne „Nach unten“.
    await p.locator('[data-blatt] [data-bid="%s"]' % ids[0][0]).hover()
    await p.locator('[data-blatt] [data-bid="%s"] .ta-griff' % ids[0][0]).click()
    await expect(menue.get_by_role("menuitem")).to_have_text(["Absatz darunter", "Nach unten", "Duplizieren", "Löschen"])
    await p.keyboard.press("Escape")
    schritt("Griff links im Rand, nur mit Zeiger oder Fokus sichtbar; Menü: Absatz darunter, Nach oben, Nach unten, Duplizieren, Löschen (Esc gibt den Fokus an den Griff)")

    # Mit der Tastatur: Umschalt+Tab aus dem Text zum Griff, Enter öffnet, „Nach unten“ verschiebt und gibt den Fokus an den Griff zurück.
    feld2 = z2.locator(".ta-ed")
    await feld2.click()
    await p.keyboard.press("Shift+Tab")
    await expect(griff).to_be_focused()
    await p.keyboard.press("Enter")
    await expect(menue.get_by_role("menuitem", name="Absatz darunter")).to_be_focused()
    await menue.get_by_role("menuitem", name="Nach unten").click()
    reihe_js = "soll => JSON.stringify([...document.querySelectorAll('[data-fluss] > .ta-zeile')].map(z => z.dataset.bid)) === JSON.stringify(soll)"
    alle = [x[0] for x in ids]
    i = alle.index(absaetze[1])
    getauscht = alle[:i] + [alle[i + 1], alle[i]] + alle[i + 2:]
    await p.wait_for_function(reihe_js, arg=getauscht)
    await expect(griff).to_be_focused()
    await p.keyboard.press("Enter")
    await menue.get_by_role("menuitem", name="Nach oben").click()
    await p.wait_for_function(reihe_js, arg=alle)
    await expect(griff).to_be_focused()
    # Absatz darunter: ein leerer Absatz mit Schreibmarke.
    await p.keyboard.press("Enter")
    await menue.get_by_role("menuitem", name="Absatz darunter").click()
    await expect(p.locator("[data-fluss] > .ta-zeile")).to_have_count(len(ids) + 1)
    neu = await p.evaluate("() => document.activeElement.closest('.ta-zeile').dataset.bid")
    assert neu not in [x[0] for x in ids] and await p.evaluate("() => document.activeElement.textContent") == "", "leerer Absatz mit Fokus"
    await p.keyboard.type("Ein neuer Absatz.")
    # Duplizieren und Löschen: sofort, mit „Rückgängig“ in der Meldung.
    zn = p.locator('[data-blatt] [data-bid="%s"]' % neu)
    await zn.hover()
    await zn.locator(".ta-griff").click()
    await menue.get_by_role("menuitem", name="Duplizieren").click()
    await expect(p.locator("[data-fluss] > .ta-zeile")).to_have_count(len(ids) + 2)
    await expect(p.locator("[data-fluss] .ta-p", has_text="Ein neuer Absatz.")).to_have_count(2)
    await zn.hover()
    await zn.locator(".ta-griff").click()
    await menue.get_by_role("menuitem", name="Löschen").click()
    await expect(p.locator("[data-fluss] > .ta-zeile")).to_have_count(len(ids) + 1)
    await expect(p.get_by_role("dialog")).to_have_count(0)
    toast = p.locator(".pb-toast", has_text="Baustein gelöscht.")
    await toast.get_by_role("button", name="Rückgängig").click()
    await expect(p.locator("[data-fluss] > .ta-zeile")).to_have_count(len(ids) + 2)
    await expect(p.locator('[data-blatt] [data-bid="%s"] .ta-p' % neu)).to_have_text("Ein neuer Absatz.")
    schritt("Tastatur: Umschalt+Tab zum Griff, Enter öffnet; Nach unten und Nach oben, Absatz darunter, Duplizieren; Löschen wirkt sofort und „Rückgängig“ holt den Block zurück")

    # Die Leiste des gewählten Blocks: Einstellungen wirken, der Fokus bleibt im Text, sie wächst nicht mit dem Zoom.
    bt = next(x[0] for x in ids if x[1] == "bild_text")
    zb = '[data-blatt] [data-bid="%s"]' % bt
    await zur_seite_von(p, zb)
    await p.locator(zb + " .ta-ed").click()
    await expect(leiste).to_have_attribute("data-fuer", bt)
    await expect(leiste.get_by_role("radiogroup", name="Bild").get_by_role("radio")).to_have_text(["Links", "Rechts"])
    assert await leiste.get_by_role("button").evaluate_all("l => l.map(e => e.getAttribute('aria-label') || e.textContent.trim())") == ["Bild wechseln", "Bild entfernen"], "Knöpfe der Leiste"
    # Ab 1.0.0 steht sie neben dem Blatt auf Höhe des Blocks, solange dort Platz ist: Bis dahin lag sie über
    # ihm und verdeckte die Zeile davor.
    async def leiste_daneben(wo):
        kl, kb, kp = await leiste.bounding_box(), await p.locator(zb).bounding_box(), await papier.bounding_box()
        assert await leiste.get_attribute("data-lage") == "neben" and kl["x"] >= kp["x"] + kp["width"] and abs(kl["y"] - kb["y"]) <= 1, ("Leiste neben dem Blatt", wo, kl, kb, kp)
        return kl
    await leiste_daneben("100 %")
    vorher = await p.locator(zb + " .ta-zweier > :first-child").evaluate("e => e.className")
    await leiste.locator('[data-k="bl-bild-rechts"]').click()
    await expect(leiste.locator('[data-k="bl-bild-rechts"]')).to_have_attribute("aria-checked", "true")
    assert await p.locator(zb + " .ta-zweier > :first-child").evaluate("e => e.className") != vorher, "Bild steht jetzt rechts"
    await expect(p.locator(zb + " .ta-ed")).to_be_focused()
    knopf_rechts = leiste.locator('[data-k="bl-bild-rechts"]')
    hoehe_100, knopf_100 = (await leiste.bounding_box())["height"], (await knopf_rechts.bounding_box())["height"]
    await p.locator('[data-k="text-zoom-rein"]').click()
    await expect(p.locator('[data-k="text-zoom-wert"]')).to_have_text("110 %")
    await bereit(p)
    await expect(leiste).to_have_attribute("data-gesetzt", "1")
    await expect(leiste).to_be_visible()
    assert (await leiste_daneben("110 %"))["height"] == hoehe_100, ("Leiste wächst nicht mit dem Zoom", hoehe_100)
    # Ohne Platz neben dem Blatt steht sie in einer Zeile unter der Werkzeugleiste (oder unten in der
    # Fläche, wenn dort der Block selbst liegt): nie auf dem Block, und auch dort nicht größer.
    await p.locator('[data-k="text-zoom-rein"]').click()
    await expect(p.locator('[data-k="text-zoom-wert"]')).to_have_text("120 %")
    await bereit(p)
    await expect(leiste).to_have_attribute("data-gesetzt", "1")
    await expect(leiste).to_have_attribute("data-lage", "fest")
    kl, kb, kf = await leiste.bounding_box(), await p.locator(zb).bounding_box(), await p.locator("[data-flaeche]").bounding_box()
    assert (await knopf_rechts.bounding_box())["height"] == knopf_100 and kl["height"] <= hoehe_100 and (abs(kl["y"] - kf["y"] - 8) <= 1 or abs(kf["y"] + kf["height"] - kl["y"] - kl["height"] - 12) <= 1), ("Leiste fest in der Fläche", kl, kf)
    assert kl["y"] + kl["height"] <= kb["y"] or kl["y"] >= kb["y"] + kb["height"], ("Leiste verdeckt den Block nicht", kl, kb)
    await hundert(p)
    # Tastatur: vom Griff mit Tab in die Leiste, Tab am Ende in den Block, Esc ebenso.
    await p.locator(zb + " .ta-ed").click()
    await p.keyboard.press("Shift+Tab")
    await expect(p.locator(zb + " .ta-griff")).to_be_focused()
    await p.keyboard.press("Tab")
    await expect(leiste.locator('[data-k="bl-bild-links"]')).to_be_focused()
    await p.keyboard.press("Escape")
    await expect(p.locator(zb + " .ta-ed")).to_be_focused()
    # Spalten und Tabelle.
    sp = next(x[0] for x in ids if x[1] == "spalten")
    await p.locator('[data-blatt] [data-bid="%s"] .ta-ed' % sp).first.click()
    await expect(leiste).to_have_attribute("data-fuer", sp)
    await leiste.locator('[data-k="bl-spaltenzahl-3"]').click()
    await expect(p.locator('[data-blatt] [data-bid="%s"] .ta-ed' % sp)).to_have_count(3)
    tb = next(x[0] for x in ids if x[1] == "tabelle")
    await zur_seite_von(p, '[data-blatt] [data-bid="%s"]' % tb)
    await p.locator('[data-blatt] [data-bid="%s"] .ta-ed' % tb).first.click()
    await expect(leiste).to_have_attribute("data-fuer", tb)
    await expect(leiste.get_by_role("button")).to_have_text(["Zeile", "Spalte"])
    await leiste.locator('[data-k="text-tabelle-zeile-%s"]' % tb).click()
    await expect(p.locator('[data-blatt] [data-bid="%s"] .ta-tzeile' % tb)).to_have_count(5)
    await leiste.locator('[data-k="text-tabelle-spalte-%s"]' % tb).click()
    await expect(p.locator('[data-blatt] [data-bid="%s"] .ta-tzeile' % tb).first.locator(".ta-zelle")).to_have_count(4)
    # Ein gewöhnlicher Absatz hat keine Leiste.
    await zur_seite(p, 1)
    await p.locator('[data-blatt] [data-bid="%s"] .ta-ed' % absaetze[0]).click()
    await expect(leiste).to_have_count(0)
    schritt("Leiste des gewählten Blocks: „Bild Links | Rechts“, Spalten 2 | 3, Zeile und Spalte der Tabelle; über dem Block, der Fokus bleibt im Text, gleich groß bei jedem Zoom; Tab und Esc führen hinein und heraus")

    # Leerer Bildblock: ein ruhiger, gerahmter Platzhalter mit „Bild auswählen“ in der Mitte.
    leer = next(x[0] for x in ids if x[1] == "abbildung" and x[0] != next(y[0] for y in ids if y[1] == "abbildung"))
    zl = '[data-blatt] [data-bid="%s"]' % leer
    await zur_seite_von(p, zl)
    platz, knopf = p.locator(zl + " .ta-bild-leer"), p.locator(zl + " .ta-bild-leer button")
    await expect(knopf).to_have_text("Bild auswählen")
    kp, kk = await platz.bounding_box(), await knopf.bounding_box()
    assert abs(kp["height"] - 230) < 0.5 and abs(kp["x"] + kp["width"] / 2 - kk["x"] - kk["width"] / 2) <= 1 and abs(kp["y"] + kp["height"] / 2 - kk["y"] - kk["height"] / 2) <= 1, ("Knopf mittig im Platzhalter", kp, kk)
    assert await platz.evaluate("e => getComputedStyle(e).borderTopStyle") == "dashed"
    await knopf.click()
    await p.screenshot(path=fotopfad("druck-bild-leer.png"))
    wahl = p.get_by_role("dialog", name="Bilder wählen")
    await expect(wahl).to_be_visible()
    await p.keyboard.press("Escape")
    await expect(wahl).to_have_count(0)
    await expect(knopf).to_be_focused()
    # Ein Bild wählen: Es steht im Block, Wechseln und Entfernen liegen in der schwebenden Leiste.
    await knopf.click()
    await wahl.locator('[data-k="bl-wahl-m-karte"]').click()
    await wahl.locator('[data-k="bl-wahl-ok"]').click()
    await expect(p.locator(zl + " img")).to_be_visible()
    await expect(platz).to_have_count(0)
    await expect(leiste).to_have_attribute("data-fuer", leer)
    await expect(leiste.locator('[data-k="text-bild-%s"]' % leer)).to_have_text("Bild wechseln")
    await leiste.locator('[data-k="text-bild-%s-weg"]' % leer).click()
    await expect(platz).to_be_visible()
    await expect(p.locator(zl + " img")).to_have_count(0)

    # Weblayout: derselbe Griff, dieselbe Leiste; kein Block wird höher, wenn er gewählt ist.
    await p.locator('[data-k="text-ansicht-fliessend"]').click()
    await expect(p.locator("[data-fluss]")).to_have_count(0)
    hoehen_js = "() => [...document.querySelectorAll('[data-blatt] > .ta-zeile')].map(z => z.getBoundingClientRect().height)"
    await p.locator("[data-blatt] .ta-titel").click()
    hoehen = await p.evaluate(hoehen_js)
    for bid in (bt, tb, sp, absaetze[0]):
        await p.locator('[data-blatt] [data-bid="%s"] .ta-ed' % bid).first.click()
        await bereit(p)
        assert await p.evaluate(hoehen_js) == hoehen, ("Weblayout: Höhe bleibt", bid)
    await p.locator('[data-blatt] [data-bid="%s"] .ta-ed' % tb).first.click()
    await expect(leiste).to_have_attribute("data-gesetzt", "1")
    kl, kb = await leiste.bounding_box(), await p.locator('[data-blatt] [data-bid="%s"]' % tb).bounding_box()
    rand = await p.locator("[data-blatt-rahmen]").bounding_box()
    assert await leiste.get_attribute("data-lage") == "neben" and kl["x"] >= rand["x"] + rand["width"] and abs(kl["y"] - kb["y"]) <= 1, ("Weblayout: Leiste neben dem Blatt", kl, kb, rand)
    zw = p.locator('[data-blatt] [data-bid="%s"]' % tb)
    await expect(zw.locator(".ta-griff")).to_be_visible()
    kg, kz = await zw.locator(".ta-griff").bounding_box(), await zw.locator(".ta-zinhalt").bounding_box()
    assert kg["x"] + kg["width"] <= kz["x"] and abs(kg["y"] - kz["y"]) <= 1, ("Weblayout: Griff links neben dem Inhalt des Blocks", kg, kz)
    assert not fehler, fehler[:3]
    await k.close()
    schritt("Leerer Bildblock als gerahmter Platzhalter mit „Bild auswählen“ in der Mitte; im Weblayout derselbe Griff und dieselbe Leiste, kein Block wird höher")


async def bilder_und_leere_felder_100(b, basis):
    """Ein Bild steht in seiner natürlichen Größe ohne Leerraum darum, links oder mittig wie seine Unterschrift.
    Leere Quelle und leere Unterschrift nehmen keinen Platz, ihr Hinweis erscheint nur am gewählten Block."""
    bild = {"medien": "m-karte", "alt": "Karte"}
    k, p, tid, fehler = await oeffnen(b, basis, [
        {"art": "abbildung", "text": "", "daten": bild}, {"art": "absatz", "text": "Nach dem Bild. " + SATZ, "daten": {}},
        {"art": "abbildung", "text": "Mittig mit Unterschrift", "daten": dict(bild, ausrichtung="zentriert")},
        {"art": "bild_text", "text": "Das Bild steht rechts. " + SATZ, "daten": dict(bild, bildseite="rechts")},
        {"art": "zitat", "text": "Ohne Quelle.", "daten": {}}, {"art": "zitat", "text": "Mit Quelle.", "daten": {"von": "Kim Beispiel"}},
        {"art": "absatz", "text": SATZ, "daten": {}}], "Bilder und leere Felder")
    await p.evaluate(DRUCK_ATTRAPPE_JS)
    await hundert(p)
    zeile = p.locator("[data-blatt] .ta-zeile")
    await expect(zeile.locator(".ta-blockbild-rahmen[data-laedt]")).to_have_count(0)
    m = await p.evaluate("""() => {
      const z = [...document.querySelectorAll('[data-blatt] .ta-zeile')], k = e => { const r = e.getBoundingClientRect(); return [r.left, r.top, r.right, r.bottom]; };
      const f = k(document.querySelector('[data-fluss]')), breite = parseFloat(getComputedStyle(document.querySelector('[data-fluss]')).columnWidth);
      return { satz: [f[0], f[0] + breite], bilder: [0, 2, 3].map(i => { const b = z[i].querySelector('img'); return { bild: k(b), rahmen: k(b.parentNode), form: b.naturalWidth / b.naturalHeight, gross: b.naturalWidth }; }),
        block: k(z[0]), danach: k(z[1]), zitat: [k(z[4]), k(z[4].querySelector('.ta-zitat'))], hinweise: [z[0].querySelector('.ta-unterschrift'), z[4].querySelector('.ta-quelle')].map(e => getComputedStyle(e, '::before').visibility) };
    }""")
    links, rechts = m["satz"]
    for x in m["bilder"]:
        l, o, r, u = x["bild"]
        assert abs((r - l) / (u - o) - x["form"]) < 0.02 and u - o <= 345.5 and r - l <= x["gross"] + 0.5, ("Proportionen und Größe", x)
        assert abs(x["rahmen"][1] - o) < 0.5 and abs(x["rahmen"][3] - u) < 0.5, ("kein Leerraum über oder unter dem Bild", x)
    b1, b2, b3 = (x["bild"] for x in m["bilder"])
    assert abs(b1[0] - links) < 0.5 and abs((b2[0] + b2[2]) / 2 - (links + rechts) / 2) < 0.5 and abs(b3[2] - rechts) < 0.5, ("links, mittig, am rechten Rand", b1, b2, b3, m["satz"])
    # Unter dem Bild ohne Unterschrift folgt nur der Abstand des Blocks (9 pt), unter dem Zitat ohne Quelle ebenso.
    assert abs(m["block"][3] - b1[3]) < 0.5 and abs(m["danach"][1] - b1[3] - 12) < 0.5, ("kein Platz für die leere Unterschrift", m["block"], b1, m["danach"])
    assert abs(m["zitat"][0][3] - m["zitat"][1][3]) < 0.5, ("kein Platz für die leere Quelle", m["zitat"])
    assert m["hinweise"] == ["hidden", "hidden"], m["hinweise"]
    # Das leere Feld überdeckt nie die Zeile darunter: Ein Klick an ihren oberen Rand landet in ihr.
    await p.mouse.click(m["danach"][0] + 40, m["danach"][1] + 2)
    await expect(zeile.nth(1).locator(".ta-ed")).to_be_focused()
    # Mit dem Fokus im Zitat erscheint der Hinweis; ein Klick darauf nimmt die Quelle auf, und erst dann bekommt sie Platz.
    quelle = zeile.nth(4).locator(".ta-quelle")
    await zeile.nth(4).locator(".ta-zitat").click()
    assert await quelle.evaluate("e => getComputedStyle(e, '::before').visibility") == "visible"
    hoch = (await zeile.nth(4).bounding_box())["height"]
    await quelle.click()
    await expect(quelle).to_be_focused()
    assert abs((await zeile.nth(4).bounding_box())["height"] - hoch) < 0.5, "der Fokus allein ändert den Umbruch nicht"
    await p.keyboard.type("Sam Beispiel")
    await expect(quelle).to_have_text("Sam Beispiel")
    await bereit(p)
    assert (await zeile.nth(4).bounding_box())["height"] > hoch + 15
    for _ in range(len("Sam Beispiel")):
        await p.keyboard.press("Backspace")
    await expect(quelle).to_have_text("")
    s = await p.evaluate("() => __mess.schirm()")
    await p.keyboard.press("Control+p")
    await p.wait_for_function("() => window.__druck.length === 1")
    d = await bogen_messen(p, A4)
    weit = gleich(s["woerter"], d["woerter"], 1, "Bilder und leere Felder")
    assert d["seiten"] == s["seiten"], (d["seiten"], s["seiten"])
    assert not fehler, fehler[:3]
    await k.close()
    schritt("Bilder in natürlicher Größe ohne Leerraum, links, mittig und rechts; leere Quelle und Unterschrift ohne Platz, Hinweis nur am gewählten Block; der Druckbogen setzt dieselben Zeilen (größter Abstand %.3f px)" % weit)


TEILE = [drucklayout_satz_100, umbruchregeln_100, druckbogen_100, bloecke_ohne_bedienelemente_100, bilder_und_leere_felder_100]
