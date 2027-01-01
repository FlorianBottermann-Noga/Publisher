"""Echte Bedienregressionen: Erstklick, Fußnoten, schmale Werkzeuge und Ordner (ab 1.0.0 ohne Ausgabe
und ohne Ordnerarchiv als ZIP)."""
import asyncio
from ablauf_bereiche.gemeinsam import leiste_messen
from playwright.async_api import expect

async def pruefen(b,basis):
 p=b.p
 async def befehl(n,a=None):
  r=await b.befehl(n,a or {});assert 'ok' in r,(n,r);return r['ok']
 async def neu(blocks,titel='Bedienprobe 0.8'):
  x=await befehl('text_anlegen',{'titel':titel,'bloecke':blocks});await p.goto(basis+'/admin/schreibwerkstatt/texte/'+x['id']);await expect(p.locator('[data-blatt]')).to_be_visible();return x['id']
 async def stand(tid):
  await expect(p.locator('.ta-speicher-aktionen')).to_have_attribute('data-zustand','gespeichert',timeout=20000)
  return await befehl('text_lesen',{'id':tid})
 async def marke(f,nach):
  await f.evaluate('''(el,nach)=>{el.focus();let n=el.querySelector('[data-notiz]'),r=document.createRange();if(nach)r.setStartAfter(n);else r.setStartBefore(n);r.collapse(true);getSelection().removeAllRanges();getSelection().addRange(r);}''',nach)
  await p.evaluate('()=>new Promise(r=>requestAnimationFrame(r))')
 print('0.8: Erstklick prüfen',flush=True)
 await p.set_viewport_size({'width':1440,'height':1000})
 await p.goto(basis+'/admin/schreibwerkstatt/texte');await expect(p.locator('[data-k="tx-neu"]')).to_be_visible()
 await p.wait_for_load_state('networkidle')
 await p.evaluate('''()=>{window.__fokusAktualisierung=e=>{if(e.target.closest('[data-k="tx-neu"]'))P.planen();};document.addEventListener('focusin',__fokusAktualisierung);}''')
 k=p.locator('[data-k="tx-neu"]');await p.evaluate('()=>new Promise(r=>requestAnimationFrame(()=>requestAnimationFrame(r)))');r=await p.evaluate('''()=>{let r=document.querySelector('[data-k="tx-neu"]').getBoundingClientRect();return {x:r.x,y:r.y,width:r.width,height:r.height};}''');await p.mouse.move(r['x']+r['width']/2,r['y']+r['height']/2);await p.mouse.down();await p.wait_for_timeout(100);await p.mouse.up();await expect(p.locator('[data-blatt] .ta-titel')).to_be_visible()
 await p.evaluate('document.removeEventListener("focusin",__fokusAktualisierung)')
 await p.goto(basis+'/admin/schreibwerkstatt/texte');await expect(p.locator('[data-k="tx-suche"]')).to_have_count(0)
 # Ein gehaltenes Tippen mit implizitem Touch-Capture übersteht dieselbe Aktualisierung. Gehalten
 # tippen lässt sich nur über das Chrome-Protokoll (CDP); WebKit kennt es nicht und prüft den Rest.
 if b.k.browser.browser_type.name=='chromium':
  await gehaltenes_tippen(b,basis)
 # Die Zeichenpositionen zählen ausschließlich Manuskripttext; die Fußnotenmarke ist atomar.
 print('0.8: Fußnoten prüfen',flush=True)
 for nach,taste in ((False,'Delete'),(True,'Backspace')):
  tid=await neu([{'id':'p','art':'absatz','text':'😀 Beleg danach','daten':{'formate':{'t':[{'von':8,'bis':8,'art':'fussnote','wert':'Die Note entfernen.'},{'von':3,'bis':8,'art':'fett'}]}}}])
  f=p.locator('[data-blatt] [data-bid="p"] .ta-ed');await expect(f.locator('[data-notiz]')).to_have_count(1);await marke(f,nach);await p.keyboard.press(taste)
  await expect(f.locator('[data-notiz]')).to_have_count(0);await expect(f).to_have_text('😀 Beleg danach');await expect(p.locator('[data-blatt] .ta-fussnoten')).to_have_count(0)
  w=await stand(tid);assert [x['art'] for x in w['bloecke'][0]['daten']['formate']['t']]==['fett']
  await p.keyboard.press('Control+z');await expect(f.locator('[data-notiz]')).to_have_count(1);await stand(tid)
 # Auch eine Auswahl über der Marke entfernt den Fußnoteninhalt; Rückgängig erhält ihn.
 await f.evaluate('''el=>{el.focus();let r=document.createRange();r.selectNodeContents(el);getSelection().removeAllRanges();getSelection().addRange(r);}''');await p.keyboard.press('Backspace');await expect(f.locator('[data-notiz]')).to_have_count(0);await p.keyboard.press('Control+z');await expect(f.locator('[data-notiz]')).to_have_count(1)
 # Globale Suche hat Vorrang, der Linkkurzbefehl bleibt mit Umschalt erreichbar.
 await f.focus();await p.keyboard.press('Control+k');await expect(p.locator('.pb-palette')).to_be_visible();await expect(p.locator('[data-k="text-inline"]')).to_have_count(0);await p.keyboard.press('Escape');await expect(p.locator('.pb-palette')).to_have_count(0)
 # Die Palette gibt den Fokus erst nach dem nächsten Zeichnen zurück; erst danach markieren, sonst nimmt die Rückgabe dem Kurzbefehl den Fokus.
 await p.wait_for_function('()=>document.activeElement&&document.activeElement!==document.body')
 await f.evaluate('''el=>{el.focus();let r=document.createRange();r.selectNodeContents(el);getSelection().removeAllRanges();getSelection().addRange(r);}''');await p.keyboard.press('Control+Shift+k');await expect(p.locator('[data-k="text-inline"]')).to_be_visible();await expect(p.locator('[data-k="text-inline-entfernen"]')).to_have_count(0);await expect(p.locator('[data-k="text-inline"]')).not_to_contain_text('Abbrechen');await p.keyboard.press('Escape');await expect(p.locator('[data-k="text-inline"]')).to_have_count(0)
 print('0.8: Schmale Werkzeuge prüfen',flush=True)
 # „Einfügen“ steht bei jeder Breite in der Werkzeugleiste, wo es eng ist nur als Symbol; die Leiste rollt nie.
 for breite in (1100,768,390,320):
  await p.set_viewport_size({'width':breite,'height':950});await p.evaluate('()=>new Promise(r=>requestAnimationFrame(()=>requestAnimationFrame(r)))');await expect(p.locator('[data-k="text-baustein"]')).to_be_visible();await expect(p.locator('[data-k="text-baustein"]')).to_have_accessible_name('Einfügen')
  await f.evaluate('''el=>{el.focus();let r=document.createRange();r.selectNodeContents(el);getSelection().removeAllRanges();getSelection().addRange(r);}''');await expect(p.locator('.ta-leiste')).to_have_count(1)
  await leiste_messen(p,breite)
  await p.locator('[data-k="text-band-vorlage"]').click();await expect(p.locator('.pb-menue')).to_be_visible();await expect(p.locator('.pb-menue')).to_be_in_viewport(ratio=1);await p.keyboard.press('Escape');await expect(p.locator('.pb-menue')).to_have_count(0)
 await p.set_viewport_size({'width':1440,'height':1000})
 # Ordner verschieben als tatsächliches Drag-and-drop, anschließend eine Datei darin.
 for o in await befehl('bibliothek_ordner',{}):
  if o['name'] in ('080 Recherche','080 Quellen','080 Belege'):await befehl('bibliothek_ordner_loeschen',{'id':o['id']})
 a=await befehl('bibliothek_ordner_anlegen',{'name':'080 Recherche'});c=await befehl('bibliothek_ordner_anlegen',{'name':'080 Quellen'})
 await p.goto(basis+'/admin/bibliothek');await expect(p.locator('[data-ordner="%s"]'%a['id'])).to_be_visible()
 await p.locator('[data-ordner="%s"]'%c['id']).drag_to(p.locator('[data-ordner="%s"]'%a['id']))
 for _ in range(50):
  l=await befehl('bibliothek_ordner',{});node=next(x for x in l if x['id']==c['id'])
  if node.get('eltern')==a['id']:break
  await asyncio.sleep(.1)
 assert node.get('eltern')==a['id'],node
 await p.locator('[data-ordner="%s"] .bib-ordner-link'%a['id']).click();await expect(p.locator('[data-ordner="%s"]'%c['id'])).to_be_visible()
 await p.locator('[data-k="ord-menue-%s"]'%c['id']).click();await p.get_by_role('menuitem',name='Ordnereinstellungen …',exact=True).click();await p.locator('[data-k="ord-name"]').fill('080 Belege');await p.locator('[data-k="ord-farbe"]').fill('#ad7134');await p.locator('[data-k="ord-uebernehmen"]').click();await expect(p.locator('[data-k="ord-fenster"]')).to_have_count(0);await expect(p.locator('[data-ordner="%s"]'%c['id'])).to_contain_text('080 Belege')
 await p.locator('[data-ordner="%s"] .bib-ordner-link'%c['id']).click()
 original=('Ein vollstaendiger Quellenbeleg. '+tid).encode()
 async with p.expect_file_chooser() as auswahl:
  await p.locator('[data-k="bib-hinzu"]').click()
 await (await auswahl.value).set_files({'name':'080 Beleg.txt','mimeType':'text/plain','buffer':original})
 await expect(p.get_by_role('button',name='080 Beleg.txt',exact=True)).to_be_visible()
 await p.get_by_role('row').filter(has=p.get_by_role('button',name='080 Beleg.txt',exact=True)).locator('[data-spalte="erstellt"]').click();await expect(p.locator('[data-k="bib-datei"] [data-k="bib-name"]')).to_have_value('080 Beleg.txt');await expect(p.locator('[data-k="bib-datei"] .bib-datei-liste')).to_be_visible();await expect(p.locator('[data-k="bib-datei"] [data-k="bib-herunterladen"]')).to_be_visible();await p.keyboard.press('Escape')
 await p.keyboard.press('Control+k');await p.locator('[data-k="palette"]').fill('080 Beleg');await expect(p.locator('.pb-palette-liste')).to_contain_text('080 Beleg.txt');await p.keyboard.press('Escape')
 await p.goto(basis+'/admin/bibliothek');await expect(p.locator('[data-k="bib-suche"]')).to_have_count(0);await expect(p.locator('[data-k="nav-bibliothek"] .pb-zaehler')).to_have_count(0)
 await p.locator('[data-k="bib-ordner-neu-knopf"]').click();await expect(p.get_by_role('dialog',name='Neuer Ordner',exact=True)).to_be_visible();await expect(p.locator('[data-k="bib-ordnername"]')).to_be_focused();await p.keyboard.press('Escape');await expect(p.get_by_role('dialog')).to_have_count(0)
 # Gleichnamige Ordner behalten getrennte Kennungen.
 await p.wait_for_load_state('networkidle')
 fremd='ffffffff-ffff-4fff-8fff-ffffffffffff'
 await p.evaluate("""([id,fremd])=>{let e=P.zustand.daten['bib-ordner'],o=e.wert.find(x=>x.id===id);e.wert.push(Object.assign({},o,{id:fremd}));P.planen();}""",[a['id'],fremd])
 await expect(p.locator('[data-ordner="%s"]'%a['id'])).to_have_count(1)
 await expect(p.locator('[data-ordner="%s"]'%fremd)).to_have_count(1)
 await p.evaluate("B.neuLaden('bib-ordner');P.planen()")
 await expect(p.locator('[data-ordner="%s"]'%fremd)).to_have_count(0)
 b.ohne_fehler('Editor/Bibliothek 0.8')
 print('Editor/Bibliothek 0.8: Erstklick, Fußnoten, mobile Werkzeuge und echte Ordnerhierarchie bestanden.',flush=True)

async def gehaltenes_tippen(b,basis):
 mobil=await b.k.browser.new_context(storage_state=await b.k.storage_state(),viewport={"width":390,"height":844},is_mobile=True,has_touch=True,locale="de-DE")
 try:
  mp=await mobil.new_page();await mp.goto(basis+'/admin/schreibwerkstatt/texte');await mp.wait_for_load_state('networkidle')
  # Ab Etappe 1 zählt der Knopf „Veröffentlichen“ nach dem Seitenwechsel neu und zeichnet danach: erst sichtbar abwarten.
  await expect(mp.locator('[data-k="tx-neu"]')).to_be_visible();await mp.wait_for_timeout(800);await expect(mp.locator('[data-k="tx-neu"]')).to_be_visible()
  r=await mp.locator('[data-k="tx-neu"]').bounding_box();cdp=await mobil.new_cdp_session(mp)
  await cdp.send('Input.dispatchTouchEvent',{'type':'touchStart','touchPoints':[{'x':r['x']+r['width']/2,'y':r['y']+r['height']/2}]})
  await mp.evaluate('P.planen()');await mp.wait_for_timeout(100);await cdp.send('Input.dispatchTouchEvent',{'type':'touchEnd','touchPoints':[]});await expect(mp.locator('[data-blatt] .ta-titel')).to_be_visible()
 finally:await mobil.close()
