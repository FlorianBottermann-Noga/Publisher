"""Prüfung 0.8.3, Paket Oberfläche: Nachweise zu den Befunden OB-1 bis OB-19, TB-3 und SK-7 gegen
die Test-Attrappe (erfundene Daten, kein Server). Muster wie ablauf.py, aber eigenständig.

Aufruf:   python3 tests/oberflaeche/pruefung083.py [Teil …]   (ohne Angabe alle Teile; Fotos nach
          $PRUEFUNG083_FOTOS, sonst tests/bildschirmfotos-pruefung083)
Braucht:  Node (für werkzeuge/oberflaeche-pruefen.mjs) und Python-Playwright mit Chromium.

Geprüft wird (je Abschnitt eine Meldung „✓ …“):
  OB-3/TB-3  Fokus übersteht einen erzwungenen Neuaufbau auf einer Stichprobe aller Bausteine
             (Schalter, Auswahl, Kontrollkästchen, Krumen, Farbschema, Bloglayout, Ordnerzeile,
             Begriffslabel, Listen- und Tabellenaktionen); Tastaturbedienung mit Neuaufbauten im
             Hintergrund (alle 40 ms) ergibt dieselbe Tab-Folge wie ohne
  OB-1       Text einer Seite (ab Etappe 2c; bis dahin im Seiteneditor): Speicherfehler behält die
             Eingabe, neuer Versuch speichert sie; Konflikt mit „Aktuelle Version laden“; Schutz beim
             Verlassen
  OB-2       Website (ab 1.0.0 ohne Konten und Rollen): keine Ausnahme auf irgendeinem Website-Weg (auch
             direkt), Website › Einstellungen im Register, Veröffentlichen einer wartenden Änderung
  OB-6       Die nachgetragenen Befehle der Attrappe antworten; Ordner mit Kennung und Menü;
             Medientypfilter zeigt Ordner mit Treffern
  OB-7       Verspätete Antworten überschreiben keine neueren
  OB-8       Fehler des Browsers und Titel der Diagnose übersetzt
  OB-4       Jede Ortsangabe „A › B“ der Hilfe steht im Baum, in allen vier Sprachen
  OB-11..18  Einstellungen › Sicherung auf 390 px (bis 0.8.4 Aufgaben, danach Externe Prüfungen), Krumen
             auf dem Handy, Kontrast, Touchziele, Funktionsleiste der Projektbereiche, Vollbild der Teile,
             Dialogknöpfe in fr, Datencache, Entwürfe (Website › Einstellungen › Grunddaten)
  SK-7       Hintergrundabgleich über texte_zuletzt, volle Liste nur bei Änderung, Rückfall
  Zusätze    Fokus nach Fenstern, Esc am Zahnrad, Tabellen ohne Überstand (1440 bis 390 px),
             Achse der eingeklappten Seitenleiste
Ab 1.0.0 (Einzelplatz) entfallen OB-9 (KI-Seiten nur mit Erweiterung), Text › Teilen (Fokus nach dem
Gastzugang) und die Quellen-Gliederung (Klick nach dem Ziehen) mit ihren Funktionen.
Bricht beim ersten Fehler ab (Exitcode 1).
"""
import asyncio, functools, http.server, json, os, re, shutil, subprocess, sys, threading
from playwright.async_api import async_playwright, expect

WURZEL = os.path.abspath(os.path.join(os.path.dirname(__file__), "..", ".."))
DIST = os.path.join(WURZEL, "dist-vorschau")
# Fotos landen in PRUEFUNG083_FOTOS (sonst tests/bildschirmfotos-pruefung083); Argumente wählen Teile aus.
FOTOS = os.environ.get("PRUEFUNG083_FOTOS") or os.path.join(WURZEL, "tests", "bildschirmfotos-pruefung083")
os.makedirs(FOTOS, exist_ok=True)
# Wie Herkunft::csp_oberflaeche; die Vorschau der Attrappe hat die eigene Herkunft ('self').
CSP = "default-src 'self'; script-src 'self'; style-src 'self' 'unsafe-inline'; img-src 'self' data: blob:; font-src 'self'; connect-src 'self'; frame-src 'self'; base-uri 'none'; object-src 'none'; require-trusted-types-for 'script'; trusted-types 'none'"
SEITENWEG = re.compile(r"^/admin/(?!(gemeinsam|app)(/|$))")
DATEI = re.compile(r"\.(html|css|js|mjs|json|svg|png|jpe?g|webp|ico|woff2?|ttf|txt)$", re.I)


def bauen():
    subprocess.run(["node", os.path.join(WURZEL, "werkzeuge", "oberflaeche-pruefen.mjs")], check=True, cwd=WURZEL, stdout=subprocess.DEVNULL)


def server():
    class Handler(http.server.SimpleHTTPRequestHandler):
        def log_message(self, *a):
            pass

        def translate_path(self, path):
            roh = path.split("?", 1)[0].split("#", 1)[0]
            if re.fullmatch(r"/api/medien/[^/]+/vorschau", roh) or roh.startswith("/api/bibliothek/ordner/"):
                path = "/admin/gemeinsam/bilder/symbol.svg"
            elif SEITENWEG.match(roh) and not DATEI.search(roh.rsplit("/", 1)[-1]):
                path = "/admin/index.html"
            return super().translate_path(path)

        def do_GET(self):
            if self.path.split("?", 1)[0].startswith("/_entwurf"):
                inhalt = b"<!doctype html><html lang=\"de\"><head><meta charset=\"utf-8\"><title>Vorschau</title></head><body><p>Vorschau der Attrappe</p></body></html>"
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
    s = http.server.ThreadingHTTPServer(("127.0.0.1", 0), functools.partial(Handler, directory=DIST))
    threading.Thread(target=s.serve_forever, daemon=True).start()
    return s


def chromium():
    if not os.path.exists("/opt/pw-browsers"):
        return shutil.which("chromium") or shutil.which("chromium-browser")
    for r, _, fs in os.walk("/opt/pw-browsers"):
        for f in fs:
            if f == "chrome" and "headless" not in r:
                return os.path.join(r, f)
    return None


def schritt(text):
    print("✓ " + text, flush=True)


class Seite:
    """Eine Seite mit Fehlersammlung: Konsolenfehler und Ausnahmen lassen den Ablauf scheitern."""

    def __init__(self, p, basis):
        self.p, self.basis, self.fehler, self.erlaubt = p, basis, [], []
        p.on("pageerror", lambda e: self.fehler.append("pageerror: " + str(e)))
        p.on("console", lambda m: m.type == "error" and self.fehler.append("console: " + m.text))

    async def geh(self, weg, warte=None):
        await self.p.goto(self.basis + weg)
        await expect(self.p.locator(warte or ".pb-seitentitel").first).to_be_attached()
        await self.p.wait_for_timeout(250)

    def ohne_fehler(self, wo):
        rest = [f for f in self.fehler if not any(e in f for e in self.erlaubt)]
        assert not rest, (wo, rest)
        self.fehler.clear()

    async def foto(self, name):
        await self.p.screenshot(path=os.path.join(FOTOS, name + ".png"))

    async def neu_zeichnen(self):
        await self.p.evaluate("() => new Promise(r => { P.planen(); requestAnimationFrame(() => requestAnimationFrame(r)); })")

    async def aktiv(self):
        return await self.p.evaluate("""() => { const a = document.activeElement; if (!a || a === document.body) return 'BODY';
            return (a.getAttribute('data-k') || '') + '|' + a.tagName + '|' + (a.getAttribute('aria-label') || a.textContent || '').trim().slice(0, 40); }""")


async def neue_seite(browser, basis, **o):
    o.setdefault("viewport", {"width": 1440, "height": 900})
    k = await browser.new_context(locale="de-DE", **o)
    s = Seite(await k.new_page(), basis)
    await s.geh("/admin/?neu")
    return s


# ------------------------------------------------------------ OB-3 / TB-3
STICHPROBE = [
    # (Weg, Selektor, Beschreibung). Ab 1.0.0 statt der entfallenen Seiten (Datenschutz, Versand,
    # Sicherheit, Benutzer): ein Schalter (ab Etappe 4b der Hinweis im Fuß unter Website › Aussehen),
    # Sprache, Sicherung. Ab Etappe 6 sind Protokoll und Liste der Sicherungen eingeklappt (ihre Klappen
    # stehen hier), die Tabellenaktion kommt aus dem Papierkorb.
    ("/admin/website/aussehen/fuss", '[data-k="ws-fuss"] button.pb-schalter', "B.schalter"),
    ("/admin/einstellungen/du", "[role=radio] >> nth=1", "Sprachwahl"),
    ("/admin/website/aussehen/farben", "button.web-kind >> nth=1", "Farbschema"),
    ("/admin/website/aussehen/blog", "button.web-layout >> nth=1", "Bloglayout"),
    ("/admin/website/seiten", '[data-k="wst-runter-forschung"]', "Pfeilknopf der Seiten"),
    ("/admin/bibliothek", ".bib-zeile-haupt", "Zeile der Bibliothek"),
    # Die Kategorien stehen im Fenster „Kategorien verwalten“ (die frühere Adresse der Seite öffnet es).
    ("/admin/schreibwerkstatt/einordnung", '.kat-zeile [data-k^="tax-mehr-"]', "Menü einer Kategorie"),
    ("/admin/einstellungen/ueber", '[data-k="au-klappe"]', "Klappe des Protokolls"),
    ("/admin/einstellungen/sicherung", '[data-k="pe-sicherungen-klappe"]', "Klappe der Sicherungen"),
    ("/admin/schreibwerkstatt/texte/start", ".pb-krumen a", "Krume"),
    ("/admin/schreibwerkstatt/texte", ".pb-seitenkopf .pb-reiter-eintrag", "Chips der Texte"),
    ("/admin/schreibwerkstatt/papierkorb", ".pb-tabelle a, .pb-tabelle button", "Tabellenaktion"),
    ("/admin/hilfe", ".ph-kapitelliste .ph-kapitel-eintrag >> nth=1", "Kapitel der Hilfe"),
]


async def fokus_und_neuaufbau(s):
    for weg, sel, name in STICHPROBE:
        await s.geh(weg)
        el = s.p.locator(sel).first
        await expect(el).to_be_attached()
        await el.focus()
        vor = await s.aktiv()
        assert vor != "BODY", (name, weg, "nicht fokussierbar")
        await s.neu_zeichnen()
        nach = await s.aktiv()
        assert nach == vor, ("Fokus nach Neuaufbau verloren", name, weg, vor, nach)
    # Auslösen per Tastatur: Schalter mit Leertaste, Farbschema und Bloglayout mit Enter.
    for weg, sel, taste in [("/admin/website/aussehen/fuss", '[data-k="ws-fuss"] button.pb-schalter', "Space"), ("/admin/website/aussehen/farben", "button.web-kind >> nth=1", "Enter"),
                            ("/admin/website/aussehen/blog", "button.web-layout >> nth=1", "Enter")]:
        await s.geh(weg)
        await s.p.locator(sel).first.focus()
        vor = (await s.aktiv()).split("|")[1:]
        await s.p.keyboard.press(taste)
        await s.p.wait_for_timeout(500)
        nach = await s.aktiv()
        assert nach != "BODY" and nach.split("|")[1] == vor[0], ("Fokus nach Auslösen", weg, vor, nach)
    s.ohne_fehler("Fokus")
    schritt("OB-3: Fokus übersteht den Neuaufbau auf %d Bausteinen und nach dem Auslösen per Tastatur" % len(STICHPROBE))


async def tab_folge(s, weg, n, hintergrund):
    await s.geh(weg)
    # blur() und ein Klick auf den nicht fokussierbaren Titel definieren keinen Tab-Startpunkt.
    # Beide Folgen beginnen deshalb am selben tatsächlich fokussierten Bedienelement (ab 1.0.0 die Suche
    # oben in der Seitenleiste; das Logo gibt es dort nicht mehr).
    start = s.p.locator('nav.pb-nav [data-k="nav-suche"]')
    await expect(start).to_be_visible()
    await start.focus()
    await expect(start).to_be_focused()
    if hintergrund:
        # Wie die Hintergrundaktualisierungen (etwa der Textliste), nur viel häufiger.
        await s.p.evaluate("() => { window.__hg = setInterval(() => P.planen(), 40); }")
    folge = []
    for _ in range(n):
        await s.p.keyboard.press("Tab")
        await s.p.wait_for_timeout(60)
        folge.append(await s.aktiv())
    if hintergrund:
        await s.p.evaluate("() => clearInterval(window.__hg)")
    return folge


async def tastatur_mit_hintergrund(s):
    for weg in ["/admin/einstellungen", "/admin/website/seiten", "/admin/website/aussehen", "/admin/website/angaben", "/admin/schreibwerkstatt/einordnung"]:
        ruhig = await tab_folge(s, weg, 14, False)
        unruhig = await tab_folge(s, weg, 14, True)
        # Nach dem letzten Element verlässt Tab die Seite (BODY); das gilt in beiden Läufen gleich.
        assert unruhig.count("BODY") == ruhig.count("BODY"), (weg, ruhig, unruhig)
        assert ruhig == unruhig, ("Tab-Folge mit Hintergrundaktualisierung", weg, ruhig, unruhig)
    s.ohne_fehler("Tastatur mit Hintergrund")
    schritt("TB-3: Tab-Folge mit Neuaufbauten alle 40 ms gleich der ohne, auf fünf Seiten")


# ------------------------------------------------------------ OB-1
async def seite_speichern(s):
    """Ab Etappe 2c sind Seiten Texte: der Nachweis im Text der Seite „Über mich“ (bis dahin im
    Seiteneditor)."""
    await s.geh("/admin/schreibwerkstatt/texte/ueber", ".ta-blatt")
    feld = s.p.locator("[data-blatt] [contenteditable]").nth(1)
    stand = s.p.locator(".ta-speicher-aktionen")
    verlassen = "() => { const e = new Event('beforeunload', { cancelable: true }); window.dispatchEvent(e); return e.defaultPrevented; }"
    # Der nächste Speicherversuch scheitert wie bei einem kurzen Netzausfall.
    await s.p.evaluate("""() => { const orig = Verbindung.befehl; let einmal = true;
        Verbindung.befehl = function (n) { if (n === 'text_speichern' && einmal) { einmal = false; return Promise.reject({ code: 'netz', text: 'Der Server ist gerade nicht erreichbar.' }); }
          return orig.apply(this, arguments); }; }""")
    await feld.click()
    await s.p.keyboard.press("End")
    await s.p.keyboard.type(" Nicht verlieren.")
    await expect(stand).to_have_attribute("data-zustand", "fehler")
    await expect(feld).to_contain_text("Nicht verlieren.")
    assert await s.p.evaluate(verlassen), "kein Schutz beim Verlassen"
    await s.foto("ob1-speicherfehler")
    await expect(stand).to_have_attribute("data-zustand", "gespeichert", timeout=9000)
    gespeichert = await s.p.evaluate("() => Verbindung.befehl('text_lesen', { id: 'ueber' }).then(t => JSON.stringify(t.bloecke).includes('Nicht verlieren.'))")
    assert gespeichert, "Server hat die Eingabe nach dem neuen Versuch nicht"
    # Konflikt: Ein anderer Tab speichert dazwischen; das Fenster sagt es, „Aktuelle Version laden“
    # verwirft die eigene Eingabe bewusst.
    await s.p.evaluate("""() => window.__PUBLISHER_ATTRAPPE__.testAendern(z => { const x = z.texte.find(y => y.id === 'ueber'); x.revision += 1; x.titel = 'Über mich (anderer Tab)'; })""")
    await feld.click()
    await s.p.keyboard.press("End")
    await s.p.keyboard.type(" Verwerfen.")
    await expect(stand).to_have_attribute("data-zustand", "konflikt", timeout=5000)
    fenster = s.p.get_by_role("dialog")
    await expect(fenster).to_be_visible()
    await expect(feld).to_contain_text("Verwerfen.")
    await s.foto("ob1-konflikt")
    await fenster.get_by_role("button", name="Aktuelle Version laden").click()
    await expect(fenster).to_have_count(0)
    await expect(stand).to_have_attribute("data-zustand", "gespeichert", timeout=5000)
    await expect(feld).not_to_contain_text("Verwerfen.")
    assert not await s.p.evaluate(verlassen)
    s.erlaubt.append("409")
    s.ohne_fehler("Text einer Seite")
    s.erlaubt.clear()
    schritt("OB-1: Text einer Seite behält die Eingabe nach Speicherfehler (neuer Versuch speichert), Konflikt mit bewusster Wahl, Schutz beim Verlassen")


# ------------------------------------------------------------ OB-2
# Die Startseitenkacheln gibt es nicht mehr, eine Seite ist ein Text: Ihre alten Wege führen zur Übersicht bzw. zum
# Text der Seite und bleiben hier, damit ein altes Lesezeichen keine Ausnahme wirft; ebenso die Wege von
# Gestaltung und Blog (zu Website › Aussehen und Website › Seiten).
ALLE_WEBSITE_WEGE = ["/admin/website", "/admin/website/aussehen", "/admin/website/aussehen/farben", "/admin/website/aussehen/kopf", "/admin/website/aussehen/blog", "/admin/website/aussehen/fuss", "/admin/website/seiten", "/admin/website/seiten/start", "/admin/website/seiten/neu", "/admin/website/vorschau",
                     "/admin/website/gestaltung/themes", "/admin/website/gestaltung/farben", "/admin/website/gestaltung/logo", "/admin/website/gestaltung/kopf-fuss", "/admin/website/gestaltung/menues",
                     "/admin/website/gestaltung/startseite", "/admin/website/blog/layout", "/admin/website/kontaktformular/texte",
                     "/admin/website/kontaktformular/datenschutz", "/admin/website/webspace", "/admin/website/einstellungen/grunddaten", "/admin/website/einstellungen/zugriff",
                     "/admin/website/angaben", "/admin/website"]


async def website_wege(browser, basis):
    """OB-2 ab 1.0.0 (Einzelplatz; bis 0.8.4 je Kombination der Website-Rechte, danach je Rolle): keine
    Ausnahme auf irgendeinem Website-Weg, alle Teile der Website im Register, Veröffentlichen einer
    wartenden Änderung."""
    s = await neue_seite(browser, basis)
    await s.geh("/admin/")
    # Ab 0.25.0 aus dem Navigationsregister (P.nav.alle): Kennungen der Orte.
    pfade = await s.p.evaluate("() => P.nav.alle().map(k => k.id)")
    for kennung in ("uebersicht", "website-seiten", "website-aussehen", "website-angaben", "website-webspace", "briefkasten"):
        assert kennung in pfade, (kennung, pfade)
    for weg in ALLE_WEBSITE_WEGE:
        await s.p.goto(basis + weg)
        await s.p.wait_for_timeout(450)
        fehlerflaeche = await s.p.locator(".pb-fehlerflaeche, pre").count()
        assert not fehlerflaeche, (weg, "Ausnahme statt Seite")
        s.ohne_fehler(weg)
    # Eine wartende Änderung veröffentlichen (wie bisher nur, wenn eine wartet); ab Etappe 1 im Fenster
    # „Veröffentlichen“ oben rechts.
    await s.geh("/admin/website", '[data-k="veroeff-knopf"]')
    await s.p.locator('[data-k="veroeff-knopf"]').click()
    await expect(s.p.locator('[data-k="web-veroeffentlichen"]')).to_be_attached()
    if await s.p.locator('[data-k="web-veroeffentlichen"]').is_disabled():
        await s.p.evaluate("""() => window.__PUBLISHER_ATTRAPPE__.testAendern(z => { z.website.geaendert = new Date().toISOString(); })""")
    if not await s.p.locator('[data-k="web-veroeffentlichen"]').is_disabled():
        await s.p.locator('[data-k="web-veroeffentlichen"]').click()
        await expect(s.p.locator(".pb-toast")).to_be_visible()
        await expect(s.p.locator('[data-k="wu-zuletzt"]')).to_contain_text("Zuletzt veröffentlicht: ", timeout=5000)
    s.ohne_fehler("Veröffentlichen")
    await s.p.context.close()
    schritt("OB-2 (ab 1.0.0 ohne Rollen): Website ohne Ausnahme auf %d Wegen, alle Teile im Register, Veröffentlichen einer wartenden Änderung" % len(ALLE_WEBSITE_WEGE))


# ------------------------------------------------------------ OB-6, Bibliothek
async def attrappe_nachtrag(s):
    antworten = await s.p.evaluate("""async () => { const aus = {};
        const versuch = async (n, a) => { try { await Verbindung.befehl(n, a); aus[n] = 'ok'; } catch (f) { aus[n] = f.code; } };
        const ordner = await Verbindung.befehl('bibliothek_ordner', {});
        // begriff_farbe_setzen entfällt ab Etappe 7 mit den Farben der Kategorien.
        await versuch('bibliothek_ordner_aendern', { id: ordner[0].id, farbe: '#336699' });
        await versuch('bibliothek_ordner_verschieben', { id: ordner[1].id, eltern: ordner[0].id });
        await versuch('bibliothek_ordner_loeschen', { id: ordner[1].id });
        await versuch('bibliothek_datei_angaben', { id: 'm-karte' });
        // text_ausgeben entfällt ab 1.0.0 mit der Ausgabe (Export).
        await versuch('text_vorschaubild_setzen', { id: (await Verbindung.befehl('texte_liste', {}))[0].id, medium: 'm-karte' });
        await versuch('texte_zuletzt', { anzahl: 5 });
        aus.ordnerForm = ['id', 'eltern', 'farbe'].every(k => k in ordner[0]);  // ab 0.9.0 ohne „eigene“, ab 1.0.0 ohne „besitzer“
        return aus; }""")
    assert all(v is True or v == "ok" for v in antworten.values()), antworten
    await s.geh("/admin/?neu")
    await s.geh("/admin/bibliothek")
    await expect(s.p.locator('[data-k^="ord-menue-"]').first).to_be_visible()
    # Medientypfilter: Ordner mit Treffern zählen (Fotos und Website enthalten Bilder).
    for gruppe, ordner in [("bild", 2), ("video", 1), ("pdf", 1)]:
        await s.p.evaluate("g => { sessionStorage.clear(); P.medienFilter.merken('bibliothek', g); }", gruppe)
        await s.geh("/admin/bibliothek")
        await expect(s.p.locator('[data-k="bib-typ-leer"]')).to_have_count(0)
        n = await s.p.locator('.bib-ordner, [data-ordner]').evaluate_all("l => new Set(l.map(e => e.getAttribute('data-ordner')).filter(Boolean)).size")
        assert n == ordner, (gruppe, n)
    await s.p.evaluate("() => P.medienFilter.merken('bibliothek', 'alle')")
    s.ohne_fehler("Attrappe")
    schritt("OB-6: sechs nachgetragene Befehle und texte_zuletzt antworten, Ordner mit Kennung und Menü; Medientypfilter zeigt Ordner mit Treffern")


# ------------------------------------------------------------ OB-7
async def wettlauf(s):
    # Bis Etappe 7 mit der Dateisuche der Suchpalette (bibliothek_suchen); seitdem findet die Palette Dateien
    # ohne Anfrage im Namen. B.juengste bleibt für Briefkasten und Webspace: die ältere, spätere Antwort verfällt.
    await s.geh("/admin/")
    feld = s.p.locator('input[data-k="palette"]')
    await expect(s.p.locator('[data-k="nav-suche"]')).to_be_visible()
    await s.p.keyboard.press("Control+k")
    await expect(feld).to_be_focused()
    await feld.fill("stadtpark")
    gruppe = s.p.locator('[data-suchgruppe="dateien"]')
    await expect(gruppe.locator('[role="option"]').first).to_contain_text("Stadtpark")
    await expect(gruppe).not_to_contain_text("Standort")
    erg = await s.p.evaluate("""async () => { const aus = []; const warte = (ms, w) => new Promise(r => setTimeout(() => r(w), ms));
        B.juengste('t', warte(200, 'alt')).then(w => aus.push(w)); B.juengste('t', warte(20, 'neu')).then(w => aus.push(w)); await warte(300); return aus; }""")
    assert erg == ["neu"], erg
    await s.p.keyboard.press("Escape")
    s.ohne_fehler("Wettlauf")
    schritt("OB-7: Die Suchpalette findet Dateien im Namen; eine verspätete ältere Antwort überschreibt die neuere nicht (B.juengste)")


async def sprachen_und_kleines(s):
    await s.p.evaluate("() => Verbindung.werkstatt('werkstatt_sprache_setzen', {sprache: 'fr'})")
    await s.geh("/admin/einstellungen/ueber", ".pe-diag")
    assert await s.p.evaluate("() => P.sprache()") == "fr"
    # Die Titel folgen der Sprache; die Erläuterungen kommen vom Server und bleiben, wie sie sind. Ab
    # Etappe 6 steht nur, was nicht in Ordnung ist (hier der Ordner für Sicherungen); die Titel aller
    # Prüfungen (auch für den kopierten Bericht) kommen aus P.texte("diag").
    titel = await s.p.locator(".pe-diag .pb-einstellung-titel").all_inner_texts()
    assert [x.strip() for x in titel] == ["Dossier des sauvegardes"], titel
    titel = await s.p.evaluate("() => ['datenbank', 'schema', 'ordner', 'schluesselbund', 'sicherungsordner', 'sicherung', 'protokoll'].map(k => P.t('diag.' + k))")
    alles = " ".join(titel)
    # Ab 1.0.0 sechs Prüfungen (Datenbank, Schema, Ordner, Schlüsselbund, Sicherung, Protokoll; einstellungen.js, P.texte("diag")).
    assert "Schéma de base de données" in alles and "Dossier du site" in alles and "Trousseau" in alles and "Journal" in alles, titel
    for deutsch in ["Datenbankschema", "Ordner der Website", "Schlüsselbund", "Sicherung", "Protokoll"]:
        assert deutsch not in alles, ("Diagnose deutsch in fr", deutsch)
    fehler = await s.p.evaluate("""() => { const f = window.fetch; window.fetch = () => Promise.reject(new TypeError('x'));
        const orig = window.__PUBLISHER_ATTRAPPE__; return Promise.resolve(P.t('verb.netz')); }""")
    assert fehler == "Publisher ne répond pas pour le moment. Patiente un instant ; si cela ne suffit pas, redémarre le programme. Ce qui est déjà enregistré est conservé.", fehler
    # Dialogknöpfe nach Bedeutung, auch auf Französisch („Supprimer“ ist Entfernen, „Enregistrer“ Speichern).
    # „Speichern“ kommt aus der Bibliothek (Website › Angaben speichert sich selbst und hat keinen Knopf mehr); die
    # Texte selbst werden mitgeprüft, damit ein fehlender Schlüssel nicht als Knopf ohne Art durchgeht.
    klassen = await s.p.evaluate("""() => { const zu = () => {}; const n = B.fenster({ k: 'x83', titel: 'x', onSchliessen: zu, inhalt: [
        B.knopf({ text: P.t('zeichen.entfernen') }), B.knopf({ text: P.t('ord.speichern') }), B.knopf({ text: 'Annuler', onClick: zu }), B.knopf({ text: 'Ohne Art', art: 'warnung' })] });
        return Array.from(n.querySelectorAll('.pb-modal-innen button')).map(b => b.textContent.trim() + ':' + (b.classList.contains('pb-warnung-sanft') ? 'w' : b.classList.contains('pb-erfolg-sanft') ? 'e' : '-')); }""")
    assert klassen[0] == "Supprimer:w" and klassen[1] == "Enregistrer:e" and klassen[-1].endswith(":w") and not any(k.startswith("Annuler") for k in klassen), klassen
    await s.p.evaluate("() => Verbindung.werkstatt('werkstatt_sprache_setzen', {sprache: 'de'}).then(() => { P.zustand.sprache = 'de'; P.planen(); })")
    # Datencache: je Vorsilbe höchstens 24 Einträge, auch wenn die Antwort eines alten Schlüssels
    # zuletzt ankommt (Reihenfolge fest vorgegeben, nicht dem Zufall der Attrappe überlassen).
    n = await s.p.evaluate("""async () => { const vorher = Verbindung.befehl, offen = [], d = P.zustand.daten || {};
        Object.keys(d).forEach(k => { if (k.indexOf('t83:') === 0) delete d[k]; });  // auch bei wiederholtem Aufruf
        Verbindung.befehl = () => new Promise(r => offen.push(r));
        try { for (let i = 0; i < 40; i++) B.daten('t83:' + i, 'taxonomie_liste');
          offen.forEach((r, i) => { if (i !== 8) r([]); }); await new Promise(r => setTimeout(r, 0));
          offen[8]([]); await new Promise(r => setTimeout(r, 0));
        } finally { Verbindung.befehl = vorher; }
        return Object.keys(P.zustand.daten).filter(k => k.indexOf('t83:') === 0); }""")
    assert len(n) == 24, (len(n), n)
    # Entwurf in Website › Angaben (vorher in Mein Konto, das ab 1.0.0 entfällt, dann unter
    # Einstellungen › Grunddaten): Neuladen fragt nach, bis die Eingabe sich gespeichert hat.
    await s.geh("/admin/website/angaben", '[data-k="ws-name"]')
    assert not await s.p.evaluate("() => P.hatUngespeichertes()")
    await s.p.locator('[data-k="ws-name"]').fill("Alex Beispiel Entwurf")
    assert await s.p.evaluate("() => P.hatUngespeichertes()"), "Entwurf ohne Schutz beim Verlassen"
    await s.p.wait_for_function("() => !P.hatUngespeichertes()")
    await s.p.locator('[data-k="ws-name"]').fill("Alex Beispiel")
    await s.p.wait_for_function("() => !P.hatUngespeichertes()")
    s.ohne_fehler("Sprachen und Kleines")
    schritt("OB-8/16/17/18: Diagnose und Browserfehler auf Französisch, Dialogknöpfe nach Bedeutung, Datencache begrenzt, Entwurf mit Schutz beim Verlassen")


# ------------------------------------------------------------ SK-7 (OB-9, die KI-Seiten, entfällt ab 1.0.0)
async def abgleich(browser, basis):
    s = await neue_seite(browser, basis)
    # SK-7: Hintergrundabgleich über texte_zuletzt; die volle Liste nur bei einer Änderung. Er gilt der geladenen
    # Textliste: ab 0.25.0 auf Alle Texte (die Startseite zeigt keine Texttabelle), wie im echten Ablauf.
    await s.geh("/admin/schreibwerkstatt/texte")
    await s.p.wait_for_function("() => { const e = (P.zustand.daten || {}).texte; return e && e.status === 'ok'; }")
    befehle = []
    await s.p.evaluate("""() => { const orig = Verbindung.befehl; window.__befehle = []; Verbindung.befehl = function (n) { window.__befehle.push(n); return orig.apply(this, arguments); }; }""")
    await s.p.evaluate("() => window.dispatchEvent(new Event('focus'))")
    await s.p.wait_for_timeout(700)
    befehle = await s.p.evaluate("() => window.__befehle.splice(0)")
    assert "texte_zuletzt" in befehle and "texte_liste" not in befehle, befehle
    await s.p.evaluate("() => window.__PUBLISHER_ATTRAPPE__.testAendern(z => { z.texte[0].titel = 'Geändert 083'; z.texte[0].geaendert = new Date().toISOString(); })")
    await s.p.evaluate("() => window.dispatchEvent(new Event('focus'))")
    await s.p.wait_for_timeout(900)
    befehle = await s.p.evaluate("() => window.__befehle.splice(0)")
    assert "texte_zuletzt" in befehle and "texte_liste" in befehle, befehle
    # Ein Server ohne den Befehl: wie bisher die volle Liste.
    await s.p.evaluate("""() => window.__PUBLISHER_ATTRAPPE__.befehl('texte_zuletzt', function () { throw window.__PUBLISHER_ATTRAPPE__.fehler('unbekannt', 'Unbekannter Befehl: texte_zuletzt', null, 404); })""")
    await s.p.evaluate("() => window.dispatchEvent(new Event('focus'))")
    await s.p.wait_for_timeout(900)
    befehle = await s.p.evaluate("() => window.__befehle.splice(0)")
    assert "texte_liste" in befehle, befehle
    s.ohne_fehler("Abgleich")
    await s.p.context.close()
    schritt("SK-7: Abgleich über texte_zuletzt, volle Liste nur bei Änderung, Rückfall ohne den Befehl")


# ------------------------------------------------------------ OB-4
async def hilfe_wege(s):
    falsch = await s.p.evaluate("""() => { const aus = [];
        for (const sp of ['de', 'en', 'fr', 'es']) {
          P.zustand.sprache = sp;
          // Ab 0.25.0 aus dem Navigationsregister: je Ort die Kette der Titel, dazu die Reiter.
          const pfade = new Set(), alle = P.nav.alle(), nach = {}; alle.forEach(k => { nach[k.id] = k; });
          alle.forEach(k => { const p = []; for (let x = k; x; x = x.eltern ? nach[x.eltern] : null) p.unshift(x.titel);
            [p].concat((k.reiter || []).map(r => p.concat([r.titel]))).forEach(q => { for (let i = 0; i < q.length - 1; i++) for (let j = i + 2; j <= q.length; j++) pfade.add(q.slice(i, j).join(' › ')); }); });
          const kl = Array.from(pfade).sort((a, b) => b.length - a.length);
          // Ab 1.0.0 zeigt die Hilfe alle Kapitel (bis dahin filterte P.hilfeSichtbar Kapitel abschaltbarer Teile).
          for (const kap of P.hilfeCms[sp] || []) { const text = JSON.stringify(kap); let i = -1;
            while ((i = text.indexOf(' › ', i + 1)) >= 0) { if (!kl.some(k => { let j = -1; while ((j = text.indexOf(k, j + 1)) >= 0) if (j <= i && j + k.length >= i + 3) return true; return false; }))
              aus.push(sp + ' ' + kap.id + ': …' + text.slice(Math.max(0, i - 40), i + 40)); } } }
        P.zustand.sprache = 'de'; return aus; }""")
    assert not falsch, falsch
    # Ab 0.25.0 auch die Begriffe bis 0.24.0 (E13): Die Hilfe nennt sie nicht, nur die Suche findet sie.
    # („Einstellungen › Allgemein“ gibt es ab 1.0.0 wieder, als Gruppe der Einstellungen.)
    for wort in ["Weiterschreiben", "aus der linken Spalte", "Website › Aufbau", "Lektorat", "Erweiterung", "Mediathek", "Externe Prüfung",
                 "Nachrichtenzentrale", "Konnektoren ›"]:
        assert wort not in await s.p.evaluate("() => JSON.stringify(P.hilfeCms.de)"), wort
    schritt("OB-4: Jede Ortsangabe der Hilfe steht im Navigationsbaum (de, en, fr, es), keine entfallenen Wege mehr")


# ------------------------------------------------------------ OB-11 bis OB-15
async def handy(browser, basis):
    s = await neue_seite(browser, basis, viewport={"width": 390, "height": 844}, has_touch=True, is_mobile=True)
    # OB-11 betraf die Aufgaben (bis 0.8.4), danach die Externen Prüfungen; ab 1.0.0 (beide entfallen)
    # dieselbe Prüfung für Einstellungen › Sicherung: „Jetzt sichern“ ganz im Bild, kein Überstand.
    await s.geh("/admin/einstellungen/sicherung", '[data-k="pe-jetzt-sichern"]')
    box = await s.p.locator('[data-k="pe-jetzt-sichern"]').bounding_box()
    assert box and box["x"] >= 0 and box["x"] + box["width"] <= 390, ("OB-11 Jetzt sichern", box)
    quer = await s.p.evaluate("() => document.documentElement.scrollWidth - document.documentElement.clientWidth")
    assert quer <= 0, quer
    await s.foto("ob11-sicherung-390")
    # OB-12: Krumen-Links sind auf dem Handy kein Tab-Halt.
    await s.geh("/admin/website/aussehen")
    tabbar = await s.p.locator(".pb-krumen a").evaluate_all("l => l.map(a => a.tabIndex)")
    assert tabbar == [-1], tabbar
    # OB-14: Touchziele mindestens 44 px.
    zu_klein = []
    for weg, sel in [("/admin/schreibwerkstatt/einordnung", '.kat-zeile [data-k^="tax-mehr-"], [data-k="tax-neu-kategorie"], [data-k="tax-hinzu-kategorie"], [data-k="tax-fenster-zu"]'), ("/admin/schreibwerkstatt/texte", ":is(button, a).pb-begriffslabel, .tx-feld"), ("/admin/bibliothek", ".bib-ordner a, a.bib-ordner, .bib-zeile-haupt"),
                     ("/admin/bibliothek", '[data-k="bib-ordner-neu-knopf"], [data-k="bib-hinzu"]')]:
        await s.geh(weg)
        gemessen = await s.p.locator(sel).evaluate_all("l => l.filter(e => e.getBoundingClientRect().width > 0).map(e => { const r = e.getBoundingClientRect(); return [e.className, r.width, r.height]; })")
        # Ein Weg, der die Elemente nicht (mehr) zeigt, prüft sonst still nichts.
        assert gemessen, ("OB-14: nichts zu messen", weg, sel)
        for b in gemessen:
            if b[1] < 43.5 or b[2] < 43.5:
                zu_klein.append((weg, b))
    assert not zu_klein, zu_klein
    # Editor: Die Werkzeugleiste sitzt bündig auf der Statusleiste und überdeckt sie nicht. Vollbild steht ab
    # 1.0.0 in ihrem Menü „Mehr“ (bis dahin vorn in der Statusleiste).
    await s.geh("/admin/schreibwerkstatt/texte/t-stadtklima", ".ta-leiste")
    lage = await s.p.evaluate("""() => { const r = s => { const b = document.querySelector(s).getBoundingClientRect(); return [b.top, b.bottom]; };
        return { status: r('.ta-seite > .pb-statusleiste'), leiste: r('.ta-editor > .ta-leiste'), leisten: document.querySelectorAll('.ta-leiste').length, h: innerHeight }; }""")
    st, le = lage["status"], lage["leiste"]
    assert lage["leisten"] == 1 and abs(st[1] - lage["h"]) <= 1 and abs(le[1] - st[0]) <= 2, lage
    # Jedes Bedienelement der beiden Leisten ist mindestens 44 × 44 px groß, ebenso die Zeilen von „Mehr“.
    masse = """s => Array.from(document.querySelectorAll(s)).filter(e => e.getClientRects().length).map(e => { const r = e.getBoundingClientRect(); return [e.getAttribute('data-k') || e.className, r.width, r.height]; })"""
    ziele = await s.p.evaluate(masse, ".ta-seite :is(.ta-leiste, .pb-statusleiste) :is(button, a[href], select, input)")
    await s.p.locator('[data-k="text-band-mehr"]').click()
    await expect(s.p.locator('[data-k="text-vollbild"]')).to_be_visible()
    zeilen = await s.p.evaluate(masse, ".pb-menue [role^=menuitem]")
    assert len(ziele) >= 9 and len(zeilen) >= 8, (ziele, zeilen)
    assert not [x for x in ziele + zeilen if x[1] < 43.5 or x[2] < 43.5], ("Ziele im Editor", ziele, zeilen)
    await s.p.keyboard.press("Escape")
    await s.foto("editor-statusleiste-390")
    s.ohne_fehler("Handy")
    await s.p.context.close()
    schritt("OB-11/12/14: Einstellungen › Sicherung auf 390 px ohne Überstand, Krumen ohne Tab-Halt, Touchziele ab 44 px, die eine Werkzeugleiste bündig auf der Statusleiste des Editors")


async def kontrast(s):
    js = """() => { function lum(c){const m=c.match(/[\\d.]+/g).map(Number);const f=v=>{v/=255;return v<=0.03928?v/12.92:Math.pow((v+0.055)/1.055,2.4)};return 0.2126*f(m[0])+0.7152*f(m[1])+0.0722*f(m[2]);}
      function bg(el){while(el){const s=getComputedStyle(el);if(!/rgba\\(0, 0, 0, 0\\)|transparent/.test(s.backgroundColor))return s.backgroundColor;el=el.parentElement;}return 'rgb(255,255,255)';}
      const aus=[]; document.querySelectorAll('#app *').forEach(el=>{ if(!Array.from(el.childNodes).some(n=>n.nodeType===3&&n.textContent.trim()))return; const s=getComputedStyle(el); if(el.getClientRects().length===0||s.visibility==='hidden')return;
        if(el.closest('.web-leinwand,.web-farben-muster,[disabled],[aria-disabled=true]'))return; const a=lum(s.color),b=lum(bg(el)),k=(Math.max(a,b)+0.05)/(Math.min(a,b)+0.05);
        const gross=parseFloat(s.fontSize)>=24||(parseFloat(s.fontSize)>=18.66&&+s.fontWeight>=700); if(k<(gross?3:4.5))aus.push(k.toFixed(2)+' '+el.textContent.trim().slice(0,30)); }); return aus; }"""
    # Die frühere Adresse der Kategorien öffnet das Fenster „Kategorien verwalten“ über Alle Texte.
    for weg in ["/admin/schreibwerkstatt/einordnung", "/admin/website/angaben", "/admin/schreibwerkstatt/texte", "/admin/einstellungen/sicherung"]:
        await s.geh(weg)
        if weg.endswith("/einordnung"):
            await expect(s.p.locator('[data-k="tax-kategorien"] .kat-name').first).to_be_visible()
        await s.p.mouse.move(1, 1)
        await s.p.wait_for_timeout(300)
        l = await s.p.evaluate(js)
        assert not l, (weg, l)
    # Auch eine überfahrene Zeile (Hoverfläche) hält 4,5 : 1.
    await s.geh("/admin/schreibwerkstatt/texte")
    await s.p.locator(".tx-zeile").nth(1).hover()
    await s.p.wait_for_timeout(300)
    l = await s.p.evaluate(js)
    assert not l, ("Hover", l)
    schritt("OB-13: gedämpfter Text auf Auswahlflächen erreicht 4,5 : 1 (Kategorien, Kontaktformular, Texte, Sicherung)")


async def projektbereiche(browser, basis):
    s = await neue_seite(browser, basis)
    tid = await s.p.evaluate("() => Verbindung.befehl('texte_liste', {}).then(l => l[0].id)")
    await s.geh("/admin/schreibwerkstatt/texte/%s" % tid, ".ta-seite")
    # Ab 1.0.0 ohne Seitenkopf (bis dahin einzeilig): Der Titel steht in der Kopfzeile, die Werkzeuge in der
    # Werkzeugleiste.
    await expect(s.p.locator(".ta-seite .pb-seitenkopf")).to_have_count(0)
    await expect(s.p.locator("aside.pb-rleiste")).to_have_count(1)
    # Ab Etappe 2d hat ein Text eine Seite, den Editor (bis dahin Einordnung, Versionen, Veröffentlichung und
    # Einstellungen als Teile in der Funktionsleiste); ihre alten Wege führen in den Editor.
    for teil in ["einordnung", "versionen", "veroeffentlichen", "einstellungen"]:
        await s.geh("/admin/schreibwerkstatt/texte/%s/%s" % (tid, teil), ".ta-seite")
        await expect(s.p).to_have_url(re.compile(r"/admin/schreibwerkstatt/texte/%s$" % re.escape(tid)))
        await expect(s.p.locator(".ta-seite .pb-seitenkopf")).to_have_count(0)
        await expect(s.p.locator('[data-k="text-bereiche"]')).to_have_count(0)
        await expect(s.p.locator('[data-k="text-band"]')).to_be_visible()
    await s.foto("ob15-editor")
    # Vollbild steht unter „Mehr“; ist es an, führt ein Knopf in der Leiste zurück, ebenso Esc.
    knopf = s.p.locator('[data-k="text-vollbild"]')
    await expect(knopf).to_have_count(0)
    for zurueck in ("Klick", "Esc"):
        await s.p.locator('[data-k="text-band-mehr"]').click()
        await knopf.click()
        await expect(s.p.locator('.pb-panel[data-fokus="1"]')).to_have_count(1)
        await expect(s.p.locator('.ta-leiste [data-k="text-vollbild"]')).to_be_focused()
        if zurueck == "Klick":
            await knopf.click()
        else:
            await s.p.locator("[data-blatt] .ta-titel").click()
            await s.p.keyboard.press("Escape")
        await expect(s.p.locator('.pb-panel[data-fokus="1"]')).to_have_count(0)
    s.ohne_fehler("Projektbereiche")
    await s.p.context.close()
    # Auf dem Handy ebenso unter „Mehr“ (bis 1.0.0 vorn in der Statusleiste).
    s = await neue_seite(browser, basis, viewport={"width": 390, "height": 844})
    await s.geh("/admin/schreibwerkstatt/texte/%s" % tid, ".ta-seite")
    await expect(s.p.locator('.ta-seite .pb-statusleiste [data-k="text-vollbild"]')).to_have_count(0)
    await s.p.locator('[data-k="text-band-mehr"]').click()
    await s.p.locator('.pb-menue [data-k="text-vollbild"]').click()
    await expect(s.p.locator('.pb-panel[data-fokus="1"]')).to_have_count(1)
    s.ohne_fehler("Projektbereiche Handy")
    await s.p.context.close()
    schritt("OB-15: ein Text, eine Seite ohne Seitenkopf (alte Wege der Teile führen in den Editor), Vollbild unter „Mehr“, auch auf dem Handy; ein Klick und Esc verlassen es")


# ------------------------------------------------------------ Tabellen mit Zeilenaktion (Zusatzbefund)
async def tabellen_ueberstand(browser, basis):
    js = """() => Array.from(document.querySelectorAll('.pb-tabelle-rahmen')).filter(r => r.getBoundingClientRect().width > 0).map(r => {
        const g = r.getBoundingClientRect(), a = Array.from(r.querySelectorAll('.pb-tabelle-aktion')).map(x => x.getBoundingClientRect().right).reduce((m, x) => Math.max(m, x), 0);
        return { k: r.getAttribute('data-k'), rollt: r.scrollWidth - r.clientWidth, ueber: Math.round(a - g.right) }; }).filter(x => x.rollt > 1 || x.ueber > 1)
        .concat(Array.from(document.querySelectorAll('.pb-seiteninhalt')).filter(i => i.scrollWidth > i.clientWidth + 1).map(i => ({ k: 'pb-seiteninhalt', rollt: i.scrollWidth - i.clientWidth })))"""
    zahl = 0
    for breite in (1440, 1024, 820, 390):
        s = await neue_seite(browser, basis, viewport={"width": breite, "height": 900})
        tid = await s.p.evaluate("() => Verbindung.befehl('texte_liste', {}).then(l => l[0].id)")
        # Ab 1.0.0 statt Benutzer, Externe Prüfungen und Benachrichtigungen (entfallen): Sicherung, Papierkorb
        # (ab Etappe 2c ohne die Seitenliste der Website).
        for weg in ["/admin/", "/admin/schreibwerkstatt/texte", "website", "/admin/einstellungen/sicherung", "/admin/schreibwerkstatt/papierkorb",
                    "/admin/schreibwerkstatt/texte/%s/versionen" % tid]:
            if weg == "website":
                # Ab 1.0.0 der Chip „Beiträge“ derselben Liste (bis dahin der Reiter „Website-Beiträge“).
                await s.geh("/admin/schreibwerkstatt/texte")
                await s.p.locator('[data-k="tx-art-beitraege"]').click()
                await expect(s.p.locator('[data-k="tx-art-beitraege"]')).to_have_attribute("aria-pressed", "true")
                await expect(s.p.locator('[data-k="tx-tabelle"]')).to_be_visible()
            else:
                await s.geh(weg)
            await s.p.wait_for_timeout(300)
            zahl += await s.p.locator(".pb-tabelle-rahmen").count()
            l = await s.p.evaluate(js)
            assert not l, (breite, weg, l)
        s.ohne_fehler("Tabellen %d" % breite)
        await s.p.context.close()
    schritt("Zusatz: Zeilenaktionen ragen in keiner Tabelle über (1440, 1024, 820, 390 px; %d Tabellen, auch Alle Texte › Beiträge)" % zahl)


# ------------------------------------------------------------ Fokus nach dem Schließen eines Fensters (Zusatzbefund)
async def fenster_fokus(s):
    # Der erste Text der Liste (ab 1.0.0 ohne Konten).
    tid = await s.p.evaluate("() => Verbindung.befehl('texte_liste', {}).then(l => l[0].id)")
    # Ab Etappe 2d in einem eigenen Fenster, ab 1.0.0 „Mehr“ › „Versionen“; das Schließen einer Version führt
    # dorthin zurück.
    await s.geh("/admin/schreibwerkstatt/texte/%s" % tid, '[data-k="text-band-mehr"]')
    await s.p.locator('[data-k="text-band-mehr"]').click()
    await s.p.locator('[data-k="text-band-versionen"]').click()
    knopf = s.p.locator('[data-k^="text-version-ansehen-"]').first
    await expect(knopf).to_be_visible()
    k = await knopf.get_attribute("data-k")
    for wie in ("Esc", "X", "daneben"):
        await knopf.focus()
        await s.p.keyboard.press("Enter")
        await expect(s.p.locator(".text-version-lese")).to_have_count(1)
        await s.p.wait_for_function("() => document.activeElement && document.activeElement.closest('.pb-modal')")
        if wie == "Esc":
            await s.p.keyboard.press("Escape")
        elif wie == "X":
            await s.p.locator(".pb-modal-leiste button[aria-label]").last.click()
        else:
            await s.p.mouse.click(5, 300)
        await expect(s.p.locator(".text-version-lese")).to_have_count(0)
        await expect(s.p.locator('[data-k="text-versionen"]')).to_be_visible()
        await s.p.wait_for_function("k => document.activeElement && document.activeElement.getAttribute('data-k') === k", arg=k)
    await s.p.keyboard.press("Escape")
    await expect(s.p.locator(".pb-modal")).to_have_count(0)
    assert await s.p.evaluate("() => document.activeElement && document.activeElement.getAttribute('data-k')") == "text-band-mehr"
    s.ohne_fehler("Fenster")
    schritt("Zusatz: Nach Esc, X oder Klick daneben steht der Fokus wieder auf dem Auslöser des Fensters (Text › Versionen › Ansehen)")


# ------------------------------------------------------------ Eingeklappte Seitenleiste (Zusatzbefund)
async def seitenleiste_achse(s):
    await s.geh("/admin/", ".pb-nav-klappe")
    if not await s.p.evaluate("() => !!document.querySelector('.pb-nav[data-zu=\"1\"]')"):
        await s.p.locator(".pb-nav-klappe").click()
    await expect(s.p.locator('.pb-nav[data-zu="1"]')).to_have_count(1)
    # Ab 1.0.0 ohne Heute und ohne Konto: die Bereiche, im Fuß Einstellungen, Papierkorb und Hilfe, der Klappknopf.
    mitten_js = """() => Array.from(document.querySelectorAll('.pb-nav-liste > .pb-nav-eintrag > i, .pb-nav-fuss > .pb-nav-eintrag > i, .pb-nav-klappe'))
        .filter(e => e.getBoundingClientRect().width > 0).map(e => { const r = e.getBoundingClientRect(); return [e.className, r.left + r.width / 2]; })"""
    mitten = await s.p.evaluate(mitten_js)
    assert len(mitten) >= 5, mitten
    achse = mitten[0][1]
    assert all(abs(x - achse) <= 1 for _, x in mitten), mitten
    # Ab 0.25.0 steht unten der Knopf „Einstellungen“ (öffnet das Flyout): eingeklappt nur sein Symbol mit
    # title (bis 0.24.0 ein Link zur Übersicht, darin eine eigene Leiste der Einstellungen).
    einst = s.p.locator('.pb-nav-fuss > [data-k="nav-einst"]')
    await expect(einst).to_have_count(1)
    assert await einst.evaluate("""e => [e.tagName, e.getAttribute('aria-haspopup'), e.getAttribute('aria-controls'), e.getAttribute('title'),
        e.querySelectorAll(':scope > i').length, getComputedStyle(e.querySelector('.pb-nav-text')).display]""") == ["A", None, None, "Einstellungen", 1, "none"]
    # In den Einstellungen bleibt die eingeklappte Leiste dieselbe, auf derselben Achse.
    await s.geh("/admin/einstellungen")
    await expect(s.p.locator('.pb-nav[data-zu="1"]')).to_have_count(1)
    await expect(einst).to_have_attribute("data-an", "1")
    nachher = await s.p.evaluate(mitten_js)
    assert len(nachher) == len(mitten) and all(abs(x - achse) <= 1 for _, x in nachher), nachher
    await s.p.locator(".pb-nav-klappe").click()
    await expect(s.p.locator('.pb-nav[data-zu="1"]')).to_have_count(0)
    s.ohne_fehler("Seitenleiste")
    schritt("Zusatz: Eingeklappte Seitenleiste mit allen Symbolen der ersten Ebene, dem Knopf Einstellungen und dem Klappknopf auf einer Achse (±1 px), auch in den Einstellungen")


# ------------------------------------------------------------ Esc in Menüs mit Tastenfang (Zusatzbefund)
async def werkzeuge_kleben(browser, basis):
    """Niedrige Fenster (Zoom 200 %) und Handy: Beim Rollen bleibt die Zeile der Werkzeuge oben stehen,
    auch seit sie in der Funktionsleiste steht (OBERFLAECHE.md › B.seite › Bildlauf); in der Hilfe die
    Zeile mit Suche und „Kapitel“, die dort zum Inhalt gehört."""
    js = """([sel, hoch]) => { const s = document.querySelector('.pb-seite');
        // Eine Seite, die sonst nicht rollt (die Vorschau der Website), bekommt Höhe.
        const st = document.createElement('style'); st.textContent = hoch ? '.pb-seite-koerper { min-height: 3000px !important; }' : ''; document.head.appendChild(st);
        s.scrollTop = 600;
        const w = document.querySelector(sel), r = e => e.getBoundingClientRect();
        const m = { gerollt: s.scrollTop, seite: r(s).top, werkzeuge: w ? r(w).top : null }; st.remove(); return m; }"""
    for vp, touch in (((720, 450), False), ((390, 844), True)):
        s = await neue_seite(browser, basis, viewport={"width": vp[0], "height": vp[1]}, has_touch=touch, is_mobile=touch)
        # Bis 1.0.0 an Alle Texte geprüft; dort stehen statt Werkzeugen jetzt Chips neben dem Titel.
        for weg, sel, hoch in (("/admin/hilfe", ".ph-leiste", False), ("/admin/website/vorschau", ".pb-seitenkopf > .pb-werkzeuge", True)):
            await s.geh(weg, sel)
            await s.p.wait_for_timeout(300)
            m = await s.p.evaluate(js, [sel, hoch])
            assert m["gerollt"] > 150 and m["werkzeuge"] is not None and abs(m["werkzeuge"] - m["seite"]) <= 1, (vp, weg, m)
        s.ohne_fehler("Werkzeuge kleben")
        await s.p.context.close()
    schritt("Zusatz: Werkzeuge der Funktionsleiste bleiben beim Rollen oben (720 × 450 und 390 px; Suche der Hilfe, Website › Vorschau; ab Etappe 2c ohne den Seiteneditor, ab 1.0.0 ohne Alle Texte, das keine Werkzeugzeile mehr hat)")


async def kopf_drittel(browser, basis):
    """Es klebt höchstens ein Drittel der Fensterhöhe (Entscheidung zu 0.8.3). Ist der Kopf ab den Werkzeugen
    höher, klebt nichts (Stufe „aus“): Der Kopf rollt mit, die Reihenfolge bleibt; sonst klebt er wie
    bisher (Texte, Website). Bis 0.8.4 zeigten die Aufgaben, danach die Benachrichtigungen auf 320 × 640
    die Stufe „aus“; beide entfallen. Ab 1.0.0 darf Einstellungen › Sicherung (ab Etappe 6 die eine Seite
    der Einstellungen) jede der beiden Stufen haben, mit „aus“ muss ihr Kopf mitrollen. Der Editor hat ab 1.0.0
    keinen Seitenkopf: Dort klebt nichts."""
    js = """() => { const k = document.querySelector('.pb-seitenkopf');
        if (!k) return { stufe: null, block: 0, h: innerHeight };
        const cs = getComputedStyle(k);
        return { stufe: k.getAttribute('data-kleben'), block: cs.position === 'sticky' ? k.getBoundingClientRect().height + parseFloat(cs.top) : 0, h: innerHeight }; }"""
    gerollt = """() => { const st = document.createElement('style'); st.textContent = '.pb-seite-koerper { min-height: 3000px !important; }'; document.head.appendChild(st);
        const s = document.querySelector('.pb-seite'); s.scrollTop = 600; const k = document.querySelector('.pb-seitenkopf').getBoundingClientRect();
        const m = { gerollt: s.scrollTop, seite: s.getBoundingClientRect().top, kopfUnten: k.bottom }; st.remove(); return m; }"""
    for vp, touch in (((390, 844), True), ((320, 640), True), ((720, 450), False)):
        s = await neue_seite(browser, basis, viewport={"width": vp[0], "height": vp[1]}, has_touch=touch, is_mobile=touch)
        erwartet = {"/admin/einstellungen/sicherung": (None, "aus"), "/admin/schreibwerkstatt/texte": (None,), "/admin/schreibwerkstatt/texte/start": (None,)}
        for weg, stufen in erwartet.items():
            await s.geh(weg)
            await s.p.wait_for_timeout(300)
            m = await s.p.evaluate(js)
            assert m["block"] <= m["h"] / 3 + 0.5 and m["stufe"] in stufen, (vp, weg, "klebt mehr als ein Drittel oder falsche Stufe", m)
            if m["stufe"] == "aus":
                g = await s.p.evaluate(gerollt)
                assert g["gerollt"] > 150 and g["kopfUnten"] <= g["seite"] + 0.5, (vp, weg, "Kopf rollt mit", g)
        s.ohne_fehler("Kopf höchstens ein Drittel")
        await s.p.context.close()
    schritt("Zusatz: Klebender Kopf höchstens ein Drittel der Fensterhöhe; ein Kopf mit Stufe „aus“ rollt ganz mit (390 × 844, 320 × 640, 720 × 450)")


# Ab 1.0.0 entfallen teilen_fokus (Text › Teilen, Gastzugang) und klick_nach_ziehen (Quellen-Gliederung)
# mit ihren Funktionen.


# Nachgestellte Bildschirmtastatur (Headless-Chromium blendet keine ein): ein eigener visualViewport,
# dessen Höhe um die Tastatur kleiner ist (wie TASTATUR_JS in ablauf.py, ohne die graue Fläche).
TASTATUR = """(() => { const ziel = new EventTarget(); let t = 0;
  const vv = { get width() { return innerWidth; }, get height() { return innerHeight - t; }, offsetTop: 0, offsetLeft: 0, pageTop: 0, pageLeft: 0, scale: 1,
    addEventListener: (...a) => ziel.addEventListener(...a), removeEventListener: (...a) => ziel.removeEventListener(...a), dispatchEvent: e => ziel.dispatchEvent(e) };
  Object.defineProperty(window, 'visualViewport', { configurable: true, get: () => vv });
  window.__tastatur = px => { t = px; ziel.dispatchEvent(new Event('resize')); }; })();"""


async def marke_im_blick(browser, basis):
    """Editor auf dem Handy mit offener Tastatur: Die Schreibmarke steht nach dem Antippen und beim Tippen
    zwischen dem oberen Rand (ab 1.0.0 ohne Seitenkopf; bis dahin der Kopf mit den Bausteinen, davor eine
    eigene Werkzeugzeile) und der (umgebrochenen) Formatierung unten."""
    mess = """() => { const r = getSelection().getRangeAt(0).getBoundingClientRect(), b = s => document.querySelector(s).getBoundingClientRect(), k = document.querySelector('.ta-seite > .pb-seitenkopf');
        return { marke: [r.top, r.bottom], oben: k ? Math.max(0, k.getBoundingClientRect().bottom) : 0, unten: b('.ta-editor > .ta-leiste').top }; }"""
    for breite, hoehe, tast in ((390, 844, 330), (320, 640, 260)):
        k = await browser.new_context(locale="de-DE", viewport={"width": breite, "height": hoehe}, has_touch=True, is_mobile=True)
        await k.add_init_script(TASTATUR)
        s = Seite(await k.new_page(), basis)
        await s.geh("/admin/?neu")
        await s.geh("/admin/schreibwerkstatt/texte/t-stadtklima", ".ta-blatt .ta-p")
        await s.p.locator(".ta-blatt .ta-p").nth(5).tap()
        await s.p.evaluate("px => __tastatur(px)", tast)
        await expect(s.p.locator("html")).to_have_attribute("data-tastatur", "1")
        for text in ("", " Unterwegs ergänzt.", " Noch ein ganzer Satz, damit die Zeile sicher umbricht und weiterläuft."):
            if text:
                await s.p.keyboard.type(text)
            await s.p.wait_for_timeout(150)
            m = await s.p.evaluate(mess)
            assert m["marke"][0] >= m["oben"] - 0.5 and m["marke"][1] <= m["unten"] + 0.5, (breite, text, m)
        s.ohne_fehler("Schreibmarke im Blick")
        await k.close()
    schritt("Zusatz: Schreibmarke bei offener Tastatur zwischen Werkzeugen und Formatierung, auch beim Tippen (390 und 320 px)")


async def zahnrad_esc(s):
    await s.geh("/admin/schreibwerkstatt/texte", '[data-k^="tx-mehr-"]')
    knopf = s.p.locator('[data-k^="tx-mehr-"]').first
    k = await knopf.get_attribute("data-k")
    await knopf.click()
    await expect(s.p.locator("[role=menu]")).to_have_count(1)
    await s.p.keyboard.press("Escape")
    await expect(s.p.locator("[role=menu]")).to_have_count(0)
    assert await s.p.evaluate("() => document.activeElement && document.activeElement.getAttribute('data-k')") == k
    s.ohne_fehler("Zahnrad")
    schritt("Zusatz: Das Menü ⋯ der Texte (bis 0.24 Zahnrad) schließt mit Esc, der Fokus bleibt am Knopf")


async def main():
    bauen()
    srv = server()
    basis = "http://127.0.0.1:%d" % srv.server_address[1]
    async with async_playwright() as pw:
        start = {}
        pfad = chromium()
        if pfad:
            start["executable_path"] = pfad
        browser = await pw.chromium.launch(**start)
        try:
            # Einzelne Teile lassen sich beim Arbeiten mit ihrem Namen aufrufen (python3 pruefung083.py handy).
            wahl = set(sys.argv[1:])
            def soll(f):
                return not wahl or f.__name__ in wahl
            einzeln = [fokus_und_neuaufbau, tastatur_mit_hintergrund, seite_speichern, wettlauf, hilfe_wege, kontrast, sprachen_und_kleines, zahnrad_esc, fenster_fokus, seitenleiste_achse]
            if any(soll(f) for f in einzeln + [attrappe_nachtrag]):
                s = await neue_seite(browser, basis)
                for f in einzeln:
                    if soll(f):
                        await f(s)
                if soll(attrappe_nachtrag):
                    await s.geh("/admin/?neu")
                    await attrappe_nachtrag(s)
                await s.p.context.close()
            for f in [website_wege, abgleich, handy, projektbereiche, tabellen_ueberstand, werkzeuge_kleben, kopf_drittel, marke_im_blick]:
                if soll(f):
                    await f(browser, basis)
        finally:
            await browser.close()
            srv.shutdown()
    print("Prüfung 0.8.3 (Oberfläche) bestanden.", flush=True)


if __name__ == "__main__":
    try:
        asyncio.run(main())
    except AssertionError as e:
        import traceback
        traceback.print_exc()
        print("✗ " + str(e), file=sys.stderr, flush=True)
        sys.exit(1)
