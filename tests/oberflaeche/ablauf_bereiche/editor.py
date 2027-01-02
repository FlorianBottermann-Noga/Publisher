"""Editor: Schreiben, Markieren, Bewegen und Einfügen wie in Word (ab 1.4.0).

Jeder Teil in TEILE läuft in einem eigenen Browserkontext mit den Beispieldaten der Attrappe (`?neu`)
und lässt sich einzeln starten: `python3 tests/oberflaeche/ablauf.py --nur <teil>`.
"""
import random
import re
from playwright.async_api import expect
from .gemeinsam import adresse, bereit, fotopfad, schritt

SATZ = "Im Untersuchungsgebiet lag die Temperatur im Juli nachts bei fast fünf Grad über dem Umland. "


async def _seite(b, basis, fehler, breite=1280, hoehe=860):
    k = await b.new_context(viewport={"width": breite, "height": hoehe}, device_scale_factor=1, locale="de-DE")
    await k.grant_permissions(["clipboard-read", "clipboard-write"], origin=basis)
    p = await k.new_page()
    p.on("pageerror", lambda e: fehler.append("Skriptfehler: " + str(e)))
    p.on("console", lambda m: fehler.append("Konsole: " + m.text) if m.type == "error" else None)
    await p.goto(adresse(basis, "schreibwerkstatt", "texte") + "?neu")
    await expect(p.locator(".pb-krumen")).to_be_visible()
    return k, p


async def _text(p, basis, bloecke, titel="Probe"):
    """Legt einen Text an und öffnet ihn; liefert seine Kennung."""
    tid = await p.evaluate("([t, bl]) => Verbindung.befehl('text_anlegen', { titel: t, bloecke: bl }).then(x => x.id)", [titel, bloecke])
    await p.goto(adresse(basis, "schreibwerkstatt", "texte", tid))
    await expect(p.locator("[data-blatt] .ta-zeile")).to_have_count(len(bloecke))
    await bereit(p)
    return tid


def absatz(text, formate=None, **daten):
    return {"art": "absatz", "text": text, "daten": dict(daten, **({"formate": {"t": formate}} if formate else {}))}


# Der Text, wie ihn der Editor speichern würde: Art, Text und Formate je Block.
STAND_JS = """async () => { const id = P.zustand.weg.teile[0]; await P.textSichern(id);
  return (await Verbindung.befehl('text_lesen', { id })).bloecke.map(b => [b.art, b.text, ((b.daten || {}).formate || {}).t || []]); }"""
# Die Auswahl am Bildschirm als Text, Absätze durch | getrennt.
AUSWAHL_JS = """() => { const s = getSelection(), r = s.rangeCount ? s.getRangeAt(0) : null; if (!r) return null;
  return [...document.querySelectorAll('[data-blatt] .ta-ed')].filter(e => r.intersectsNode(e)).map(e => { const q = document.createRange(); q.selectNodeContents(e);
    if (e.contains(r.startContainer)) q.setStart(r.startContainer, r.startOffset); if (e.contains(r.endContainer)) q.setEnd(r.endContainer, r.endOffset); return q.toString(); }).join('|'); }"""
MARKE_JS = """() => { const e = document.activeElement, s = getSelection(); if (!e || !e.classList.contains('ta-ed')) return [e && (e.dataset.k || e.tagName), null];
  const r = document.createRange(); r.selectNodeContents(e); r.setEnd(s.focusNode, s.focusOffset); return [[...document.querySelectorAll('[data-blatt] .ta-zeile')].indexOf(e.closest('.ta-zeile')), r.toString().length]; }"""


async def stand(p):
    return await p.evaluate(STAND_JS)


async def setzen(p, zeile, pos):
    """Die Schreibmarke in den Absatz `zeile` (ab 0) an die Stelle `pos`."""
    await p.evaluate("""([z, n]) => { P.bereich.beenden(); const e = document.querySelectorAll('[data-blatt] .ta-zeile')[z].querySelector('.ta-ed'); e.focus();
      const w = document.createTreeWalker(e, NodeFilter.SHOW_TEXT); let k, r = n; while ((k = w.nextNode()) && r > k.length) r -= k.length;
      getSelection().collapse(k || e, k ? r : 0); }""", [zeile, pos])


async def punkt(p, zeile, pos):
    """Die Mitte der Zeile am Bildschirm vor dem Zeichen `pos`."""
    return await p.evaluate("""([z, n]) => { const e = document.querySelectorAll('[data-blatt] .ta-zeile')[z].querySelector('.ta-ed');
      const w = document.createTreeWalker(e, NodeFilter.SHOW_TEXT); let k, r = n; while ((k = w.nextNode()) && r >= k.length) r -= k.length;
      const q = document.createRange(); q.setStart(k, r); q.setEnd(k, r + 1); const c = q.getBoundingClientRect(); return [c.left + 1, (c.top + c.bottom) / 2]; }""", [zeile, pos])


async def tippen_140(b, basis):
    """Tippen und Löschen in einem langen Text (ab 1.4.0). Bis 1.3.0 baute jede Taste die ganze Seite und jeden
    Absatz neu: Eine gehaltene Rücktaste löschte nach dem Loslassen noch sekundenlang weiter. Jetzt ändert eine
    Taste nur ihr Feld; die Zeilen bleiben dieselben Knoten, und der Rest folgt, sobald die Hände ruhen."""
    fehler = []
    k, p = await _seite(b, basis, fehler)
    bl = [{"art": "ueberschrift", "text": "Abschnitt %d" % (i // 10 + 1), "daten": {"ebene": 2}} if i % 10 == 0 else absatz(SATZ * 2 + "Absatz %d." % i, [{"von": 3, "bis": 22, "art": "fett"}] if i % 4 == 0 else None) for i in range(300)]
    await _text(p, basis, bl)
    await p.evaluate("""() => { window.__zeilen = [...document.querySelectorAll('[data-blatt] .ta-zeile')]; window.__bau = 0; const s = P.seiten.text, alt = s.bau; s.bau = function () { window.__bau++; return alt.apply(this, arguments); };
      window.__umbau = 0; new MutationObserver(l => { window.__umbau += l.filter(m => m.type === 'childList').length; }).observe(document.querySelector('[data-blatt]'), { childList: true, subtree: true }); }""")
    await setzen(p, 4, len(bl[4]["text"]))
    await p.wait_for_timeout(600)
    await p.evaluate("() => { window.__bau = 0; window.__umbau = 0; }")
    lang = len(bl[4]["text"])
    for _ in range(30):
        await p.keyboard.press("Backspace")
    m = await p.evaluate("() => ({ bau: window.__bau, umbau: window.__umbau, lang: document.activeElement.textContent.length, fett: document.activeElement.querySelector('strong').textContent })")
    assert m["lang"] == lang - 30 and m["fett"] == bl[4]["text"][3:22], m
    assert m["bau"] <= 1 and m["umbau"] == 0, ("Jede Taste baut neu", m)
    await p.keyboard.type("Wort ")
    await expect(p.locator(".ta-speicher-aktionen")).not_to_have_attribute("data-zustand", "gespeichert")
    await expect(p.locator('[data-k="text-band-rueck"]')).to_be_enabled()
    await p.wait_for_timeout(700)
    assert await p.evaluate("() => window.__bau") >= 1, "Nach der Pause fehlt das Zeichnen"
    assert await p.evaluate("() => window.__zeilen.every((z, i) => z.isConnected && document.querySelectorAll('[data-blatt] .ta-zeile')[i] === z)"), "Zeilen neu gebaut"
    assert await p.evaluate(MARKE_JS) == [4, lang - 25]
    # Enter teilt sofort: Was danach kommt, steht schon im neuen Absatz. Rücktaste am Anfang verbindet wieder.
    await p.keyboard.press("Enter")
    await p.keyboard.type("Neu")
    assert await p.evaluate(MARKE_JS) == [5, 3]
    for _ in range(4):
        await p.keyboard.press("Backspace")
    assert await p.evaluate(MARKE_JS) == [4, lang - 25]
    await expect(p.locator("[data-blatt] .ta-zeile")).to_have_count(300)
    await p.keyboard.press("Control+z")
    await p.wait_for_timeout(100)
    assert await p.evaluate("() => window.__zeilen.filter(z => z.isConnected).length") >= 299, "Rückgängig baut alles neu"
    # Strg+Z vor der ersten Pause: Der Text lautet wieder wie beim letzten Zeichnen, und so steht er auch da.
    feld = p.locator("[data-blatt] .ta-p").nth(6)
    vorher = await feld.text_content()
    for taste, erwartet in (("!", vorher + "!"), ("Backspace", vorher[:-1]), ("Delete", vorher[1:])):
        await feld.click()
        await feld.evaluate("(f, vorn) => { const r = document.createRange(); r.selectNodeContents(f); r.collapse(vorn); const s = getSelection(); s.removeAllRanges(); s.addRange(r); }", taste == "Delete")
        await p.wait_for_timeout(700)
        await p.keyboard.press(taste)
        assert await feld.text_content() == erwartet, taste
        await p.keyboard.press("Control+z")
        await expect(feld).to_have_text(vorher, timeout=300)
        await p.keyboard.press("Control+y")
        await expect(feld).to_have_text(erwartet, timeout=300)
        await p.keyboard.press("Control+z")
        await expect(feld).to_have_text(vorher, timeout=300)
    assert not fehler, fehler
    schritt("Tippen und Löschen in 300 Absätzen: Eine Taste ändert nur ihr Feld, die Zeilen bleiben stehen, Formate auch; Speicherstand und Rückgängig folgen sofort, alles andere in der Pause; Enter und Rücktaste am Rand wirken ohne Warten")

    # Im Drucklayout stehen auch die Blätter mit ihrer Seitenzahl und die Marke am Textende still: Käme eine davon bei
    # jedem Zeichnen neu, setzte WebKit den ganzen Text noch einmal.
    await p.locator('[data-k="text-ansicht-einzeln"]').click()
    await expect(p.locator('[data-seitenblatt="1"] [data-seitenzahl]')).to_have_text("1")
    await bereit(p)
    await setzen(p, 2, 3)
    await p.wait_for_timeout(700)
    await p.evaluate("""() => { window.__fest = ["[data-blatt]", "[data-seitenzahl]", "[data-flussende]"].map(x => document.querySelector(x)); window.__raus = 0;
      const m = new MutationObserver(l => l.forEach(x => x.removedNodes.forEach(n => { if (window.__fest.includes(n)) window.__raus++; }))); m.observe(document.querySelector("[data-blatt-rahmen]"), { childList: true, subtree: true }); }""")
    await p.keyboard.press("Enter")
    await p.keyboard.type("Neu")
    await p.keyboard.press("Backspace")
    await p.wait_for_timeout(700)
    assert await p.evaluate("() => window.__fest.every(x => x.isConnected) && window.__raus === 0"), "Blatt, Seitenzahl oder Marke am Textende kamen neu"
    assert not fehler, fehler
    schritt("Drucklayout: Blatt, Seitenzahl und Marke am Textende bleiben beim Schreiben dieselben Knoten")
    await k.close()


async def bereich_140(b, basis):
    """Markieren und Bewegen über Absätze hinweg (ab 1.4.0): Maus, Umschalt und Klick, Umschalt und Pfeile,
    Strg+A; Löschen, Überschreiben, Formatieren, Ausrichten und Rückgängig für den ganzen Bereich; die
    Schreibmarke wandert mit den Pfeilen wie in einem einzigen Text und hält ihre waagrechte Lage."""
    fehler = []
    k, p = await _seite(b, basis, fehler)
    eins, zwei, drei, vier = "Der erste Absatz mit einigen Worten.", "Kurz.", "Der dritte Absatz ist wieder etwas länger.", "Und der letzte Absatz schließt den Text."
    await _text(p, basis, [absatz(eins), absatz(zwei), absatz(drei, [{"von": 4, "bis": 10, "art": "kursiv"}]), absatz(vier)])

    # Ziehen mit der Maus, vorwärts und rückwärts.
    x0, y0 = await punkt(p, 0, 4)
    x1, y1 = await punkt(p, 2, 10)
    for von, bis in (((x0, y0), (x1, y1)), ((x1, y1), (x0, y0))):
        await p.mouse.move(*von)
        await p.mouse.down()
        await p.mouse.move((von[0] + bis[0]) / 2, (von[1] + bis[1]) / 2, steps=4)
        await p.mouse.move(*bis, steps=4)
        await p.mouse.up()
        assert await p.evaluate(AUSWAHL_JS) == eins[4:] + "|" + zwei + "|" + drei[:10], ("Ziehen", von, bis, await p.evaluate(AUSWAHL_JS))
    await p.wait_for_timeout(500)
    assert await p.evaluate(AUSWAHL_JS) == eins[4:] + "|" + zwei + "|" + drei[:10], "Nach dem Zeichnen ist die Auswahl weg"
    await p.keyboard.type("X")
    await expect(p.locator("[data-blatt] .ta-zeile")).to_have_count(2)
    await p.keyboard.type("Y")
    assert await stand(p) == [["absatz", eins[:4] + "XY" + drei[10:], []], ["absatz", vier, []]], await stand(p)
    await p.keyboard.press("Control+z")
    await expect(p.locator("[data-blatt] .ta-zeile")).to_have_count(4)
    await p.wait_for_timeout(100)
    assert await p.evaluate(AUSWAHL_JS) == eins[4:] + "|" + zwei + "|" + drei[:10], "Rückgängig zeigt die Markierung wieder"
    assert (await stand(p))[2] == ["absatz", drei, [{"art": "kursiv", "von": 4, "bis": 10}]], await stand(p)
    schritt("Markieren mit der Maus über drei Absätze, vorwärts und rückwärts; die erste getippte Taste ersetzt den Bereich, Rückgängig bringt Text, Formate und Markierung zurück")

    # Umschalt und Klick, Umschalt und Pfeile.
    await p.mouse.click(*(await punkt(p, 1, 2)))
    await p.keyboard.down("Shift")
    await p.mouse.click(*(await punkt(p, 3, 3)))
    await p.keyboard.up("Shift")
    assert await p.evaluate(AUSWAHL_JS) == "rz.|" + drei + "|Und", await p.evaluate(AUSWAHL_JS)
    await setzen(p, 1, 3)
    for _ in range(4):
        await p.keyboard.press("Shift+ArrowRight")
    assert await p.evaluate(AUSWAHL_JS) == "z.|D", await p.evaluate(AUSWAHL_JS)
    await p.keyboard.press("Shift+Control+ArrowRight")
    assert await p.evaluate(AUSWAHL_JS) == "z.|Der ", await p.evaluate(AUSWAHL_JS)
    for _ in range(3):
        await p.keyboard.press("Shift+Control+ArrowLeft")
    assert await p.evaluate(AUSWAHL_JS) == "z", await p.evaluate(AUSWAHL_JS)
    await p.keyboard.press("Shift+ArrowDown")
    await p.keyboard.press("Shift+ArrowDown")
    await p.keyboard.press("Shift+Control+End")
    assert await p.evaluate(AUSWAHL_JS) == "z.|" + drei + "|" + vier, await p.evaluate(AUSWAHL_JS)
    await p.keyboard.press("ArrowLeft")
    assert await p.evaluate(MARKE_JS) == [1, 3], "Pfeil nach links geht an den Anfang der Markierung"

    # Strg+A, Formate und Ausrichtung für alles.
    await p.keyboard.press("Control+a")
    assert await p.evaluate(AUSWAHL_JS) == "|".join([eins, zwei, drei, vier])
    await p.keyboard.press("Control+b")
    await expect(p.locator('[data-k="text-band-fett"]')).to_have_attribute("aria-pressed", "true")
    assert [[f["art"], f["von"], f["bis"]] for x in await stand(p) for f in x[2] if f["art"] == "fett"] == [["fett", 0, len(x)] for x in (eins, zwei, drei, vier)], await stand(p)
    assert await p.evaluate(AUSWAHL_JS) == "|".join([eins, zwei, drei, vier]), "Nach dem Formatieren bleibt markiert"
    await p.keyboard.press("Control+b")
    await expect(p.locator('[data-k="text-band-fett"]')).to_have_attribute("aria-pressed", "false")
    await p.keyboard.press("Control+e")
    await expect(p.locator('[data-blatt] .ta-p[style*="center"]')).to_have_count(4)
    await p.keyboard.press("Control+l")
    await expect(p.locator('[data-blatt] .ta-p[style*="center"]')).to_have_count(0)
    await p.keyboard.press("Control+Shift+L")
    await expect(p.locator('[data-blatt] .ta-liste')).to_have_count(4)
    await p.keyboard.press("Control+Shift+N")
    await expect(p.locator('[data-blatt] .ta-liste')).to_have_count(0)
    assert await p.evaluate(AUSWAHL_JS) == "|".join([eins, zwei, drei, vier])
    await p.keyboard.press("Control+Shift+K")
    await expect(p.locator(".pb-toast", has_text="Markiere dafür Text in einem einzigen Absatz.")).to_be_visible()
    await p.keyboard.press("Delete")
    assert await stand(p) == [["absatz", "", []]], await stand(p)
    await p.keyboard.type("Neu")
    assert await p.evaluate(MARKE_JS) == [0, 3]
    await p.keyboard.press("Control+z")
    await p.keyboard.press("Control+z")
    await expect(p.locator("[data-blatt] .ta-zeile")).to_have_count(4)
    schritt("Umschalt und Klick, Umschalt und Pfeile (auch wortweise, auch zurück), Strg+A; Fett, Ausrichtung und Liste für alle markierten Absätze, die Markierung bleibt; Entf löscht alles, Rückgängig holt es zurück")

    # Die Schreibmarke: am Rand weiter in den Nachbarn, auf und ab bei derselben waagrechten Lage.
    await setzen(p, 0, len(eins))
    await p.keyboard.press("ArrowRight")
    assert await p.evaluate(MARKE_JS) == [1, 0]
    await p.keyboard.press("ArrowLeft")
    assert await p.evaluate(MARKE_JS) == [0, len(eins)]
    await setzen(p, 0, 20)
    x = (await punkt(p, 0, 20))[0]
    await p.keyboard.press("ArrowDown")
    assert await p.evaluate(MARKE_JS) == [1, len(zwei)], await p.evaluate(MARKE_JS)
    await p.keyboard.press("ArrowDown")
    z, n = await p.evaluate(MARKE_JS)
    assert z == 2 and abs((await punkt(p, 2, n))[0] - x) < 8, ("Waagrechte Lage verloren", z, n)
    await p.keyboard.press("ArrowUp")
    await p.keyboard.press("ArrowUp")
    z, n = await p.evaluate(MARKE_JS)
    assert [z, n] == [0, 20], (z, n)
    await p.keyboard.press("ArrowUp")
    assert await p.evaluate("() => document.activeElement.classList.contains('ta-titel')"), "Über dem ersten Absatz steht der Titel"
    await p.keyboard.press("ArrowDown")
    assert (await p.evaluate(MARKE_JS))[0] == 0
    await p.keyboard.press("Control+End")
    assert await p.evaluate(MARKE_JS) == [3, len(vier)]
    await p.keyboard.press("Control+Home")
    assert await p.evaluate(MARKE_JS) == [0, 0]
    await p.keyboard.press("Control+ArrowDown")
    assert await p.evaluate(MARKE_JS) == [1, 0]
    # Ein Klick neben oder zwischen die Absätze setzt die Schreibmarke an die nächste Stelle.
    kasten = await p.locator("[data-blatt]").bounding_box()
    await p.mouse.click(kasten["x"] + 20, (await punkt(p, 2, 0))[1])
    assert await p.evaluate(MARKE_JS) == [2, 0], await p.evaluate(MARKE_JS)
    await p.mouse.click(kasten["x"] + 200, kasten["y"] + kasten["height"] - 20)
    assert (await p.evaluate(MARKE_JS))[0] == 3, await p.evaluate(MARKE_JS)
    assert not fehler, fehler
    schritt("Pfeile führen von Absatz zu Absatz und halten die waagrechte Lage, auch über einen kurzen Absatz; Strg+Pos1, Strg+Ende und Strg+Pfeil; ein Klick neben den Text setzt die Schreibmarke an die nächste Stelle")

    # Mit Bausteinen dazwischen: Sie gehören ganz zur Markierung.
    await _text(p, basis, [absatz("Davor steht Text."), {"art": "tabelle", "text": "A\tB\n1\t2"}, {"art": "trennlinie", "text": ""}, {"art": "ueberschrift", "text": "Danach", "daten": {"ebene": 2}}, absatz("Ende.")])
    await setzen(p, 0, 6)
    await p.keyboard.down("Shift")
    await p.mouse.click(*(await punkt(p, 3, 2)))
    await p.keyboard.up("Shift")
    await p.keyboard.press("Backspace")
    assert await stand(p) == [["absatz", "Davor nach", []], ["absatz", "Ende.", []]], await stand(p)
    await p.keyboard.press("Control+z")
    await expect(p.locator("[data-blatt] .ta-zeile")).to_have_count(5)
    await setzen(p, 0, 3)
    await p.keyboard.press("ArrowDown")
    assert await p.evaluate("() => document.activeElement.classList.contains('ta-zelltext')")
    for _ in range(2):
        await p.keyboard.press("ArrowDown")
    assert (await p.evaluate(MARKE_JS))[0] == 3, "Die Trennlinie hat kein Feld: Die Schreibmarke überspringt sie"
    assert not fehler, fehler
    schritt("Tabelle und Trennlinie in der Markierung gehen mit; die Pfeile führen in die Tabelle hinein, durch ihre Zeilen und über die Linie hinweg")

    # Alt mit einem Buchstaben ist ein Kürzel: Es löscht nichts. Am Mac führen ⌘ und ⌥ statt Strg.
    await p.keyboard.press("Control+a")
    await p.keyboard.press("Alt+q")
    await expect(p.locator("[data-blatt] .ta-zeile")).to_have_count(5)
    await p.add_init_script("Object.defineProperty(navigator, 'platform', { get: () => 'MacIntel' }); Object.defineProperty(navigator, 'userAgentData', { get: () => undefined })")
    await _text(p, basis, [absatz(eins), absatz(zwei), absatz(vier)])
    await setzen(p, 1, 2)
    await p.keyboard.press("Meta+ArrowDown")
    assert await p.evaluate(MARKE_JS) == [2, len(vier)], await p.evaluate(MARKE_JS)
    await p.keyboard.press("Meta+ArrowUp")
    assert await p.evaluate(MARKE_JS) == [0, 0], await p.evaluate(MARKE_JS)
    await setzen(p, 1, len(zwei))
    await p.keyboard.press("Shift+ArrowRight")
    await p.keyboard.press("Shift+Alt+ArrowRight")
    assert await p.evaluate(AUSWAHL_JS) == "|Und ", await p.evaluate(AUSWAHL_JS)
    await p.keyboard.press("Shift+Meta+ArrowRight")
    assert await p.evaluate(AUSWAHL_JS) == "|" + vier, await p.evaluate(AUSWAHL_JS)
    await p.keyboard.press("Shift+Meta+ArrowUp")
    assert await p.evaluate(AUSWAHL_JS) == eins + "|" + zwei, await p.evaluate(AUSWAHL_JS)
    assert not fehler, fehler
    schritt("Alt mit einem Buchstaben löscht nichts Markiertes; am Mac führen ⌘ und ⌥ mit den Pfeilen an den Rand des Texts, der Zeile und des Worts")
    await k.close()


async def ablage_140(b, basis):
    """Ausschneiden, Kopieren und Einfügen (ab 1.4.0): über Absätze mit Formaten, aus Word, LibreOffice und dem
    Browser; fremdes HTML läuft nie, und nur erlaubte Links bleiben."""
    fehler = []
    k, p = await _seite(b, basis, fehler)
    await _text(p, basis, [absatz("Eins mit fettem Wort.", [{"von": 9, "bis": 15, "art": "fett"}]), {"art": "ueberschrift", "text": "Zwei", "daten": {"ebene": 3}}, absatz("Drei am Ende."), absatz("")])
    await setzen(p, 0, 5)
    await p.keyboard.down("Shift")
    await p.mouse.click(*(await punkt(p, 2, 4)))
    await p.keyboard.up("Shift")
    await p.keyboard.press("Control+c")
    ab = await p.evaluate("async () => { const i = (await navigator.clipboard.read())[0]; return [await navigator.clipboard.readText(), i.types.includes('text/html') ? await (await i.getType('text/html')).text() : '']; }")
    assert ab[0].replace("\r\n", "\n") == "mit fettem Wort.\nZwei\nDrei" and "<strong>fettem</strong>" in ab[1] and "<h3>Zwei</h3>" in ab[1], ab
    await setzen(p, 3, 0)
    await p.keyboard.press("Control+v")
    await expect(p.locator("[data-blatt] .ta-zeile")).to_have_count(6)
    assert (await stand(p))[3:] == [["absatz", "mit fettem Wort.", [{"art": "fett", "von": 4, "bis": 10}]], ["ueberschrift", "Zwei", []], ["absatz", "Drei", []]], await stand(p)
    assert await p.evaluate(MARKE_JS) == [5, 4]
    # Mitten in einen Absatz: Der erste und der letzte Teil schließen an, Ausschneiden räumt auf.
    await setzen(p, 2, 4)
    await p.keyboard.press("Control+v")
    assert [x[:2] for x in (await stand(p))[2:5]] == [["absatz", "Dreimit fettem Wort."], ["ueberschrift", "Zwei"], ["absatz", "Drei am Ende."]], await stand(p)
    await p.keyboard.press("Control+z")
    await p.keyboard.press("Control+a")
    await p.keyboard.press("Control+x")
    assert await stand(p) == [["absatz", "", []]]
    await p.keyboard.press("Control+v")
    assert len(await stand(p)) == 6 and (await stand(p))[0] == ["absatz", "Eins mit fettem Wort.", [{"art": "fett", "von": 9, "bis": 15}]], await stand(p)
    schritt("Kopieren über drei Absätze (einfacher Text und HTML), Einfügen mit Formaten und Überschrift, mitten in einen Absatz und in einen leeren; Ausschneiden von allem und zurück")

    async def einfuegen(html, klar, text=""):
        await _text(p, basis, [absatz(text)])
        await setzen(p, 0, len(text))
        await p.evaluate("""([h, k]) => { const c = new DataTransfer(); if (h) c.setData('text/html', h); c.setData('text/plain', k);
          document.activeElement.dispatchEvent(new ClipboardEvent('paste', { clipboardData: c, bubbles: true, cancelable: true })); }""", [html, klar])
        return await stand(p)

    word = """<html xmlns:o="urn:schemas-microsoft-com:office:office"><head><style>p { color: red }</style></head><body><!--StartFragment-->
<h1>Titel</h1><p class=MsoNormal>Ein <b>fettes</b> und
<i>kursives</i> Wort, <a href="https://example.org/a?b=1">Link</a>.<o:p></o:p></p><p class=MsoNormal><o:p>&nbsp;</o:p></p>
<p class=MsoListParagraphCxSpFirst style='text-indent:-18.0pt;mso-list:l0 level1 lfo1'><![if !supportLists]><span style='mso-list:Ignore'>·<span>&nbsp;&nbsp; </span></span><![endif]>Punkt</p>
<p class=MsoListParagraphCxSpLast style='mso-list:l1 level1 lfo2'><span style='mso-list:Ignore'>1.<span>&nbsp; </span></span>Nummer</p>
<table><tr><td><p>A</p></td><td><p>B</p></td></tr><tr><td>1</td><td>2</td></tr></table><!--EndFragment--></body></html>"""
    x = await einfuegen(word, "egal")
    assert [y[:2] for y in x] == [["ueberschrift", "Titel"], ["absatz", "Ein fettes und kursives Wort, Link."], ["liste", "Punkt"], ["liste", "Nummer"], ["tabelle", "A\tB\n1\t2"], ["absatz", ""]], x
    assert x[1][2] == [{"art": "fett", "von": 4, "bis": 10}, {"art": "kursiv", "von": 15, "bis": 23}, {"art": "link", "von": 30, "bis": 34, "wert": "https://example.org/a?b=1"}], x[1]
    docs = """<meta charset="utf-8"><b style="font-weight:normal"><p><span style="font-weight:700">Fett</span><span style="font-weight:400"> nicht</span></p><ul><li><p>Eins</p></li><li><p>Zwei</p></li></ul></b>"""
    x = await einfuegen(docs, "egal", "Davor ")
    assert x == [["absatz", "Davor Fett nicht", [{"art": "fett", "von": 6, "bis": 10}]], ["liste", "Eins", []], ["liste", "Zwei", []]], x
    boese = """<p onclick="window.__boese=1">Gut <a href="javascript:window.__boese=1">eins</a> <a href="https://a@b.example">zwei</a></p><script>window.__boese=1</script><img src="x" onerror="window.__boese=1"><svg onload="window.__boese=1"></svg><iframe srcdoc="<script>parent.__boese=1</script>"></iframe>"""
    x = await einfuegen(boese, "egal")
    await p.wait_for_timeout(200)
    assert x == [["absatz", "Gut eins zwei", []]] and await p.evaluate("() => window.__boese") is None, x
    assert await einfuegen("", "Zeile eins\r\n\r\nZeile zwei") == [["absatz", "Zeile eins", []], ["absatz", "Zeile zwei", []]]
    assert await einfuegen("", "nur ein Wort", "Hier: ") == [["absatz", "Hier: nur ein Wort", []]]
    # Ohne Formate (Strg+Umschalt+V) und in eine Zelle: nur der Text.
    await _text(p, basis, [{"art": "tabelle", "text": "A\tB\n1\t2"}])
    await p.locator("[data-blatt] .ta-zelltext").first.click()
    await p.evaluate("""() => { const c = new DataTransfer(); c.setData('text/plain', 'x\\ty\\nz'); document.activeElement.dispatchEvent(new ClipboardEvent('paste', { clipboardData: c, bubbles: true, cancelable: true })); }""")
    assert (await stand(p))[0][1].split("\n")[1] == "1\t2" and "\n" not in (await stand(p))[0][1].split("\t")[0], await stand(p)
    assert not fehler, fehler
    schritt("Einfügen aus Word (Überschrift, Formate, Link, Listen, Tabelle) und Google Docs; fremde Skripte, Bilder und unerlaubte Links bleiben draußen; einfacher Text wird zu Absätzen, eine Zelle bleibt eine Zelle")
    await k.close()


async def schliessen_140(b, basis):
    """Vor dem Schließen fragt Publisher (ab 1.4.0): Bis 1.3.0 ging das Fenster zu, und die Änderungen galten
    stillschweigend. Jetzt zählt, was die Person speichert; das Sichern nebenher schützt nur vor einem Absturz."""
    fehler = []
    k, p = await _seite(b, basis, fehler)
    fenster, stand_unten, knopf = p.locator('[data-k="schluss"]'), p.locator(".ta-speicher-aktionen"), p.locator('[data-k="text-speichern"]')

    async def huelle(soll_fragen):
        """Wie die Hülle: fragt, ob sie schließen darf, und liefert, was die Oberfläche bis dahin antwortet."""
        await p.evaluate("() => { window.__PUBLISHER_ATTRAPPE__.werkstattAendern(w => { w.schliessen = []; }); window.dispatchEvent(new Event('publisher-schliessen')); }")
        await p.wait_for_function("n => window.__PUBLISHER_ATTRAPPE__.werkstattLesen().schliessen.includes(n)", arg="fragt" if soll_fragen else "ja")
        await expect(fenster).to_have_count(1 if soll_fragen else 0)

    async def antwort():
        return await p.evaluate("() => window.__PUBLISHER_ATTRAPPE__.werkstattLesen().schliessen")

    async def gelesen(tid):
        return await p.evaluate("id => Verbindung.befehl('text_lesen', { id }).then(x => [x.titel, x.bloecke.map(b => b.text), x.revision])", tid)

    tid = await _text(p, basis, [absatz("Der alte Stand.")], "Brief")
    await huelle(False)
    assert await antwort() == ["angekommen", "ja"], await antwort()

    # Geändert und nebenher gesichert: Unten steht „Speichern“, und vor dem Schließen kommt die Frage.
    await setzen(p, 0, 15)
    await p.keyboard.type(" Neu.")
    await expect(knopf).to_have_text("Speichern")
    await expect(stand_unten).to_have_attribute("data-zustand", "gespeichert", timeout=8000)
    await expect(knopf).to_have_text("Speichern")
    assert (await gelesen(tid))[1] == ["Der alte Stand. Neu."], "Nebenher gesichert, falls Publisher abstürzt"
    await huelle(True)
    await expect(fenster).to_contain_text("Du hast „Brief“ geändert und noch nicht gespeichert.")
    await expect(p.locator('[data-k="schluss-ja"]')).to_be_focused()
    await p.keyboard.press("Escape")
    await expect(fenster).to_have_count(0)
    await p.wait_for_function("() => window.__PUBLISHER_ATTRAPPE__.werkstattLesen().schliessen.includes('nein')")
    assert await antwort() == ["angekommen", "fragt", "nein"], await antwort()
    assert await p.evaluate(MARKE_JS) == [0, 20], "Wer bleibt, schreibt weiter, wo die Schreibmarke stand"
    await expect(knopf).to_have_text("Speichern")
    await huelle(True)
    await p.keyboard.press("Enter")
    await p.wait_for_function("() => window.__PUBLISHER_ATTRAPPE__.werkstattLesen().schliessen.includes('ja')")
    await expect(knopf).to_have_text("Gespeichert")
    await huelle(False)
    schritt("Schließen: Ohne Änderung geht es gleich zu; mit Änderung fragt Publisher, Esc bleibt, „Speichern“ speichert und schließt; danach fragt es nicht noch einmal")

    # „Nicht speichern“ sofort nach dem Tippen: Der Stand von vorher gilt, die Änderungen stehen unter „Versionen“.
    vorher = await gelesen(tid)
    await setzen(p, 0, 0)
    await p.keyboard.type("Weg damit. ")
    await huelle(True)
    await p.locator('[data-k="schluss-nein"]').click()
    await p.wait_for_function("() => window.__PUBLISHER_ATTRAPPE__.werkstattLesen().schliessen.includes('ja')")
    nachher = await gelesen(tid)
    assert nachher[:2] == vorher[:2] and nachher[2] > vorher[2], (vorher, nachher)
    alte = await p.evaluate("([id, n]) => Verbindung.befehl('text_version_lesen', { id, revision: n }).then(x => x.bloecke[0].text)", [tid, nachher[2] - 1])
    assert alte == "Weg damit. " + vorher[1][0], alte
    await expect(p.locator("[data-blatt] .ta-p").first).to_have_text(vorher[1][0])
    await expect(knopf).to_have_text("Gespeichert")
    # Läuft Publisher im Hintergrund weiter, steht der Text noch da: Lesen und Anklicken ändert nichts.
    for zeile in range(await p.locator("[data-blatt] .ta-zeile").count()):
        await p.locator("[data-blatt] .ta-zeile").nth(zeile).locator(".ta-ed").first.click()
        await p.keyboard.press("End")
    await huelle(False)

    # Strg+S entscheidet, Rückgängig bis zum gespeicherten Stand ist keine Änderung.
    await setzen(p, 0, 3)
    await p.keyboard.type("X")
    await p.keyboard.press("Control+s")
    await expect(knopf).to_have_text("Gespeichert")
    await p.keyboard.type("Y")
    await expect(knopf).to_have_text("Speichern")
    await p.keyboard.press("Control+z")
    await expect(knopf).to_have_text("Gespeichert", timeout=8000)
    await huelle(False)
    schritt("„Nicht speichern“ holt den Stand von vorher zurück, die verworfene Fassung bleibt unter „Versionen“; Strg+S speichert; Rückgängig bis zum gespeicherten Stand fragt nicht")

    # Mehrere Texte, auch ein neuer und einer aus einer Word-Datei; offen bleibt es über den Wechsel der Seite hinweg.
    await setzen(p, 0, 0)
    await p.keyboard.type("A")
    await p.evaluate("() => P.navigiere('texte')")
    await p.evaluate("() => P.neuerText()")
    await expect(p.locator(".ta-titel")).to_be_focused()
    await p.keyboard.type("Ganz neu")
    neu = await p.evaluate("() => P.zustand.weg.teile[0]")
    await huelle(True)
    await expect(p.locator('[data-k="schluss-liste"] li')).to_have_text(["Brief", "Ganz neu"])
    await p.locator('[data-k="schluss-nein"]').click()
    await p.wait_for_function("() => window.__PUBLISHER_ATTRAPPE__.werkstattLesen().schliessen.includes('ja')")
    liste = await p.evaluate("() => Verbindung.befehl('texte_liste', {}).then(l => l.map(x => x.id))")
    assert neu not in liste and tid in liste, "Der neue Text liegt im Papierkorb"
    await p.evaluate("""() => { window.__PUBLISHER_ATTRAPPE__.werkstattAendern(w => { w.dokumente = [{ name: 'Vertrag.docx', titel: 'Vertrag', bloecke: [{ art: 'absatz', text: 'Absatz eins.' }] }]; }); window.dispatchEvent(new Event('publisher-dokumente')); }""")
    await p.locator('[data-k="dok-nein"]').click()
    await expect(p.locator("[data-blatt] .ta-p").first).to_have_text("Absatz eins.")
    # Wer noch keine Ansicht gewählt hat, sieht ein Dokument wie in Word in Seiten.
    await expect(p.locator("[data-papier]")).to_have_attribute("data-seiten", "1")
    await bereit(p)
    await huelle(False)
    await setzen(p, 0, 12)
    await p.keyboard.press("Backspace")
    await huelle(True)
    await expect(p.locator('[data-k="schluss-datei"]')).to_contain_text("Die Datei „Vertrag.docx“ selbst ändert Publisher nicht.")
    await p.locator('[data-k="schluss-abbrechen"]').click()
    await expect(fenster).to_have_count(0)
    schritt("Mehrere Texte in einer Frage, auch nach einem Seitenwechsel; ein neuer Text kommt ohne Speichern in den Papierkorb; bei einer Word-Datei steht, dass sie selbst bleibt")

    # Lässt sich nicht speichern: Publisher bleibt offen und sagt warum; ohne Speichern geht es trotzdem zu.
    await p.evaluate("() => { const A = window.__PUBLISHER_ATTRAPPE__; window.__alt = A.befehlFn('text_speichern'); A.befehl('text_speichern', () => { throw A.fehler('intern', 'Die Festplatte ist voll.'); }); }")
    await p.keyboard.press("Control+End")
    await p.keyboard.type("!")
    await huelle(True)
    await p.locator('[data-k="schluss-ja"]').click()
    await expect(p.locator('[data-k="schluss-fehler"]')).to_contain_text("Die Festplatte ist voll.")
    assert "ja" not in await antwort()
    await p.locator('[data-k="schluss-nein"]').click()
    await expect(p.locator('[data-k="schluss-nein"]')).to_have_text("Ohne Speichern schließen")
    await p.locator('[data-k="schluss-nein"]').click()
    await p.wait_for_function("() => window.__PUBLISHER_ATTRAPPE__.werkstattLesen().schliessen.includes('ja')")
    # Antwortet das Speichern gar nicht, kommt die Frage trotzdem, und das Fenster lässt sich schließen.
    await p.evaluate("() => { const A = window.__PUBLISHER_ATTRAPPE__; A.befehl('text_speichern', window.__alt); A.testVerzoegern('text_speichern', 600000); }")
    await p.locator("[data-blatt] .ta-p").first.click()
    await p.keyboard.type("?")
    await huelle(True)
    await p.locator('[data-k="schluss-ja"]').click()
    await expect(p.locator('[data-k="schluss-fehler"]')).to_contain_text("Das Speichern antwortet nicht.")
    await p.locator('[data-k="schluss-nein"]').click()
    await expect(p.locator('[data-k="schluss-nein"]')).to_have_text("Ohne Speichern schließen")
    await p.locator('[data-k="schluss-nein"]').click()
    await p.wait_for_function("() => window.__PUBLISHER_ATTRAPPE__.werkstattLesen().schliessen.includes('ja')")
    await k.close()
    assert not [f for f in fehler if "Festplatte" not in f], fehler
    schritt("Misslingt das Speichern oder antwortet es nicht, bleibt Publisher offen und nennt den Grund; schließen lässt es sich trotzdem")

    # In jeder Sprache und am Handy passt das Fenster.
    k, p = await _seite(b, basis, fehler, 390, 800)
    tid = await _text(p, basis, [absatz("Text.")], "Ein recht langer Titel für einen kurzen Text")
    await p.locator("[data-blatt] .ta-p").first.click()
    await p.keyboard.type("Neu")
    for sprache in ("de", "en", "fr", "es"):
        await p.evaluate("l => P.setze({ sprache: l })", sprache)
        await p.evaluate("() => { P.schluss.fragen(); }")
        await expect(p.locator('[data-k="schluss"]')).to_be_visible()
        m = await p.evaluate("() => { const f = document.querySelector('[data-k=\"schluss\"]'); return { quer: f.scrollWidth - f.clientWidth, knoepfe: [...f.querySelectorAll('.pb-fenster-fuss button')].map(x => [x.textContent, x.scrollWidth > x.clientWidth + 1, x.getBoundingClientRect().right <= innerWidth]) }; }")
        assert m["quer"] <= 0 and len(m["knoepfe"]) == 3 and all(not x[1] and x[2] for x in m["knoepfe"]), (sprache, m)
        await p.locator('[data-k="schluss-abbrechen"]').click()
    await k.close()
    schritt("Die Frage passt in vier Sprachen auf 390 px")


# Steht im Blatt, was im Text steht? Jedes Zeichen mit seinen Formaten (F, K, U, D, L) und jede Fußnote (#) an
# ihrem Platz; leer heißt ja.
GLEICH_JS = """() => {
  const d = window.__dok || (window.__dok = document.querySelector('[data-blatt] .ta-ed')._d), zeilen = [...document.querySelectorAll('[data-blatt] .ta-zeile')];
  if (zeilen.length !== d.bloecke.length) return zeilen.length + ' Zeilen statt ' + d.bloecke.length;
  for (let i = 0; i < zeilen.length; i++) {
    const b = d.bloecke[i], f = zeilen[i].querySelector('.ta-ed'), l = ((b.daten || {}).formate || {}).t || [], ist = [], soll = [];
    if (f._key !== b.id + ':t') return 'Reihenfolge in Zeile ' + i;
    (function geh(k, fo) { for (const n of k.childNodes) {
      if (n.nodeType === 3) for (const z of n.data.split('')) ist.push(z + [...fo].sort().join(''));
      else if (n.dataset.notizWert) ist.push('#' + JSON.parse(n.dataset.notizWert).wert);
      else geh(n, fo.concat({ STRONG: 'F', EM: 'K', U: 'U', S: 'D', SPAN: 'L' }[n.tagName] || '?')); } })(f, []);
    for (let n = 0; n <= b.text.length; n++) {
      l.filter(x => x.art === 'fussnote' && x.bis === n).forEach(x => soll.push('#' + x.wert));
      if (n < b.text.length) soll.push(b.text[n] + l.filter(x => x.art !== 'fussnote' && x.von <= n && x.bis > n).map(x => ({ fett: 'F', kursiv: 'K', unterstrichen: 'U', durchgestrichen: 'D', link: 'L' }[x.art])).sort().join(''));
    }
    if (JSON.stringify(ist) !== JSON.stringify(soll)) return b.art + ' in Zeile ' + i + ': steht ' + ist.join(' ') + ', soll ' + soll.join(' ');
  }
  return ''; }"""


async def gleich_140(b, basis):
    """Was dasteht, ist, was gespeichert wird (ab 1.4.0): Der Editor zeichnet nach einer Taste nur noch, was sich
    änderte. Dieser Teil vergleicht Blatt und Text nach jeder Taste, erst gezielt, dann mit gewürfelten."""
    fehler = []
    k, p = await _seite(b, basis, fehler)

    async def gleich(spur):
        # Was eine Taste nicht selbst zeichnet (Strg+Z), zeichnet das nächste Bild.
        if await p.evaluate(GLEICH_JS):
            await p.evaluate("() => new Promise(r => requestAnimationFrame(() => requestAnimationFrame(r)))")
            m = await p.evaluate(GLEICH_JS)
            assert not m, (spur, m)

    async def formate(zeile):
        return sorted((x["art"], x["von"], x["bis"]) for x in await p.evaluate("i => ((window.__dok.bloecke[i].daten || {}).formate || {}).t || []", zeile))

    await _text(p, basis, [absatz("Ein fetter Schluss", [{"art": "fett", "von": 4, "bis": 18}]), absatz("Wort mit Note", [{"art": "fussnote", "von": 13, "bis": 13, "wert": "Quelle"}]),
                           absatz("Siehe hier", [{"art": "link", "von": 6, "bis": 10, "wert": "https://example.org/"}])])
    # Enter hinter fettem Text: Er bleibt fett stehen, auch nach dem nächsten Zeichnen.
    await setzen(p, 0, 18)
    await p.keyboard.press("Enter")
    await gleich("Enter hinter Fett")
    await p.wait_for_timeout(600)
    await gleich("Enter hinter Fett, nach der Pause")
    assert await formate(0) == [("fett", 4, 18)]
    await p.keyboard.press("Backspace")
    # Vor einem fetten Wort schreibt man schlicht, dahinter fett weiter.
    await setzen(p, 0, 4)
    await p.keyboard.type("so ")
    await gleich("vor Fett")
    assert await formate(0) == [("fett", 7, 21)]
    # Hinter einer Fußnote bleibt sie an ihrem Wort; davor rückt sie mit.
    await p.locator("[data-blatt] .ta-p").nth(1).evaluate("f => { f.focus(); const r = document.createRange(); r.selectNodeContents(f); r.collapse(false); const s = getSelection(); s.removeAllRanges(); s.addRange(r); }")
    await p.keyboard.type(" und mehr")
    await gleich("hinter der Fußnote")
    assert await formate(1) == [("fussnote", 13, 13)]
    await p.locator("[data-blatt] .ta-p").nth(1).evaluate("f => { const r = document.createRange(); r.setStartBefore(f.querySelector('[data-notiz]')); r.collapse(true); const s = getSelection(); s.removeAllRanges(); s.addRange(r); }")
    await p.keyboard.type("n")
    await gleich("vor der Fußnote")
    assert await formate(1) == [("fussnote", 14, 14)]
    # Ein Link endet an seinem Ende.
    await setzen(p, 2, 10)
    await p.keyboard.type(" nach")
    await gleich("hinter dem Link")
    assert await formate(2) == [("link", 6, 10)]
    schritt("Fett bleibt nach Enter stehen, Fußnoten bleiben an ihrem Wort, ein Link endet an seinem Ende")

    # Gewürfelt, mit festem Anfang: Jeder Lauf drückt dieselben Tasten.
    tasten = [("text", 26), ("Backspace", 16), ("Delete", 7), ("Enter", 7), ("Control+z", 9), ("Control+y", 4), ("ArrowLeft", 5), ("ArrowRight", 5), ("ArrowUp", 5), ("ArrowDown", 5), ("Home", 2), ("End", 2),
              ("Shift+ArrowLeft", 4), ("Shift+ArrowRight", 4), ("Shift+ArrowDown", 5), ("Shift+ArrowUp", 4), ("Control+Shift+ArrowLeft", 2), ("Control+Backspace", 3), ("Control+Delete", 2),
              ("Control+b", 3), ("Control+i", 2), ("Control+Home", 1), ("Control+End", 1), ("Shift+Enter", 1), ("pause", 1)]
    for druck in (False, True):
        wuerfel = random.Random(140 + druck)
        await p.evaluate("() => { delete window.__dok; }")
        await _text(p, basis, [{"art": "ueberschrift", "text": "Kapitel", "daten": {"ebene": 1}},
                               absatz("Ein fetter und ein kursiver Text mit Note.", [{"art": "fett", "von": 4, "bis": 10}, {"art": "kursiv", "von": 19, "bis": 27}, {"art": "fussnote", "von": 41, "bis": 41, "wert": "Quelle"}]),
                               absatz(""), {"art": "liste", "text": "Erster Punkt"}, {"art": "liste", "text": "Zweiter Punkt"}, absatz("Schluss mit 😀 und etwas mehr Text.")])
        if druck:
            await p.locator('[data-k="text-ansicht-einzeln"]').click()
            await expect(p.locator("[data-papier]")).to_be_visible()
        await setzen(p, 1, 20)
        spur = []
        for _ in range(350):
            taste = wuerfel.choices([x[0] for x in tasten], [x[1] for x in tasten])[0]
            spur = (spur + [taste])[-12:]
            if taste == "text":
                await p.keyboard.type(wuerfel.choice(["x", "ab ", "Wort ", "ß", ". "]))
            elif taste == "pause":
                await p.wait_for_timeout(450)
            else:
                await p.keyboard.press(taste)
            await gleich(spur)
        # Alles zurück und wieder vor: Es steht dasselbe da wie vorher.
        ende = await p.evaluate("() => JSON.stringify(window.__dok.bloecke.map(b => [b.art, b.text]))")
        zurueck = await p.evaluate("() => window.__dok.rueck.length")
        for taste in ("Control+z", "Control+y"):
            for _ in range(zurueck):
                await p.keyboard.press(taste)
                await gleich(taste)
        assert await p.evaluate("() => JSON.stringify(window.__dok.bloecke.map(b => [b.art, b.text]))") == ende, "Wiederholen führt nicht zurück"
    await k.close()
    assert not fehler, fehler
    schritt("350 gewürfelte Tasten je Ansicht: Nach jeder steht im Blatt genau, was im Text steht, auch beim Zurücknehmen und Wiederholen")


# Was im Blatt steht: Art (mit Stufe) und Text je Block.
BLOECKE_JS = """() => [...document.querySelectorAll('[data-blatt] .ta-zeile')].map(z => { const h = z.querySelector('.ta-h1, .ta-h2, .ta-h3');
  return z.dataset.art + (h ? (h.className.match(/ta-h(\\d)/) || [])[1] : '') + ':' + [...z.querySelectorAll('.ta-ed')].map(e => e.textContent).join('/'); })"""


async def enter_170(b, basis):
    """Enter, Rücktaste, Entf und Strg+Enter am Rand eines Absatzes wie in Word (ab 1.7.0). Bis 1.6.0 machte
    Enter am Anfang einer Überschrift aus ihr einen gewöhnlichen Absatz."""
    fehler = []
    k, p = await _seite(b, basis, fehler)

    async def sind(soll, marke=None, wo=""):
        """Blatt und gespeicherter Text stimmen mit `soll` überein; die Schreibmarke steht in Zeile und Stelle `marke`."""
        await bereit(p)
        ist = await p.evaluate(BLOECKE_JS)
        assert ist == soll, (wo, ist, soll)
        gespeichert = [a + ((":" + t) if a != "umbruch" else ":") for a, t, _ in await stand(p)]
        assert [re.sub(r"^(\w+?)\d?:", r"\1:", x) for x in soll] == gespeichert, (wo, "gespeichert", gespeichert)
        if marke:
            assert await p.evaluate(MARKE_JS) == marke, (wo, await p.evaluate(MARKE_JS), marke)
    klausur = [{"art": "ueberschrift", "text": "Klausur", "daten": {"ebene": 1}}, absatz("Viel Erfolg!"),
               {"art": "ueberschrift", "text": "Aufgabe 1", "daten": {"ebene": 2}}, absatz("Erkläre den Begriff.")]
    anfang = ["ueberschrift1:Klausur", "absatz:Viel Erfolg!", "ueberschrift2:Aufgabe 1", "absatz:Erkläre den Begriff."]
    await _text(p, basis, klausur)
    await sind(anfang)
    # Am Anfang der Überschrift: Sie rückt nach unten und bleibt Überschrift, die Schreibmarke bleibt vor ihr.
    await setzen(p, 2, 0)
    for _ in range(3):
        await p.keyboard.press("Enter")
    await sind(anfang[:2] + ["absatz:"] * 3 + anfang[2:], [5, 0], "Enter am Anfang")
    # Die Rücktaste nimmt es Zeile für Zeile zurück, Entf in der leeren Zeile ebenso.
    await p.keyboard.press("Backspace")
    await sind(anfang[:2] + ["absatz:"] * 2 + anfang[2:], [4, 0], "Rücktaste")
    await p.keyboard.press("ArrowUp")
    await p.keyboard.press("Delete")
    await sind(anfang[:2] + ["absatz:"] + anfang[2:], [3, 0], "Entf in der leeren Zeile")
    await p.keyboard.press("Backspace")
    await sind(anfang, [2, 0], "wieder wie am Anfang")
    # Ein Tippfehler davor verschwindet, ohne die Überschrift zu verändern; Rückgängig und Wiederholen auch.
    await p.keyboard.press("Enter")
    await p.keyboard.press("Control+z")
    await sind(anfang, None, "Rückgängig")
    await p.keyboard.press("Control+y")
    await sind(anfang[:2] + ["absatz:"] + anfang[2:], None, "Wiederholen")
    await p.keyboard.press("Control+z")
    # Mitten darin behalten beide Teile die Art, am Ende folgt ein gewöhnlicher Absatz.
    await setzen(p, 2, 7)
    await p.keyboard.press("Enter")
    await sind(anfang[:2] + ["ueberschrift2:Aufgabe", "ueberschrift2: 1"] + anfang[3:], [3, 0], "Enter mitten darin")
    await p.keyboard.press("Backspace")
    await sind(anfang, [2, 7], "zusammengehängt")
    await p.keyboard.press("End")
    await p.keyboard.press("Enter")
    await p.keyboard.type("Neu")
    await sind(anfang[:3] + ["absatz:Neu"] + anfang[3:], [3, 3], "Enter am Ende")
    for _ in range(4):
        await p.keyboard.press("Backspace")
    await sind(anfang, [2, 9], "leerer Absatz entfernt")
    # Steht vor dem Absatz Text, hängt er sich an und übernimmt dessen Art.
    await setzen(p, 3, 0)
    await p.keyboard.press("Backspace")
    await sind(anfang[:2] + ["ueberschrift2:Aufgabe 1Erkläre den Begriff."], [2, 9], "Absatz an die Überschrift gehängt")
    await p.keyboard.press("Control+z")
    await sind(anfang, [3, 0], "zurückgenommen")
    schritt("Enter am Anfang einer Überschrift schiebt sie nach unten, ohne sie zu verändern; Rücktaste und Entf nehmen leere Zeilen zurück; mitten darin teilt Enter in zwei Überschriften, am Ende folgt ein Absatz")

    # Strg+Enter beginnt eine neue Seite an der Schreibmarke, die Rücktaste nimmt den Umbruch zurück.
    await setzen(p, 2, 0)
    await p.keyboard.press("Control+Enter")
    await sind(anfang[:2] + ["umbruch:"] + anfang[2:], [3, 0], "Strg+Enter am Anfang")
    await p.keyboard.press("Backspace")
    await sind(anfang, [2, 0], "Umbruch entfernt")
    await setzen(p, 3, 8)
    await p.keyboard.press("Control+Enter")
    await sind(anfang[:3] + ["absatz:Erkläre ", "umbruch:", "absatz:den Begriff."], [5, 0], "Strg+Enter mitten darin")
    await setzen(p, 3, 8)
    await p.keyboard.press("Delete")
    await sind(anfang[:3] + ["absatz:Erkläre ", "absatz:den Begriff."], [3, 8], "Entf vor dem Umbruch")
    await p.keyboard.press("Delete")
    await sind(anfang, [3, 8], "wieder ein Absatz")
    schritt("Strg+Enter beginnt eine neue Seite an der Schreibmarke; Rücktaste dahinter und Entf davor nehmen den Umbruch weg")

    # Listen: leerer Punkt darüber, neuer Punkt darunter, zweimal Enter beendet; die Rücktaste nimmt erst das Zeichen.
    await _text(p, basis, [{"art": "liste", "text": "Eins"}, {"art": "liste", "text": "Zwei"}, absatz("Danach")])
    await setzen(p, 1, 0)
    await p.keyboard.press("Enter")
    await sind(["liste:Eins", "liste:", "liste:Zwei", "absatz:Danach"], [2, 0], "leerer Punkt darüber")
    await p.keyboard.press("Control+z")
    await sind(["liste:Eins", "liste:Zwei", "absatz:Danach"], [1, 0], "leerer Punkt zurückgenommen")
    await setzen(p, 1, 4)
    await p.keyboard.press("Enter")
    await sind(["liste:Eins", "liste:Zwei", "liste:", "absatz:Danach"], [2, 0], "neuer Punkt")
    await p.keyboard.press("Enter")
    await sind(["liste:Eins", "liste:Zwei", "absatz:", "absatz:Danach"], [2, 0], "Liste beendet")
    await setzen(p, 1, 0)
    await p.keyboard.press("Backspace")
    await sind(["liste:Eins", "absatz:Zwei", "absatz:", "absatz:Danach"], [1, 0], "Punkt ohne Zeichen")
    # Ein Zitat: Seine Quelle bleibt beim hinteren Teil.
    await _text(p, basis, [{"art": "zitat", "text": "Erst das eine, dann das andere.", "daten": {"von": "Kim Beispiel"}}, absatz("Danach")])
    await setzen(p, 0, 15)
    await p.keyboard.press("Enter")
    assert [x.split("/")[0] for x in await p.evaluate(BLOECKE_JS)] == ["zitat:Erst das eine, ", "zitat:dann das andere.", "absatz:Danach"], await p.evaluate(BLOECKE_JS)
    quellen = await p.evaluate("async () => { const id = P.zustand.weg.teile[0]; await P.textSichern(id); return (await Verbindung.befehl('text_lesen', { id })).bloecke.map(b => (b.daten || {}).von || ''); }")
    assert quellen == ["", "Kim Beispiel", ""], quellen
    # Enter im Titel schiebt den Text nach unten, die Rücktaste in der leeren Zeile führt zurück ans Ende des Titels.
    await _text(p, basis, klausur)
    await p.locator("[data-blatt] .ta-titel").click()
    await p.keyboard.press("End")
    await p.keyboard.press("Enter")
    await sind(["absatz:"] + anfang, [0, 0], "Enter im Titel")
    await p.keyboard.press("Backspace")
    await sind(anfang, None, "leere Zeile unter dem Titel entfernt")
    await expect(p.locator("[data-blatt] .ta-titel")).to_be_focused()
    await k.close()
    assert not fehler, fehler
    schritt("Listen, Zitate mit Quelle und der Titel folgen denselben Regeln")


async def seiten_170(b, basis):
    """Aufgabe 1 mit Enter auf die nächste Seite schieben und durch das Dokument rollen wie in Word (ab 1.7.0);
    dazu der Ersatzweg für Engines, die Seiten nicht untereinander legen können."""
    for quer in (False, True):
        fehler = []
        k, p = await _seite(b, basis, fehler)
        if quer:
            await p.add_init_script("const kann = CSS.supports.bind(CSS); CSS.supports = (a, w) => /^(column-wrap|column-height|-webkit-column-axis)$/.test(a) ? false : w === undefined ? kann(a) : kann(a, w);")
        bl = [{"art": "ueberschrift", "text": "Klausur", "daten": {"ebene": 1}}] + [absatz(SATZ * 3) for _ in range(4)] + [{"art": "ueberschrift", "text": "Aufgabe 1", "daten": {"ebene": 2}}] + [absatz(SATZ * 5) for _ in range(12)]
        await _text(p, basis, bl)
        await p.locator('[data-k="text-ansicht-einzeln"]').click()
        papier = p.locator("[data-papier]")
        await expect(papier).to_have_attribute("data-stapel", "quer" if quer else "reihe")
        await bereit(p)
        wo = """() => { const z = document.querySelector('[data-blatt] .ta-h2').getBoundingClientRect(), f = document.querySelector('[data-flaeche]').getBoundingClientRect();
          const b = [...document.querySelectorAll('[data-seitenblatt]')].map(x => x.getBoundingClientRect());
          return [b.findIndex(r => z.top >= r.top && z.top < r.bottom && z.left >= r.left && z.left < r.right) + 1, z.top >= f.top && z.bottom <= f.bottom && z.left >= f.left && z.left < f.right, b.length]; }"""
        assert (await p.evaluate(wo))[0] == 1
        await setzen(p, 5, 0)
        gedrueckt = 0
        while (await p.evaluate(wo))[0] == 1 and gedrueckt < 40:
            await p.keyboard.press("Enter")
            await bereit(p)
            gedrueckt += 1
        seite, sichtbar, blaetter = await p.evaluate(wo)
        assert seite == 2 and sichtbar and 3 < gedrueckt < 40, ("Aufgabe 1 auf Seite 2 und zu sehen", seite, sichtbar, gedrueckt)
        assert (await p.evaluate(BLOECKE_JS))[5 + gedrueckt] == "ueberschrift2:Aufgabe 1", await p.evaluate(BLOECKE_JS)
        await expect(p.locator('[data-k="text-band"]')).to_contain_text("Überschrift 2")
        await p.screenshot(path=fotopfad("druck-aufgabe-auf-seite-2%s.png" % ("-quer" if quer else "")))
        # Von der leeren Zeile am Ende der ersten Seite führt Pfeil ab auf die zweite und zurück.
        await p.keyboard.press("ArrowUp")
        assert (await p.evaluate(MARKE_JS))[0] == 4 + gedrueckt
        await p.keyboard.press("ArrowDown")
        assert await p.evaluate(MARKE_JS) == [5 + gedrueckt, 0]
        for _ in range(gedrueckt):
            await p.keyboard.press("Backspace")
        await bereit(p)
        assert (await p.evaluate(wo))[:2] == [1, True], ("mit der Rücktaste zurück auf Seite 1", await p.evaluate(wo))
        # Rollen führt bis ans Ende, in der Richtung, in der die Blätter stehen.
        maus = await p.locator("[data-flaeche]").bounding_box()
        await p.mouse.move(maus["x"] + maus["width"] / 2, maus["y"] + maus["height"] / 2)
        for _ in range(blaetter * 4):
            await p.mouse.wheel(600 if quer else 0, 0 if quer else 600)
            await bereit(p)
        await expect(papier).to_have_attribute("data-seite", str(blaetter))
        assert blaetter >= 3, blaetter
        await k.close()
        assert not fehler, fehler
        schritt("%s: Nach %d-mal Enter steht „Aufgabe 1“ als Überschrift auf Seite 2, die Fläche geht mit; die Rücktaste holt sie zurück; Rollen führt durch alle %d Seiten" % ("Ersatzweg nebeneinander" if quer else "Seiten untereinander", gedrueckt, blaetter))


# „Text gestalten …“: Text, eigener Titel ("" = keiner), Erwartung (Art je Block; Überschrift mit Stufe, Sammlungen
# mit Zahl der Einträge, „T“ für einen neuen Titel). „|“ trennt Zeilen, „||“ steht für eine leere Zeile dazwischen.
GARTEN = ("Der Garten am Kanal|Hinter der alten Spedition lagen jahrelang nur Schotter und Brennnesseln.|Wie es anfing|Im Frühjahr fragten drei Nachbarinnen bei der Stadt an, "
          "ob sie die Fläche nutzen dürfen.|So machst du mit|Zuerst kommst du vorbei und schaust dir alles an. Danach trägst du dich in die Liste ein. Wenn es dir gefällt, bekommst du einen Schlüssel.|"
          "Wichtig ist nur eines: Das Wasser aus der Zisterne ist kein Trinkwasser.|Was viele fragen|Kostet das etwas? Nein, wir freuen uns aber über Spenden.|Darf mein Hund mit? Ja, an der Leine.|Und im Winter? Dann reparieren wir Werkzeug.")
MARKDOWN = ("# Der Garten|Ein **kurzer** Text mit [Link](https://beispiel.example.org/a_b).|## Zahlen und Fakten|46 Menschen|18 Hochbeete|### Geschichte|2019: Die Idee|2021: Erste Beete|2023: Eröffnung|"
            "- Tomaten|- **Bohnen**|1. Eins|2. Zwei|- [ ] Saatgut|- [x] Beete|***|\\| Tag \\| Zeit \\||\\|---\\|---\\||\\| Mo \\| 9 \\||> Ein Satz aus dem Garten.|> – Kim Beispiel")
REGELN = [
    (GARTEN, "", "T infokasten ueberschrift2 absatz ueberschrift2 schritte3 infokasten ueberschrift2 fragen3"),
    (GARTEN, "Anderer Titel", "ueberschrift2 absatz ueberschrift2 absatz ueberschrift2 schritte3 infokasten ueberschrift2 fragen3"),
    (MARKDOWN, "", "T infokasten ueberschrift2 kennzahlen2 ueberschrift3 zeitleiste3 liste liste nummer nummer checkliste2 trennlinie tabelle zitat"),
    ("Apfelkuchen|Ein einfacher Kuchen für den Nachmittag.|Zutaten|200 g Mehl|3 Eier|1 Prise Salz|Zubereitung|1. Den Ofen vorheizen.|2. Alles verrühren.|Tipp: Mit Zimt schmeckt er noch besser.", "",
     "T infokasten ueberschrift2 liste liste liste ueberschrift2 schritte2 infokasten"),
    ("1. Einleitung|Das ist der erste Abschnitt dieses Texts.|1.1 Ziel|Wir wollen etwas erreichen.|2. Schluss|Das war es schon wieder.", "x", "ueberschrift2 absatz ueberschrift3 absatz ueberschrift2 absatz"),
    ("Häufige Fragen|Kostet das etwas?|Nein, es ist frei.|Darf mein Hund mit?|Ja, an der Leine.|Aber nicht in die Beete.|Und im Winter?|Dann ruht der Garten.", "x", "ueberschrift2 fragen3"),
    ("Programm|10:00 Uhr Begrüßung|10:30 – 12:00 Uhr Workshops|12:00 Uhr Mittagessen", "x", "ueberschrift2 zeitleiste3"),
    ("Alle sind gern hier.|„Ich wollte nur Petersilie, jetzt kenne ich die halbe Straße.“|– Kim Beispiel, von Anfang an dabei|Das sagt viel über den Garten.", "x", "absatz zitat absatz"),
    ("Ort: Garten am Kanal|Beginn: 14 Uhr|Eintritt: frei", "x", "liste liste liste"),
    ("Bitte mitbringen:|Handschuhe|Schuhe|Wasser||Anfahrt|Die Linie 4 hält direkt am Tor.", "x", "absatz liste liste liste ueberschrift2 absatz"),
    ("Getting started|This garden belongs to everyone in town.|Note: The water is not for drinking.|What to bring:|gloves|boots|water|First, open the gate. Then pick up your key. Finally, close it behind you.", "",
     "T absatz infokasten absatz liste liste liste schritte3"),
    ("Comment faire|1. Ouvrir la porte|2. Prendre la clé|À noter : l’eau n’est pas potable.", "x", "ueberschrift2 schritte2 infokasten"),
    ("Ingredientes|200 g de harina|3 huevos|1 pizca de sal|Primero, mezcla la harina. Luego, añade los huevos. Por último, hornea todo.", "x", "ueberschrift2 liste liste liste schritte3"),
    ("Über mich|Ich fotografiere seit 15 Jahren Menschen bei der Arbeit.||Was ich anbiete:|Porträts|Reportagen|Hochzeiten||So läuft es ab|Du schreibst mir eine Nachricht|Wir telefonieren kurz|"
     "Nach zwei Wochen hast du die Bilder||Preise|Porträt: 180 €|Halber Tag: 450 €|Ganzer Tag: 800 €||Kontakt|Schreib mir einfach an alex@example.org", "",
     "T absatz absatz liste liste liste ueberschrift2 schritte3 ueberschrift2 liste liste liste ueberschrift2 absatz"),
    # Dasselbe ohne leere Zeilen, wie aus einer geöffneten Datei: Jeder Abschnitt endet von selbst.
    ("Über mich|Ich fotografiere seit 15 Jahren Menschen bei der Arbeit.|Was ich anbiete:|Porträts|Reportagen|Hochzeiten|So läuft es ab|Du schreibst mir eine Nachricht|Wir telefonieren kurz|"
     "Nach zwei Wochen hast du die Bilder|Preise|Porträt: 180 €|Halber Tag: 450 €|Ganzer Tag: 800 €|Kontakt|Schreib mir einfach an alex@example.org", "",
     "T absatz absatz liste liste liste ueberschrift2 schritte3 ueberschrift2 liste liste liste ueberschrift2 absatz"),
    ("Neues aus dem Verein|Liebe Mitglieder,|das Jahr ging schnell vorbei.|Sommerfest|Im Juli kamen über 200 Gäste.|Termine|15.01. Versammlung|20.03. Frühjahrsputz|12.06. Sommerfest|Bitte denkt an den Beitrag.|Viele Grüße|Kim Beispiel", "",
     "T absatz absatz ueberschrift2 absatz ueberschrift2 zeitleiste3 absatz absatz absatz"),
    ("Abstract|Bäume senken die Temperatur im Hof.|Methode|Wir haben drei Höfe verglichen.|Kontakt|Kim Beispiel, Institut", "", "ueberschrift2 absatz ueberschrift2 absatz ueberschrift2 absatz"),
    ("Seit 2020 gibt es den Treffpunkt.|„Ohne ihn säße ich den ganzen Tag allein“, sagt eine Besucherin.|Das hören wir oft.", "x", "absatz zitat absatz"),
    ("Du brauchst:|Mehl,|Zucker,|Eier|Danach geht es in die Küche.", "x", "absatz liste liste liste absatz"),
    # Was bleibt, wie es ist: Erzählung, Wortwechsel, Gedicht, Brief, Anschrift, Jahreszahlen im Satz, ein einzelner Strich.
    ("Zuerst ging ich zum Fluss hinunter. Dann sah ich das Boot. Danach lief ich nach Hause.|Er wartete dort schon seit einer Stunde und sagte nichts.", "x", "absatz absatz"),
    ("„Kommst du mit?“, fragte Kim.|„Gleich.“|– Wohin denn?|– An den Kanal.|Dann gingen sie los.", "x", "absatz absatz absatz absatz absatz"),
    ("„Ich komme heute nicht mehr nach Hause“, sagt Kim.|„Warum denn nicht?“|Draußen regnet es.", "x", "absatz absatz absatz"),
    ("Alex Beispiel|Liebe Kim,|ich schreibe dir aus dem Garten.|Hier ist alles ruhig.", "", "absatz absatz absatz absatz"),
    ("So geht der Abend zu Ende|Der Kran steht still|Das Wasser ruht|Niemand ruft an", "x", "absatz absatz absatz absatz"),
    ("Kim: Wie fing es an?|Alex: Mit einem Brief.|Kim: Und dann?|Alex: Kam elf Wochen nichts.", "x", "absatz absatz absatz absatz"),
    ("Am Kanal steht ein Kran|Er hebt den Abend an|Und setzt ihn leise ab|Der Wind wird knapp", "x", "absatz absatz absatz absatz"),
    ("Der Kran am Kanal steht still|Weil niemand mehr heben will.|Die Nacht legt sich über das Boot|Und färbt den Himmel im Westen rot.", "x", "absatz absatz absatz absatz"),
    ("Beispielstadt, 3. Mai 2026|Liebe Kim,|vielen Dank für deinen Brief, ich habe mich sehr gefreut.|Wir sehen uns im Sommer.|Viele Grüße|Alex Beispiel", "x", "absatz absatz absatz absatz absatz absatz"),
    ("Garten am Kanal|Uferweg 12|12345 Beispielstadt|garten@example.org", "x", "absatz absatz absatz absatz"),
    ("2019 gründeten wir den Verein mit sieben Leuten.|2021 kamen die Beete dazu, und es wurde voll.|2023 feierten wir das erste große Fest am Kanal.", "x", "absatz absatz absatz"),
    ("- Ein einzelner Strich am Anfang.|Dann ein Satz ohne Strich.", "x", "absatz absatz"),
]
# Text, der schon Überschriften hat (ab 1.6.0): „¹“, „²“ und „³“ stehen für eine gesetzte Überschrift der Stufe 1 bis 3.
PROJEKTE = ("In meiner Freizeit baue ich Möbel für kleine Räume. Jedes Stück gibt es nur einmal.|²Die Stücke|³Klapptisch|Ein Tisch, der an der Wand verschwindet. Aus Eiche.|³Regal|Ein Regal ohne Schrauben. Aus Esche.|"
            "³Hocker|Ein Hocker, der auch Leiter ist. Aus Buche.|²Was Maßarbeit bedeutet|Am Anfang steht der Raum. Ich messe ihn aus und zeichne, was hineinpasst. Erst dann kaufe ich Holz.")
P_FERTIG = "infokasten ueberschrift2 karten3 ueberschrift2 absatz"
P_BLEIBT = "infokasten ueberschrift2 ueberschrift3 absatz ueberschrift3 absatz ueberschrift3 absatz ueberschrift2 absatz"
REGELN += [
    (PROJEKTE, "x", P_FERTIG),
    (PROJEKTE.replace("²", "## ").replace("³", "### "), "x", P_FERTIG),
    (PROJEKTE.replace("²", "").replace("³", ""), "x", P_FERTIG),
    # Hinter dem letzten ist das Ende offen: Der Schlusssatz gehört nicht in die Karte.
    (PROJEKTE.replace("|²Was", "|Alle Stücke stehen in der Werkstatt.|²Was"), "x", "infokasten ueberschrift2 karten3 absatz ueberschrift2 absatz"),
    (PROJEKTE.replace("²", "").replace("³", "").replace("|Was Maß", "|Alle Stücke stehen in der Werkstatt.|Was Maß"), "x", "infokasten ueberschrift2 karten3 absatz ueberschrift2 absatz"),
    (PROJEKTE.replace("²", "").replace("³", "").replace("Was Maßarbeit bedeutet", "Echte Maßarbeit"), "x", P_FERTIG),
    # Ein Satz unter der Überschrift bleibt darüber stehen.
    (PROJEKTE.replace("|³Klapp", "|Drei sind fertig.|³Klapp"), "x", "infokasten ueberschrift2 absatz karten3 ueberschrift2 absatz"),
    # Nicht alle gleich gebaut: einer zu lang, einer mit Liste, nur zwei, einer mit Anschrift. Dann bleibt es Text.
    (PROJEKTE.replace("Aus Esche.", "Es trägt viel. " * 20), "x", P_BLEIBT),
    (PROJEKTE.replace("|³Hocker", "|- stabil|- leicht|³Hocker"), "x", P_BLEIBT.replace("absatz ueberschrift3 absatz ueberschrift2", "absatz liste liste ueberschrift3 absatz ueberschrift2")),
    (PROJEKTE.replace("|³Regal|Ein Regal ohne Schrauben. Aus Esche.", ""), "x", "infokasten ueberschrift2 ueberschrift3 absatz ueberschrift3 absatz ueberschrift2 absatz"),
    (PROJEKTE.replace("Aus Buche.", "Frag an unter alex@example.org."), "x", P_BLEIBT),
    # Abschnitte zweiter Stufe sind der Text selbst, keine Karten.
    ("²Frühling|Im März beginnt die Arbeit.|²Sommer|Im Juli ist Ernte.|²Herbst|Im Oktober wird aufgeräumt.", "x", "ueberschrift2 absatz ueberschrift2 absatz ueberschrift2 absatz"),
    ("²Häufige Fragen|³Was kostet das?|Nichts, der Eintritt ist frei.|³Muss ich mich anmelden?|Nein, komm einfach vorbei.", "x", "ueberschrift2 fragen2"),
    ("²Kostet das etwas?|Nein, es ist frei.|²Wer darf mit?|Alle, die Lust haben.|²Wo ist das?|Am Kanal, gleich hinter der Brücke.|²Kontakt|Schreib uns eine Nachricht.", "x", "fragen3 ueberschrift2 absatz"),
    ("²So geht es|³Schritt 1: Anfragen|Schreib uns kurz.|³Schritt 2: Treffen|Wir sprechen eine halbe Stunde.|²Danach|Dann geht es los mit dem Bau.", "x", "ueberschrift2 zeitleiste2 ueberschrift2 absatz"),
    ("²Directions|³1. Mix|Stir the flour and the eggs.|³2. Bake|Leave it in the oven for an hour.", "x", "ueberschrift2 zeitleiste2"),
    ("²1. Lage|Der Hof liegt am Kanal.|²2. Geschichte|Er ist über hundert Jahre alt.", "x", "ueberschrift2 absatz ueberschrift2 absatz"),
    # Ein Word-Dokument trägt seinen Titel oft als einzige „Überschrift 1“ im Text. Mehrere davon sind Kapitel.
    ("¹Möbel nach Maß|" + PROJEKTE, "x", "ueberschrift1 " + P_FERTIG),
    ("¹Möbel nach Maß|" + PROJEKTE, "", "ueberschrift1 " + P_FERTIG),
    ("¹Der Anfang|Es regnet schon den ganzen Tag lang.|²Am Kanal|Alle warten auf die Sonne.|¹Das Ende|Am Abend hört der Regen auf.", "x", "ueberschrift1 absatz ueberschrift2 absatz ueberschrift1 absatz"),
    # Keine Einleitung: ein Buch, ein Bericht mit eigener „Einleitung“, ein Gruß, ein Text mit nur einer Überschrift.
    ("Ein kurzer erster Absatz vor dem Buch.|²Kapitel 1|Es regnet den ganzen Tag.|²Kapitel 2|Es regnet immer noch.", "x", "absatz ueberschrift2 absatz ueberschrift2 absatz"),
    ("Dieser Bericht vergleicht drei Höfe.|²1. Einleitung|Höfe heizen sich im Sommer auf.|²2. Methode|Wir haben drei Höfe verglichen.", "x", "absatz ueberschrift2 absatz ueberschrift2 absatz"),
    ("Liebe Mitglieder, das Jahr ging schnell vorbei.|²Sommerfest|Im Juli kamen über 200 Gäste.|²Ausblick|Im Mai geht es weiter.", "x", "absatz ueberschrift2 absatz ueberschrift2 absatz"),
    ("Ein kurzer erster Absatz über den Garten.|²Anfahrt|Die Linie 4 hält direkt am Tor.", "x", "absatz ueberschrift2 absatz"),
]
REGELN_JS = r"""faelle => faelle.map(([text, titel]) => {
  const klar = text.replace(/\\\|/g, '\u0001').replace(/\|/g, '\n').replace(/\u0001/g, '|'), bl = klar.split('\n').filter(z => z.trim()).map((z, i) => /^[¹²³]/.test(z) ? { id: 'b' + i, art: 'ueberschrift', text: z.slice(1), daten: { ebene: ' ¹²³'.indexOf(z[0]) } }
    : { id: 'b' + i, art: 'absatz', text: z, daten: {} });
  const vorher = JSON.stringify(bl); P.gestalten.eingefuegt(klar);
  const e = P.gestalten.anwenden(P.gestalten.lesen(bl, { titel })); P.gestalten.eingefuegt('');
  const worte = s => (s.match(/[\p{L}\p{N}]+/gu) || []).sort(), werte = b => (b.daten.eintraege || []).map(x => Object.values(x).join(' ')).join(' ');
  // Jedes Wort bleibt, jedes genau einmal; weg fallen dürfen nur Nummern („1.“, „Schritt 1:“), das x im Kästchen und die Adresse eines Links.
  const alt = worte(klar.replace(/\]\(https?:[^)]*\)/g, ']').replace(/^[¹²³]/gm, '').replace(/^(Schritt \d+: |\d+[.)] |- \[x\])/gm, '')), neu = worte([e.titel || ''].concat(e.bloecke.map(b => [b.art === 'ueberschrift' ? b.text.replace(/^\d+\. /, '') : b.text, b.daten.von || '', werte(b)].join(' '))).join(' '));
  return [(e.titel ? 'T ' : '') + e.bloecke.map(b => b.daten.nummeriert ? 'nummer' : b.art + (b.daten.ebene || (b.daten.eintraege || []).length || (/^(schritte|checkliste)$/.test(b.art) ? b.text.split('\n').length : ''))).join(' '), alt.join(' ') === neu.join(' '), JSON.stringify(bl) === vorher];
})"""


async def gestalten_150(b, basis):
    """„Text gestalten …“ (ab 1.5.0): Die Regeln finden, was eindeutig ist, und lassen den Rest stehen; kein Wort geht
    verloren. Das Fenster zeigt den Text, wie er wird; ohne Häkchen bleibt eine Stelle; „Übernehmen“ ist ein Schritt."""
    fehler = []
    k, p = await _seite(b, basis, fehler)
    ist = await p.evaluate(REGELN_JS, [[x[0], x[1]] for x in REGELN])
    for (text, _, soll), (arten, worte, unberuehrt) in zip(REGELN, ist):
        assert arten == soll, (text[:60], "soll", soll, "ist", arten)
        assert worte, ("Der Wortlaut hat sich geändert", text[:60])
        assert unberuehrt, ("Lesen ändert den Text nicht", text[:60])
    schritt("Regeln: %d Texte in vier Sprachen, darunter Gedicht, Brief, Wortwechsel und Erzählung, die bleiben, wie sie sind; jedes Wort steht danach noch da" % len(REGELN))

    # Ein eingefügter Text ohne Titel wird mit zwei Klicks gestaltet.
    klar = GARTEN.replace("|", "\n\n")
    await _text(p, basis, [absatz("")], "Ohne Titel")
    await setzen(p, 0, 0)
    await p.evaluate("t => navigator.clipboard.writeText(t)", klar)
    await p.keyboard.press("Control+v")
    await expect(p.locator("[data-blatt] .ta-zeile")).to_have_count(11)
    vorher = await stand(p)
    await p.locator('[data-k="text-gestalten"]').click()
    f = p.locator('[data-k="text-gestalten-fenster"]')
    await expect(f.locator(".gst-text")).to_contain_text("Publisher hat 8 Stellen gefunden.")
    await expect(f.locator("[data-blatt], [contenteditable]")).to_have_count(0)
    vorschau = f.locator('[data-k="gst-vorschau"]')
    await expect(vorschau.locator(".ta-titel")).to_have_text("Der Garten am Kanal")
    await expect(vorschau.locator(".ta-h2")).to_have_text(["Wie es anfing", "So machst du mit", "Was viele fragen"])
    await expect(vorschau.locator(".bs-frage")).to_have_count(3)
    assert await stand(p) == vorher, "Das Fenster ändert den Text nicht"
    # Ohne Häkchen bleibt die Stelle, wie sie ist, und „Alle“ zeigt es an.
    await f.locator('.gst-stelle[data-art="fragen"] input').click()
    await expect(vorschau.locator(".bs-frage")).to_have_count(0)
    await expect(vorschau).to_contain_text("Kostet das etwas? Nein, wir freuen uns aber über Spenden.")
    assert await f.locator('[data-k="gst-alle"]').evaluate("e => [e.checked, e.indeterminate]") == [False, True]
    await f.locator('[data-k="gst-alle"]').click()
    await expect(vorschau.locator(".bs-frage")).to_have_count(3)
    await f.locator('[data-k="gst-alle"]').click()
    await expect(f.locator('[data-k="gst-uebernehmen"]')).to_be_disabled()
    await expect(vorschau.locator("[data-neu]")).to_have_count(0)
    await f.locator('[data-k="gst-alle"]').click()
    await f.locator('.gst-stelle[data-art="infokasten"] input').click()
    await f.locator('[data-k="gst-uebernehmen"]').click()
    await expect(f).to_have_count(0)
    await expect(p.locator('[data-k="text-gestalten"]')).to_be_focused()
    await expect(p.locator("[data-blatt] .ta-titel")).to_have_text("Der Garten am Kanal")
    nachher = [x[0] for x in await stand(p)]
    assert nachher == ["infokasten", "ueberschrift", "absatz", "ueberschrift", "schritte", "absatz", "ueberschrift", "fragen"], nachher
    # Ein einziger Schritt für Rückgängig, mitsamt dem Titel.
    await p.locator(".pb-toast button").click()
    await expect(p.locator("[data-blatt] .ta-titel")).to_have_text("Ohne Titel")
    assert await stand(p) == vorher, "Rückgängig führt zum schlichten Text zurück"
    # Esc schließt und ändert nichts.
    await p.locator('[data-k="text-gestalten"]').click()
    await expect(f).to_be_visible()
    await p.keyboard.press("Escape")
    await expect(f).to_have_count(0)
    assert await stand(p) == vorher
    schritt("Einfügen, „Gestalten“, Vorschau mit Häkchen je Stelle, „Übernehmen“ als ein Schritt; Rückgängig und Esc führen zum schlichten Text")

    # Ein neuer Text beginnt im Titel: Wer dort einen ganzen Text einfügt, bekommt Titel und Absätze, nicht alles im Titel.
    await p.evaluate("() => { P.neuerText(); }")
    titel = p.locator("[data-blatt] .ta-titel")
    await expect(titel).to_be_focused()
    await p.keyboard.press("Control+v")
    await expect(titel).to_have_text("Der Garten am Kanal")
    await expect(p.locator("[data-blatt] .ta-zeile")).to_have_count(10)
    assert await p.evaluate(MARKE_JS) == [9, len(GARTEN.split("|")[-1])], "Die Schreibmarke steht am Ende des Eingefügten"
    await p.locator('[data-k="text-gestalten"]').click()
    await expect(f.locator(".gst-text")).to_contain_text("Publisher hat 7 Stellen gefunden.")
    # Gleich nach „Übernehmen“ gilt auch Strg+Z, und die Wörter in „Fragen & Antworten“ zählen mit.
    woerter = await p.locator('[data-k="text-woerter"]').text_content()
    await f.locator('[data-k="gst-uebernehmen"]').click()
    await expect(p.locator("[data-blatt] .bs-frage")).to_have_count(3)
    await expect(p.locator('[data-k="text-woerter"]')).to_have_text(woerter)
    await p.keyboard.press("Control+z")
    await expect(p.locator("[data-blatt] .ta-zeile")).to_have_count(10)
    await expect(p.locator("[data-blatt] .bs-frage")).to_have_count(0)
    await p.locator('[data-k="text-band-rueck"]').click()
    await expect(titel).to_have_text("Ohne Titel")
    assert [x[:2] for x in await stand(p)] == [["absatz", ""]]
    # Beginnt der Text mit einem Satz, bleibt der Titel; eine einzelne Zeile ersetzt ihn wie bisher.
    for t, soll, zeilen in (("Liebe Kim,\nich schreibe dir aus dem Garten.", "Ohne Titel", ["Liebe Kim,", "ich schreibe dir aus dem Garten."]), ("Nur ein Titel", "Nur ein Titel", [""])):
        await titel.click(click_count=3)
        await p.evaluate("t => navigator.clipboard.writeText(t)", t)
        await p.keyboard.press("Control+v")
        await expect(titel).to_have_text(soll)
        assert [x[1] for x in await stand(p)] == zeilen, await stand(p)
        await p.locator('[data-k="text-band-rueck"]').click()
    schritt("Ein ganzer Text, in den Titel eines neuen Texts eingefügt: erste Zeile als Titel, der Rest darunter, zurück in einem Schritt")

    # Formate, Links und Fußnoten wandern mit; was schon gestaltet ist, bleibt; leere Absätze neben Neuem fallen weg.
    await _text(p, basis, [absatz("Der Plan", [{"art": "fett", "von": 0, "bis": 8}]), absatz("Mitbringen:\n- feste Schuhe\n- Wasser", [{"art": "kursiv", "von": 14, "bis": 19}]), absatz(""),
                           absatz("Wichtig: Es gibt eine Notiz.", [{"art": "link", "von": 9, "bis": 11, "wert": "https://example.org/"}, {"art": "fussnote", "von": 28, "bis": 28, "wert": "Quelle"}]),
                           {"art": "liste", "text": "- schon eine Liste"}, absatz("Ein **fettes** Wort.")])
    await p.locator('[data-k="text-gestalten"]').click()
    await expect(f.locator(".ta-fussnoten")).to_contain_text("Quelle")
    await f.locator('[data-k="gst-uebernehmen"]').click()
    s = await stand(p)
    assert [x[0] for x in s] == ["ueberschrift", "absatz", "liste", "liste", "infokasten", "liste", "absatz"], s
    assert s[0][1:] == ["Der Plan", []] and s[1][1] == "Mitbringen:" and s[5][1] == "- schon eine Liste", s
    assert [s[2][1], [(x["art"], x["von"], x["bis"]) for x in s[2][2]]] == ["feste Schuhe", [("kursiv", 0, 5)]], s[2]
    assert sorted((x["art"], x["von"], x["bis"]) for x in s[4][2]) == [("fussnote", 28, 28), ("link", 9, 11)], s[4]
    assert [s[6][1], [(x["art"], x["von"], x["bis"]) for x in s[6][2]]] == ["Ein fettes Wort.", [("fett", 4, 10)]], s[6]
    # Ab 1.6.0 auch ein Text, der schon Überschriften hat: Einleitung, Karten und Schritte, mit allem, was daran hängt.
    def kopf(text, ebene, formate=None):
        return {"art": "ueberschrift", "text": text, "daten": {"ebene": ebene, **({"formate": {"t": formate}} if formate else {})}}
    await _text(p, basis, [absatz("Ich baue Möbel für kleine Räume."), kopf("Die Stücke", 2), kopf("Klapptisch", 3, [{"art": "fussnote", "von": 10, "bis": 10, "wert": "Nur auf Anfrage"}]), absatz("Verschwindet an der Wand.", [{"art": "fett", "von": 0, "bis": 12}]),
                           kopf("Regal", 3), absatz("Hält ohne Schrauben."), absatz("Aus Esche.", [{"art": "link", "von": 4, "bis": 9, "wert": "https://example.org/"}]), absatz(""), kopf("Hocker", 3), absatz("Ist auch eine Leiter."),
                           kopf("So geht es", 2), kopf("Schritt 1: Messen", 3), absatz("Ich komme vorbei."), kopf("Schritt 2: Bauen", 3), absatz("Das dauert vier Wochen.")], "Möbel")
    vorher = await stand(p)
    await p.locator('[data-k="text-gestalten"]').click()
    await expect(f.locator(".gst-liste .gst-name")).to_have_text(["Einleitung", "Karten", "Schritte"])
    await expect(f.locator(".gst-auszug")).to_have_text(["Ich baue Möbel für kleine Räume.", "Klapptisch · Regal · Hocker", "Messen · Bauen"])
    await expect(vorschau.locator(".bs-karten")).to_have_count(1)
    await f.locator('.gst-stelle[data-art="karten"] input').click()
    await expect(vorschau.locator(".ta-h3")).to_have_text([re.compile("^Klapptisch"), "Regal", "Hocker"])
    await f.locator('.gst-stelle[data-art="karten"] input').click()
    await f.locator('[data-k="gst-uebernehmen"]').click()
    s = await p.evaluate("""async () => { const id = P.zustand.weg.teile[0]; await P.textSichern(id);
      return (await Verbindung.befehl('text_lesen', { id })).bloecke.map(b => [b.art, b.daten]); }""")
    assert [x[0] for x in s] == ["infokasten", "ueberschrift", "karten", "ueberschrift", "zeitleiste"], s
    karten, schritte_ = s[2][1], s[4][1]
    assert [[e["titel"], e["text"]] for e in karten["eintraege"]] == [["Klapptisch", "Verschwindet an der Wand."], ["Regal", "Hält ohne Schrauben.\nAus Esche."], ["Hocker", "Ist auch eine Leiter."]], karten
    assert {k: [(y["art"], y["von"], y["bis"]) for y in l] for k, l in karten["formate"].items()} == {"e0_titel": [("fussnote", 10, 10)], "e0_text": [("fett", 0, 12)], "e1_text": [("link", 25, 30)]}, karten
    assert schritte_["form"] == "schritte" and [e["titel"] for e in schritte_["eintraege"]] == ["Messen", "Bauen"], schritte_
    await p.keyboard.press("Control+z")
    assert await stand(p) == vorher, "Strg+Z bringt alle Überschriften zurück"
    schritt("Ein Text mit Überschriften: Einleitung, Karten und Schritte samt Fett, Link und Fußnote; ohne Häkchen und nach Strg+Z stehen die Überschriften wieder da")
    # Nichts zu finden: eine Erklärung statt eines leeren Fensters, und auf dem Handy steht der Weg unter „Mehr“.
    await _text(p, basis, [absatz("Ein einzelner Satz ohne alles.")])
    await p.set_viewport_size({"width": 390, "height": 800})
    await p.locator('[data-k="text-band-mehr"]').click()
    await p.locator('.pb-menue [data-k="text-gestalten"]').click()
    await expect(p.locator('[data-k="gst-leer"]')).to_contain_text("Hier gibt es nichts zu gestalten.")
    await p.keyboard.press("Escape")
    await expect(p.locator('[data-k="gst-leer"]')).to_have_count(0)
    await k.close()
    assert not fehler, fehler
    schritt("Fett, Links und Fußnoten wandern mit, Gestaltetes bleibt stehen; findet sich nichts, sagt das Fenster, wonach es sucht")


TEILE = [tippen_140, enter_170, seiten_170, gleich_140, bereich_140, ablage_140, schliessen_140, gestalten_150]
