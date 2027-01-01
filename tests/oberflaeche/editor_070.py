"""Reale Editorabläufe 0.7.0: Formate, Bausteine, Menügrenzen und persönliche Navigation (ab 1.0.0
ohne Ausgabe als PDF, Word und HTML und ohne Schreibprüfung)."""
import asyncio
import re
from ablauf_bereiche.gemeinsam import baustein_einfuegen, formatvorlage, werkzeug
from playwright.async_api import expect


async def pruefen(b, basis):
    p = b.p

    async def befehl(n, a=None):
        r = await b.befehl(n, a or {})
        assert "ok" in r, (n, r)
        return r["ok"]

    stand = {}

    async def text(bloecke, titel="Editor 0.7"):
        t = await befehl("text_anlegen", {"titel": titel, "bloecke": bloecke})
        stand[t["id"]] = t["revision"]
        await p.goto(basis + "/admin/schreibwerkstatt/texte/" + t["id"])
        await expect(p.locator('[data-blatt]')).to_be_visible()
        return t["id"]

    async def gespeichert(tid, neu=True):
        """Wartet auf den gespeicherten Stand selbst: P.textSichern sendet ausstehende Änderungen sofort und
        erfüllt sich mit der Revision, die der Server angenommen hat. Mit neu muss sie neuer sein als beim
        letzten Mal (die Änderung kommt erst nach dem Tastendruck im Modell an); die Anzeige „Gespeichert“
        allein kann noch vom vorigen Speichern stehen."""
        vorher = stand.get(tid)
        for _ in range(100):
            await p.evaluate("() => new Promise(r=>requestAnimationFrame(()=>requestAnimationFrame(r)))")
            rev = await p.evaluate("id => P.textSichern(id)", tid)
            if not neu or vorher is None or rev > vorher:
                break
            await asyncio.sleep(0.1)  # Abfrage des Zustands, keine feste Wartezeit
        assert not neu or vorher is None or rev > vorher, ("keine neue Revision", tid, vorher, rev)
        await expect(p.locator(".ta-speicher-aktionen")).to_have_attribute("data-zustand", "gespeichert", timeout=20000)
        w = await befehl("text_lesen", {"id": tid})
        assert w["revision"] == rev, (rev, w["revision"])
        stand[tid] = rev
        return w

    async def auswahl(f, a, e=None):
        await f.evaluate("""(el,[a,e])=>{el.focus();let w=document.createTreeWalker(el,NodeFilter.SHOW_TEXT),n,o=0,x=null,y=null;while(n=w.nextNode()){if(!x&&a<=o+n.length)x=[n,a-o];if(!y&&e<=o+n.length)y=[n,e-o];o+=n.length;}x=x||[el,el.childNodes.length];y=y||[el,el.childNodes.length];let r=document.createRange();r.setStart(...x);r.setEnd(...y);getSelection().removeAllRanges();getSelection().addRange(r);}""", [a, a if e is None else e])
        await p.evaluate("()=>new Promise(r=>requestAnimationFrame(r))")

    async def grenzen(el):
        await expect(el).to_be_visible()
        await expect(el).to_be_in_viewport(ratio=1)

    await p.set_viewport_size({"width":1440,"height":1000})
    # Fett, Kursiv und Link stehen in der Werkzeugleiste (ab 1.0.0 immer da, ohne Blase an der Markierung);
    # Unterstrichen hier als Kurzbefehl, Durchgestrichen ist schon im Text.
    tid = await text([{"id":"p","art":"absatz","text":"😀 Hallo Welt","daten":{"formate":{"t":[{"von":3,"bis":8,"art":"durchgestrichen"}]}}}])
    f = p.locator('[data-blatt] [data-bid="p"] .ta-ed')
    leiste = p.locator('[data-k="text-band"]')
    await expect(leiste).to_be_visible()
    # In einem Schritt suchen und messen: Zeichnet die Oberfläche dazwischen neu, hat das alte Element keine Lage mehr.
    async def lage_der_leiste():
        return await p.evaluate("() => { const r = document.querySelector('[data-k=\"text-band\"]').getBoundingClientRect(); return [r.x, r.y, r.width, r.height]; }")
    lage = await lage_der_leiste()
    assert lage[2] > 0 and lage[3] > 0, lage
    for art in ("fett", "kursiv"):
        await auswahl(f, 3, 8)
        # Eine Markierung verschiebt die Leiste nicht und bringt keine zweite.
        await expect(p.locator('.ta-leiste')).to_have_count(1)
        jetzt = await lage_der_leiste()
        assert jetzt == lage, ("Leiste verschoben", lage, jetzt)
        await expect(p.locator('[data-k="text-band-%s"]' % art)).to_be_enabled()
        await p.locator('[data-k="text-band-%s"]' % art).click()
        await expect(p.locator('[data-k="text-band-%s"]' % art)).to_have_attribute('aria-pressed', 'true')
    await auswahl(f, 3, 8)
    await p.keyboard.press('Control+u')
    await expect(f.locator('strong')).to_have_text('Hallo')
    await expect(f.locator('em')).to_have_text('Hallo')
    await expect(f.locator('u')).to_have_text('Hallo')
    await expect(f.locator('s')).to_have_text('Hallo')
    await auswahl(f,9,13)
    await p.locator('[data-k="text-band-link"]').click()
    await p.locator('[data-k="text-inline-wert"]').fill('https://example.org/quelle?a=1&b=2')
    await p.locator('[data-k="text-inline-uebernehmen"]').click()
    # Erst wenn der Link im Text steht und das Fenster zu ist: Danach stellt die Oberfläche die Markierung
    # des Links wieder her (rueck). Käme das erst nach der neuen Schreibmarke (WebKit ist langsamer),
    # stünde die Fußnote an der falschen Stelle.
    await expect(f.locator('.ta-inline-link')).to_have_text('Welt')
    await expect(p.locator('[data-k="text-inline-wert"]')).to_have_count(0)
    await p.evaluate("()=>new Promise(r=>requestAnimationFrame(()=>requestAnimationFrame(r)))")
    # Eine Fußnote lässt sich wie in einer Textverarbeitung direkt an der Schreibmarke einfügen (ab Etappe
    # 2d mit Strg+Alt+F).
    await auswahl(f,13)
    await p.keyboard.press('Control+Alt+f')
    await p.locator('[data-k="text-inline-wert"]').fill('Eine persönliche Quellenangabe.')
    await p.locator('[data-k="text-inline-uebernehmen"]').click()
    await expect(p.locator('[data-blatt] .ta-fussnoten')).to_contain_text('persönliche Quellenangabe')
    w = await gespeichert(tid)
    assert {x['art'] for x in w['bloecke'][0]['daten']['formate']['t']} == {'fett','kursiv','unterstrichen','durchgestrichen','link','fussnote'}
    await p.reload()
    await expect(f.locator('strong')).to_have_text('Hallo')
    await auswahl(f,13)
    await p.keyboard.insert_text('!')
    await p.keyboard.press('Control+z')
    await expect(f).to_have_text('😀 Hallo Welt')
    await gespeichert(tid, neu=False)

    # Ein Absatzwechsel unmittelbar hinter einer Fußnotenmarke darf die Note nicht entfernen.
    await auswahl(f,13)
    await p.keyboard.press('Enter')
    w = await gespeichert(tid)
    assert len(w['bloecke'])==2
    assert any(x['art']=='fussnote' and x['von']==x['bis']==13 for x in w['bloecke'][0]['daten']['formate']['t'])
    await p.keyboard.press('Backspace')
    w = await gespeichert(tid)
    assert len(w['bloecke'])==1
    assert any(x['art']=='fussnote' for x in w['bloecke'][0]['daten']['formate']['t'])

    print("Editor 0.7: Formate, Links und Fußnoten bestanden.",flush=True)
    # Vollbild steht unter „Mehr“ und nur dort; echtes Einpassen der vollständigen Blattfläche.
    await expect(p.locator('[data-k="text-vollbild"]')).to_have_count(0)
    # Einpassen und Zoom gibt es ab Etappe 2d nur in der Druckansicht.
    await p.locator('[data-k="text-ansicht-einzeln"]').click()
    await p.locator('[data-k="text-einpassen"]').click()
    await p.evaluate("()=>new Promise(r=>requestAnimationFrame(()=>requestAnimationFrame(r)))")
    blatt = await p.locator('[data-blatt-rahmen]').first.bounding_box()
    flaeche = await p.locator('[data-flaeche]').first.bounding_box()
    assert blatt['height'] <= flaeche['height'] and blatt['width'] <= flaeche['width'],(blatt,flaeche)
    # Im Vollbild steht der Weg zurück sichtbar in der Leiste; Esc führt ebenso hinaus.
    await werkzeug(p, 'text-vollbild')
    await expect(leiste.locator('[data-k="text-vollbild"]')).to_have_accessible_name('Vollbild verlassen')
    await expect(p.locator('nav.pb-nav')).to_be_hidden()
    await p.keyboard.press('Escape')
    await expect(p.locator('[data-k="text-vollbild"]')).to_have_count(0)
    await expect(p.locator('nav.pb-nav')).to_be_visible()

    # Der gemeinsame Menüstandard muss am rechten Rand und in schmalen/kurzen Ausschnitten passen.
    for breite,hoehe in ((1280,800),(1024,768),(768,600),(390,700),(320,568)):
        await p.set_viewport_size({'width':breite,'height':hoehe})
        await p.locator('[data-k="text-baustein"]').click()
        await grenzen(p.locator('.abs-fenster'))
        await p.keyboard.press('Escape')
        await expect(p.locator('.abs-fenster')).to_have_count(0)
        assert await p.evaluate('document.documentElement.scrollWidth<=innerWidth+1')
    await p.set_viewport_size({'width':1440,'height':1000})
    for _ in range(12):
        await p.locator('[data-k="text-zoom-rein"]').click()
    # Der Griff am Block öffnet sein Menü (bis 0.29 der Papierkorb mit Rückfrage): Es bleibt auch bei größtem
    # Zoom im Fenster und wächst nicht mit.
    await f.hover()
    await p.locator('[data-k="text-griff-p"]').click()
    menue = p.locator('.pb-menue[role=menu]')
    await expect(menue.get_by_role('menuitem')).to_have_text(['Absatz darunter', 'Duplizieren', 'Löschen'])
    await grenzen(menue)
    groesse = await menue.get_by_role('menuitem', name='Löschen').evaluate('e=>getComputedStyle(e).fontSize')
    assert groesse=='14px',groesse
    await p.keyboard.press('Escape')
    await expect(menue).to_have_count(0)
    await p.locator('[data-k="text-einpassen"]').click()
    await p.locator('[data-k="text-ansicht-fliessend"]').click()

    print("Editor 0.7: Footer, Einpassen und Menügrenzen bestanden.",flush=True)
    # Die Galerie „Einfügen“ mit Maus und Tastatur (ab 1.0.0 ohne eigene Anordnung).
    await p.locator('[data-k="text-baustein"]').click()
    galerie = p.locator('.abs-fenster')
    await expect(p.locator('[data-k="text-baustein-absatz"]')).to_have_count(0)
    # Mit der Website-Funktion stehen Aufmacher, Karten, Kennzahlen und Aufruf bei den fertigen Abschnitten.
    await p.locator('[data-k="text-palette-tab-gestaltung"]').click()
    eintraege = galerie.locator('.abs-muster')
    await expect(eintraege).to_have_count(5)
    assert await eintraege.evaluate_all('l=>l.map(x=>x.dataset.k)') == ['text-baustein-' + x for x in ('spalten', 'zeitleiste', 'abschnitt', 'trennlinie', 'umbruch')]
    # Pfeiltasten gehen durch das Raster, wie es zu sehen ist; ein Neuaufbau im Hintergrund behält den Fokus.
    zwei = "()=>new Promise(r=>{P.planen();requestAnimationFrame(()=>requestAnimationFrame(r));})"
    await p.locator('[data-k="text-palette-tab-website"]').click()
    await expect(eintraege).to_have_count(22)
    orte = await eintraege.evaluate_all('l=>l.map(x=>{let r=x.getBoundingClientRect();return [x.dataset.k,Math.round(r.left),Math.round(r.top)];})')
    spalten = sum(1 for x in orte if x[2] == orte[0][2])
    assert spalten >= 2, orte
    await eintraege.nth(1).focus()
    await p.evaluate(zwei)
    await expect(eintraege.nth(1)).to_be_focused()
    await p.keyboard.press('ArrowDown')
    await expect(eintraege.nth(1 + spalten)).to_be_focused()
    assert orte[1 + spalten][1] == orte[1][1] and orte[1 + spalten][2] > orte[1][2], orte
    await p.evaluate(zwei)
    await expect(eintraege.nth(1 + spalten)).to_be_focused()
    await p.keyboard.press('ArrowLeft')
    await expect(eintraege.nth(spalten)).to_be_focused()
    await p.locator('[data-k="text-palette-tab-gestaltung"]').click()
    await p.locator('[data-k="text-palette-tab-gestaltung"]').focus()
    await p.keyboard.press('ArrowLeft')
    await expect(p.locator('[data-k="text-palette-tab-bilder"]')).to_be_focused()
    await p.keyboard.press('ArrowRight')
    await expect(p.locator('[data-k="text-palette-tab-gestaltung"]')).to_be_focused()
    # Die Gruppe merkt sich der Browser.
    await p.keyboard.press('Escape');await p.reload()
    await p.locator('[data-k="text-baustein"]').click()
    await expect(galerie).to_be_visible()
    await expect(p.locator('[data-k="text-palette-tab-gestaltung"]')).to_have_attribute('aria-selected', 'true')
    await expect(eintraege).to_have_count(5)
    await p.keyboard.press('Escape')
    await expect(galerie).to_have_count(0)
    # Eine Galerie als Folge (bis Etappe 3 der Eintrag „Bildfolge“) mit zwei Bildern; die Sprechblase
    # kommt im Baustein dazu.
    await baustein_einfuegen(p, 'galerie', 'bilder')
    # Die Einstellungen des gewählten Bausteins stehen in seiner schwebenden Leiste, nicht im Text.
    await expect(p.locator('[data-blatt] [data-k="bl-anordnung-folge"]')).to_have_count(0)
    await p.locator('[data-blockleiste] [data-k="bl-anordnung-folge"]').click()
    await expect(p.locator('[data-blockleiste] [data-k="bl-anordnung-folge"]')).to_have_attribute('aria-checked', 'true')
    for _ in range(2):
        await p.locator('[data-blatt] .ta-bildfolge').get_by_role('button', name='Eintrag hinzufügen').click()
    await expect(p.locator('[data-blatt] .ta-bildfeld')).to_have_count(2)
    # Der Bildtext kommt über das Werkzeug am Bild dazu (sichtbar mit Zeiger oder Fokus).
    await p.locator('[data-blatt] .ta-bildfeld').first.hover()
    await p.locator('[data-blatt] .ta-bildfeld').first.get_by_role('button', name='Bildtext hinzufügen').click()
    await p.locator('[data-blatt] .ta-bildfeld').first.get_by_role('menuitem', name='Sprechblase').click()
    blase = p.locator('[data-blatt] .ta-bildblase .ta-ed').first
    await blase.fill('Ein Dialog im Bild.')
    await auswahl(blase,0,3)
    await p.locator('[data-k="text-band-fett"]').click()
    w = await gespeichert(tid)
    bildblock = next(x for x in w['bloecke'] if x['art']=='galerie')
    assert bildblock['daten']['anordnung']=='folge', bildblock
    assert bildblock['daten']['bilder'][0]['blasen'][0]['text']=='Ein Dialog im Bild.'
    assert bildblock['daten']['formate']['p0_b0'][0]['art']=='fett'
    await p.reload();await expect(p.locator('[data-blatt] .ta-bildblase strong').first).to_have_text('Ein')

    # Spalten zu dritt (ab Etappe 3): Der Umschalter zeigt die mittlere Spalte, sie trägt ihren Text.
    await baustein_einfuegen(p, 'spalten', 'gestaltung')
    await expect(p.locator('[data-blatt] [data-k="bl-spaltenzahl-3"]')).to_have_count(0)
    await p.locator('[data-blockleiste] [data-k="bl-spaltenzahl-3"]').click()
    await expect(p.locator('[data-blockleiste] [data-k="bl-spaltenzahl-3"]')).to_have_attribute('aria-checked', 'true')
    mitte = p.locator('[data-blatt] .ta-zweier > .ta-ed:nth-child(2)')
    await expect(mitte).to_have_attribute('aria-label', 'Mittlere Spalte')
    await mitte.fill('In der Mitte')
    w = await gespeichert(tid)
    sp = next(x for x in w['bloecke'] if x['art'] == 'spalten')
    assert sp['daten']['spalten'] == 3 and sp['daten']['mitte'] == 'In der Mitte', sp
    # Karten mit Ziel: Ein Ziel, das der Kern nicht annimmt, meldet der Baustein sofort.
    await baustein_einfuegen(p, 'karten', 'website')
    karte = p.locator('[data-blatt] .ta-sammlung-karten .ta-sammlung-eintrag').first
    ziel = karte.get_by_role('textbox', name='Ziel der Karte (/seite oder https://…)')
    await expect(ziel).to_have_count(0)
    await karte.hover()
    await karte.locator('[data-k$="-link-oeffnen"]').click()
    await ziel.fill('javascript:alert(1)')
    await expect(p.locator('[data-blatt] .ta-sammlung-karten .bl-fehler')).to_be_visible()
    await ziel.fill('/blog')
    await expect(p.locator('[data-blatt] .ta-sammlung-karten .bl-fehler')).to_have_count(0)
    await p.keyboard.press('Escape')  # Schließt das Feld des Ziels; der Fokus geht zurück auf „Link“.
    await expect(ziel).to_have_count(0)
    await expect(karte.locator('[data-k$="-link-oeffnen"]')).to_be_focused()
    w = await gespeichert(tid)
    ka = next(x for x in w['bloecke'] if x['art'] == 'karten')
    assert ka['daten']['eintraege'][0]['link'] == '/blog', ka
    # Abschnitt mit Hintergrund: Titel, Text und kräftiger Grund.
    await baustein_einfuegen(p, 'abschnitt', 'gestaltung')
    ab = p.locator('[data-blatt] .ta-website[data-art="abschnitt"]')
    await ab.get_by_label('Titel').fill('Werkstatt')
    await expect(ab.locator('[data-k="bl-hintergrund-kraeftig"]')).to_have_count(0)
    await p.locator('[data-blockleiste] [data-k="bl-hintergrund-kraeftig"]').click()
    await expect(ab).to_have_attribute('data-hintergrund', 'kraeftig')
    w = await gespeichert(tid)
    an = next(x for x in w['bloecke'] if x['art'] == 'abschnitt')
    assert an['daten'] == {'titel': 'Werkstatt', 'hintergrund': 'kraeftig'}, an
    # Zeitleiste oder Schritte: Als Schritte verschwindet das Feld der Zeit.
    await baustein_einfuegen(p, 'zeitleiste', 'gestaltung')
    zl = p.locator('[data-blatt] .ta-sammlung-zeitleiste')
    await expect(zl.get_by_label('Zeitpunkt')).to_have_count(2)
    await expect(zl.locator('[data-k="bl-form-schritte"]')).to_have_count(0)
    await p.locator('[data-blockleiste] [data-k="bl-form-schritte"]').click()
    await expect(zl).to_have_class(re.compile(r'ta-schritte-form'))
    await expect(zl.get_by_label('Zeitpunkt')).to_have_count(0)
    w = await gespeichert(tid)
    zs = next(x for x in w['bloecke'] if x['art'] == 'zeitleiste')
    assert zs['daten']['form'] == 'schritte', zs
    # Seitenvorlagen (ab Etappe 3; ab 1.0.0 als Gruppe „Vorlagen“ in den Bausteinen, bis dahin unter dem
    # leeren Text): „Projekt“ setzt in einem leeren Text Titel und Bausteine.
    tv = await text([{"id": "leer", "art": "absatz", "text": ""}], titel="Ohne Titel")
    await expect(p.locator('.ta-vorlagen')).to_have_count(0)
    await p.locator('[data-k="text-baustein"]').click()
    await p.locator('[data-k="text-palette-tab-vorlagen"]').click()
    await expect(p.locator('[data-k^="text-vorlage-"]')).to_have_count(6)
    await p.locator('[data-k="text-vorlage-projekt"]').click()
    await expect(p.locator('[data-blatt] .ta-website[data-art="aufmacher"]')).to_be_visible()
    w = await gespeichert(tv)
    assert w['titel'] == 'Projekt', w['titel']
    assert [x['art'] for x in w['bloecke']] == ['aufmacher', 'kennzahlen', 'ueberschrift', 'absatz', 'zeitleiste', 'stimmen', 'aufruf'], w['bloecke']
    assert len({x['id'] for x in w['bloecke']}) == 7 and 'projekt' not in {x['id'] for x in w['bloecke']}, w['bloecke']
    # Ab 1.0.0 gestaltet wie Abschnitte aus dem Baukasten; die Gestaltung kommt mit.
    assert w['bloecke'][1]['daten']['gestaltung'] == {'hintergrund': 'dunkel', 'breite': 'voll', 'ausrichtung': 'mitte'}, w['bloecke'][1]

    # Auch viele Projekte erzeugen keine weiteren Navigationsebenen. Ab 1.0.0 ohne Konto: im Fuß Einstellungen, Papierkorb und Hilfe.
    for i in range(6):
        await befehl('text_anlegen',{'titel':'Zuletztprobe '+str(i),'bloecke':[{'art':'absatz','text':'Beispiel'}]})
    await p.reload()
    # Im Editor ist die Navigation eingeklappt, bis man sie dort aufklappt.
    await expect(p.locator('[data-k="nav-klappe"]')).to_have_attribute('aria-label', 'Linke Seitenleiste ausklappen')
    await p.locator('[data-k="nav-klappe"]').click()
    # „Schreibwerkstatt“ ist ein einzelner Eintrag (Alle Texte), ohne Unterseiten; nirgends eine dritte Ebene.
    await expect(p.locator('.pb-baum [data-k="nav-schreibwerkstatt"]')).to_be_visible()
    await expect(p.locator('.pb-baum-knoten[data-id="schreibwerkstatt"] [role="treeitem"][aria-level="2"]')).to_have_count(0)
    await expect(p.locator('.pb-baum [aria-level="3"]')).to_have_count(0)
    # Ab 1.0.0 ohne Logo in der Seitenleiste: oben die Suche, zuerst die Übersicht.
    await expect(p.locator('nav .pb-marke')).to_have_count(0)
    await expect(p.locator('nav.pb-nav [data-k="nav-uebersicht"]')).to_be_visible()
    for kn in ("nav-einst","nav-papierkorb","nav-hilfe"):await expect(p.locator('.pb-nav-fuss [data-k="%s"]'%kn)).to_be_visible()
    await expect(p.locator('[data-k="nav-konto"]')).to_have_count(0)
    await expect(p.locator('[data-k="nav-abmelden"]')).to_have_count(0)
    # Formatierte Teilungen und Zusammenführungen bewahren Inhalte und Zeichenbereiche.
    tx = await text([{"id":"a","art":"absatz","text":"Alpha Beta","daten":{"formate":{"t":[{"von":0,"bis":5,"art":"fett"}]}}}])
    af = p.locator('[data-blatt] [data-bid="a"] .ta-ed')
    await auswahl(af,2)
    await p.keyboard.press('Enter')
    w = await gespeichert(tx)
    assert [b['text'] for b in w['bloecke']]==['Al','pha Beta']
    assert w['bloecke'][1]['daten']['formate']['t'][0]['bis']==3
    await p.keyboard.press('Backspace')
    w = await gespeichert(tx)
    assert w['bloecke'][0]['text']=='Alpha Beta'
    assert len(w['bloecke'])==1
    # Alt+F10 führt in die Werkzeugleiste, die Pfeiltasten zu Fett; nach dem Knopf geht der Fokus zurück in den Text.
    await auswahl(af,10)
    await p.keyboard.press('Alt+F10')
    in_leiste = "()=>{let a=document.activeElement;return a&&a.closest('[data-k=\"text-band\"]')?a.dataset.k:null}"
    await p.wait_for_function(in_leiste)
    for _ in range(12):
        if await p.evaluate(in_leiste) == 'text-band-fett':
            break
        await p.keyboard.press('ArrowRight')
    await expect(p.locator('[data-k="text-band-fett"]')).to_be_focused()
    await p.keyboard.press('Enter')
    await expect(af).to_be_focused()
    await p.keyboard.insert_text(' Next')
    w = await gespeichert(tx)
    assert w['bloecke'][0]['text']=='Alpha Beta Next'
    assert any(x['art']=='fett' and x['von']<=10 and x['bis']==15 for x in w['bloecke'][0]['daten']['formate']['t']),w['bloecke']
    await auswahl(af,15)
    await p.keyboard.press('Control+b')
    await p.keyboard.insert_text(' Plain')
    w=await gespeichert(tx)
    assert w['bloecke'][0]['text']=='Alpha Beta Next Plain'
    assert all(x['bis']<=15 for x in w['bloecke'][0]['daten']['formate']['t'] if x['art']=='fett'),w['bloecke']
    tx = await text([{"id":"s","art":"schritte","text":"Erster\nZweiter","daten":{"formate":{"s0":[{"von":0,"bis":6,"art":"fett"}],"s1":[{"von":0,"bis":7,"art":"kursiv"}]}}}])
    sf=p.locator('[data-blatt] [data-bid="s"] .ta-ed')
    await auswahl(sf.nth(0),3)
    await p.keyboard.press('Enter')
    w=await gespeichert(tx)
    assert w['bloecke'][0]['text']=='Ers\nter\nZweiter'
    assert w['bloecke'][0]['daten']['formate']['s2'][0]['art']=='kursiv'
    await sf.nth(1).fill('')
    await p.keyboard.press('Enter')
    w=await gespeichert(tx)
    assert w['bloecke'][0]['text']=='Ers\nZweiter'
    assert w['bloecke'][0]['daten']['formate']['s1'][0]['art']=='kursiv'
    tx=await text([{"id":"q","art":"zitat","text":"Ein Zitat","daten":{"von":"Quelle","formate":{"t":[{"von":0,"bis":3,"art":"kursiv"}],"q":[{"von":0,"bis":6,"art":"fett"}]}}}])
    await auswahl(p.locator('[data-blatt] [data-bid="q"] .ta-ed').first,2)
    await formatvorlage(p, 'h2')
    w=await gespeichert(tx)
    assert [x['text'] for x in w['bloecke']]==['Ein Zitat','Quelle']
    assert w['bloecke'][1]['daten']['formate']['t'][0]['art']=='fett'

    # Mehrere Textfelder desselben Bausteins teilen eine eindeutige Nummerierung.
    tx=await text([{"id":"n","art":"spalten","text":"Links","daten":{"rechts":"Rechts","formate":{"t":[{"von":5,"bis":5,"art":"fussnote","wert":"Beleg links"}],"r":[{"von":6,"bis":6,"art":"fussnote","wert":"Beleg rechts"}]}}}])
    for _ in range(2):
        assert await p.locator('[data-blatt] .ta-inline-fussnote[data-notiz]').evaluate_all('l=>l.map(x=>x.dataset.notiz)')==['1','2']
        assert await p.locator('[data-blatt] .ta-fussnoten li').all_text_contents()==['Beleg links','Beleg rechts']
        await p.reload();await expect(p.locator('[data-blatt]')).to_be_visible()
    await auswahl(p.locator('[data-blatt] .ta-zweier .ta-ed').first,5)
    await p.keyboard.press('Control+Alt+f')
    await p.locator('[data-k="text-inline-entfernen"]').click()
    await gespeichert(tx)
    assert await p.locator('[data-blatt] .ta-inline-fussnote[data-notiz]').evaluate_all('l=>l.map(x=>x.dataset.notiz)')==['1']
    await expect(p.locator('[data-blatt] .ta-fussnoten li')).to_have_text('Beleg rechts')

    print('Editor 0.7: Formatierte Strukturänderungen bestanden.',flush=True)
    # „+“ am leeren Absatz öffnet die Galerie an dieser Stelle, „/“ am Anfang eine kurze Liste, die beim Tippen
    # filtert; der gewählte Baustein tritt an die Stelle des leeren Absatzes, Esc führt in den Absatz zurück.
    tx=await text([{"id":"v","art":"absatz","text":"Vorher"},{"id":"l","art":"absatz","text":""},{"id":"z","art":"absatz","text":"Nachher"}])
    leer=p.locator('[data-blatt] [data-bid="l"] .ta-ed');plus=p.locator('[data-k="text-plus-l"]');palette=p.locator('.abs-fenster');schnell=p.locator('[data-k="text-schnell"]')
    await expect(plus).to_be_hidden()
    await auswahl(leer,0)
    await expect(plus).to_be_visible()
    await plus.click()
    await expect(palette).to_be_visible()
    await p.keyboard.press('Escape')
    await expect(palette).to_have_count(0)
    await expect(leer).to_be_focused()
    await p.keyboard.type('/info')
    await expect(schnell).to_be_visible()
    await expect(schnell.locator('[role="option"]')).to_have_text(['Infokasten'])
    await p.keyboard.press('Enter')
    await expect(schnell).to_have_count(0)
    w=await gespeichert(tx)
    assert [x['art'] for x in w['bloecke']]==['absatz','infokasten','absatz'] and w['bloecke'][1]['text']=='',w['bloecke']
    # Ein „/“ im Text bleibt ein Zeichen.
    await auswahl(p.locator('[data-blatt] [data-bid="v"] .ta-ed'),6)
    await p.keyboard.insert_text('/')
    w=await gespeichert(tx)
    assert w['bloecke'][0]['text']=='Vorher/',w['bloecke']
    await expect(schnell).to_have_count(0)
    await expect(palette).to_have_count(0)
    print('Editor 2d: „+“ und „/“ bestanden.',flush=True)
    b.ohne_fehler('Editor 0.7.0')
    print('Editor 0.7.0: Formate, Fußnoten, Menügrenzen, Galerie und Navigation bestanden.',flush=True)
