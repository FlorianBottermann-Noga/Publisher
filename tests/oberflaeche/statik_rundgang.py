"""Rundgang über die statische Website im Browser (docs/UMBAU.md 12.2, Abnahme: CSP-Test).

Aufruf:   python3 tests/oberflaeche/statik_rundgang.py <ordner> [--browser chromium|webkit] [--nur <theme>]

`<ordner>` hält `rundgang.json` und je Theme einen Web-Ordner `<theme>/`, wie
ihn `STATIK_BEISPIEL_AUSGABE=<ordner> cargo test --test alle statik::alle_themes_bauen_ohne_warnung`
ablegt: die Beispielwebsite mit allen Blöcken, Einbettungen und geschützten Inhalten (nur
Testdaten und Testpasswörter). Ein kleiner Server auf 127.0.0.1 liefert jeden Web-Ordner aus wie
Apache mit seiner `.htaccess`: mit deren Kopfzeilen (die Richtlinie gilt dann zweimal, als
Kopfzeile und als `<meta>`), mit festen Medientypen, Ordnern über `index.html` und `404.html` für
unbekannte Adressen.

Besucht wird jede Seite des Web-Ordners (jede `index.html` und eine unbekannte Adresse):
  - kein Verstoß gegen die Richtlinie (`securitypolicyviolation`), kein Skriptfehler, keine
    Fehlermeldung in der Konsole, keine Antwort ab 400 außer der gewollten 404, keine
    gescheiterte Anfrage, nichts an fremde Quellen;
  - jedes sichtbare Bild lädt, auch die mit `loading="lazy"` (die Seite wird dazu durchgescrollt);
  - ein Tresor zeigt gesperrt keinen der geschützten Sätze aus `rundgang.json`, öffnet sich mit
    einem der Passwörter von dort und zeigt dann einen davon; danach gilt alles hier auch für
    seinen Inhalt;
  - auf Seiten mit Einbettung lädt der erste Knopf den Rahmen; Anfragen an den Anbieter gehen nur an
    Ursprünge aus `frame-src` und werden abgebrochen (nichts geht hinaus);
  - die Seite einer Einbettung (`…/einbettung/<b>/`) zeigt ihren Rahmen.
Dazu je Fassung: Die Suche findet etwas (`/suche/?q=…`).

Bricht beim ersten Fehler ab (Exitcode 1).
"""
import argparse, asyncio, functools, http.server, json, os, re, sys, threading
from playwright.async_api import async_playwright, expect

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from statik_tresor import Kontext, mit_tls  # noqa: E402

# Medientypen wie in der `.htaccess` (AddType, AddCharset); nicht aus der Registry des Systems,
# die unter Windows `.js` als Text führen kann.
TYPEN = {
    ".html": "text/html; charset=utf-8", ".css": "text/css; charset=utf-8", ".js": "text/javascript; charset=utf-8",
    ".json": "application/json", ".xml": "application/xml; charset=utf-8", ".txt": "text/plain; charset=utf-8",
    ".woff2": "font/woff2", ".png": "image/png", ".jpg": "image/jpeg", ".gif": "image/gif", ".webp": "image/webp",
    ".ico": "image/x-icon", ".svg": "image/svg+xml", ".bin": "application/octet-stream",
}


def kopfzeilen(ordner):
    """Die Kopfzeilen aus `Header always set NAME "WERT"` der `.htaccess`."""
    pfad = os.path.join(ordner, ".htaccess")
    with open(pfad, encoding="utf-8") as f:
        zeilen = f.read().splitlines()
    k = [m.groups() for m in (re.match(r'\s*Header always set (\S+) "(.*)"\s*$', z) for z in zeilen) if m]
    assert any(n == "Content-Security-Policy" for n, _ in k), "keine Richtlinie in %s" % pfad
    return k


class _WieApache(http.server.SimpleHTTPRequestHandler):
    extensions_map = TYPEN
    koepfe = []
    # Wie Apache: Verbindungen bleiben offen (jede Antwort nennt ihre Länge). Mit einer neuen
    # Verbindung je Datei scheitert unter Windows ab und zu eine.
    protocol_version = "HTTP/1.1"

    def log_message(self, *a):
        pass

    def copyfile(self, quelle, ziel):
        # Bricht der Browser eine Anfrage ab (er verlässt die Seite), ist das kein Fehler.
        try:
            super().copyfile(quelle, ziel)
        except (ConnectionAbortedError, ConnectionResetError, BrokenPipeError):
            pass

    def end_headers(self):
        for n, w in self.koepfe:
            self.send_header(n, w)
        self.send_header("Cache-Control", "no-cache")
        super().end_headers()

    def send_error(self, code, message=None, explain=None):
        # ErrorDocument 404 /404.html
        seite = os.path.join(self.directory, "404.html")
        if code != 404 or not os.path.isfile(seite):
            return super().send_error(code, message, explain)
        with open(seite, "rb") as f:
            inhalt = f.read()
        self.send_response(404)
        self.send_header("Content-Type", TYPEN[".html"])
        self.send_header("Content-Length", str(len(inhalt)))
        self.end_headers()
        if self.command != "HEAD":
            self.wfile.write(inhalt)


class _Server(http.server.ThreadingHTTPServer):
    # Ein Browser öffnet viele Verbindungen auf einmal; mit der Vorgabe (5) weist Windows sie ab.
    request_queue_size = 128
    daemon_threads = True


class Webspace:
    """Liefert einen Web-Ordner auf 127.0.0.1 aus wie Apache mit der `.htaccess` dieses Ordners."""

    def __init__(self, ordner):
        handler = type("Handler", (_WieApache,), {"koepfe": kopfzeilen(ordner)})
        self.server = _Server(("127.0.0.1", 0), functools.partial(handler, directory=ordner))
        # HTTPS wie hinter Apache: Mit upgrade-insecure-requests rüstet WebKit sonst auch http://127.0.0.1 auf.
        self.basis = mit_tls(self.server)
        self.thread = threading.Thread(target=self.server.serve_forever, daemon=True)

    def __enter__(self):
        self.thread.start()
        return self

    def __exit__(self, *a):
        self.server.shutdown()
        self.server.server_close()


def seiten(ordner):
    """Die Adresse jeder Seite des Web-Ordners (`/`, `/blog/`, `/beitraege/…/`, …), sortiert."""
    aus = []
    for wurzel, _, dateien in os.walk(ordner):
        if "index.html" in dateien:
            rel = os.path.relpath(wurzel, ordner).replace(os.sep, "/")
            aus.append("/" if rel == "." else "/%s/" % rel)
    return sorted(aus)


async def durchscrollen(p):
    """Scrollt einmal durch die Seite, damit Bilder mit `loading="lazy"` laden, und wartet auf jedes
    sichtbare Bild."""
    await p.evaluate("""async () => {
        for (let y = 0; y < document.documentElement.scrollHeight; y += 500) {
            window.scrollTo(0, y);
            await new Promise(r => setTimeout(r, 25));
        }
        window.scrollTo(0, 0);
    }""")
    await p.wait_for_function(
        "() => Array.from(document.images).filter(i => i.getAttribute('src') && i.getClientRects().length).every(i => i.complete && i.naturalWidth > 0)",
        timeout=20000,
    )


async def rahmen_quellen(p):
    """Die Ursprünge in `frame-src` der Richtlinie im `<meta>`."""
    csp = await p.evaluate("() => (document.querySelector('meta[http-equiv=\"Content-Security-Policy\"]') || {}).content || ''")
    for teil in csp.split(";"):
        teil = teil.strip()
        if teil.startswith("frame-src "):
            return teil.split()[1:]
    return []


async def fremd_nur_an(c, quellen, was):
    """Nach einem gewollten Abruf beim Anbieter: Jede abgebrochene Anfrage ging an `quellen`."""
    await c.p.wait_for_timeout(400)
    assert c.http, "%s: keine Anfrage an den Anbieter" % was
    falsch = [u for u in c.http if not any(u.startswith(q + "/") for q in quellen)]
    assert not falsch, "%s: Anfragen außerhalb von frame-src %s: %s" % (was, quellen, falsch[:3])
    c.fremd_erlaubt = False
    c.http.clear()


async def tresor_oeffnen(c, passwoerter, was):
    """Versucht die Passwörter der Reihe nach. Ein Versuch ist zu Ende, wenn der Tresor ersetzt ist
    oder die Meldung „falsch“ dasteht. `aria-busy` allein sagt das nicht: Es fehlt auch dann noch,
    wenn der Klick das Formular noch nicht erreicht hat (WebKit unter Last)."""
    p = c.p
    for pw in passwoerter:
        await p.locator("form.entschluesseln input[type=password]").fill(pw)
        # Die Meldung des vorigen Versuchs zählt nicht für diesen.
        await p.evaluate("() => { const f = document.getElementById('entschluesseln-fehler'); if (f) f.textContent = ''; }")
        await p.locator("form.entschluesseln button[type=submit]").click()
        await p.wait_for_function(
            """() => !document.querySelector('section.verschluesselt')
              || ((document.getElementById('entschluesseln-fehler') || {}).textContent
                && !document.querySelector('form.entschluesseln').hasAttribute('aria-busy'))""",
            timeout=30000,
        )
        if not await p.locator("section.verschluesselt").count():
            return
        await expect(p.locator("#entschluesseln-fehler")).to_be_visible()
    raise AssertionError("%s: kein Passwort öffnet den Tresor" % was)


async def seite_besuchen(c, adresse, rundgang, name):
    was = "%s %s" % (name, adresse)
    p = c.p
    einbettung = "/einbettung/" in adresse
    if einbettung:
        c.fremd_erlaubt = True
    await p.goto(c.basis + adresse)
    await expect(p.locator("main")).to_be_visible()
    if await p.locator("section.verschluesselt").count():
        gesperrt = await p.content()
        for g in rundgang["geheim"]:
            assert g not in gesperrt, "%s: „%s“ steht in der gesperrten Seite" % (was, g)
        await tresor_oeffnen(c, rundgang["passwoerter"], was)
        inhalt = await p.locator("main").inner_text()
        assert any(g in inhalt for g in rundgang["geheim"]), "%s: geöffnet, aber ohne den geschützten Text" % was
    await durchscrollen(p)
    if einbettung:
        await expect(p.locator("main .einbettung iframe")).to_have_count(1)
        await fremd_nur_an(c, await rahmen_quellen(p), was)
    knopf = p.locator("main .einbettung-laden")
    if not einbettung and await knopf.count():
        quellen = await rahmen_quellen(p)
        c.fremd_erlaubt = True
        await knopf.first.scroll_into_view_if_needed()
        await knopf.first.click()
        await expect(p.locator("main .einbettung iframe")).to_have_count(1, timeout=10000)
        await fremd_nur_an(c, quellen, was + " (Einbettung)")
    await c.ohne_fehler(was)


async def fassung_pruefen(browser, ordner, name, rundgang):
    with Webspace(ordner) as w:
        c = await Kontext.neu(browser, w.basis, 1440)
        # Gescheiterte Anfragen an die eigene Website; abgebrochene zählen nicht (der Browser
        # verlässt die Seite, bevor ein Bild geladen ist: Chromium „ERR_ABORTED“, WebKit „cancelled“).
        def gescheitert(r):
            grund = (r.failure or "").lower()
            if r.url.startswith(w.basis + "/") and "abort" not in grund and "cancel" not in grund:
                c.fehler.append("gescheitert: %s %s" % (r.url, r.failure))
        c.p.on("requestfailed", gescheitert)
        liste = seiten(ordner)
        assert "/" in liste and "/suche/" in liste, "%s: %s" % (name, liste)
        for adresse in liste:
            await seite_besuchen(c, adresse, rundgang, name)

        # Eine unbekannte Adresse: 404 mit der Seite der Website, sonst ohne Fehler.
        r = await c.p.goto(w.basis + "/gibt-es-nicht/")
        assert r.status == 404, "%s: %d" % (name, r.status)
        await expect(c.p.locator("main")).to_be_visible()
        c.fehler = [f for f in c.fehler if not (f.startswith("HTTP 404 ") or (f.startswith("Konsole:") and "404" in f))]
        await c.ohne_fehler(name + " 404")

        # Die Suche findet im Browser, ohne fremde Quelle und ohne Verstoß (connect-src 'self').
        await c.p.goto(w.basis + "/suche/?q=Werkstattnotiz")
        treffer = c.p.locator(".suche-treffer a[href^='/beitraege/werkstattnotiz-']")
        try:
            await expect(treffer.first).to_be_visible(timeout=10000)
        except AssertionError:
            raise AssertionError("%s: Suche ohne Treffer, Status „%s“, %s" % (name, await c.p.locator(".suche-status").inner_text(), c.fehler[:5]))
        assert await treffer.count() >= 10, "%s: %d Treffer" % (name, await treffer.count())
        await c.ohne_fehler(name + " Suche")
        await c.k.close()
        return len(liste)


async def main():
    a = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    a.add_argument("ordner")
    a.add_argument("--browser", default="chromium", choices=["chromium", "webkit"])
    a.add_argument("--nur", default=None)
    a = a.parse_args()
    with open(os.path.join(a.ordner, "rundgang.json"), encoding="utf-8") as f:
        rundgang = json.load(f)
    fassungen = [f for f in rundgang["fassungen"] if not a.nur or f == a.nur]
    assert fassungen, "keine Fassung in %s" % a.ordner
    gesamt = 0
    async with async_playwright() as pw:
        browser = await getattr(pw, a.browser).launch()
        for name in fassungen:
            n = await fassung_pruefen(browser, os.path.join(a.ordner, name), name, rundgang)
            gesamt += n
            print("ok  %s: %d Seiten" % (name, n), flush=True)
        await browser.close()
    print("Rundgang in %s: %d Fassungen, %d Seiten ohne Verstoß gegen die Richtlinie und ohne Fehler." % (a.browser, len(fassungen), gesamt))


if __name__ == "__main__":
    try:
        asyncio.run(main())
    except AssertionError as e:
        print("FEHLER:", e, file=sys.stderr)
        sys.exit(1)
