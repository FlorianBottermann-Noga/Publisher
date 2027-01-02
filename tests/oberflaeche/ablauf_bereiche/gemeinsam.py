"""Gemeinsame Teile des Ablauftests mit der Attrappe: Vorschau-Server mit der CSP des Servers,
Chromium, Fotos und Hilfen, die mehrere Bereiche benutzen (Zustand der Attrappe, Baum der
Seitenleiste, Einstellungen, Texte, Messungen).
"""
import asyncio, functools, http.server, json, os, re, shutil, struct, subprocess, sys, threading, zlib
from playwright.async_api import expect


WURZEL = os.path.abspath(os.path.join(os.path.dirname(__file__), "..", "..", ".."))


DIST = os.path.join(WURZEL, "dist-vorschau")
# Der Ordner für Bildschirmfotos steht erst beim Start fest (ablauf.py --fotos); angelegt wird er
# dann, nicht schon beim Import (sonst entstünde etwa ein Ordner namens „--fotos“).
_FOTOS = [os.path.join(WURZEL, "tests", "bildschirmfotos-oberflaeche")]


def fotos_setzen(ordner):
    os.makedirs(ordner, exist_ok=True)
    _FOTOS[0] = ordner


def fotopfad(name):
    return os.path.join(_FOTOS[0], name)


async def element_foto(loc, name):
    """Bildschirmfoto eines Elements nach fotopfad(name). Zeichnet die Oberfläche das Element neu,
    während Playwright auf seine Ruhe wartet, ist der alte Knoten fort („not attached“); dann gilt der
    neue. Das Foto dokumentiert nur, es prüft nichts."""
    for versuch in range(3):
        try:
            return await loc.screenshot(path=fotopfad(name))
        except Exception as f:
            if "not attached" not in str(f) or versuch == 2:
                raise


# Wie Herkunft::csp_oberflaeche; die Vorschau der Attrappe hat die eigene Herkunft ('self').
CSP = "default-src 'self'; script-src 'self'; style-src 'self' 'unsafe-inline'; img-src 'self' data: blob:; font-src 'self'; connect-src 'self'; frame-src 'self'; base-uri 'none'; object-src 'none'; require-trusted-types-for 'script'; trusted-types 'none'"


def bauen():
    subprocess.run(["node", os.path.join(WURZEL, "werkzeuge", "oberflaeche-pruefen.mjs")], check=True, cwd=WURZEL)


# Seitenweg des Backends wie in src/oberflaeche.rs (und werkzeuge/oberflaeche-vorschau.mjs):
# /admin/<seite…> liefert admin/index.html.
SEITENWEG = re.compile(r"^/admin/(?!(gemeinsam|app)(/|$))")


DATEI = re.compile(r"\.(html|css|js|mjs|json|svg|png|jpe?g|webp|ico|woff2?|txt)$", re.I)


def server(verzeichnis=None):
    """Liefert `verzeichnis` (sonst dist-vorschau/) aus wie der Server: Seitenwege, CSP, Vorschau."""
    class Handler(http.server.SimpleHTTPRequestHandler):
        # Verbindungen offen halten wie der Kern (HTTP/1.1): Mit HTTP/1.0 öffnet jede Datei eine eigene
        # Verbindung; bei mehreren Browsern gleichzeitig (-j) schlug unter Windows dann ab und zu eine
        # fehl (ERR_CONNECTION_FAILED, ein Skript fehlte). Jede Antwort nennt ihre Länge.
        protocol_version = "HTTP/1.1"

        def log_message(self, *a):
            pass

        def translate_path(self, path):
            roh = path.split("?", 1)[0].split("#", 1)[0]
            # Bilder der Bibliothek gibt es ohne Server nicht, die Vorschau zeigt dafür ein Beispielbild.
            if re.fullmatch(r"/api/medien/[^/]+/vorschau", roh):
                path = "/admin/gemeinsam/bilder/symbol.svg"
            elif SEITENWEG.match(roh) and not DATEI.search(roh.rsplit("/", 1)[-1]):
                path = "/admin/index.html"
            return super().translate_path(path)

        def do_GET(self):
            roh = self.path.split("?", 1)[0]
            if roh == "/_entwurf" or roh.startswith("/_entwurf/"):
                # Wie website::vorschau (der Entwurf), nur ohne Renderer: eine eigene Seite unter der
                # Adresse. Die Attrappe nennt als Herkunft der Vorschau die eigene (werkstatt_stand).
                inhalt = ("<!doctype html><html lang=\"de\"><head><meta charset=\"utf-8\"><title>Vorschau</title></head>"
                          "<body><p data-pfad=\"%s\">Vorschau der Attrappe</p></body></html>" % roh.replace("&", "").replace("<", "").replace('"', "")).encode()
                self.send_response(200)
                self.send_header("Content-Type", "text/html; charset=utf-8")
                self.send_header("Content-Length", str(len(inhalt)))
                self.end_headers()
                self.wfile.write(inhalt)
                return
            return super().do_GET()

        def end_headers(self):
            self.send_header("Content-Security-Policy", CSP)
            self.send_header("Cache-Control", "no-store")
            super().end_headers()
    class Server(http.server.ThreadingHTTPServer):
        daemon_threads = True
        # Mehrere Browser gleichzeitig (-j): Unter Windows weist die Vorgabe (5 wartende
        # Verbindungen) weitere ab, im Browser als ERR_CONNECTION_REFUSED.
        request_queue_size = 128

        def handle_error(self, request, client_address):
            # Bricht der Browser eine Anfrage ab (Seitenwechsel), ist das kein Fehler des Ablaufs;
            # der Stapel würde echte Fehler im Protokoll nur überdecken.
            if isinstance(sys.exc_info()[1], (BrokenPipeError, ConnectionResetError)):
                return
            super().handle_error(request, client_address)
    s = Server(("127.0.0.1", 0), functools.partial(Handler, directory=verzeichnis or DIST))
    threading.Thread(target=s.serve_forever, daemon=True).start()
    return s


def chromium():
    # Zum Nachstellen der CI (dort die Headless Shell von Playwright): ein anderes Chromium vorgeben.
    if os.environ.get("PUBLISHER_ABLAUF_CHROMIUM"):
        return os.environ["PUBLISHER_ABLAUF_CHROMIUM"]
    if not os.path.exists("/opt/pw-browsers"):
        return shutil.which("chromium") or shutil.which("chromium-browser")
    for r, _, fs in os.walk("/opt/pw-browsers"):
        for f in fs:
            if f == "chrome" and "headless" not in r:
                return os.path.join(r, f)
    return None


async def zustand(p):
    return await p.evaluate("JSON.parse(localStorage.getItem('publisher.attrappe'))")


async def krumen_sind(p, *eltern, titel):
    """Wo die Seite steht (ab 1.0.0): Die Brotkrumen nennen genau ihre Eltern, etwa
    krumen_sind(p, "Bibliothek", "Fotos", titel="Probe"), und ihr Seitenkopf (die h1) nennt sie selbst; eine
    Zahl dahinter („Alle Texte (8)“) gehört nicht zum Namen. Ohne Eltern gibt es keine Navigation „Brotkrumen“.
    Wo auch die Kopfzeile den Titel zeigt (Handy, Editor), ist es derselbe. Der Trenner „/“ steht nur im CSS."""
    await expect(p.locator("h1.pb-seitentitel")).to_have_text(re.compile(r"^%s( \([\d.]+\))?$" % re.escape(titel)))
    await expect(p.locator('.pb-krumen nav[data-k="krumen"] li[data-nr] > .pb-krume')).to_have_text(list(eltern))
    await expect(p.locator(".pb-krumen nav")).to_have_count(1 if eltern else 0)
    oben = p.locator(".pb-kopf-titel")
    await expect(oben).to_have_text([titel] * await oben.count())


async def nav_eintraege(p):
    """Die sichtbaren Beschriftungen der Seitenleiste, von oben nach unten (ohne den Fuß mit den
    Einstellungen; zugeklappte Bereiche zeigen ihre Einträge nicht)."""
    await expect(p.locator("nav.pb-nav .pb-baum .pb-nav-eintrag").first).to_be_visible()
    return await p.eval_on_selector_all("nav.pb-nav .pb-baum .pb-nav-eintrag .pb-nav-text > span:first-child", "l => l.map(x => x.textContent.trim())")


async def nav_auf(p, *ids):
    """Klappt Bereiche der Seitenleiste auf (Kennung des Registers, etwa „schreibwerkstatt“); schon
    offene bleiben offen. Ab 0.25.0 ist der Bereich der aktiven Seite offen, die übrigen sind zu,
    solange niemand sie geöffnet hat. Auf dem Handy die Leiste in der offenen Schublade."""
    nav = p.locator("nav.pb-nav:not([hidden])")
    for id_ in ids:
        await expect(nav.locator('[data-k="nav-%s"]' % id_)).to_be_visible()
        if await nav.locator('[data-k="nav-%s"]' % id_).get_attribute("aria-expanded") == "false":
            await nav.locator('[data-k="nav-%s-klappe"]' % id_).click()
        await expect(nav.locator('[data-k="nav-%s"]' % id_)).to_have_attribute("aria-expanded", "true")


async def nav_pfade(p):
    """Die Kennungen aller Orte, die das Navigationsregister in diesem Stand zeigt (Seitenleiste und
    Einstellungen, auch in zugeklappten Bereichen), etwa „website-aussehen“ oder „einst-audit“. So prüfen
    die Schritte die Orte unabhängig vom gemerkten Auf und Zu."""
    await expect(p.locator("nav.pb-nav, .pb-krumen").first).to_be_attached()
    return await p.evaluate("() => P.nav.alle().map(k => k.id)")


# Ab 0.25.0: alle Ortsangaben „A › B“, die das Navigationsregister in der aktuellen Sprache kennt (je Ort
# die Kette der Titel samt Reitern, auch Teilstücke). Für Prüfungen der Hilfe in einem JS-Ausdruck:
# `const pfade = new Set(); ` + REGISTER_PFADE_JS füllt `pfade`.
REGISTER_PFADE_JS = """{ const alle = P.nav.alle(), nach = {}; alle.forEach(k => { nach[k.id] = k; });
  alle.forEach(k => { const p = []; for (let x = k; x; x = x.eltern ? nach[x.eltern] : null) p.unshift(x.titel);
    [p].concat((k.reiter || []).map(r => p.concat([r.titel]))).forEach(q => { for (let i = 0; i < q.length - 1; i++) for (let j = i + 2; j <= q.length; j++) pfade.add(q.slice(i, j).join(' › ')); }); }); }"""


async def nav_leiste(p):
    """Die Bereiche der Seitenleiste mit ihren Einträgen (Kennungen): {bereich: [eintrag, …]}."""
    await expect(p.locator("nav.pb-nav, .pb-krumen").first).to_be_attached()
    return await p.evaluate("() => Object.fromEntries(P.nav.leiste().map(g => [g.id, g.kinder.map(k => k.id)]))")


# Der sichtbare Knopf der globalen Suche (ab 1.0.0 in der Seitenleiste, auf dem Handy im Kopf).
SUCHKNOPF = ':is([data-k="nav-suche"], [data-k="kopf-suche"]):visible'


async def palette_oeffnen(p):
    """Öffnet die Suchpalette mit Strg+K und gibt ihr Feld zurück. Erst wenn der Rahmen steht (der
    Suchknopf ist da), hört die Oberfläche auf die Taste; vorher ginge der Druck verloren. Ab 1.0.0 steht
    er in der Seitenleiste (`nav-suche`), auf dem Handy als Symbol im Kopf (`kopf-suche`)."""
    feld = p.locator('input[data-k="palette"]')
    await expect(p.locator(SUCHKNOPF).first).to_be_visible()
    await p.keyboard.press("Control+k")
    await expect(feld).to_be_focused()
    return feld


async def warte_bis(f, soll, sekunden=5):
    """Wartet, bis `await f()` den Wert `soll` liefert (für Werte, die sich nicht als Locator prüfen lassen)."""
    ende = asyncio.get_event_loop().time() + sekunden
    while True:
        ist = await f()
        if ist == soll or asyncio.get_event_loop().time() > ende:
            assert ist == soll, (ist, soll)
            return ist
        await asyncio.sleep(0.1)


async def bib_dateien(p):
    """Zahl der Dateien einer Ansicht der Bibliothek: ab 0.8.0 zeigt die Wurzel die Ordner mit ihrer Zahl
    („3 Dateien“) und nur die Dateien ohne Ordner als Zeilen."""
    zahlen = await p.locator(".bib-ordner").all_inner_texts()
    return sum(int(m.group(1)) for m in (re.search(r"(\d+) Datei", x) for x in zahlen) if m) + await p.locator(".bib-zeile").count()


def schritt(text):
    print("✓ " + text, flush=True)


def backend(basis, weg=""):
    """Adresse einer Seite des Backends (Pfadform, z. B. /admin/einstellungen/sprache)."""
    return basis + "/admin/" + weg


def png_schreiben(pfad, breite, hoehe):
    """Ein PNG mit Farbverlauf und Schachbrett, ohne Bildbibliothek: Zuschnitt und Vorschau
    sollen etwas zeigen, an dem man Verschieben und Zoomen erkennt."""
    roh = b"".join(b"\x00" + bytes(v for x in range(breite) for v in ((x * 255) // breite, (y * 255) // hoehe, 200 if (x // 24 + y // 24) % 2 else 90)) for y in range(hoehe))

    def block(art, daten):
        return struct.pack(">I", len(daten)) + art + daten + struct.pack(">I", zlib.crc32(art + daten) & 0xFFFFFFFF)
    with open(pfad, "wb") as f:
        f.write(b"\x89PNG\r\n\x1a\n" + block(b"IHDR", struct.pack(">IIBBBBB", breite, hoehe, 8, 2, 0, 0, 0)) + block(b"IDAT", zlib.compress(roh)) + block(b"IEND", b""))


# Die Einstellungen ab Etappe 6 (docs/VEREINFACHUNG.md 4.8): eine Seite mit vier Abschnitten
# (einstellungen.js, ABSCHNITTE); Weg /admin/einstellungen/<abschnitt> rückt einen in den Blick.
EINST_ABSCHNITTE = ["du", "sicherung", "updates", "ueber"]


EINST_TITEL = ["Du und Publisher", "Sicherung und Schlüssel", "Updates", "Über Publisher"]


async def einst_oeffnen(p, abschnitt=None):
    """Öffnet die Einstellungen über den Knopf im Fuß der Seitenleiste (auf dem Handy erst die
    Schublade), wie eine Person es täte. Mit `abschnitt` (du, sicherung, updates, ueber) rückt er in
    den Blick, wie ein Verweis aus dem Programm (/admin/einstellungen/<abschnitt>)."""
    handy = await p.evaluate("() => matchMedia('(max-width: 599px)').matches")
    if handy:
        await expect(p.locator('[data-k="nav-menue"]')).to_be_visible()
        if await p.locator(".pb-nav-schublade").count() == 0:
            await p.locator('[data-k="nav-menue"]').click()
    knopf = p.locator('nav.pb-nav:not([hidden]) [data-k="nav-einst"]')
    await expect(knopf).to_be_visible()
    await knopf.click()
    await expect(p.locator(".pe-einstellungen #pe-du")).to_be_visible()
    # Auf dem Handy schließt die Schublade mit dem Klick; sonst trägt der Knopf den Ort.
    if not handy:
        await expect(knopf).to_have_attribute("aria-current", "page")
    if abschnitt:
        await p.evaluate("a => P.navigiere('einstellungen', a)", abschnitt)
        await expect(p.locator("#pe-%s-titel" % abschnitt)).to_be_focused()
    await bereit(p)


def adresse(basis, *teile):
    """Die Adresse eines Wegs im Backend (an einer Stelle, falls sich die Form der Wege ändert)."""
    return basis + "/admin/" + "/".join(teile)


def text_von(z, titel):
    return next(x for x in z["texte"] if x["titel"] == titel)


async def warte_auf(p, ausdruck, *arg):
    """Wartet, bis die Attrappe den Zustand gespeichert hat (z ist ihr Zustand)."""
    await p.wait_for_function("(a) => { const z = JSON.parse(localStorage.getItem('publisher.attrappe')); try { return !!(" + ausdruck + "); } catch (e) { return false; } }", arg=list(arg))


async def texte_ansicht(p, art):
    """Wählt einen Chip der Art neben dem Titel von „Alle Texte“ (ab 1.0.0 eine Chip-Zeile: alle, texte,
    seiten, beitraege; bis dahin die Reiter „Alle“ und „Website-Beiträge“). Die Wahl steht in der Adresse."""
    knopf = p.locator('[data-k="tx-art-%s"]' % art)
    await expect(p.locator('.tx-seite .pb-seitenkopf')).to_be_visible()
    await knopf.click()
    await expect(knopf).to_have_attribute("aria-pressed", "true")
    if art == "alle":
        assert "art=" not in p.url, p.url
    else:
        assert ("art=" + art) in p.url, p.url


async def text_aktion(p, k):
    """Eine Aktion im Kopf des Texts (ab 0.5.0): sichtbar als Knopf oder, wenn der Platz fehlt, im Menü „…“."""
    knopf = p.locator('.ta-seite .pb-seitenkopf [data-k="%s"]' % k)
    await expect(p.locator(".ta-seite .pb-seitenkopf")).to_be_visible()
    if await knopf.count() and await knopf.is_visible():
        await knopf.click()
    else:
        await p.locator('.ta-seite .pb-seite-mehr button[data-k$="-mehr"]').click()
        await p.locator('[data-k="%s-menue"]' % k).click()


async def angaben_oeffnen(p, *karten):
    """Öffnet im Editor die rechte Seitenleiste „Angaben“, falls sie nicht schon offen ist (Klappknopf
    `aria-expanded`; auf dem Handy rechts in der Statusleiste), und klappt darin die genannten Karten auf
    (Name in ihrer Kennung, etwa „kurz“ für `text-ang-kurz`; ohne Namen alle, die da sind). Ab 1.0.0 sind
    Leiste und Karten beim ersten Öffnen zu; beides merkt sich der Browser."""
    feld = p.locator('[data-k="text-angaben-feld"]')
    knopf = p.locator('[data-k="text-kontext-knopf"]')
    await expect(knopf).to_be_visible()
    if await knopf.get_attribute("aria-expanded") != "true":
        await knopf.click()
    await expect(feld).to_be_visible()
    klappen = ["text-angaben-klappe" if x == "weitere" else "text-ang-%s-klappe" % x for x in karten]
    if not karten:
        klappen = await feld.locator(".ta-ang-klappe").evaluate_all("l => l.map(x => x.dataset.k)")
    for k in klappen:
        klappe = feld.locator('[data-k="%s"]' % k)
        await expect(klappe).to_be_visible()
        if await klappe.get_attribute("aria-expanded") != "true":
            await klappe.click()
        await expect(klappe).to_have_attribute("aria-expanded", "true")
    return feld


async def werkzeug(p, k):
    """Ein Werkzeug des Editors mit einem Klick (ab 1.0.0 eine Werkzeugleiste statt Menüband und
    Formatleiste): in der Leiste, wo es hineinpasst, sonst als Zeile unter „Mehr“ (`text-band-mehr`)."""
    leiste = p.locator('[data-k="text-band"]')
    await expect(leiste).to_be_visible()
    knopf = leiste.locator('[data-k="%s"]' % k)
    if not (await knopf.count() and await knopf.first.is_visible()):
        await leiste.locator('[data-k="text-band-mehr"]').click()
        knopf = p.get_by_role("menu", name="Mehr").locator('[data-k="%s"]' % k)
    await knopf.first.click()


async def formatvorlage(p, wert):
    """Eine Formatvorlage aus der Auswahl der Werkzeugleiste: absatz, h1 bis h4, zitat."""
    await werkzeug(p, "text-band-vorlage")
    await p.locator('[data-k="text-band-vorlage-%s"]' % wert).click()


async def versionen_oeffnen(p):
    """Das Fenster „Versionen“ (ab 1.0.0 nur unter „Mehr“); danach steht der Fokus beim Schließen dort."""
    await werkzeug(p, "text-band-versionen")
    await expect(p.locator('[data-k="text-versionen"]')).to_be_visible()


async def baustein_einfuegen(p, art, register):
    """Fügt im Editor einen Baustein aus der Galerie „Einfügen“ ein: Gruppe text, bilder, gestaltung, mit
    der Website-Funktion website und vorlagen; der Eintrag heißt `text-baustein-<art>`, ein fertiger
    Abschnitt der Website `abs-muster-<name>`."""
    await p.locator('[data-k="text-baustein"]').click()
    await p.locator('[data-k="text-palette-tab-%s"]' % register).click()
    await expect(p.locator('[data-k="text-palette-tab-%s"]' % register)).to_have_attribute("aria-selected", "true")
    await p.locator('[data-k="%s-%s"]' % ("abs-muster" if register == "website" else "text-baustein", art)).click()


# Alles, was der Editor an Werkzeugen hat (Kennungen); jedes muss bei jeder Breite erreichbar sein.
WERKZEUGE_ALLE = ("rueck vor vorlage-absatz vorlage-h1 vorlage-h2 vorlage-h3 vorlage-h4 vorlage-zitat fett kursiv unterstrichen durchgestrichen link fussnote "
                  "liste nummeriert links zentriert blocksatz docx pdf drucken seite oeffnen versionen lesen").split()


async def leiste_messen(p, wo):
    """Die Werkzeugleiste rollt nicht (scrollWidth = clientWidth), ist ein Tabstopp, und nichts ragt hinaus
    oder überdeckt sich. Gibt die Kennungen der sichtbaren Knöpfe zurück, von links nach rechts."""
    leiste = p.locator('[data-k="text-band"]')
    await expect(leiste).to_be_visible()
    await bereit(p)
    # Holen und Messen in einem Schritt: leiste.evaluate holt erst das Element und misst dann. Zeichnet der
    # Editor dazwischen neu (er speichert 1,5 s nach dem Tippen), mäße es die alte, schon entfernte Leiste.
    m = await p.evaluate("""() => { const l = document.querySelector('[data-k="text-band"]'), s = x => x.getClientRects().length > 0, k = x => { const r = x.getBoundingClientRect(); return { k: x.dataset.k, l: r.left, r: r.right, t: r.top, b: r.bottom }; };
      return { sw: l.scrollWidth, cw: l.clientWidth, sh: l.scrollHeight, ch: l.clientHeight, overflow: getComputedStyle(l).overflowX, leiste: k(l), rolle: l.getAttribute('role'), name: l.getAttribute('aria-label'),
        tab: [...l.querySelectorAll('button')].filter(x => s(x) && !x.closest('.pb-menue') && x.tabIndex === 0).length, teile: [...l.querySelectorAll('button')].filter(x => s(x) && !x.closest('.pb-menue')).map(k) }; }""")
    assert m["sw"] == m["cw"] and m["sh"] <= m["ch"], (wo, "Leiste rollt", m["sw"], m["cw"], m["sh"], m["ch"])
    assert m["rolle"] == "toolbar" and m["name"] == "Werkzeugleiste" and m["tab"] == 1, (wo, m["rolle"], m["name"], m["tab"])
    for i, a in enumerate(m["teile"]):
        assert a["l"] >= m["leiste"]["l"] - 0.5 and a["r"] <= m["leiste"]["r"] + 0.5 and a["t"] >= m["leiste"]["t"] - 0.5 and a["b"] <= m["leiste"]["b"] + 0.5, (wo, "ragt hinaus", a, m["leiste"])
        for c in m["teile"][i + 1:]:
            assert ueberlappung(a, c) <= 0.5, (wo, "überdeckt", a, c)
    return [x["k"] for x in m["teile"]]


async def leiste_pruefen_breite(p, wo, seite=False, handy=False):
    """leiste_messen, und dazu ist jede Funktion erreichbar: als Knopf, in einem Menü der Leiste, unter
    „Mehr“ oder (auf dem Handy) in der Galerie; keine wird doppelt angeboten, jedes Menü steht im Bild.
    `seite`: eine Seite der Website, ohne die Dinge des Drucks. Gibt die sichtbaren Knöpfe zurück."""
    leiste = p.locator('[data-k="text-band"]')
    await expect(leiste).to_be_visible()
    # Formatvorlage und Ausrichtung gelten für den Absatz mit der Schreibmarke; ohne ihn sind sie aus.
    if await leiste.locator('[data-k="text-band-vorlage"]').is_disabled():
        await p.locator("[data-blatt] .ta-p").first.focus()
        await expect(leiste.locator('[data-k="text-band-vorlage"]')).to_be_enabled()
    sichtbar = await leiste_messen(p, wo)
    da = set(sichtbar)
    for menue in ("text-band-vorlage", "text-band-absatz", "text-band-export", "text-band-mehr"):
        if menue not in sichtbar:
            continue
        await leiste.locator('[data-k="%s"]' % menue).click()
        zeilen = p.locator(".pb-menue [data-k]:visible")
        await expect(zeilen.first).to_be_visible()
        neu = await zeilen.evaluate_all("l => l.map(x => x.dataset.k)")
        assert len(neu) == len(set(neu)) and not (set(neu) & da), (wo, menue, "doppelt angeboten", [x for x in neu if x in da])
        # Das Menü steht im Bild und rollt nicht waagrecht.
        kb = await p.evaluate("() => { const x = [...document.querySelectorAll('.pb-menue')].find(m => m.checkVisibility()), r = x.getBoundingClientRect(); return [r.left, r.right, innerWidth, r.top, r.bottom, innerHeight, x.scrollWidth, x.clientWidth]; }")
        assert kb[0] >= -0.5 and kb[1] <= kb[2] + 0.5 and kb[3] >= -0.5 and kb[4] <= kb[5] + 0.5 and kb[6] <= kb[7], (wo, menue, "Menü im Bild", kb)
        da |= set(neu)
        await p.keyboard.press("Escape")
        await expect(p.locator(".pb-menue:visible")).to_have_count(0)
    soll = {"text-band-" + x for x in WERKZEUGE_ALLE} | {"text-vollbild", "text-baustein"}
    if seite:
        soll -= {"text-band-seite"}
        assert not da & {"text-band-seite", "text-band-neu-umbruch"}, (wo, "Druck bei einer Seite der Website", da)
    assert soll <= da, (wo, "nicht erreichbar", sorted(soll - da))
    # Was die Leiste einfügt: Knopf, Zeile unter „Mehr“ oder Eintrag der Galerie.
    fehlt = [x for x in ["abbildung", "tabelle", "trennlinie", "infokasten", "spalten"] + ([] if seite else ["umbruch"]) if "text-band-neu-" + x not in da]
    if fehlt:
        assert handy, (wo, "am Computer in der Leiste oder unter „Mehr“", fehlt)
        await p.locator('[data-k="text-baustein"]').click()
        galerie = set()
        for g in ("text", "bilder", "gestaltung"):
            await p.locator('[data-k="text-palette-tab-%s"]' % g).click()
            await expect(p.locator('[data-k="text-palette-tab-%s"]' % g)).to_have_attribute("aria-selected", "true")
            galerie |= set(await p.locator('.abs-fenster [data-k^="text-baustein-"]').evaluate_all("l => l.map(x => x.dataset.k.slice(14))"))
        assert set(fehlt) <= galerie, (wo, "nicht in der Galerie", sorted(set(fehlt) - galerie))
        await p.keyboard.press("Escape")
    return sichtbar


def texte_ansichten(p):
    """Namen der Chips neben dem Titel der Texte: die Arten und „Kategorie“."""
    return p.locator('.tx-seite .pb-seitenkopf :is([data-k^="tx-art-"], [data-k="tx-kategorie"]) > span')


def ueberlappung(a, b):
    """Fläche, die zwei Kästen gemeinsam haben (0, wenn sie sich höchstens berühren)."""
    return max(0, min(a["r"], b["r"]) - max(a["l"], b["l"])) * max(0, min(a["b"], b["b"]) - max(a["t"], b["t"]))


# Editor auf Handy und Tablet (ab 0.3.2).
# Nachgestellte Bildschirmtastatur: Ein eigener visualViewport, dessen Höhe der Test verkleinert
# (Headless-Chromium blendet keine Tastatur ein). Die graue Fläche zeigt sie auf den Fotos.
TASTATUR_JS = """(() => {
  const ziel = new EventTarget(); let tastatur = 0;
  const vv = { get width() { return innerWidth; }, get height() { return innerHeight - tastatur; }, offsetTop: 0, offsetLeft: 0, pageTop: 0, pageLeft: 0, scale: 1,
    addEventListener: (...a) => ziel.addEventListener(...a), removeEventListener: (...a) => ziel.removeEventListener(...a), dispatchEvent: e => ziel.dispatchEvent(e) };
  Object.defineProperty(window, 'visualViewport', { configurable: true, get: () => vv });
  window.__tastatur = px => {
    tastatur = px;
    let t = document.getElementById('__tastatur');
    if (px && !t) { t = document.createElement('div'); t.id = '__tastatur'; document.documentElement.appendChild(t); }
    if (t && px) { t.style.cssText = 'position:fixed;left:0;right:0;bottom:0;z-index:2147483647;pointer-events:none;display:flex;align-items:center;justify-content:center;background:#d1d5db;border-top:1px solid #9ca3af;font:14px system-ui;color:#374151;height:' + px + 'px'; t.textContent = 'Bildschirmtastatur (nachgestellt)'; }
    if (t && !px) t.remove();
    ziel.dispatchEvent(new Event('resize'));
  };
})();"""


# Ziele unter 44 px (Breite oder Höhe) in den angegebenen Bereichen. Kästchen zählen mit ihrer
# Beschriftung, Knöpfe eines Segments mit dessen Rand, eine unsichtbare Trefferfläche (::before) mit.
ZIELE_JS = """sel => {
  const alle = 'button, a[href], input:not([type=hidden]), select, textarea, [role=switch], [role=checkbox], [role=radio], [tabindex="0"]';
  const aus = [];
  document.querySelectorAll(sel).forEach(w => w.querySelectorAll(alle).forEach(x => {
    if (!x.getClientRects().length || getComputedStyle(x).visibility === 'hidden' || x.closest('[inert]') || x.closest('.ta-messung') || x.disabled) return;
    if (x.closest('[contenteditable=true]') || x.isContentEditable) return;
    let r = x.getBoundingClientRect();
    const lab = x.closest('label'); if (lab && (x.type === 'checkbox' || x.type === 'radio')) r = lab.getBoundingClientRect();
    const seg = x.parentElement && x.parentElement.classList.contains('pb-segment') ? x.parentElement.getBoundingClientRect() : null;
    let h = seg ? seg.height : r.height, b = r.width;
    const vor = getComputedStyle(x, '::before');
    if (vor.content !== 'none' && vor.position === 'absolute') { h = Math.max(h, r.height - 2 * (parseFloat(vor.top) || 0)); b = Math.max(b, r.width - 2 * (parseFloat(vor.left) || 0)); }
    // Abgeschnitten: von einem Vorfahren mit overflow hidden oder vom Bildschirmrand (außer in einer
    // Leiste zum Wischen oder einem Bereich, der rollt: dort holt man es ins Bild).
    let l = r.left, o = r.top, re = r.right, u = r.bottom, rollt = false;
    for (let a = x.parentElement; a && a !== document.documentElement; a = a.parentElement) {
      const cs = getComputedStyle(a);
      if (/(auto|scroll)/.test(cs.overflowX + cs.overflowY)) { rollt = true; break; }
      if (/(hidden|clip)/.test(cs.overflowX + cs.overflowY)) { const q = a.getBoundingClientRect(); l = Math.max(l, q.left); o = Math.max(o, q.top); re = Math.min(re, q.right); u = Math.min(u, q.bottom); }
      if (cs.position === 'fixed') break;  // fest positioniert: Vorfahren darüber schneiden nicht mehr
    }
    if (!rollt) { l = Math.max(l, 0); re = Math.min(re, innerWidth); }
    const ab = re - l < r.width - 1 || u - o < r.height - 1;
    if (h < 43.5 || b < 43.5 || ab) aus.push({ name: (x.getAttribute('aria-label') || x.textContent || x.tagName).trim().replace(/\\s+/g, ' ').slice(0, 40), klasse: String(x.className).slice(0, 40), b: Math.round(b), h: Math.round(h), abgeschnitten: ab });
  }));
  return aus;
}"""


async def bereit(p):
    """Statt einer festen Wartezeit (TB-19): bis keine Anfrage mehr läuft (höchstens 5 s), nichts mehr
    lädt, Einblendungen fertig sind und der Rahmen danach zweimal gezeichnet hat. Die laufenden Anfragen
    zählt ab 1.0.0 die Attrappe (bis 0.29 Verbindung.ruhig, das mit der Abmeldung entfiel)."""
    await p.evaluate("""() => (window.__PUBLISHER_ATTRAPPE__ ? __PUBLISHER_ATTRAPPE__.ruhig(5000) : Promise.resolve())
      .then(() => Promise.all(document.getAnimations().filter(a => a.effect && a.effect.getComputedTiming().endTime !== Infinity).map(a => a.finished.catch(() => null))))
      .then(() => new Promise(r => requestAnimationFrame(() => requestAnimationFrame(r))))""")
    await expect(p.locator(".pb-laden")).to_have_count(0)


async def sichtbare(p, sel, je):
    """Was die Funktion `je` (JavaScript) zu jedem sichtbaren Element von `sel` liefert, in einem Schritt geholt.
    `evaluate_all` sucht und misst getrennt: Zeichnet die Oberfläche dazwischen neu, misst es die schon
    ersetzten Elemente und findet nichts."""
    return await p.evaluate("sel => [...document.querySelectorAll(sel)].filter(e => e.getClientRects().length).map(%s)" % je, sel)


async def ruhig(loc):
    """Wartet, bis die Einblendung eines Elements (Animation) fertig ist, damit die Messung die Endlage trifft."""
    # Zeichnet die Oberfläche währenddessen neu, bricht die Animation ab; das zählt als fertig.
    await loc.evaluate("x => Promise.all(x.getAnimations({ subtree: true }).map(a => a.finished.catch(() => null)))")


async def kasten(loc):
    """Der Kasten eines Elements. Die Oberfläche baut bei jeder Änderung neu auf; erwischt die
    Messung einen gerade ersetzten Knoten, gibt es keinen Kasten, und es wird neu gemessen."""
    for _ in range(20):
        await loc.wait_for()
        k = await loc.bounding_box()
        if k:
            return k
        await asyncio.sleep(0.05)
    raise AssertionError("kein Kasten für %s" % loc)


async def ohne_waagrecht(p, breite, wo):
    w = await p.evaluate("document.documentElement.scrollWidth")
    assert w <= breite + 1, "%s: waagrechtes Scrollen bei %d px (%d)" % (wo, breite, w)


# Gleiche Ränder links und rechts: Kopf, Arbeitsspalte und Hauptfläche haben links und rechts
# denselben Innenrand, und jeder Block, der so breit ist wie der Inhalt, hat links und rechts
# gleich viel Platz bis zum Fensterrand (gemessen, nicht aus dem Stil gelesen).
SYMMETRIE_JS = """() => {
  const vw = document.documentElement.clientWidth, b = document.querySelector('.pb-seite'), fehler = [];
  const rand = parseFloat(getComputedStyle(b).getPropertyValue('--pb-rand')) || 16;
  const pruefe = (el, wo) => { const r = el.getBoundingClientRect(); if (!r.width || !r.height) return; const l = r.left, re = vw - r.right; if (Math.abs(l - re) > 1) fehler.push([wo, String(el.className || el.tagName).slice(0, 40), Math.round(l), Math.round(re)]); };
  b.querySelectorAll('.pb-seitenkopf, .pb-werkzeuge, .pb-inhalt:not([data-randlos="1"]), .pb-seiteninhalt:not([data-randlos="1"]), .web-scroll, .web-leinwand').forEach(c => {
    if (!c.getClientRects().length) return;
    const cs = getComputedStyle(c);
    if (Math.abs(parseFloat(cs.paddingLeft) - parseFloat(cs.paddingRight)) > 0.5) fehler.push(['Innenrand', String(c.className).slice(0, 40), cs.paddingLeft, cs.paddingRight]);
    pruefe(c, 'Behälter');
    // Die sichtbare Wischleiste hat gleiche Außenränder. Ihr absichtlich breiterer Inhalt
    // ist keine volle Inhaltskarte; Erreichbarkeit und globalen Überlauf prüfen wir separat.
    if (c.matches('.pb-werkzeuge') && /(auto|scroll)/.test(cs.overflowX) && c.scrollWidth > c.clientWidth + 1) return;
    [...c.children].forEach(x => {
      const s = getComputedStyle(x);
      if (s.display === 'none' || s.position === 'absolute' || s.position === 'fixed') return;
      if (x.getBoundingClientRect().width >= vw - 2 * rand - 1) pruefe(x, 'Block');
      // Eine Ebene tiefer (Stapel von Karten wie auf Website › Übersicht): dieselbe Regel.
      [...x.children].forEach(y => { const t = getComputedStyle(y); if (t.display !== 'none' && t.position !== 'absolute' && y.getBoundingClientRect().width >= vw - 2 * rand - 1) pruefe(y, 'Karte'); });
    });
  });
  const ws = document.querySelector('.web-leinwand [data-ws]');
  if (ws) pruefe(ws, 'Vorschau');
  // Die erste Zeile einer Tabelle (Listen wie Alle Texte).
  const karte = document.querySelector('.pb-seiteninhalt .pb-tabelle tbody tr, .pb-inhalt .pt-item'), kr = karte && karte.getBoundingClientRect();
  return { rand, fehler, karte: kr ? { l: kr.left, r: vw - kr.right } : null };
}"""


TEXTKONTRAST_JS = """() => {
  const rgb = c => { const n = (c.match(/[\\d.]+/g) || []).map(Number); return { f: n.slice(0, 3), a: n.length > 3 ? n[3] : 1 }; };
  const lum = f => { const [r, g, b] = f.map(v => { v /= 255; return v <= 0.03928 ? v / 12.92 : Math.pow((v + 0.055) / 1.055, 2.4); }); return 0.2126 * r + 0.7152 * g + 0.0722 * b; };
  const kontrast = (a, b) => { const x = lum(a), y = lum(b); return (Math.max(x, y) + 0.05) / (Math.min(x, y) + 0.05); };
  const grund = el => { const l = []; for (let e = el; e && e.nodeType === 1; e = e.parentElement) { const c = rgb(getComputedStyle(e).backgroundColor); if (c.a > 0) { l.push(c); if (c.a >= 1) break; } }
    let f = [255, 255, 255]; for (let i = l.length - 1; i >= 0; i--) f = f.map((v, j) => v * (1 - l[i].a) + l[i].f[j] * l[i].a); return f; };
  const deckung = el => { let o = 1; for (let e = el; e && e.nodeType === 1; e = e.parentElement) o *= parseFloat(getComputedStyle(e).opacity); return o; };
  const schlecht = [], gesehen = new Set(), w = document.createTreeWalker(document.querySelector('main'), NodeFilter.SHOW_TEXT);
  for (let n; (n = w.nextNode());) {
    const el = n.parentElement;
    if (!el || !n.textContent.trim() || gesehen.has(el)) continue;
    gesehen.add(el);
    // Die Vorschau der Website trägt die Farben ihres Themes; gesperrte Bedienelemente und reine
    // Zierde (aria-hidden, etwa der Schrägstrich zwischen den Brotkrumen) zählen nicht.
    if (el.closest('[data-ws], [disabled], [aria-disabled="true"], [aria-hidden="true"], .pb-unsichtbar, option')) continue;
    const r = el.getBoundingClientRect(), cs = getComputedStyle(el);
    if (!r.width || !r.height || cs.visibility === 'hidden') continue;
    const c = rgb(cs.color), g = grund(el), a = c.a * deckung(el);
    const k = kontrast(c.f.map((v, j) => v * a + g[j] * (1 - a)), g);
    if (k < 4.5) schlecht.push([String(el.className || el.tagName).slice(0, 30), n.textContent.trim().slice(0, 40), Math.round(k * 100) / 100]);
  }
  return schlecht;
}"""


# Wo ein Element in der Mitte seines Kastens wirklich zu treffen ist (nicht verdeckt, nicht
# weggeschnitten), und ob ein Vorfahr inert ist (Handy, Bildschirmtastatur).
TREFFBAR_JS = """x => { const r = x.getBoundingClientRect(); const o = document.elementFromPoint(r.left + r.width / 2, r.top + r.height / 2);
  return { treffer: o === x || x.contains(o), oben: o ? String(o.className || o.tagName).slice(0, 40) : null, inert: !!x.closest('[inert]'), oben_y: Math.round(r.top), unten_y: Math.round(r.bottom) }; }"""
