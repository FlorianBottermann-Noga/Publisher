"""Verschlüsselte Beiträge und Seiten der statischen Website im Browser (docs/UMBAU.md 12.2, E12).

Aufruf:   python3 tests/oberflaeche/statik_tresor.py <ordner> [--browser chromium|webkit] [--fotos <ordner>]
          [--nur <theme>]

`<ordner>` hält `tresore.json` und je Theme einen Web-Ordner `<theme>/`, wie ihn
`STATIK_TRESOR_AUSGABE=<ordner> cargo test --test alle beitragsschutz::tresore_fuer_den_browser`
ablegt (nur Testdaten und Testpasswörter). Das Skript liefert jeden Web-Ordner über einen eigenen
kleinen Server auf 127.0.0.1 aus, wie ein Webspace ohne `.htaccess`: Die Richtlinie steht als
`<meta>` in jeder Seite und gilt auch so. Er spricht HTTPS mit einem Wegwerfzertifikat, wie der
Webspace: Mit upgrade-insecure-requests in der Richtlinie rüstet WebKit sonst auch http://127.0.0.1 auf.

Je Tresor und Breite (1440 und 390 px), in einem frischen Browserkontext:
  1. Gesperrt: Passwortfenster, nichts vom Inhalt in der Seite, keine Anfrage an fremde Quellen.
  2. Falsches Passwort: Meldung am Feld, der Tresor bleibt zu.
  3. Richtiges Passwort: Der Inhalt ersetzt das Fenster, mit jedem erwarteten Satz; jedes Bild ist
     geladen, die nur geschützten als `data:`-Adresse (entschlüsselt aus `medien/<sha>.bin`).
  4. Kein Link führt auf ein entschlüsseltes Bild (eine `data:`-Adresse öffnet der Browser nicht).
  5. Einbettung (wo vorhanden): erst nach dem Klick, aus der Vorlage im Inhalt, ohne Verstoß gegen
     die Richtlinie. Die Anfrage an den Anbieter bricht das Skript selbst ab (nichts geht hinaus).
  6. Neu laden: Der Inhalt öffnet sich ohne Passwort (Schlüssel in sessionStorage); das Passwort
     steht weder dort noch in localStorage, es gibt kein Cookie. Ein neuer Kontext ist wieder gesperrt.
  7. Bei 390 px kein waagrechtes Scrollen. Keine Skriptfehler, keine Verstöße gegen die Richtlinie.

Bricht beim ersten Fehler ab (Exitcode 1). Auch als Modul: `kern.py` prüft damit die Ausgabe der
Werkstatt (`ausgabe_ordner`, `Webserver`, `tresor_pruefen`).
"""
import argparse, asyncio, functools, http.server, json, os, re, ssl, subprocess, sys, tempfile, threading
from playwright.async_api import async_playwright, expect
from fotos import foto, vom_foto

# Meldet jeden Verstoß gegen die Richtlinie, bevor die Seite selbst ein Skript ausführt.
CSP_MELDER = """
window.__csp = [];
document.addEventListener("securitypolicyviolation", function (e) {
  window.__csp.push(e.effectiveDirective + " " + e.blockedURI);
});
"""


def ausgabe_ordner(werkstatt):
    """Der gültige Web-Ordner der statischen Website in der Werkstatt unter `werkstatt`
    (`…/ausgabe/<aktuell>/web`)."""
    for wurzel, ordner, dateien in os.walk(werkstatt):
        if os.path.basename(wurzel) == "ausgabe" and "aktuell" in dateien:
            with open(os.path.join(wurzel, "aktuell"), encoding="utf-8") as f:
                name = f.read().strip()
            web = os.path.join(wurzel, name, "web")
            assert os.path.isdir(web), web
            return web
        # Nicht in die Ausgabe selbst oder in Medien hinabsteigen.
        ordner[:] = [o for o in ordner if o not in ("web", "publisher", "medien", "oeffentlich")]
    raise AssertionError("keine gebaute Ausgabe unter %s" % werkstatt)


class _Leise(http.server.SimpleHTTPRequestHandler):
    def log_message(self, *a):
        pass

    def end_headers(self):
        # Wie ein Webspace: Seiten werden nicht aus einem alten Zwischenspeicher gezeigt.
        self.send_header("Cache-Control", "no-cache")
        super().end_headers()


def mit_tls(server):
    """Lässt `server` HTTPS sprechen, mit einem Wegwerfzertifikat für 127.0.0.1; gibt die Basisadresse.
    Die Kontexte übergehen das Zertifikat (`Kontext.neu`)."""
    with tempfile.TemporaryDirectory() as t:
        schluessel, zert = os.path.join(t, "schluessel.pem"), os.path.join(t, "zert.pem")
        subprocess.run(["openssl", "req", "-x509", "-newkey", "ec", "-pkeyopt", "ec_paramgen_curve:P-256", "-nodes",
                        "-keyout", schluessel, "-out", zert, "-days", "1", "-subj", "/CN=127.0.0.1",
                        "-addext", "subjectAltName=IP:127.0.0.1"], check=True, capture_output=True)
        kontext = ssl.SSLContext(ssl.PROTOCOL_TLS_SERVER)
        kontext.load_cert_chain(zert, schluessel)
    server.socket = kontext.wrap_socket(server.socket, server_side=True)
    return "https://127.0.0.1:%d" % server.server_address[1]


class Webserver:
    """Liefert einen Web-Ordner auf 127.0.0.1 aus (Ordner → `index.html`), in einem Thread."""

    def __init__(self, ordner):
        handler = functools.partial(_Leise, directory=ordner)
        self.server = http.server.ThreadingHTTPServer(("127.0.0.1", 0), handler)
        self.basis = mit_tls(self.server)
        self.thread = threading.Thread(target=self.server.serve_forever, daemon=True)

    def __enter__(self):
        self.thread.start()
        return self

    def __exit__(self, *a):
        self.server.shutdown()
        self.server.server_close()


class Kontext:
    """Ein frischer Browserkontext mit Fehler-, Richtlinien- und Fremdquellen-Protokoll."""

    def __init__(self, k, p, basis):
        self.k, self.p, self.basis = k, p, basis
        self.fehler, self.fremd, self.http = [], [], []
        self.fremd_erlaubt = False

    @classmethod
    async def neu(cls, browser, basis, breite):
        k = await browser.new_context(viewport={"width": breite, "height": 900}, service_workers="block", ignore_https_errors=True)
        p = await k.new_page()
        c = cls(k, p, basis)
        await k.add_init_script(CSP_MELDER)

        async def leiten(route):
            if route.request.url.startswith(basis + "/") or route.request.url.startswith("data:"):
                await route.continue_()
            else:
                # Nichts geht an fremde Quellen; nach dem Klick auf eine Einbettung ist der Versuch
                # erwartet und wird nur abgebrochen.
                (c.http if c.fremd_erlaubt else c.fremd).append(route.request.url)
                await route.abort()

        await k.route("**/*", leiten)
        p.on("pageerror", lambda e: c.fehler.append("Skript: %s" % e))
        p.on("console", lambda m: c.fehler.append("Konsole: %s" % m.text) if m.type == "error" and not c.erwartet(m.text) and not vom_foto(m) else None)
        p.on("response", lambda r: c.fehler.append("HTTP %d %s" % (r.status, r.url)) if r.status >= 400 else None)
        return c

    def erwartet(self, text):
        # Abgebrochene Anfragen an den Anbieter einer Einbettung (nach dem Klick) sind gewollt.
        return self.fremd_erlaubt and ("ERR_FAILED" in text or "net::" in text)

    async def csp(self):
        return await self.p.evaluate("() => window.__csp || []")

    async def ohne_fehler(self, was):
        v = await self.csp()
        assert not v, "%s: Verstöße gegen die Richtlinie %s" % (was, v)
        assert not self.fremd, "%s: Anfragen an fremde Quellen %s" % (was, self.fremd[:3])
        assert not self.fehler, "%s: %s" % (was, self.fehler[:5])


async def bilder_geladen(p):
    """Wartet, bis jedes Bild im Inhalt geladen ist; liefert (Anzahl, davon `data:`)."""
    await p.wait_for_function(
        "() => Array.from(document.querySelectorAll('main img')).every(i => i.complete && i.naturalWidth > 0)",
        timeout=15000,
    )
    return await p.evaluate(
        "() => { const b = Array.from(document.querySelectorAll('main img')); return [b.length, b.filter(i => i.src.startsWith('data:')).length]; }"
    )


async def oeffnen(p, passwort):
    feld = p.locator("form.entschluesseln input[type=password]")
    await feld.fill(passwort)
    await p.locator("form.entschluesseln button[type=submit]").click()


async def tresor_pruefen(browser, basis, t, breite=1440, fotos=None, name=""):
    """Prüft einen Tresor (`t`: adresse, passwort, geheim, bilder, einbettung) unter
    `basis` bei `breite` Pixeln."""
    was = "%s %s bei %d px" % (name, t["adresse"], breite)
    c = await Kontext.neu(browser, basis, breite)
    p = c.p
    await p.goto(basis + t["adresse"])
    abschnitt = p.locator("section.verschluesselt")
    await expect(abschnitt).to_be_visible()
    inhalt = await p.content()
    for g in t["geheim"]:
        assert g not in inhalt, "%s: „%s“ steht im gesperrten Dokument" % (was, g)
    if fotos:
        await foto(p, os.path.join(fotos, "%s-%d-gesperrt.png" % (name, breite)), full_page=True)

    # Falsches Passwort: Meldung, der Tresor bleibt zu.
    await oeffnen(p, "Falsches-Passwort-0000")
    await expect(p.locator("#entschluesseln-fehler")).to_contain_text("stimmt nicht", timeout=20000)
    await expect(p.locator("form.entschluesseln input[type=password]")).to_have_attribute("aria-invalid", "true")
    await expect(abschnitt).to_have_count(1)

    # Richtiges Passwort: Inhalt statt Fenster, alle Bilder geladen.
    await oeffnen(p, t["passwort"])
    await expect(abschnitt).to_have_count(0, timeout=20000)
    for g in t["geheim"]:
        await expect(p.locator("main")).to_contain_text(g)
    anzahl, daten = await bilder_geladen(p)
    assert daten >= t["bilder"], "%s: %d von %d Bildern entschlüsselt, erwartet %d" % (was, daten, anzahl, t["bilder"])
    assert not await p.locator("main [onclick], main script, main style").count(), was
    if fotos:
        await foto(p, os.path.join(fotos, "%s-%d-offen.png" % (name, breite)), full_page=True)

    # Ein entschlüsseltes Bild verliert seinen Link: eine `data:`-Adresse öffnet der Browser nicht.
    roh = await p.locator("main a[href^='data:']").count()
    assert not roh, "%s: %d Links auf data:-Adressen" % (was, roh)

    if t.get("einbettung"):
        assert not await p.locator("main iframe").count(), "%s: Rahmen vor dem Klick" % was
        c.fremd_erlaubt = True
        knopf = p.locator("main .einbettung-laden").first
        await knopf.scroll_into_view_if_needed()
        await knopf.click()
        rahmen = p.locator("main .einbettung iframe")
        await expect(rahmen).to_have_count(1)
        quelle = await rahmen.get_attribute("src")
        assert quelle and quelle.startswith("https://player.vimeo.com/"), "%s: Rahmen %s" % (was, quelle)
        await p.wait_for_timeout(300)
        c.fremd_erlaubt = False
        assert all(u.startswith("https://player.vimeo.com/") for u in c.http), "%s: %s" % (was, c.http)

    if breite < 768:
        breit = await p.evaluate("() => document.documentElement.scrollWidth - document.documentElement.clientWidth")
        assert breit <= 0, "%s: waagrechtes Scrollen (%d px)" % (was, breit)

    # Neu laden: öffnet sich ohne Passwort. Das Passwort steht nirgends im Browser.
    await p.reload()
    await expect(abschnitt).to_have_count(0, timeout=20000)
    await expect(p.locator("main")).to_contain_text(t["geheim"][0])
    speicher = await p.evaluate("() => JSON.stringify([Object.entries(sessionStorage), Object.entries(localStorage)])")
    assert t["passwort"] not in speicher, was
    assert "publisher:schluessel:" in speicher, "%s: kein Schlüssel im sessionStorage" % was
    assert not await c.k.cookies(), "%s: Cookies %s" % (was, await c.k.cookies())
    await c.ohne_fehler(was)
    await c.k.close()

    # Ein neuer Kontext (neuer Tab ohne gemeinsamen Speicher) ist wieder gesperrt.
    c = await Kontext.neu(browser, basis, breite)
    await c.p.goto(basis + t["adresse"])
    await expect(c.p.locator("section.verschluesselt")).to_be_visible()
    await c.p.wait_for_timeout(200)
    await expect(c.p.locator("section.verschluesselt")).to_have_count(1)
    await c.ohne_fehler(was + " (neuer Kontext)")
    await c.k.close()


async def offene_seite_pruefen(browser, basis, adresse, name=""):
    """Eine offene Seite: ohne Skriptfehler, ohne Verstöße, ohne fremde Quellen."""
    c = await Kontext.neu(browser, basis, 1440)
    await c.p.goto(basis + adresse)
    await expect(c.p.locator("main")).to_be_visible()
    await bilder_geladen(c.p)
    await c.ohne_fehler("%s %s" % (name, adresse))
    await c.k.close()


async def main():
    a = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    a.add_argument("ordner")
    a.add_argument("--browser", default="chromium", choices=["chromium", "webkit"])
    a.add_argument("--fotos", default=None)
    a.add_argument("--nur", default=None)
    a = a.parse_args()
    with open(os.path.join(a.ordner, "tresore.json"), encoding="utf-8") as f:
        beschreibung = json.load(f)
    themes = sorted(d for d in os.listdir(a.ordner) if os.path.isdir(os.path.join(a.ordner, d)) and re.fullmatch(r"[a-z]+", d))
    if a.nur:
        themes = [t for t in themes if t == a.nur]
    assert themes, "keine Web-Ordner in %s" % a.ordner
    if a.fotos:
        os.makedirs(a.fotos, exist_ok=True)
    async with async_playwright() as pw:
        browser = await getattr(pw, a.browser).launch()
        for theme in themes:
            with Webserver(os.path.join(a.ordner, theme)) as w:
                for t in beschreibung["tresore"]:
                    for breite in (1440, 390):
                        await tresor_pruefen(browser, w.basis, t, breite, a.fotos, "%s-%s" % (theme, t["adresse"].strip("/").replace("/", "-")))
                for adresse in beschreibung.get("offen", []):
                    await offene_seite_pruefen(browser, w.basis, adresse, theme)
            print("ok  %s" % theme, flush=True)
        await browser.close()
    print("Alle Tresore öffnen sich in %s (%d Themes)." % (a.browser, len(themes)))


if __name__ == "__main__":
    try:
        asyncio.run(main())
    except AssertionError as e:
        print("FEHLER:", e, file=sys.stderr)
        sys.exit(1)
