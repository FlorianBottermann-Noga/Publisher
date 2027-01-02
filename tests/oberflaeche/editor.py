"""Editor 0.6.0 gegen den echten Server: Überschriften, Tastatur und Seiten im Drucklayout (ab 1.0.0
ohne Gliederung, Schreibprüfung, Sprachfassungen und Doppelseite)."""
import os
from ablauf_bereiche.gemeinsam import formatvorlage
from playwright.async_api import expect


async def pruefen(b, basis):
    p = b.p

    async def befehl(n, a=None):
        w = await b.befehl(n, a or {})
        assert "ok" in w, (n, w)
        return w["ok"]

    async def text(bloecke, titel="Editorprobe"):
        t = await befehl("text_anlegen", {"titel": titel, "bloecke": bloecke})
        await p.goto(basis + "/admin/schreibwerkstatt/texte/" + t["id"])
        await expect(p.locator('[data-blatt]')).to_be_visible()
        print("Editorprobe: " + titel, flush=True)
        return t["id"]

    async def gespeichert(tid):
        """Wartet auf den gespeicherten Stand selbst: P.textSichern sendet ausstehende Änderungen sofort und erfüllt sich mit der Revision, die der Server angenommen hat. Die Anzeige „Gespeichert“ allein kann noch vom vorigen Speichern stehen."""
        await p.evaluate("() => new Promise(r => requestAnimationFrame(() => requestAnimationFrame(r)))")
        rev = await p.evaluate("id => P.textSichern(id)", tid)
        # Ab 1.4.0 steht unten „Speichern“, bis die Person es tut; das Sichern nebenher nennt data-zustand.
        await expect(p.locator(".ta-speicher-aktionen")).to_have_attribute("data-zustand", "gespeichert", timeout=30000)
        w = await befehl("text_lesen", {"id": tid})
        assert w["revision"] == rev, (rev, w["revision"])
        return w

    async def feld_auswahl(f, a, e=None):
        await f.evaluate("""(el, [a,e]) => {
          el.focus(); const w=document.createTreeWalker(el,NodeFilter.SHOW_TEXT);
          let n, o=0, von=null, bis=null;
          while(n=w.nextNode()){if(!von&&a<=o+n.length)von=[n,Math.max(0,a-o)];if(!bis&&e<=o+n.length)bis=[n,Math.max(0,e-o)];o+=n.length;}
          if(!von)von=[el,el.childNodes.length];if(!bis)bis=[el,el.childNodes.length];
          const r=document.createRange();r.setStart(...von);r.setEnd(...bis);const s=getSelection();s.removeAllRanges();s.addRange(r);
        }""", [a, a if e is None else e])
        await p.evaluate("() => new Promise(r => requestAnimationFrame(() => requestAnimationFrame(r)))")

    # Vollständige H-Ebenen, zwei disjunkte editierbare Seiten.
    bloecke = [
        {"id": "h1", "art": "ueberschrift", "text": "Kapitel Eins", "daten": {"ebene": 1}},
        {"id": "h2", "art": "ueberschrift", "text": "Abschnitt Zwei", "daten": {"ebene": 2}},
        {"id": "p1", "art": "absatz", "text": "Ein normaler Absatz."},
        {"id": "u1", "art": "umbruch", "text": ""},
        {"id": "h3", "art": "ueberschrift", "text": "Unterabschnitt Drei", "daten": {"ebene": 3}},
        {"id": "u2", "art": "umbruch", "text": ""},
        {"id": "h4", "art": "ueberschrift", "text": "Detail Vier", "daten": {"ebene": 4}},
    ]
    tid = await text(bloecke)
    # Die Formatvorlage steht in der Werkzeugleiste; das Zitat gehört ab 1.0.0 dazu.
    await feld_auswahl(p.locator('[data-blatt] [data-bid="p1"] .ta-ed'), 0)
    await p.locator('[data-k="text-band-vorlage"]').click()
    vorlagen = p.locator('.pb-menue [data-k^="text-band-vorlage-"]')
    await expect(vorlagen).to_have_count(6)
    assert await vorlagen.evaluate_all("l=>l.map(x=>x.dataset.k.replace('text-band-vorlage-',''))") == ["absatz", "h1", "h2", "h3", "h4", "zitat"]
    await p.keyboard.press("Escape")
    await expect(vorlagen).to_have_count(0)
    await expect(p.locator('[data-k="text-baustein"] .sym-plus')).to_have_count(1)
    await p.locator('[data-k="text-baustein"]').click()
    await p.locator('[data-k="text-palette-tab-gestaltung"]').click()
    # Jeder Eintrag zeigt eine Skizze. Einen Absatz fügt man nicht ein, den schreibt man; den Seitenumbruch
    # gibt es für Texte, die gedruckt werden (nicht für Seiten der Website).
    await expect(p.locator('[data-k="text-baustein-zeitleiste"] .abs-skizze')).to_have_count(1)
    await expect(p.locator('[data-k="text-baustein-umbruch"]')).to_have_count(1)
    await expect(p.locator('[data-k="text-baustein-absatz"]')).to_have_count(0)
    # „Text“ beginnt mit Überschrift und Liste.
    await p.locator('[data-k="text-palette-tab-text"]').click()
    for art in ("ueberschrift", "liste", "zitat", "infokasten"):
        await expect(p.locator('[data-k="text-baustein-%s"]' % art)).to_be_visible()
    await p.keyboard.press("Escape")
    # Ab Etappe 2d (V9) öffnet der Text als Fließtext, ohne Seiten, Messung und Zoom; Blätter zeigt die
    # Druckansicht auf Wunsch.
    await expect(p.locator('[data-k="text-ansicht-fliessend"]')).to_have_attribute("aria-pressed", "true")
    await expect(p.locator('[data-blatt]')).to_have_count(1)
    await expect(p.locator('.ta-messung, .ta-blaettern, .ta-zoomgruppe')).to_have_count(0)
    # Das Drucklayout ist ein Fluss auf einem Blatt (keine Doppelseite mehr): Die zwei Seitenumbrüche ergeben
    # drei Seiten untereinander; alle Felder bleiben editierbar.
    await expect(p.locator('[data-k="text-ansicht-doppelt"]')).to_have_count(0)
    await p.locator('[data-k="text-ansicht-einzeln"]').click()
    papier = p.locator('[data-papier]')
    await expect(p.locator('[data-papier] > [data-blatt][data-fluss]')).to_have_count(1)
    await expect(p.locator('[data-blatt]')).to_have_count(1)
    await expect(papier).to_have_attribute("data-seiten", "3")
    await expect(p.locator('[data-seitenstand]')).to_have_text("Seite 1 von 3")
    await expect(p.locator('[data-blatt] [contenteditable]')).to_have_count(6)
    # Das Blatt passt in die Fläche (eingepasst wird nach dem ersten Zeichnen; gemessen wird dieser Stand).
    await expect(p.locator('[data-seitenblatt]')).to_have_count(3)
    await p.wait_for_function("() => { const b = document.querySelector('[data-papier]').getBoundingClientRect(), f = document.querySelector('[data-flaeche]').getBoundingClientRect();"
                              " return b.width > 300 && b.left >= f.left && b.right <= f.right + 1; }", timeout=5000)
    await expect(p.locator('[data-blatt] [data-bid="p1"] .ta-ed')).to_be_in_viewport()
    await expect(p.locator('[data-blatt] [data-bid="h3"] .ta-ed')).not_to_be_in_viewport()
    # Seite 2 beginnt nach dem Umbruch oben am Satzspiegel mit der Überschrift; Seite 3 ebenso.
    for seite, block in ((2, "h3"), (3, "h4")):
        # Ein Blick auf die Seite: ihr Blatt oben in der Fläche, wie nach dem Rollen.
        await p.evaluate("""n => { const f = document.querySelector('[data-flaeche]'); f.scrollTop += document.querySelector('[data-seitenblatt="' + n + '"]').getBoundingClientRect().top - f.getBoundingClientRect().top; }""", seite)
        await expect(papier).to_have_attribute("data-seite", str(seite))
        await expect(p.locator('[data-seitenstand]')).to_have_text("Seite %d von 3" % seite)
        await expect(p.locator('[data-blatt] [data-bid="%s"] .ta-ed' % block)).to_be_in_viewport()
        await expect(p.locator('[data-blatt] [data-bid="p1"] .ta-ed')).not_to_be_in_viewport()
        lage = await p.evaluate("""([id, n]) => { const z = document.querySelector('[data-blatt] [data-bid="' + id + '"]').getBoundingClientRect(), f = document.querySelector('[data-fluss]'),
          s = getComputedStyle(f), m = new DOMMatrix(getComputedStyle(f.parentNode).transform).a, pr = document.querySelector('[data-seitenblatt="' + n + '"]').getBoundingClientRect();
          return [(z.top - pr.top) / m - parseFloat(s.top), (z.left - pr.left) / m - parseFloat(s.left)]; }""", [block, seite])
        assert abs(lage[0]) < 0.5 and abs(lage[1]) < 0.5, ("oben links im Satzspiegel", block, lage)
        if seite == 2:
            await p.locator('[data-blatt] [data-bid="h3"] .ta-ed').fill("Unterabschnitt bearbeitet")
            await p.screenshot(path=os.path.join(b.fotos, "editor-drucklayout.png"))
    w = await gespeichert(tid)
    assert next(x["text"] for x in w["bloecke"] if x["id"] == "h3") == "Unterabschnitt bearbeitet", w["bloecke"]
    # Zurück zur Vorgabe (der Browser merkt sich die Wahl für die folgenden Teile).
    await p.locator('[data-k="text-ansicht-fliessend"]').click()
    await expect(p.locator('[data-blatt]')).to_have_count(1)
    await expect(p.locator('[data-fluss], [data-papier]')).to_have_count(0)

    # Quelle, Spalten, Tabellen und Schrittlisten lassen sich verlassen. Inhalte bleiben erhalten.
    for art, inhalt, daten, klasse in [
        ("zitat", "Zitattext", {"von": "Beispielquelle"}, ".ta-quelle"),
        ("spalten", "Linke Spalte", {"rechts": "Rechte Spalte"}, ".ta-zweier > .ta-ed:last-child"),
        ("tabelle", "Kopf\tSpalte\nWert\tFeld", {}, ".ta-tzeile:last-child .ta-zelle:last-child .ta-ed"),
        ("schritte", "Erster Schritt\n", {}, ".ta-schritte li:last-child .ta-ed"),
        ("infokasten", "Wichtiger Hinweis", {}, ".ta-ed"),
        ("abbildung", "Bildunterschrift", {}, ".ta-ed"),
        ("bild_text", "Text zum Bild", {}, ".ta-ed"),
        ("bild_text", "Text vor dem Bild", {"bildseite": "rechts"}, ".ta-ed"),
    ]:
        tx = await text([{"id": "probe", "art": art, "text": inhalt, "daten": daten}], "Tastenprobe " + art)
        f = p.locator('[data-blatt] [data-bid="probe"] ' + klasse)
        await feld_auswahl(f, len(await f.text_content()))
        await p.keyboard.press("Enter")
        await expect(p.locator('[data-blatt] > .ta-zeile:last-of-type > div > .ta-p')).to_be_focused()
        await p.keyboard.type("Neuer Standardabsatz")
        w = await gespeichert(tx)
        assert w["bloecke"][-1]["art"] == "absatz" and w["bloecke"][-1]["text"] == "Neuer Standardabsatz", (art, w)
        if art == "zitat":
            assert w["bloecke"][0]["daten"]["von"] == "Beispielquelle"
        if art == "schritte":
            assert w["bloecke"][0]["text"] == "Erster Schritt"
    tx = await text([{"id": "t", "art": "tabelle", "text": "A\tB\nC\tD"}])
    zellen = p.locator('[data-blatt] .ta-zelltext')
    await zellen.nth(0).focus(); await p.keyboard.press("Tab"); await expect(zellen.nth(1)).to_be_focused()
    await p.keyboard.press("Shift+Tab"); await expect(zellen.nth(0)).to_be_focused()
    await zellen.nth(3).focus(); await p.keyboard.press("Control+Enter")
    await expect(p.locator('[data-blatt] > .ta-zeile:last-of-type > div > .ta-p')).to_be_focused()

    # Die drei leeren Vorgabeschritte dürfen bei Enter keinen endlosen Listenmodus bilden.
    tx = await text([{"id":"schritte","art":"schritte","text":"Erster Schritt\n\n"}])
    f = p.locator('[data-blatt] .ta-schritte li .ta-ed').first
    await feld_auswahl(f, len("Erster Schritt")); await f.press("Enter")
    leer = p.locator('[data-blatt] .ta-schritte li .ta-ed').nth(1)
    await expect(leer).to_be_focused(); await leer.press("Enter")
    await expect(p.locator('[data-blatt] > .ta-zeile:last-of-type > div > .ta-p')).to_be_focused()
    w = await gespeichert(tx); assert w["bloecke"][0]["text"] == "Erster Schritt" and w["bloecke"][-1]["art"] == "absatz", w

    # Auch Formatwechsel und Löschen an einer Zitatgrenze erhalten die Quellenangabe.
    # Die Rücktaste hängt das Zitat wie in Word an den Absatz davor; die Quelle folgt als eigener Absatz.
    tx = await text([{"id":"davor", "art":"absatz", "text":"Davor. "}, {"id":"zitat", "art":"zitat", "text":"Ein Zitat.", "daten":{"von":"Quelle bleibt erhalten"}}])
    f = p.locator('[data-blatt] [data-bid="zitat"] .ta-zitat')
    await feld_auswahl(f, 0)
    await p.keyboard.press("Backspace")
    w = await gespeichert(tx)
    assert [(x["art"], x["text"]) for x in w["bloecke"]] == [("absatz", "Davor. Ein Zitat."), ("absatz", "Quelle bleibt erhalten")], w
    await p.keyboard.press("Control+z")
    await expect(p.locator('[data-blatt] .ta-quelle')).to_have_text("Quelle bleibt erhalten")
    # Steht das Zitat ganz oben, ist davor nichts wegzunehmen: Es bleibt, wie es ist.
    tx = await text([{"id":"zitat", "art":"zitat", "text":"Ein Zitat.", "daten":{"von":"Quelle bleibt erhalten"}}])
    await feld_auswahl(f, 0)
    await p.keyboard.press("Backspace")
    w = await gespeichert(tx)
    assert [(x["art"], x["text"], x["daten"]["von"]) for x in w["bloecke"]] == [("zitat", "Ein Zitat.", "Quelle bleibt erhalten")], w
    # Alt+F10 führt aus dem Text in die Werkzeugleiste.
    await feld_auswahl(f, 0)
    await p.keyboard.press("Alt+F10")
    await p.wait_for_function("() => document.activeElement && document.activeElement.closest('[data-k=\"text-band\"]')")
    await formatvorlage(p, "h4")
    w = await gespeichert(tx)
    assert w["bloecke"][0]["daten"]["ebene"] == 4 and w["bloecke"][1]["text"] == "Quelle bleibt erhalten", w

    # Lange Absätze werden vollständig angezeigt; keine versteckten Zeilen hinter der Blattkante.
    lang = "Dies ist eine lange Zeile im Manuskript. " * 400
    await text([{"id": "lang", "art": "absatz", "text": lang}])
    await p.wait_for_timeout(300)
    f = p.locator('[data-blatt] [data-bid="lang"] .ta-ed')
    assert await f.inner_text() == lang
    assert await f.evaluate("e=>e.getBoundingClientRect().bottom <= e.closest('[data-blatt]').getBoundingClientRect().bottom"), "Langer Baustein wird abgeschnitten"

    # Eine laufende Eingabekomposition übersteht auch eine Aktualisierung der Oberfläche.
    tx = await text([{"id":"ime","art":"absatz","text":"Vorher"}])
    f = p.locator('[data-blatt] [data-bid="ime"] .ta-ed')
    await f.evaluate("e=>{e.focus();e.dispatchEvent(new CompositionEvent('compositionstart',{bubbles:true}));e.textContent='Café';e.dispatchEvent(new InputEvent('input',{bubbles:true,isComposing:true,inputType:'insertCompositionText',data:'é'}));P.planen();}")
    await p.evaluate("() => new Promise(r => requestAnimationFrame(() => requestAnimationFrame(r)))")
    await expect(f).to_have_text("Café")
    await f.evaluate("e=>e.dispatchEvent(new CompositionEvent('compositionend',{bubbles:true,data:'é'}))")
    assert (await gespeichert(tx))["bloecke"][0]["text"] == "Café"
    await p.keyboard.press("Control+z"); await expect(f).to_have_text("Vorher")
    b.ohne_fehler("Editor 0.6.0")
