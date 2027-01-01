"""Abnahme 0.8.2: kompakte Leisten, Kategorien, Projektbereiche und Ordnernavigation (ab 1.0.0 ohne
Quellen am Text und ohne KI-Kennzeichnung; Kategorien unter /admin/schreibwerkstatt/einordnung, weil der Kern
die alten Wege /admin/taxonomie[/tags] nicht mehr umleitet; ab Etappe 7 ohne Schlagworte und Farben)."""
import asyncio
import re
import uuid
from ablauf_bereiche.gemeinsam import angaben_oeffnen, versionen_oeffnen
from playwright.async_api import expect


async def pruefen(b, basis):
    p = b.p
    kennung = uuid.uuid4().hex[:6]

    async def befehl(name, argumente=None):
        r = await b.befehl(name, argumente or {})
        assert 'ok' in r, (name, r)
        return r['ok']

    async def stand(tid):
        await p.evaluate('()=>new Promise(r=>requestAnimationFrame(()=>requestAnimationFrame(r)))')
        await expect(p.locator('.ta-speicher-aktionen')).to_have_attribute('data-zustand', 'gespeichert', timeout=20000)
        return await befehl('text_lesen', {'id': tid})

    async def anlegen(name, taste=True):
        feld = p.locator('[data-k="tax-neu-kategorie"]')
        await feld.fill(name)
        if taste:
            await feld.press('Enter')
        else:
            await p.locator('[data-k="tax-hinzu-kategorie"]').click()
        await expect(p.locator('.kat-zeile .kat-name').filter(has_text=name)).to_have_count(1)
        await expect(feld).to_have_value('')
        await expect(feld).to_be_focused()
        tax = await befehl('taxonomie_liste')
        return next(x for x in tax['kategorien'] if x['name'] == name)

    print('0.8.2: Schnellanlage, Doppelanfragen und Zähler prüfen', flush=True)
    await p.set_viewport_size({'width': 1440, 'height': 1000})
    await p.goto(basis + '/admin/schreibwerkstatt/texte')
    await expect(p.locator('[data-k="tx-neu"]')).to_be_visible()
    await p.goto(basis + '/admin/schreibwerkstatt/einordnung')
    await expect(p.locator('[data-k="tax-neu-kategorie"]')).to_be_visible()
    # Keine eigene Seite: Die frühere Adresse öffnet das Fenster „Kategorien verwalten“ über Alle Texte.
    await expect(p.locator('.pb-modal [data-k="tax-kategorien"]')).to_have_count(1)
    await expect(p).to_have_url(basis + '/admin/schreibwerkstatt/texte')
    await expect(p.locator('[data-k="tax-hinzu-kategorie"]')).to_be_disabled()
    z = await anlegen('082 Z Beispiel ' + kennung)
    a = await anlegen('082 A Beispiel ' + kennung, False)
    assert await p.locator('[data-begriff="%s"] .kat-name' % a['id']).evaluate('n=>n.scrollWidth<=n.clientWidth+1'), 'Kurze Namen dürfen nicht unnötig gekürzt werden'
    namen = await p.locator('.kat-zeile .kat-name').all_text_contents()
    assert namen.index(a['name']) < namen.index(z['name']), namen
    feld = p.locator('[data-k="tax-neu-kategorie"]')
    await feld.fill(a['name'].upper())
    erwartete_ablehnung = (r'/api/befehl$', 422)
    b.erlaubt.append(erwartete_ablehnung)
    try:
        await feld.press('Enter')
        await expect(p.locator('#tax-meldung')).to_contain_text('gibt es schon')
    finally:
        b.erlaubt.remove(erwartete_ablehnung)
    await expect(feld).to_have_value(a['name'].upper())
    await expect(p.locator('[data-begriff="%s"]' % a['id'])).to_have_count(1)
    # Ein versehentlicher zweiter Submit während einer laufenden Speicherung bleibt folgenlos.
    doppelt = '082 Einzelner Eintrag ' + kennung
    await feld.fill(doppelt)
    anfragen = []

    def merken(r):
        if r.method == 'POST' and r.url.endswith('/api/befehl'):
            v = r.post_data_json
            if v and v.get('name') == 'kategorie_anlegen':
                anfragen.append(v)

    p.on('request', merken)
    await feld.evaluate('el=>{el.form.requestSubmit();el.form.requestSubmit()}')
    await expect(p.locator('.kat-zeile .kat-name').filter(has_text=doppelt)).to_have_count(1)
    p.remove_listener('request', merken)
    assert len(anfragen) == 1, anfragen
    # Ab Etappe 7 hat eine Kategorie keine eigene Farbe mehr: Das Menü bietet keine an.
    await p.locator('[data-k="tax-mehr-%s"]' % a['id']).click()
    await expect(p.get_by_role('menuitem', name='Umbenennen', exact=True)).to_be_visible()
    await expect(p.get_by_role('menuitem', name='Farbe wählen', exact=True)).to_have_count(0)
    await p.keyboard.press('Escape')

    lang = '082 Sehr langer Beispielprojekttitel zur Prüfung der einheitlichen Oberfläche ' + kennung
    text = await befehl('text_anlegen', {'titel': lang, 'kategorien': [a['id']], 'bloecke': [{'id': 'p', 'art': 'absatz', 'text': 'Beispielanfang'}]})
    ohne = await befehl('text_anlegen', {'titel': '082 Ohne Kategorie ' + kennung})
    await p.goto(basis + '/admin/schreibwerkstatt/einordnung')
    await expect(p.locator('[data-begriff="%s"] .kat-anzahl' % a['id'])).to_have_text('1 Text')
    await p.goto(basis + '/admin/schreibwerkstatt/texte')
    await expect(p.locator('[data-k="tx-zeile-%s"]' % text['id'])).to_be_visible(timeout=20000)
    await expect(p.locator('[data-k="tx-zeile-%s"] [data-spalte="kategorie"]' % ohne['id'])).to_have_text('Ohne Kategorie')
    label = p.locator('[data-k="tx-zeile-%s"] .pb-begriffslabel' % text['id'])
    await expect(label).to_have_text(a['name'])
    await expect(p.locator('.tx-seite > .pb-werkzeuge')).to_have_count(0)
    await expect(p.locator('.tx-seite .pb-funktionsleiste [data-k="tx-neu"]')).to_be_visible()
    # Über den Locator, nicht über evaluate: evaluate holt erst das Element und liest dann in einer
    # zweiten Anfrage. Zeichnet die Seite dazwischen neu (Daten kommen an), ist das alte h1 abgehängt,
    # und getComputedStyle liefert eine leere Größe. Der Titel im Kopf hat ab Gestaltung 2 immer 18 px
    # (--pub-text-kopf, bis 0.30 14 px und damit kleiner als die Abschnitte).
    await expect(p.locator('.tx-seite .pb-seitentitel')).to_have_css('font-size', '18px')

    print('0.8.2: Projektwechsel ohne Datenverlust und neue Einstellungen prüfen', flush=True)
    await p.locator('[data-k="tx-zeile-%s"] .tx-titel-link' % text['id']).click()
    # Ab Etappe 2d nennt der Kopf den Titel des Texts (bis dahin die Bereichswahl der Teile).
    await expect(p.locator('.ta-seite .pb-seitentitel')).to_have_text(lang)
    await expect(p.locator('[data-k="text-bereiche"]')).to_have_count(0)
    f = p.locator('[data-blatt] [data-bid="p"] .ta-ed').first
    await f.evaluate('el=>{el.focus();let r=document.createRange();r.selectNodeContents(el);r.collapse(false);getSelection().removeAllRanges();getSelection().addRange(r)}')
    await p.keyboard.insert_text(' bleibt beim Ansichtswechsel erhalten')
    # Bis 0.29 über die Quellen des Texts (entfallen ab 1.0.0), bis Etappe 2d über den Teil Versionen,
    # jetzt über das Fenster „Versionen und Verlauf“ (ab 1.0.0 unter „Mehr“).
    await versionen_oeffnen(p)
    await p.keyboard.press('Escape')
    await expect(p.locator('[data-k="text-versionen"]')).to_have_count(0)
    await expect(f).to_have_text('Beispielanfang bleibt beim Ansichtswechsel erhalten')
    w = await stand(text['id'])
    assert w['bloecke'][0]['text'].endswith('erhalten')
    # Ab Etappe 2d stehen Ort, Einordnung, Passwort und Angaben im Seitenfeld „Angaben“ (bis dahin
    # eigene Teile mit Ankerliste), ab 1.0.0 als Karten, die anfangs zu sind.
    feld = await angaben_oeffnen(p)
    # Nur Karten, die für diesen Text gelten: Titelbild und Passwort gehören zur Website, und dieser Text
    # steht nur in der Schreibwerkstatt.
    karten = await feld.locator('.ta-ang-teil').evaluate_all('l=>l.map(n=>n.dataset.k)')
    assert karten == ['text-ang-ort', 'text-ang-kurz', 'text-ang-einordnung', 'text-angaben', 'text-ang-gliederung'], karten
    await feld.locator('[data-k="text-angabe-neu"]').click()
    await p.locator('[data-k="text-angabe-bezeichnung-0"]').fill('Beispielort')
    await p.locator('[data-k="text-angabe-wert-0"]').fill('Beispielstadt')
    w = await stand(text['id'])
    assert w['angaben'] == [{'bezeichnung': 'Beispielort', 'wert': 'Beispielstadt'}]

    print('0.8.2: Globale Ordnernavigation und gemeinsame Bibliotheksleisten prüfen', flush=True)
    eltern = await befehl('bibliothek_ordner_anlegen', {'name': '082 Elternordner ' + kennung})
    kind = await befehl('bibliothek_ordner_anlegen', {'name': '082 Unterordner ' + kennung})
    await befehl('bibliothek_ordner_verschieben', {'id': kind['id'], 'eltern': eltern['id']})
    await p.goto(basis + '/admin/bibliothek/ordner/' + kind['id'])
    # Ab 1.0.0 nennen die Brotkrumen nur, was über dem Ordner steht; der Ordner selbst ist der Titel.
    await expect(p.locator('.pb-krumen li[data-nr] > .pb-krume')).to_have_text(['Bibliothek', eltern['name']])
    await expect(p.locator('.bib-pfad')).to_have_count(0)
    await expect(p.locator('.pb-funktionsleiste .pb-seitentitel')).to_have_text(kind['name'] + ' (0)')
    await p.locator('.pb-krumen a').filter(has_text=eltern['name']).click()
    await expect(p.locator('.pb-funktionsleiste .pb-seitentitel')).to_have_text(eltern['name'] + ' (0)')
    await p.locator('[data-ordner="%s"]' % kind['id']).drag_to(p.locator('.pb-krumen a').filter(has_text=re.compile('^Bibliothek$')))
    for _ in range(30):
        ordner = await befehl('bibliothek_ordner')
        if next(x for x in ordner if x['id'] == kind['id'])['eltern'] is None:
            break
        await asyncio.sleep(.1)
    else:
        raise AssertionError('Ordner ließ sich nicht über den globalen Pfad nach oben verschieben')
    # Die früheren Unterseiten „Zuletzt hinzugefügt“ und „Markiert“ zeigen ab Etappe 7 die eine Seite.
    for weg in ('zuletzt', 'markiert'):
        await p.goto(basis + '/admin/bibliothek/' + weg)
        await expect(p.locator('.pb-funktionsleiste .pb-seitentitel')).to_have_text(re.compile(r'^Bibliothek \(\d+\)$'))
        await expect(p.locator('.bib-pfad')).to_have_count(0)

    print('0.8.2: Responsive Klickflächen und einzeilige Zeitangaben prüfen', flush=True)
    for breite in (1440, 1024, 768, 390, 320):
        await p.set_viewport_size({'width': breite, 'height': 1000})
        for weg in ('schreibwerkstatt/texte', 'schreibwerkstatt/einordnung', 'bibliothek', 'schreibwerkstatt/papierkorb', 'schreibwerkstatt/texte/' + text['id']):
            await p.goto(basis + '/admin/' + weg)
            # Der Editor hat ab 1.0.0 keinen Seitenkopf; seine Werkzeuge stehen in der rechten Seitenleiste
            # (auf dem Handy in der Statusleiste).
            await expect(p.locator('.pb-seitenkopf, .pb-rleiste-kopf, .pb-rleiste-status').first).to_be_visible()
            await p.evaluate('()=>new Promise(r=>requestAnimationFrame(()=>requestAnimationFrame(r)))')
            grenzen = await p.locator('.pb-seitenkopf button:visible,.pb-werkzeuge button:visible,.pb-werkzeuge select:visible,.pb-rleiste button:visible,.pb-rleiste-status button:visible').evaluate_all('l=>l.map(n=>{let r=n.getBoundingClientRect();return {k:n.dataset.k,l:r.left,r:r.right,o:r.top,u:r.bottom}})')
            assert all(x['l'] >= -1 and x['r'] <= breite + 1 for x in grenzen), (breite, weg, grenzen)
            for i, x in enumerate(grenzen):
                for y in grenzen[i + 1:]:
                    assert min(x['r'], y['r']) - max(x['l'], y['l']) <= 1 or min(x['u'], y['u']) - max(x['o'], y['o']) <= 1, ('Überlappende Bedienelemente', breite, weg, x, y)
            if weg == 'schreibwerkstatt/texte':
                await expect(p.locator('[data-k="tx-mehr-%s"]' % text['id'])).to_be_visible(timeout=20000)
                # In einem Aufruf gemessen: Alle Texte zeichnet neu, wenn weitere Daten ankommen; ein zuvor
                # geholtes Element wäre dann abgehängt (0 Rechtecke).
                await p.wait_for_function('''id => { const n = document.querySelector('[data-k="tx-zeile-' + id + '"] .tx-datum'), m = document.querySelector('[data-k="tx-mehr-' + id + '"]');
                  if (!n || !m) return false; const r = document.createRange(); r.selectNodeContents(n);
                  const a = m.getBoundingClientRect(), z = m.closest("tr").getBoundingClientRect();
                  return r.getClientRects().length === 1 && a.left >= z.left && a.right <= z.right + .5; }''', arg=text['id'], timeout=10000)
    await p.set_viewport_size({'width': 1440, 'height': 1000})
    b.ohne_fehler('Release 0.8.2')
    print('0.8.2 vollständig bestanden', flush=True)
