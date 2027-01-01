"""Regressionsabläufe für flache Navigation, Zitat, Verlauf und eine stabile globale Suche."""
import asyncio
import re
import uuid
from ablauf_bereiche.gemeinsam import formatvorlage
from playwright.async_api import expect


async def pruefen(b, basis):
    p = b.p

    async def befehl(name, argumente=None):
        r = await b.befehl(name, argumente or {})
        assert 'ok' in r, (name, r)
        return r['ok']

    async def gespeichert(tid):
        """Wartet auf den gespeicherten Stand selbst: P.textSichern sendet ausstehende Änderungen sofort und erfüllt sich mit der Revision, die der Server angenommen hat. Die Anzeige „Gespeichert“ allein kann noch vom vorigen Speichern stehen."""
        await p.evaluate('()=>new Promise(r=>requestAnimationFrame(()=>requestAnimationFrame(r)))')
        rev = await p.evaluate('id => P.textSichern(id)', tid)
        await expect(p.locator('.ta-speicher-aktionen')).to_have_attribute('data-zustand', 'gespeichert', timeout=20000)
        w = await befehl('text_lesen', {'id': tid})
        assert w['revision'] == rev, (rev, w['revision'])
        return w

    print('0.8.1: Projektlisten und Projektbereiche prüfen', flush=True)
    await p.set_viewport_size({'width': 1440, 'height': 1000})
    await p.goto(basis + '/admin/schreibwerkstatt/texte')
    await expect(p.locator('[data-k="tx-neu"]')).to_be_visible()
    texte = []
    for i in range(4):
        texte.append(await befehl('text_anlegen', {'titel': '081 Beispielprojekt ' + str(i), 'bloecke': [{'id': 'p', 'art': 'absatz', 'text': 'Anfang'}]}))
    # „Schreibwerkstatt“ ist ein einzelner Eintrag und öffnet Alle Texte: ohne Pfeil, ohne Unterseiten.
    await p.goto(basis + '/admin/bibliothek')
    await p.locator('[data-k="nav-schreibwerkstatt"]').click()
    await expect(p).to_have_url(basis + '/admin/schreibwerkstatt/texte')
    await expect(p.locator('.pb-baum-knoten[data-id="schreibwerkstatt"] [role="treeitem"][aria-level="2"]')).to_have_count(0)
    await expect(p.locator('[data-k="nav-schreibwerkstatt-klappe"]')).to_have_count(0)
    # Der Papierkorb steht im Fuß.
    await expect(p.locator('.pb-nav-fuss [data-k="nav-papierkorb"]')).to_be_visible()
    await expect(p.locator('.tx-seite .pb-seitentitel')).to_have_text(re.compile(r'^Alle Texte \(\d+\)$'))
    await expect(p.locator('.tx-seite .pb-statusleiste,.tx-zahl-label')).to_have_count(0)
    # Die Liste der Texte steht unter Alle Texte (die Startseite Website › Übersicht hat keine Texttabelle).
    for weg, tabelle in (('/admin/schreibwerkstatt/texte', 'tx-tabelle'),):
        await p.goto(basis + weg)
        await expect(p.locator('[data-k="%s"] tbody tr' % tabelle).first).to_be_visible()
        # Ab 0.25.0 (E11) mit Status und Wörtern.
        await expect(p.locator('[data-k="%s"] thead [data-spalte]' % tabelle)).to_have_text(['Titel', 'Kategorie', 'Status', 'Wörter', 'Zuletzt bearbeitet'])
        # Vor dem Titel nur das Einzel-Dokument-Symbol der Suche (E11), kein anderes.
        await expect(p.locator('[data-k="%s"] .tx-zelle-titel > i:not(.tx-dok)' % tabelle)).to_have_count(0)
        await expect(p.locator('[data-k="%s"] a' % tabelle).filter(has_text='Weiterschreiben')).to_have_count(0)
    tid = texte[-1]['id']
    # Eine eigene Titeländerung muss vor der Editorlesung abgeschlossen sein. Die Route hält
    # die echte Anfrage vor dem Core an; Antworten und Revisionen kommen unverändert vom Core.
    angekommen, freigabe = asyncio.Event(), asyncio.Event()
    netz = {'halten': False, 'abbrechen': False, 'umbenennungen': 0, 'lesungen': 0}

    async def titelnetz(route):
        daten = route.request.post_data_json
        if daten.get('argumente', {}).get('id') == tid:
            if daten.get('name') == 'text_lesen':
                netz['lesungen'] += 1
            elif daten.get('name') == 'text_umbenennen':
                netz['umbenennungen'] += 1
                angekommen.set()
                if netz['abbrechen']:
                    await route.abort()
                    return
                if netz['halten']:
                    await freigabe.wait()
        await route.continue_()

    async def titel_eingeben(titel, taste='Enter'):
        await p.locator('[data-k="tx-mehr-%s"]' % tid).click()
        await p.get_by_role('menuitem', name='Umbenennen', exact=True).click()
        await p.locator('[data-k="tx-umbenennen"]').fill(titel)
        await p.locator('[data-k="tx-umbenennen"]').press(taste)

    # Über Alle Texte: ein Wegwechsel zur Liste mit frisch geladenen Texten.
    async def liste():
        await p.evaluate("B.neuLaden('texte');P.navigiere('texte');P.planen()")
        await expect(p.locator('[data-k="tx-zeile-%s"]' % tid)).to_be_visible()

    await p.route('**/api/befehl', titelnetz)
    try:
        await titel_eingeben('081 verworfener Titel', 'Escape')
        assert netz['umbenennungen'] == 0
        await expect(p.locator('[data-k="tx-zeile-%s"]' % tid)).to_contain_text(texte[-1]['titel'])
        for nummer, titel in enumerate(('081 Beispielprojekt Zwischenstand', '081 Beispielprojekt umbenannt'), 1):
            angekommen.clear()
            freigabe.clear()
            netz.update(halten=True, lesungen=0)
            await titel_eingeben(titel)
            await asyncio.wait_for(angekommen.wait(), timeout=15)
            await p.evaluate("id=>P.navigiere('text',id)", tid)
            await expect(p).to_have_url(basis + '/admin/schreibwerkstatt/texte/' + tid)
            await expect(p.locator('.ta-seite')).to_be_visible()
            await expect(p.locator('[data-blatt] [contenteditable="true"]')).to_have_count(0)
            assert netz['lesungen'] == 0, 'Keine alte Editorrevision vor dem Rename lesen'
            # Auch nach einem Wegwechsel und einem zweiten Menüaufruf bleibt es eine Anfrage.
            await liste()
            await p.locator('[data-k="tx-mehr-%s"]' % tid).click()
            await p.get_by_role('menuitem', name='Umbenennen', exact=True).click()
            await expect(p.locator('[data-k="tx-umbenennen"]')).to_have_count(0)
            assert netz['umbenennungen'] == nummer
            await p.evaluate("id=>P.navigiere('text',id)", tid)
            await expect(p.locator('[data-blatt] [contenteditable="true"]')).to_have_count(0)
            assert netz['lesungen'] == 0
            async with p.expect_response(lambda r: r.url.endswith('/api/befehl') and r.request.post_data_json.get('name') == 'text_umbenennen') as antwort:
                freigabe.set()
            r = await antwort.value
            assert r.status == 200
            kopf = await r.json()
            await expect(p.locator('[data-blatt] [data-bid="p"] .ta-ed').first).to_have_text('Anfang')
            # Der Editor hält die Revision der Umbenennung (bis 0.29 über P.textInfo); P.textSichern erfüllt
            # sich ohne Anfrage mit ihr, wenn nichts zu speichern ist.
            assert await p.evaluate('id=>P.textSichern(id)', tid) == kopf['revision']
            assert (await befehl('text_lesen', {'id': tid}))['titel'] == titel
            await expect(p.locator('.pb-modal-schleier')).to_have_count(0)
            netz['halten'] = False
            if nummer == 1:
                # Ein anderer Tab ändert den Core, während der Editorcache sauber auf N bleibt.
                frischer = await befehl('text_speichern', {'id': tid, 'revision': kopf['revision'], 'beschreibung': '081 gespeicherter zweiter Stand', 'bloecke': [{'id': 'p', 'art': 'absatz', 'text': 'Anfang'}, {'id': 'p-server', 'art': 'absatz', 'text': '081 erhaltene Serveränderung'}]})
                assert frischer['revision'] == kopf['revision'] + 1
                await liste()
                await expect(p.locator('[data-k="tx-zeile-%s"]' % tid)).to_contain_text('081 gespeicherter zweiter Stand')
        await expect(p.locator('[data-blatt] [data-bid="p-server"] .ta-ed')).to_have_text('081 erhaltene Serveränderung')
        # Ein gezielt vor dem Core abgebrochener Rename darf weder Titel noch Revision ändern.
        await liste()
        angekommen.clear()
        netz['abbrechen'] = True
        await titel_eingeben('081 nicht gespeicherter Netzfehler')
        await asyncio.wait_for(angekommen.wait(), timeout=15)
        await p.wait_for_function('id=>!P.textUmbenennung(id)', arg=tid)
        await expect(p.locator('[data-k="tx-zeile-%s"]' % tid)).to_contain_text('081 Beispielprojekt umbenannt')
        unveraendert = await befehl('text_lesen', {'id': tid})
        assert unveraendert['titel'] == '081 Beispielprojekt umbenannt' and unveraendert['revision'] == kopf['revision']
        assert any(x['id'] == 'p-server' and x['text'] == '081 erhaltene Serveränderung' for x in unveraendert['bloecke'])
        await p.locator('[data-k="tx-zeile-%s"] .tx-titel-link' % tid).click()
        await expect(p.locator('[data-blatt] [data-bid="p"] .ta-ed').first).to_have_text('Anfang')
        # Die Serveränderung ist nachweislich erhalten. Für die anschließenden bestehenden
        # Absatz-/Zitatabläufe wieder deren ausdrücklich einabsätzigen Testbestand herstellen.
        await befehl('text_speichern', {'id': tid, 'revision': unveraendert['revision'], 'bloecke': [{'id': 'p', 'art': 'absatz', 'text': 'Anfang'}]})
        await p.goto(basis + '/admin/schreibwerkstatt/texte/' + tid)
        await expect(p.locator('[data-blatt] [data-bid="p"] .ta-ed').first).to_have_text('Anfang')
    finally:
        freigabe.set()
        await p.unroute('**/api/befehl', titelnetz)
    print('0.8.1: Echte Rename-Anfragen kalt und mit älterem Editorcache vor dem Lesen abgeschlossen; Mehrfachklick, Escape und Netzabbruch ohne Konflikt oder verlorenen Serverinhalt', flush=True)
    await expect(p.locator('.ta-seite')).to_have_attribute('data-bereich', 'schreiben')
    await expect(p.locator('.pb-krumen')).not_to_contain_text('Manuskript')
    # Ab 1.0.0 ohne Quellen am Text (docs/UMBAU.md 3.2), ab Etappe 2d ohne Bereichswahl (ein Text, eine Seite).
    await expect(p.locator('[data-k="text-bereiche"], [data-k^="text-bereich-"]')).to_have_count(0)

    print('0.8.1: Verlauf und Zitat in der Werkzeugleiste prüfen', flush=True)
    feld = p.locator('[data-blatt] [data-bid="p"] .ta-ed').first
    await feld.evaluate('el=>{el.focus();let r=document.createRange();r.selectNodeContents(el);r.collapse(false);getSelection().removeAllRanges();getSelection().addRange(r)}')
    await p.keyboard.insert_text(' Zusatz')
    # Nur in der Werkzeugleiste, nicht noch einmal in der rechten Seitenleiste.
    await expect(p.locator('[data-k="text-rueckgaengig"], [data-k="text-wiederholen"], aside.pb-rleiste [data-k="text-band-rueck"]')).to_have_count(0)
    rueck = p.locator('[data-k="text-band-rueck"]')
    vor = p.locator('[data-k="text-band-vor"]')
    await expect(rueck).to_be_enabled()
    await rueck.click()
    await expect(feld).to_have_text('Anfang')
    await vor.click()
    await expect(feld).to_have_text('Anfang Zusatz')
    # Aus dem Absatz wird ein Zitat: ab 1.0.0 eine Formatvorlage (bis dahin ein Schalter in den Bausteinen).
    await feld.focus()
    await formatvorlage(p, 'zitat')
    w = await gespeichert(tid)
    assert w['bloecke'][0]['id'] == 'p' and w['bloecke'][0]['art'] == 'zitat' and w['bloecke'][0]['text'] == 'Anfang Zusatz'
    quelle = p.locator('[data-blatt] [data-bid="p"] .ta-quelle')
    await quelle.fill('081 Beispielquelle')
    await quelle.press('Enter')
    await expect(p.locator('[data-blatt] > .ta-zeile:last-of-type > div > .ta-p')).to_be_focused()
    await p.keyboard.insert_text('Ein neuer Standardabsatz')
    w = await gespeichert(tid)
    assert w['bloecke'][-1]['art'] == 'absatz' and w['bloecke'][-1]['text'] == 'Ein neuer Standardabsatz', w['bloecke']
    assert w['bloecke'][0]['daten']['von'] == '081 Beispielquelle'
    await feld.focus()
    await expect(p.locator('[data-k="text-band-vorlage"]')).to_have_text('Zitat')
    await formatvorlage(p, 'absatz')
    w = await gespeichert(tid)
    assert w['bloecke'][0]['art'] == 'absatz' and any(x['text'] == '081 Beispielquelle' for x in w['bloecke']), w['bloecke']
    await p.locator('[data-k="text-baustein"]').click()
    arten = []
    # Eine Galerie für alles (ab 1.0.0): Bausteine, fertige Abschnitte der Website und Vorlagen. Kein Eintrag
    # und kein Name kommt zweimal vor; was es als fertigen Abschnitt gibt (Karten, Stimmen …), steht nicht
    # noch einmal leer daneben. Checkliste und Schrittliste bleiben nur lesbar.
    namen = []
    for gruppe, zahl in (('text', 7), ('bilder', 4), ('gestaltung', 5), ('website', 22), ('vorlagen', 6)):
        await p.locator('[data-k="text-palette-tab-%s"]' % gruppe).click()
        await expect(p.locator('[data-k="text-palette-tab-%s"]' % gruppe)).to_have_attribute('aria-selected', 'true')
        await expect(p.locator('.abs-muster')).to_have_count(zahl)
        arten += await p.locator('.abs-muster').evaluate_all('l=>l.map(n=>n.dataset.k)')
        namen += await p.locator('.abs-muster .abs-muster-text strong').all_text_contents()
    assert len(arten) == len(set(arten)) == 44, arten
    assert len(namen) == len(set(namen)) == 44, [x for x in namen if namen.count(x) > 1]
    bausteine = {x[len('text-baustein-'):] for x in arten if x.startswith('text-baustein-')}
    assert bausteine == {'ueberschrift', 'liste', 'nummerierung', 'zitat', 'infokasten', 'tabelle', 'fragen', 'abbildung', 'bild_text', 'galerie', 'einbettung', 'spalten', 'zeitleiste', 'abschnitt', 'trennlinie', 'umbruch'}, bausteine
    abschnitte = {x[len('abs-muster-'):] for x in arten if x.startswith('abs-muster-')}
    assert {'aufmacherBild', 'karten', 'kennzahlen', 'aufrufAkzent', 'stimmen', 'personen', 'angebote', 'neuigkeiten', 'kontakt'} <= abschnitte, abschnitte
    await p.keyboard.press('Escape')
    await expect(p.locator('[data-k="text-ansicht-fliessend"]')).to_have_attribute('title', 'Weblayout')
    await expect(p.locator('[data-k="text-ansicht-einzeln"]')).to_have_attribute('title', 'Drucklayout')
    # Zwei Ansichten, Knöpfe nur mit Symbol (die Doppelseite gibt es ab 1.0.0 nicht mehr).
    await expect(p.locator('[data-k="text-ansicht-doppelt"]')).to_have_count(0)
    assert not (await p.locator('[data-k="text-ansicht-einzeln"]').inner_text()).strip()
    await p.locator('[data-k="text-ansicht-einzeln"]').click()
    await expect(p.locator('[data-k="text-ansicht-einzeln"]')).to_have_attribute('aria-pressed', 'true')
    await expect(p.locator('[data-papier] > [data-fluss]')).to_have_count(1)
    await p.locator('[data-k="text-ansicht-fliessend"]').click()
    await expect(p.locator('[data-k="text-ansicht-fliessend"]')).to_have_attribute('aria-pressed', 'true')
    await expect(p.locator('.pb-status-datum')).to_have_count(0)

    print('0.8.1: persönliche Suchvorschläge und zuletzt hinzugefügte Dateien prüfen', flush=True)
    await p.goto(basis + '/admin/bibliothek')
    lauf = uuid.uuid4().hex[:6]
    dateinamen = ['081 Quelle %s %s.txt' % (n, lauf) for n in ('Eins', 'Zwei', 'Drei', 'Vier')]
    async with p.expect_file_chooser() as auswahl:
        await p.locator('[data-k="bib-hinzu"]').click()
    await (await auswahl.value).set_files([{'name': n, 'mimeType': 'text/plain', 'buffer': ('081 Quellenbeleg ' + n).encode()} for n in dateinamen])
    for name in dateinamen:
        await expect(p.get_by_role('button', name=name, exact=True)).to_be_visible()
    # Eine Textdatei öffnet ihr Fenster: Angaben und Herunterladen, keine Vorschau, kein Inhalt.
    await p.get_by_role('button', name=dateinamen[1], exact=True).click()
    await expect(p.locator('[data-k="bib-datei"] [data-k="bib-name"]')).to_have_value(dateinamen[1])
    await expect(p.locator('[data-k="bib-datei"] [data-k="bib-herunterladen"]')).to_be_visible()
    await expect(p.locator('[data-k="bib-datei"] [data-k="bib-vorschau"]')).to_have_count(0)
    await expect(p.locator('[data-k="bib-datei"]')).not_to_contain_text('081 Quellenbeleg')
    await p.keyboard.press('Escape')
    # Ab 1.0.0 ist die Startseite die Übersicht (bis 0.29 Heute), eigene Wurzel unter /admin/.
    for weg in ('', 'hilfe', 'bibliothek', 'bibliothek', 'bibliothek'):
        await p.goto(basis + '/admin/' + weg)
        await expect(p.locator('[data-k="nav-suche"]')).to_be_visible()
    await p.keyboard.press('Control+k')
    suchfeld = p.locator('[data-k="palette"]')
    await expect(suchfeld).to_be_focused()
    await expect(p.locator('.pb-palette-eingabe kbd')).to_have_text('Strg + K')
    await expect(p.locator('[data-suchgruppe]')).to_have_count(3)
    bereiche = p.locator('[data-suchgruppe="bereiche"] [role="option"]')
    await expect(bereiche).to_have_count(3)
    assert 'Bibliothek' in await bereiche.nth(0).inner_text()
    assert 'Hilfe' in await bereiche.nth(1).inner_text()
    assert 'Übersicht' in await bereiche.nth(2).inner_text()
    ziele = await bereiche.evaluate_all('l=>l.map(n=>n.dataset.suchziel)')
    assert len(set(ziele)) == 3
    dateien = p.locator('[data-suchgruppe="dateien"] [role="option"]')
    await expect(dateien).to_have_count(3)
    assert await dateien.all_text_contents() == [dateinamen[3], dateinamen[2], dateinamen[1]]
    await expect(p.locator('[data-suchgruppe="texte"] [role="option"]')).to_have_count(3)
    await p.evaluate('window.__081Fenster=document.querySelector(".pb-palette");window.__081Feld=document.querySelector("[data-k=palette]");P.planen()')
    await p.evaluate('()=>new Promise(r=>requestAnimationFrame(()=>requestAnimationFrame(r)))')
    assert await p.evaluate('__081Fenster.isConnected&&__081Feld.isConnected&&document.activeElement===__081Feld')
    assert await p.locator('.pb-palette').evaluate('n=>n.getAnimations().length') == 0
    await p.keyboard.press('Escape')
    await expect(p.locator('[data-k="nav-suche"]')).to_be_focused()

    # Eine echte verzögerte Antwort (die Dateiliste, die die Palette beim Öffnen neu holt; ab Etappe 7
    # gibt es keine Suchanfrage an den Kern mehr) darf ein bereits gedrücktes Ergebnis nicht ersetzen.
    print('0.8.1: Erstklick während einer Suchantwort prüfen', flush=True)
    angekommen, freigeben = asyncio.Event(), asyncio.Event()

    async def verzoegern(route):
        if route.request.post_data_json.get('name') != 'bibliothek_liste':
            await route.continue_()
            return
        antwort = await route.fetch()
        angekommen.set()
        await freigeben.wait()
        await route.fulfill(response=antwort)

    await p.route('**/api/befehl', verzoegern)
    try:
        await p.keyboard.press('Control+k')
        await suchfeld.fill('081')
        await asyncio.wait_for(angekommen.wait(), timeout=15)
        ziel = p.locator('[data-suchgruppe="texte"] [role="option"]').first
        ziel_id = await ziel.get_attribute('data-suchziel')
        await ziel.evaluate('n=>window.__081Ziel=n')
        r = await ziel.bounding_box()
        await p.mouse.move(r['x'] + r['width'] / 2, r['y'] + r['height'] / 2)
        await p.mouse.down()
        freigeben.set()
        await p.wait_for_timeout(200)
        assert await p.evaluate('__081Ziel.isConnected')
        await p.mouse.up()
        await expect(p).to_have_url(basis + '/admin/schreibwerkstatt/texte/' + ziel_id)
    finally:
        freigeben.set()
        await p.unroute('**/api/befehl', verzoegern)
    # Ab 1.0.0 ohne Benachrichtigungen: keine Glocke.
    await expect(p.locator('[data-k="pb-glocke"]')).to_have_count(0)
    b.ohne_fehler('Oberfläche 0.8.1')
    print('0.8.1: Navigation, gemeinsame Listen, Zitat und Verlauf, drei Suchgruppen und stabiler Erstklick bestanden.', flush=True)
