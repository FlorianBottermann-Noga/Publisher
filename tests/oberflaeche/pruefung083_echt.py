"""Prüfung 0.8.3, Paket Oberfläche, gegen den echten Server (Teil von kern.py, Pflicht-CI):
  - Text einer Seite (ab Etappe 2c; bis dahin der Seiteneditor): Ein gescheiterter Speicherversuch
    (Netz) verliert nichts, der neue Versuch speichert die Eingabe beim Server (OB-1)
  - Fokus übersteht einen Neuaufbau (Schalter ohne Kennung) und Tastaturbedienung mit
    Hintergrundaktualisierungen (OB-3/TB-3); nach dem Schließen eines Fensters steht er wieder
    auf dem Auslöser
  - Projektbereiche: Funktionsleiste mit der Bereichswahl im Titel (OB-15)
  - Hintergrundabgleich der Seitenleiste mit texte_zuletzt (SK-7)
Ab 1.0.0 entfallen die Prüfung ohne KI-Skripte (OB-9, es gibt keine KI mehr) und das Vollbild der Quellen
(OB-15, Quellen am Text entfallen). Die Attrappenprüfung derselben Punkte (und der übrigen) steht in
pruefung083.py.
"""
import json

from ablauf_bereiche.gemeinsam import versionen_oeffnen
from playwright.async_api import expect


async def pruefen(b, basis):
    p = b.p

    async def befehl(name, argumente=None):
        r = await b.befehl(name, argumente or {})
        assert "ok" in r, (name, r)
        return r["ok"]

    async def neu_zeichnen():
        await p.evaluate("() => new Promise(r => { P.planen(); requestAnimationFrame(() => requestAnimationFrame(r)); })")

    # ---------------------------------------------------------------- OB-1
    await p.goto(basis + "/admin/")
    await expect(p.locator(".pb-seitentitel").first).to_be_visible()
    w = await befehl("website_lesen")
    sid = w["seiten"][0]["id"]
    vorher = await befehl("text_lesen", {"id": sid})
    await p.goto(basis + "/admin/schreibwerkstatt/texte/%s" % sid)
    await expect(p.locator(".ta-blatt")).to_be_visible()
    feld = p.locator("[data-blatt] [contenteditable]").nth(1)
    einmal = {"offen": True}

    async def netz_weg(route):
        if einmal["offen"] and '"text_speichern"' in (route.request.post_data or ""):
            einmal["offen"] = False
            await route.abort()
        else:
            await route.continue_()
    await p.route("**/api/befehl", netz_weg)
    await feld.click()
    await p.keyboard.press("End")
    await p.keyboard.type(" Bleibt 083.")
    stand = p.locator(".ta-speicher-aktionen")
    await expect(stand).to_have_attribute("data-zustand", "fehler", timeout=8000)
    await expect(feld).to_contain_text("Bleibt 083.")
    assert await p.evaluate("() => { const e = new Event('beforeunload', { cancelable: true }); window.dispatchEvent(e); return e.defaultPrevented; }"), "kein Schutz beim Verlassen"
    await expect(stand).to_have_attribute("data-zustand", "gespeichert", timeout=15000)
    await p.unroute("**/api/befehl", netz_weg)
    assert not einmal["offen"], "Speicherversuch nicht abgefangen"
    await p.wait_for_function("() => !P.hatUngespeichertes()")
    t = await befehl("text_lesen", {"id": sid})
    assert "Bleibt 083." in json.dumps(t["bloecke"], ensure_ascii=False), "Server hat die Eingabe nach dem neuen Versuch nicht"
    # Zurück auf die früheren Bausteine (erst den Editor verlassen), damit die späteren Schritte die Seite
    # wie bisher sehen.
    await p.goto(basis + "/admin/")
    await befehl("text_speichern", {"id": sid, "revision": t["revision"], "bloecke": vorher["bloecke"]})
    # Der abgebrochene Versuch erscheint im Browser als Netzfehler; das ist hier gewollt.
    b.fehler = [f for f in b.fehler if "ERR_FAILED" not in f and "Failed to fetch" not in f]
    b.ohne_fehler("Text einer Seite nach Netzfehler")

    # ---------------------------------------------------------------- OB-3 / TB-3
    # Ab 1.0.0 ohne Einstellungen › Datenschutz, ab Etappe 4a ohne Website › Kontaktformular: ein Schalter
    # unter Website › Aussehen (ab Etappe 4b; bis dahin Gestaltung › Kopf und Fuß).
    await p.goto(basis + "/admin/website/aussehen/fuss")
    schalter = p.locator("button.pb-schalter:not([disabled])").first
    await expect(schalter).to_be_visible()
    await schalter.focus()
    name = await schalter.get_attribute("aria-label")
    await neu_zeichnen()
    assert await p.evaluate("(n) => document.activeElement && document.activeElement.classList.contains('pb-schalter') && document.activeElement.getAttribute('aria-label') === n", name), \
        "Fokus des Schalters nach Neuaufbau verloren"

    async def folge(hintergrund):
        await p.goto(basis + "/admin/website/aussehen/fuss")
        await expect(schalter).to_be_visible()
        # Ohne Fokus beginnen (blur). Bis 0.23.1 setzte das Rollen der Leiste (scrollIntoView) Chromiums
        # sequentiellen Tab-Startpunkt in den Baum; main fokussierte deshalb vorher die Marke. Ab 0.24.0
        # rollt rahmen.js nur die Liste (eintragZeigen), und der Test prüft unten, dass die Folge ohne
        # diese Hilfe beim ersten Element der Seite beginnt.
        await p.evaluate("() => document.activeElement && document.activeElement.blur()")
        if hintergrund:
            await p.evaluate("() => { window.__hg = setInterval(() => P.planen(), 40); }")
        aus = []
        for _ in range(10):
            await p.keyboard.press("Tab")
            await p.wait_for_timeout(90)
            aus.append(await p.evaluate("() => { const a = document.activeElement; return !a || a === document.body ? 'BODY' : a.tagName + '|' + (a.getAttribute('data-k') || a.getAttribute('aria-label') || a.textContent || '').trim().slice(0, 30); }"))
        if hintergrund:
            await p.evaluate("() => clearInterval(window.__hg)")
        return aus
    ruhig, unruhig = await folge(False), await folge(True)
    assert ruhig == unruhig, ("Tab-Folge mit Hintergrundaktualisierung", ruhig, unruhig)
    # Beide Folgen beginnen beim ersten Element der Seite. Früher setzte das Rollen der Leiste zum
    # aktiven Eintrag (scrollIntoView) den Startpunkt der Tab-Folge in den Baum der Einstellungen; ob
    # das erste Tab Kopf und Baum übersprang, hing davon ab, ob vor dem Tastendruck noch einmal neu
    # gezeichnet wurde (rahmen.js, eintragZeigen). Das traf beide Folgen gleichermaßen.
    erstes = await p.evaluate("""() => { const e = [...document.querySelectorAll('a[href], button:not([disabled]), input:not([disabled]), select, textarea, [tabindex]')]
        .find(x => x.tabIndex >= 0 && x.getClientRects().length && getComputedStyle(x).visibility !== 'hidden');
        return e ? e.tagName + '|' + (e.getAttribute('data-k') || e.getAttribute('aria-label') || e.textContent || '').trim().slice(0, 30) : 'BODY'; }""")
    assert ruhig[0] == erstes, ("Tab-Folge beginnt nicht beim ersten Element", erstes, ruhig)

    # Fenster: Esc gibt den Fokus an den Auslöser zurück (Text › Versionen und Verlauf › Ansehen; ab Etappe 2d
    # führt das Schließen einer Version zurück in das Fenster „Versionen und Verlauf“, Esc dort zu „Mehr“ in der Werkzeugleiste).
    t = await befehl("text_anlegen", {"titel": "Prüfung 083 Versionen"})
    tid = t["id"]
    for i in range(2):
        r = await befehl("text_lesen", {"id": tid})
        await befehl("text_speichern", {"id": tid, "revision": r["revision"], "titel": r["titel"],
                                        "bloecke": [{"art": "absatz", "text": "Fassung %d für die Prüfung." % (i + 1)}]})
    await p.goto(basis + "/admin/schreibwerkstatt/texte/%s" % tid)
    await versionen_oeffnen(p)
    knopf = p.locator('[data-k^="text-version-ansehen-"]').first
    await expect(knopf).to_be_visible()
    k = await knopf.get_attribute("data-k")
    await knopf.focus()
    await p.keyboard.press("Enter")
    # Erst das Fenster der Version, nicht mehr „Versionen und Verlauf“: Ging Esc noch an dieses (es steht bis
    # zum nächsten Zeichnen), schloss es beide, und der Fokus stand richtig auf „Mehr“.
    await expect(p.locator(".pb-modal .text-version-lese")).to_have_count(1)
    await expect(p.locator(".pb-modal")).to_have_count(1)
    await p.wait_for_function("() => document.activeElement && document.activeElement.closest('.pb-modal')")
    await p.keyboard.press("Escape")
    await expect(p.locator(".text-version-lese")).to_have_count(0)
    try:
        await p.wait_for_function("k => document.activeElement && document.activeElement.getAttribute('data-k') === k", arg=k)
    except Exception:
        # Wohin ging der Fokus?
        lage = await p.evaluate("""k => { const a = document.activeElement;
          return { fokus: a ? a.tagName + ' ' + (a.getAttribute('data-k') || a.className || '') : null,
                   knopf: !!document.querySelector('[data-k="' + k + '"]'), fenster: document.querySelectorAll('.pb-modal').length,
                   inhalt: (document.querySelector('.pb-modal-inhalt') || {}).textContent?.slice(0, 120) }; }""", k)
        raise AssertionError(("Fokus nicht zurück auf „Ansehen“", k, lage))
    await p.keyboard.press("Escape")
    await expect(p.locator(".pb-modal")).to_have_count(0)
    await p.wait_for_function("() => document.activeElement && document.activeElement.getAttribute('data-k') === 'text-band-mehr'")
    b.ohne_fehler("Fokus")

    # ---------------------------------------------------------------- OB-15
    # Ab Etappe 2d führt der alte Weg eines Teils in den Editor (ein Text, eine Seite).
    await p.goto(basis + "/admin/schreibwerkstatt/texte/%s/versionen" % tid)
    # Ab 1.0.0 ohne Seitenkopf, mit der rechten Seitenleiste.
    await expect(p.locator("aside.pb-rleiste")).to_have_count(1)
    await expect(p.locator(".ta-seite .pb-seitenkopf")).to_have_count(0)
    assert p.url.endswith("/admin/schreibwerkstatt/texte/%s" % tid), p.url
    await expect(p.locator('[data-k="text-bereiche"]')).to_have_count(0)
    b.ohne_fehler("Projektbereiche")

    # ---------------------------------------------------------------- SK-7
    await p.goto(basis + "/admin/schreibwerkstatt/texte")
    await expect(p.locator('[data-k^="tx-mehr-"]').first).to_be_visible()
    await p.wait_for_function("() => { const e = (P.zustand.daten || {}).texte; return e && e.status === 'ok'; }")
    await p.evaluate("""() => { const orig = Verbindung.befehl; window.__befehle = [];
        Verbindung.befehl = function (n) { window.__befehle.push(n); return orig.apply(this, arguments); }; }""")
    await p.evaluate("() => window.dispatchEvent(new Event('focus'))")
    await p.wait_for_function("() => window.__befehle.indexOf('texte_zuletzt') >= 0")
    await p.wait_for_timeout(800)
    befehle = await p.evaluate("() => window.__befehle.slice()")
    assert "texte_liste" not in befehle, ("Abgleich ohne Änderung lädt die volle Liste", befehle)
    l = await befehl("texte_zuletzt", {"anzahl": 3, "dazu": [tid]})
    assert any(x["id"] == tid for x in l), l
    await befehl("text_loeschen", {"id": tid})
    b.ohne_fehler("Abgleich der Seitenleiste")
