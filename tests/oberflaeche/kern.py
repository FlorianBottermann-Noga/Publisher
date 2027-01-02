"""Kernablauf im Browser gegen einen frischen echten Publisher-Prüfserver (Pflichtteil der CI).

Aufruf:   python3 tests/oberflaeche/kern.py <Adresse> [--ordner <Wurzel>] [--fotos <Ordner>]
                                           [--nur website|bibliothek|bildmatrix|briefkasten] [--browser chromium|webkit]
                                           [--ab <teil>] [--webspace <Ordner>]
Der Prüfserver (src/bin/pruefserver.rs, nur mit `--features pruefserver`) öffnet die Werkstatt in einem
leeren Ordner und lauscht auf 127.0.0.1, z. B. `publisher-pruefserver <ordner> 8095`;
werkzeuge/browserablauf.sh startet ihn und diesen Ablauf. `--ordner` nennt die Wurzel der Werkstatt,
damit der Ablauf auch die Dateien prüft (der Schlüssel steht nirgends). Die Web-Engines der Werkstatt
sind WebView2 (Chromium) und WebKit; `--browser webkit` spielt denselben Ablauf in WebKit (docs/UMBAU.md 4.4).

Ab 1.0.0 ist Publisher ein Programm für eine Person (docs/UMBAU.md 3.2): keine Konten, keine Anmeldung,
kein zweiter Faktor, keine Sitzung. Ändernde Anfragen der Oberfläche tragen nur den Kopf
`X-Publisher-Api: 1`. Abnahme von Phase 1 (docs/UMBAU.md 7 und 12.1): Schreiben, Bibliothek und
Website-Entwurf, beginnend mit einem leeren Ordner.

Klein und repräsentativ:
  1. Einrichtung im leeren Ordner: Fachbefehle antworten mit 409 `keine_website`, die Oberfläche
     beginnt mit der Grundeinrichtung (Name, Zustimmung; Name, Anrede und Zustimmung stehen danach in
     werkstatt.json), legt still die erste Website nach dem Namen an und zeigt den
     Wiederherstellungsschlüssel genau einmal; er steht danach weder in einer Antwort noch in einer
     Datei der Werkstatt. Danach die leere Schreibwerkstatt mit Gruß und ohne Website; der Schalter unter
     Alle Texte schaltet sie ein und legt die ersten Seiten an. Die Adresse kommt über die Grunddaten. Dann das Backend ohne Anmeldung: keine Spur von Konto oder Anmeldung, eine
     ändernde Anfrage ohne `X-Publisher-Api` lehnt der Server ab (403); Theme „Sentimental“ im
     Schema „klar“ und die erste Veröffentlichung für die Teile, die einen veröffentlichten Stand
     brauchen.
  2. Editorabläufe je Fassung (editor.py: Überschriften, Tastatur und Seiten im Drucklayout;
     editor_070.py bis editor_082.py: Formate, Fußnoten, Menügrenzen, flache Navigation, Suche,
     Begriff-Farben, Projektbereiche, Ordnernavigation), jeder mit eigener Meldung
  3. Website und Veröffentlichung (website_echt.py): Übersicht mit „Zur Website“ und „Veröffentlichen“,
     Seiten als Liste, Editor, Veröffentlichen über die Oberfläche, öffentliche Startseite, Löschen mit
     „Rückgängig“. `--nur website` spielt nach Schritt 1 nur diesen Teil.
  4. Prüfung 0.8.3 (pruefung083_echt.py): Text einer Seite nach einem Netzfehler, Fokus über
     Neuaufbau und nach Fenstern, Projektbereiche, Abgleich der Seitenleiste mit texte_zuletzt
  5. Öffentliche Theme-Navigation: ein veröffentlichter Text in allen sechs Themes, als Besucher
     der erzeugten Website (in der Herkunft der Vorschau) bei 1440 und 390 px (Kopfmenü mit Maus,
     schmal mit der Tastatur), Seitenwege, Textseite, keine fremden Quellen und keine Skript- oder
     CSP-Fehler
  6. Verschlüsselter Beitrag (E12): in der statischen Website, wie die Werkstatt sie gebaut hat
     (braucht `--ordner`), im Blog Titel und Zeichen ohne Inhalt, Passwortfenster, falsches Passwort
     abgewiesen, richtiges öffnet im Browser, 1440 und 390 px (statik_tresor.py)
  7. Suche (E19): Menüpunkt „Suche“ über die Oberfläche, in der statischen Website Treffer ohne
     Unterschied von Akzenten, der geschützte Beitrag aus 6. nur mit Titel und Zeichen, `?q=` nach dem
     Neuladen, 1440 und 390 px
  8. Bibliothek (bibliothek_echt.py): Hochladen über die Oberfläche, Erkennung am Inhalt (nicht an
     der Endung), Vorschaubild aus dem Kern, gleiche Bytes ohne zweiten Eintrag, Suche im Namen (nicht
     im Inhalt), Papierkorb, Wiederherstellen und endgültig Löschen. `--nur bibliothek` spielt nach
     Schritt 1 nur diesen Teil.
  9. Bildmatrix (bildmatrix_echt.py, Etappe 3 von docs/VEREINFACHUNG.md, E30): jeder Baustein auf
     einer Seite und in einem Beitrag, je Theme bei 390, 768 und 1440 px; Fotos und Übersicht in
     <fotos>/bildmatrix/. `--nur bildmatrix` spielt nach Schritt 1 nur diesen Teil.
  10. Webspace und Briefkasten (briefkasten_echt.py, Abnahme von Phase 3, docs/UMBAU.md 12.3), nur mit
     `--webspace` (dem Ordner, den der Prüfserver mit `--webspace` anlegt): Einrichten über die
     Oberfläche gegen SFTP im Test, Hochladen, Veröffentlichen mit Kontaktformular und Probe, eine
     Nachricht als Besucher über das echte Formular, Abholen und Lesen. `--nur briefkasten` spielt
     nach Schritt 1 nur diesen Teil.
Entfallen ab 1.0.0: Einrichtung mit Pflicht-Zweitfaktor, zwei Konten mit Rollen, Gastzugang mit
Prüfansicht, zweiter Faktor auf dem Handy, Konnektoren, Dienste, Erweiterung mit Seiten, Heute.
`--ab <teil>` (editor, editor_070 … editor_082, website, pruefung083, themes, beitragsschutz,
suche, bibliothek, bildmatrix, briefkasten) beginnt nach Schritt 1 mit diesem Teil, zum Eingrenzen eines Fehlers; die CI spielt alles.
Bricht beim ersten Fehler ab (Exitcode 1). Skript- und Serverfehler im Browser lassen ihn
scheitern, außer an Stellen, an denen der Ablauf eine Ablehnung ausdrücklich erwartet.
"""
import argparse, asyncio, json, os, re, ssl, sys, urllib.error, urllib.request
import shutil
from fotos import foto, vom_foto
from playwright.async_api import async_playwright, expect

WURZEL = os.path.abspath(os.path.join(os.path.dirname(__file__), "..", ".."))
# Wurzel der Werkstatt des Prüfservers (`--ordner`), für die Teile, die auch Dateien prüfen.
ORDNER = None


def argumente():
    a = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    a.add_argument("adresse", help="z. B. http://127.0.0.1:8095")
    a.add_argument("--fotos", default=os.path.join(WURZEL, "tests", "bildschirmfotos-kern"))
    a.add_argument("--ordner", help="Wurzel der Werkstatt des Prüfservers (prüft die Dateien)")
    a.add_argument("--nur", choices=["website", "bibliothek", "bildmatrix", "briefkasten"], help="nur Einrichtung und Backend (Schritt 1) und diesen Teil")
    a.add_argument("--webspace", help="Ordner des Test-Webspace (publisher-pruefserver --webspace); ohne ihn entfällt Teil 9")
    a.add_argument("--browser", choices=["chromium", "webkit"], default="chromium")
    a.add_argument("--ab", help="erst mit diesem Teil beginnen (nach Schritt 1; zum Eingrenzen, nicht für die CI)")
    return a.parse_args()


def chromium():
    """Lokal (Container mit vorinstalliertem Chromium) dieses, in der CI das von Playwright."""
    if os.environ.get("CI"):
        return None
    if not os.path.exists("/opt/pw-browsers"):
        return shutil.which("chromium") or shutil.which("chromium-browser")
    for r, _, fs in os.walk("/opt/pw-browsers"):
        for f in fs:
            if f == "chrome" and "headless" not in r:
                return os.path.join(r, f)
    return None


def schritt(text):
    print("✓ " + text, flush=True)


class OhneUmleitung(urllib.request.HTTPRedirectHandler):
    def redirect_request(self, *a, **k):
        return None


def holen(url, koepfe=None, daten=None):
    """(Status, Köpfe in Kleinschreibung, Inhalt) ohne Umleitungen zu folgen; mit `daten` als POST."""
    teile = [OhneUmleitung]
    if url.startswith("https://127.0.0.1:"):
        # Die WebKit-Vorschau des Prüfservers (--vorschau-https) trägt ein Wegwerfzertifikat für 127.0.0.1.
        teile.append(urllib.request.HTTPSHandler(context=ssl._create_unverified_context()))
    op = urllib.request.build_opener(*teile)
    try:
        r = op.open(urllib.request.Request(url, data=daten, headers=koepfe or {}), timeout=15)
        return r.status, {k.lower(): v for k, v in r.headers.items()}, r.read()
    except urllib.error.HTTPError as e:
        return e.code, {k.lower(): v for k, v in e.headers.items()}, e.read()


class Browser:
    """Ein Browserkontext mit Fehlersammlung: HTTP-Fehler, Skriptfehler, Konsolenfehler."""

    def __init__(self, kontext, seite, name, fotos):
        self.k, self.p, self.name, self.fotos = kontext, seite, name, fotos
        self.fehler, self.erlaubt = [], []
        seite.on("response", self._antwort)
        seite.on("pageerror", lambda e: None if Browser._abgebrochen(seite, e) else self.fehler.append("Skriptfehler: " + str(e)))
        seite.on("console", lambda m: self.fehler.append("Konsole: " + m.text + Browser._ort(m))
                 if m.type == "error" and "Failed to load resource" not in m.text and not vom_foto(m) else None)

    @staticmethod
    def _abgebrochen(seite, e):
        """WebKit meldet eine eigene Anfrage, die beim Neuladen oder Wechsel der Seite abbricht, als Fehler
        der Seite („… /api/befehl due to access control checks.“). Die Oberfläche fängt den Abbruch selbst
        ab (netzFehler in verbindung.js). Nur genau diese Meldung, nur in WebKit."""
        return seite.context.browser.browser_type.name == "webkit" and str(e).endswith("/api/befehl due to access control checks.")

    @staticmethod
    def _ort(m):
        """Wo die Meldung entstand (Adresse und Zeile), damit ein Fehler aus der CI zu finden ist."""
        o = m.location or {}
        return " [%s:%s]" % (o.get("url"), o.get("lineNumber")) if o.get("url") else ""

    def _antwort(self, r):
        if r.status < 400 or any(re.search(m, r.url) and r.status == s for m, s in self.erlaubt):
            return
        # Bei einem Befehl den Namen dazu: Alle Befehle gehen an dieselbe Adresse, und ohne den Namen
        # sagt ein Fehler in der CI nicht, welcher es war.
        name = re.search(r'^\s*\{\s*"name"\s*:\s*"([A-Za-z0-9_]{1,80})"', r.request.post_data or "")
        self.fehler.append("HTTP %d %s %s%s" % (r.status, r.request.method, r.url, " (%s)" % name.group(1) if name else ""))

    def erwarte(self, muster, status):
        self.erlaubt.append((muster, status))

    def ohne_fehler(self, wo):
        assert not self.fehler, "%s (%s): %s" % (wo, self.name, self.fehler[:5])

    async def foto(self, name):
        await foto(self.p, os.path.join(self.fotos, "%s-%s.png" % (self.name, name)))

    async def befehl(self, name, argumente=None):
        """Ein Befehl über die Verbindung der geöffneten Oberfläche (für Prüfungen neben der Oberfläche)."""
        return await self.p.evaluate("([n, a]) => Verbindung.befehl(n, a).then(r => ({ok: r}), f => ({fehler: f}))",
                                     [name, argumente or {}])


SCHLUESSEL = re.compile(r"AGE-SECRET-KEY-1[0-9A-Z]{58}")


async def werkstatt_stand(p):
    return await p.evaluate("() => Verbindung.werkstatt('werkstatt_stand', {})")


async def einrichtung(b, basis, ordner):
    """1. Die Einrichtung im leeren Ordner (docs/UMBAU.md 12.1): Grundeinrichtung mit Name und
    Zustimmung zu den Rechtstexten, dann der Wiederherstellungsschlüssel genau einmal; danach ist die
    erste Website (nach dem Namen) offen, und die Oberfläche beginnt in der Schreibwerkstatt."""
    p = b.p
    # Ohne Website gibt es keine Fachbefehle, nur die der Werkstatt.
    roh = json.dumps({"name": "website_lesen", "argumente": {}}).encode()
    st, _, inhalt = holen(basis + "/api/befehl", {"Content-Type": "application/json", "X-Publisher-Api": "1"}, roh)
    assert st == 409 and json.loads(inhalt)["code"] == "keine_website", ("Fachbefehl ohne Website", st, inhalt)
    # Ein tiefer Link führt ebenfalls zur Einrichtung.
    await p.goto(basis + "/admin/website")
    await expect(p.locator('[data-k="wk-einrichtung"]')).to_be_visible()
    await expect(p).to_have_url(basis + "/admin/")
    s = await werkstatt_stand(p)
    assert not s["eingerichtet"] and s["websites"] == [] and s["offen"] is None, s
    assert not s["zugestimmt"] and s["zustimmung"] is None and s["datenordnerWaehlbar"], s
    await expect(p.locator('[data-k="wk-ein-name"]')).to_be_focused()
    await p.locator('[data-k="wk-ein-name"]').fill("Alex Beispiel")
    await p.locator('[data-k="wk-ein-zustimmung"]').check()
    await b.foto("einrichtung")
    await p.locator('[data-k="wk-ein-weiter"]').click()

    schl = p.locator('[data-k="wk-schluessel"]')
    # Die Einrichtung leitet die Schlüssel absichtlich langsam ab; im Debug-Bau auf einem ausgelasteten
    # Runner dauerte das schon gut 5 Sekunden (die übliche Wartezeit).
    await expect(schl).to_be_visible(timeout=30000)
    await expect(p.locator('[data-k="wk-ein-schluessel-kopieren"]')).to_be_focused()
    geheim = re.sub(r"\s", "", await p.locator('[data-k="wk-ein-schluessel-wert"]').inner_text())
    assert SCHLUESSEL.fullmatch(geheim), "kein Wiederherstellungsschlüssel"
    s = await werkstatt_stand(p)
    assert s["eingerichtet"] and s["offen"] == "alex-beispiel", s
    assert re.fullmatch(r"[0-9a-f]{4}( [0-9a-f]{4}){3}", s["schluessel"] or ""), s
    await expect(schl.locator(".wk-fp")).to_contain_text("Schlüsselkennung " + s["schluessel"])
    # Der Kern behält den Schlüssel nicht: kein Stand, keine Liste der Sicherungen, kein Browser-Speicher.
    assert geheim not in json.dumps(s), "Schlüssel im Stand der Werkstatt"
    sl = await b.befehl("sicherung_liste")
    assert "ok" in sl and geheim not in json.dumps(sl), sl
    assert sl["ok"]["schluessel"] == s["schluessel"], (sl["ok"], s["schluessel"])
    gespeichert = await p.evaluate("() => [localStorage, sessionStorage].map(s => Object.keys(s).map(k => k + '=' + s.getItem(k)).join(' ')).join(' ')")
    assert geheim not in gespeichert, "Schlüssel im Speicher des Browsers"
    if ordner:
        for wurzel, _, dateien in os.walk(ordner):
            for d in dateien:
                if wurzel == ordner and d == "werkstatt.sperre":
                    # Unter Windows sperrt das System die Datei auch fürs Lesen; sie bleibt leer.
                    assert os.path.getsize(os.path.join(wurzel, d)) == 0, "Sperre nicht leer"
                    continue
                with open(os.path.join(wurzel, d), "rb") as f:
                    assert geheim.encode() not in f.read(), ("Schlüssel in einer Datei", os.path.join(wurzel, d))
        with open(os.path.join(ordner, "werkstatt.json"), encoding="utf8") as f:
            w = json.load(f)
        assert w["sprache"] == "de" and w["zuletzt"] == "alex-beispiel" and re.fullmatch(r"age1[0-9a-z]{58}", w["empfaenger"]), w
        assert w["name"] == "Alex Beispiel" and w["anrede"] == "du" and w["zustimmung"]["fassung"] == s["rechtstexte"], w
        assert "datenordner" not in w or w["datenordner"] is None, w
        assert os.path.isfile(os.path.join(ordner, "websites", "alex-beispiel", "werkstatt.sqlite"))
    await b.foto("einrichtung-schluessel")
    await p.locator('[data-k="wk-ein-schluessel-notiert"]').check()
    await p.locator('[data-k="wk-ein-fertig"]').click()
    # Publisher ist zuerst eine Schreibwerkstatt: Nach der Einrichtung begrüßt sie die Person.
    await expect(p).to_have_url(basis + "/admin/schreibwerkstatt/texte")
    await expect(p.locator('[data-k="tx-leer"]')).to_contain_text("Willkommen, Alex Beispiel")
    # Ab 1.0.0 beginnt sie leer und ohne Website (werkstatt.json websiteAus); darunter bietet eine Karte
    # die Website an. Der Schalter fragt ab 1.3.0 nach den ersten Seiten; angelegt werden nur die gewählten,
    # hier ohne die drei Rechtsseiten (ab Etappe 2c Texte; für die Begrüßung zählen sie nicht).
    await expect(p.locator(".tx-zeile")).to_have_count(0)
    await expect(p.locator('nav.pb-nav [data-k="nav-website"]')).to_have_count(0)
    s = await werkstatt_stand(p)
    assert s["websiteFunktion"] is False, s
    angebot = p.locator('[data-k="tx-website-angebot"]')
    await expect(angebot).to_contain_text("Publisher kann aus deinen Texten auch eine eigene Website machen.")
    await b.foto("schreibwerkstatt-leer")
    await angebot.locator('[data-k="tx-website-schalter"]').click()
    neu = p.locator('[data-k="wk-seiten-frage"]')
    await expect(neu.locator("input:checked")).to_have_count(7)
    await expect(p.locator('[data-k="wk-seiten-anlegen"]')).to_be_focused()
    await expect(p.locator(".tx-zeile")).to_have_count(0)
    for s in ("impressum", "datenschutz", "nutzungsbedingungen"):
        await p.locator('[data-k="wk-seite-%s"]' % s).uncheck()
    await b.foto("website-eingeschaltet")
    await p.locator('[data-k="wk-seiten-anlegen"]').click()
    await expect(neu).to_have_count(0)
    await expect(p.locator(".tx-zeile")).to_have_count(4)
    await expect(angebot).to_have_count(0)
    assert (await werkstatt_stand(p))["websiteFunktion"] is True
    await expect(p.locator("nav.pb-nav")).to_be_visible()
    # Mit einer Website kein Wechsler unter dem Logo (docs/UMBAU.md E37).
    await expect(p.locator('nav.pb-nav [data-k="wk-wechsler"]')).to_have_count(0)
    # Die Adresse fragt die Einrichtung nicht ab; die späteren Abläufe brauchen sie (Website › Angaben).
    r = await b.befehl("website_grunddaten_setzen", {"adresse": "beispiel.example.org"})
    assert "ok" in r, r
    await p.reload()
    await expect(p.locator("nav.pb-nav")).to_be_visible()
    # Die Diagnose kennt den Schlüsselbund des Prüfservers: nur im Arbeitsspeicher.
    dg = await b.befehl("diagnose")
    sb = next(x for x in dg["ok"]["pruefungen"] if x["id"] == "schluesselbund")
    assert sb["stufe"] == "ok" and "Arbeitsspeicher" in sb["text"], sb
    b.ohne_fehler("Einrichtung")


async def backend(b, basis):
    """1. Das Backend ohne Anmeldung: /admin/ ist die Startseite, die Übersicht (ab 1.0.0 eigene Wurzel)."""
    p = b.p
    await p.goto(basis + "/admin/")
    await expect(p).to_have_url(basis + "/admin/")
    await expect(p.locator(".pb-seitenkopf h1")).to_have_text("Übersicht")
    # Über der Übersicht steht nichts: Die Kopfzeile hat dort keine Brotkrumen.
    await expect(p.locator(".pb-krumen .pb-verlauf")).to_be_visible()
    await expect(p.locator(".pb-krumen nav")).to_have_count(0)
    await expect(p.locator('nav.pb-nav [data-k="nav-uebersicht"]')).to_have_attribute("aria-current", "page")
    # Keine Anmeldung, kein Konto, keine Glocke im Rahmen.
    await expect(p.locator('[data-k="anm-name"], .pb-konto, [data-k="nav-konto"], [data-k="pb-glocke"]')).to_have_count(0)
    for kennung in ("nav-einst", "nav-papierkorb", "nav-hilfe"):
        await expect(p.locator('.pb-nav-fuss [data-k="%s"]' % kennung)).to_be_visible()
    r = await b.befehl("website_lesen")
    assert "ok" in r, r
    # Ändernde Anfragen nur von der eigenen Oberfläche (src/web.rs, nur_eigene_oberflaeche).
    roh = json.dumps({"name": "website_lesen", "argumente": {}}).encode()
    # Ohne Körper: Der Server weist ab, bevor er ihn liest, und ein ungelesener Körper ließe Windows
    # die Verbindung abbrechen (WinError 10053), bevor die Antwort ankommt.
    st, _, _ = holen(basis + "/api/befehl", {"Content-Type": "application/json"}, b"")
    assert st == 403, ("POST ohne X-Publisher-Api", st)
    st, _, _ = holen(basis + "/api/befehl", {"Content-Type": "application/json", "X-Publisher-Api": "1"}, roh)
    assert st == 200, ("POST mit X-Publisher-Api", st)
    await b.foto("backend")
    b.ohne_fehler("Backend")


async def website_grundstock(b):
    """Theme „Sentimental“ im Schema „klar“ und die erste Veröffentlichung, wie Website, Prüfung
    0.8.3 und die öffentlichen Teile sie brauchen. Die ersten Seiten (Startseite, Blog, Über mich,
    Kontakt) legt die Einrichtung an (src/website.rs, `grundeinstellungen` und `vorlagen`); fehlen
    sie, legt der Ablauf sie über Befehle an (ab Etappe 2c Texte mit dem Ort „seite“). Ist schon etwas
    veröffentlicht, bleibt alles, wie es ist."""
    async def befehl(name, argumente=None):
        r = await b.befehl(name, argumente or {})
        assert "ok" in r, (name, r)
        return r["ok"]
    w = await befehl("website_lesen")
    if w.get("veroeffentlicht"):
        return
    if w["seiten"]:
        assert [s["slug"] for s in w["seiten"]][:4] == ["/", "/blog", "/ueber-mich", "/kontakt"], [s["slug"] for s in w["seiten"]]
        await befehl("website_theme_setzen", {"theme": "sentimental"})
        await befehl("website_farben_setzen", {"schema": "klar"})
        await befehl("website_veroeffentlichen", {})
        b.ohne_fehler("Erste Veröffentlichung")
        return
    await befehl("website_grunddaten_setzen", {"name": "Alex Beispiel"})
    await befehl("website_theme_setzen", {"theme": "sentimental"})
    await befehl("website_farben_setzen", {"schema": "klar"})
    # Reihenfolge wie die Vorlagen. Ab Etappe 2c ist jede Seite ein Text (text_anlegen), der mit
    # text_website_setzen {ort: "seite", adresse?} zur Seite wird; der Kern hängt sie ans Kopfmenü.
    seiten = [
        ("Startseite", None, [
            {"art": "aufmacher", "text": "Schön, dass du da bist. Hier erscheinen bald Texte, Notizen und Neuigkeiten.",
             "daten": {"titel": "Alex Beispiel", "cta": "Zu den Texten", "link": "/blog"}},
            {"art": "ueberschrift", "text": "Worum es hier geht", "daten": {"ebene": 2}},
            {"art": "absatz", "text": "Diese Website ist gerade neu entstanden."},
            {"art": "textliste", "text": "", "daten": {"titel": "Neue Texte"}}]),
        ("Blog", "blog", [{"art": "textliste", "text": "", "daten": {"titel": "Alle Texte"}}]),
        ("Über mich", "ueber-mich", [{"art": "absatz", "text": "Hier stelle ich mich bald ausführlicher vor."}]),
        ("Kontakt", "kontakt", [{"art": "absatz", "text": "Wie du mich erreichst, steht hier in Kürze."}]),
    ]
    angelegt = {}
    for titel, adresse, bloecke in seiten:
        t = await befehl("text_anlegen", {"titel": titel, "bloecke": bloecke})
        wunsch = {"id": t["id"], "ort": "seite"}
        if adresse:
            wunsch["adresse"] = adresse
        else:
            wunsch["startseite"] = True
        await befehl("text_website_setzen", wunsch)
        angelegt["/" + (adresse or "")] = t["id"]
    await befehl("website_blog_setzen", {"seiteId": angelegt["/blog"], "layout": "liste"})
    await befehl("website_veroeffentlichen", {})
    b.ohne_fehler("Erste Seiten der Website")


async def themes_oeffentlich(b, neuer_browser, basis):
    """5. Inhalt über Befehle (schnell und unabhängig von der Oberfläche), dann als Besucher
    durch alle sechs Themes navigieren, in der erzeugten Website unter der Herkunft der Vorschau.
    Kein Theme hat einen Menüknopf: Das Kopfmenü steht auch schmal offen und ist mit der Tastatur
    erreichbar."""
    basis = (await werkstatt_stand(b.p))["vorschau"]
    r = await b.befehl("text_anlegen", {"titel": "Kühle Höfe im Quartier", "beschreibung": "Schatten, Wasser und kurze Wege.",
                                        "bloecke": [{"art": "absatz", "text": "Ein erster Satz über kühle Höfe und schattige Wege."}]})
    assert "ok" in r, r
    text = r["ok"]
    r = await b.befehl("text_veroeffentlichung_setzen", {"id": text["id"], "veroeffentlicht": True})
    assert "ok" in r, r
    assert r["ok"]["status"]["website"] == "vorbereitet", r["ok"]["status"]
    slug = (await b.befehl("text_lesen", {"id": text["id"]}))["ok"]["slug"]
    w = (await b.befehl("website_lesen"))["ok"]
    kopf = [x["titel"] for x in w["aufbau"]["menue"] if x["zeigen"]]
    assert "Über mich" in kopf, kopf
    themes = [(x["kennung"], x["name"]) for x in w["themes"]]
    assert [k for k, _ in themes] == ["sentimental", "linie", "satz", "fluss", "atelier", "portfolio"], themes
    for theme, name in themes:
        r = await b.befehl("website_theme_setzen", {"theme": theme})
        assert "ok" in r, r
        r = await b.befehl("website_veroeffentlichen", {})
        assert "ok" in r, r
        for breite in (1440, 390):
            v = await neuer_browser("besuch-%s-%d" % (name.lower(), breite), viewport={"width": breite, "height": 900})
            fremd = []
            v.p.on("request", lambda q: fremd.append(q.url) if not q.url.startswith(basis) and not q.url.startswith("data:") else None)
            v.p.on("console", lambda m: v.fehler.append("CSP: " + m.text) if "Content Security Policy" in m.text and not vom_foto(m) else None)
            p = v.p
            await p.goto(basis + "/")
            await expect(p.locator("html")).to_have_attribute("lang", "de")
            await expect(p.get_by_role("link", name="Kühle Höfe im Quartier").first).to_be_visible()
            assert await p.locator("button.menue-knopf").count() == 0, name
            punkt = p.locator("nav.hauptnavigation").get_by_role("link", name="Über mich")
            await expect(punkt).to_be_visible()
            if breite <= 390:
                # Schmal: mit der Tastatur zum Menüpunkt und Enter.
                await punkt.focus()
                await expect(punkt).to_be_focused()
                await p.keyboard.press("Enter")
            else:
                await punkt.click()
            await expect(p).to_have_url(basis + "/ueber-mich/")
            await expect(p.locator("main")).to_be_visible()
            await p.goto(basis + "/")
            await p.get_by_role("link", name="Kühle Höfe im Quartier").first.click()
            await expect(p).to_have_url(re.compile(re.escape("/" + slug.strip("/")) + "/?$"))
            await expect(p.locator("main")).to_contain_text("kühle Höfe und schattige Wege")
            breit = await p.evaluate("() => document.documentElement.scrollWidth - document.documentElement.clientWidth")
            assert breit <= 0, "%s bei %d px: waagrechtes Scrollen (%d px)" % (name, breite, breit)
            await v.foto("text")
            assert not fremd, "%s: Anfragen an fremde Quellen %s" % (name, fremd[:3])
            v.ohne_fehler("%s bei %d px" % (name, breite))
            await v.k.close()
    b.ohne_fehler("Themes veröffentlichen")


async def beitragsschutz(b, browser, fotos):
    """6. Verschlüsselter Beitrag (E12, ab 1.0.0): Schutz über den Befehl (ein zu kurzes Passwort
    lehnt er ab), Website veröffentlichen. Geprüft wird die statische Website, wie `statik` sie in
    der Werkstatt gebaut hat (`--ordner`), über einen eigenen Server auf 127.0.0.1: im Blog Titel
    und Zeichen ohne Inhalt; die Beitragsseite trägt nur das Passwortfenster; falsches Passwort
    abgewiesen, richtiges öffnet den Inhalt im Browser, auch nach dem Neuladen, ein neuer Tab ist
    wieder gesperrt (statik_tresor.py); 1440 und 390 px, keine Skript- oder CSP-Fehler, keine
    fremden Quellen, kein Cookie."""
    import statik_tresor
    assert ORDNER, "Schritt 6 prüft die gebaute statische Website und braucht --ordner"
    passwort = "Mitglieder-Protokoll-2026"
    geheim = "GEHEIMER-SATZ der Mitgliederversammlung."
    r = await b.befehl("text_anlegen", {"titel": "Protokoll für Mitglieder", "beschreibung": "Nur für Mitglieder.",
                                        "bloecke": [{"art": "absatz", "text": geheim}]})
    assert "ok" in r, r
    tid = r["ok"]["id"]
    r = await b.befehl("text_veroeffentlichung_setzen", {"id": tid, "veroeffentlicht": True})
    assert "ok" in r, r
    slug = r["ok"]["slug"]
    b.erwarte(r"/api/befehl$", 422)
    r = await b.befehl("text_website_schutz_setzen", {"id": tid, "passwort": "elf-Zeichen"})
    b.erlaubt.pop()
    assert r.get("fehler", {}).get("code") == "ungueltig", ("unter 12 Zeichen", r)
    r = await b.befehl("text_website_schutz_setzen", {"id": tid, "passwort": passwort})
    assert "ok" in r and r["ok"]["websiteSchutz"] == {"kurzZeigen": False}, r
    assert passwort not in json.dumps(r)
    r = await b.befehl("website_veroeffentlichen", {})
    assert "ok" in r, r
    web = statik_tresor.ausgabe_ordner(ORDNER)
    for wurzel, _, dateien in os.walk(os.path.dirname(web)):
        for d in dateien:
            with open(os.path.join(wurzel, d), "rb") as f:
                inhalt = f.read()
            assert geheim.encode() not in inhalt and passwort.encode() not in inhalt, ("Klartext in der Ausgabe", d)
    with statik_tresor.Webserver(web) as w:
        c = await statik_tresor.Kontext.neu(browser, w.basis, 1440)
        p = c.p
        await p.goto(w.basis + "/blog/")
        eintrag = p.get_by_role("link", name="Protokoll für Mitglieder").first
        await expect(eintrag).to_be_visible()
        await expect(p.locator(".schutz-marke").first).to_contain_text("Geschützt")
        assert "GEHEIMER-SATZ" not in await p.content() and "Nur für Mitglieder." not in await p.content()
        await foto(p, os.path.join(fotos, "beitragsschutz-blog.png"))
        await eintrag.click()
        await expect(p.locator("section.verschluesselt form.entschluesseln")).to_be_visible()
        await expect(p.locator("main")).to_contain_text("Dieser Beitrag ist passwortgeschützt.")
        await c.ohne_fehler("Blog und gesperrter Beitrag")
        await c.k.close()
        t = {"adresse": "/beitraege/%s/" % slug, "passwort": passwort, "geheim": [geheim], "bilder": 0}
        for breite in (1440, 390):
            await statik_tresor.tresor_pruefen(browser, w.basis, t, breite, fotos, "beitragsschutz")
    b.ohne_fehler("Beitragsschutz")


async def suche(b, basis, browser, fotos):
    """7. Suche (E19, ab 1.0.0): Der Menüpunkt „Suche“ steht ab Etappe 4b von selbst im Menü (Website ›
    Aussehen), veröffentlichen.
    In der statischen Website (wie in 6. über einen eigenen Server): Der Menüpunkt führt nach
    `/suche/`; Treffer nach Titel und Kategorie, ohne Unterschied von Akzenten; der geschützte
    Beitrag aus 6. nur mit Titel und Zeichen, was nur in seinem Inhalt steht, findet nichts; `?q=`
    bleibt in der Adresse und gilt nach dem Neuladen; 1440 und 390 px, keine Skript- oder
    CSP-Fehler, nur eigene Quellen."""
    import statik_tresor
    assert ORDNER, "Schritt 7 prüft die gebaute statische Website und braucht --ordner"
    p = b.p
    await p.goto(basis + "/admin/website/seiten")
    await expect(p.locator('[data-k="wst-zeile-suche"]')).to_contain_text("Suche")
    await expect(p.locator('[data-k="wst-zeigen-suche"]')).to_have_attribute("aria-checked", "true")
    w = (await b.befehl("website_lesen"))["ok"]
    assert w["aufbau"]["menue"][-1] == {"id": "suche", "titel": "Suche", "zeigen": True, "zustand": "ok"}, w["aufbau"]["menue"]
    r = await b.befehl("website_veroeffentlichen", {})
    assert "ok" in r, r
    b.ohne_fehler("Menüpunkt Suche")
    web = statik_tresor.ausgabe_ordner(ORDNER)
    with open(os.path.join(web, "suche.json"), encoding="utf-8") as f:
        index = json.load(f)
    geschuetzt = [t for t in index["texte"] if t.get("geschuetzt")]
    assert [t["titel"] for t in geschuetzt] == ["Protokoll für Mitglieder"] and "kategorien" not in geschuetzt[0] and "anriss" not in geschuetzt[0], geschuetzt
    with statik_tresor.Webserver(web) as s:
        for breite in (1440, 390):
            c = await statik_tresor.Kontext.neu(browser, s.basis, breite)
            v = c.p
            await v.goto(s.basis + "/")
            await expect(v.locator('a[href="/suche/"]:visible').first).to_have_text("Suche")
            await v.locator('a[href="/suche/"]:visible').first.click()
            await expect(v).to_have_url(s.basis + "/suche/")
            await expect(v.locator("main h1")).to_have_text("Suche")
            feld = v.get_by_label("Suchbegriff")
            status = v.locator(".suche-status")
            treffer = v.locator(".suche-treffer article")
            # Ohne Akzente und in anderer Schreibung: „kuhle HOFE“ findet „Kühle Höfe im Quartier“.
            await feld.fill("kuhle HOFE")
            await feld.press("Enter")
            await expect(status).to_have_text("Ein Treffer.")
            await expect(treffer.get_by_role("link", name="Kühle Höfe im Quartier")).to_be_visible()
            await expect(treffer.locator(".anriss")).to_have_text("Schatten, Wasser und kurze Wege.")
            await expect(v).to_have_url(s.basis + "/suche/?q=kuhle%20HOFE")
            # Der geschützte Beitrag: nur mit Titel und Zeichen; sein Inhalt bleibt unauffindbar.
            await feld.fill("Protokoll")
            await expect(status).to_have_text("Ein Treffer.")
            eintrag = treffer.first
            await expect(eintrag.get_by_role("link", name="Protokoll für Mitglieder")).to_be_visible()
            await expect(eintrag.locator(".schutz-marke")).to_contain_text("Geschützt")
            await expect(eintrag.locator(".anriss")).to_have_count(0)
            await feld.fill("GEHEIMER-SATZ Mitgliederversammlung")
            await expect(status).to_have_text("Nichts gefunden.")
            await expect(treffer).to_have_count(0)
            # Neu geladen mit ?q=: dieselbe Suche ohne Eingabe.
            await v.goto(s.basis + "/suche/?q=Protokoll")
            await expect(feld).to_have_value("Protokoll")
            await expect(treffer.get_by_role("link", name="Protokoll für Mitglieder")).to_be_visible()
            html = await v.content()
            assert "GEHEIMER-SATZ" not in html and "Nur für Mitglieder." not in html
            breit = await v.evaluate("() => document.documentElement.scrollWidth - document.documentElement.clientWidth")
            assert breit <= 0, "Suche bei %d px: waagrechtes Scrollen (%d px)" % (breite, breit)
            await foto(v, os.path.join(fotos, "suche-%d.png" % breite))
            await treffer.get_by_role("link", name="Protokoll für Mitglieder").click()
            await expect(v.locator("section.verschluesselt form.entschluesseln")).to_be_visible()
            await c.ohne_fehler("Suche bei %d px" % breite)
            await c.k.close()
    b.ohne_fehler("Suche")


async def gestalten(b):
    """„Text gestalten …“ (ab 1.5.0) am echten Kern: Was die Regeln bauen, nimmt text_anlegen an und gibt es unverändert zurück."""
    zeilen = ["# Der Garten", "Ein **kurzer** Text mit [Link](https://beispiel.example.org/a).", "## Zahlen und Fakten", "46 Menschen", "18 Hochbeete", "## Geschichte", "2019: Die Idee", "2021: Erste Beete",
              "2023: Eröffnung", "- Tomaten", "- **Bohnen**", "1. Eins", "2. Zwei", "- [ ] Saatgut", "- [x] Beete", "***", "| Tag | Zeit |", "|---|---|", "| **Mo** | 9 |", "> Ein Satz aus dem Garten.", "> – Kim Beispiel",
              "Schritt 1: Erde lockern", "Schritt 2: Samen legen", "Hinweis: Das Wasser ist kein Trinkwasser.", "F: Kostet das etwas?", "A: Nein.", "F: Darf mein Hund mit?", "A: Ja, an der Leine.",
              "## Das Team", "### **Alex** Beispiel", "Leitet die [Werkstatt](https://beispiel.example.org/w).", "### Kim Beispiel", "Kümmert sich um die Kurse.", "### Robin Beispiel", "Macht die **Buchhaltung**.",
              "## So geht es", "### Schritt 1: Anfragen", "Schreib uns kurz.", "### Schritt 2: Treffen", "Wir sprechen **eine** halbe Stunde."]
    x = await b.p.evaluate("""z => { const e = P.gestalten.anwenden(P.gestalten.lesen(z.map((t, i) => ({ id: 'g' + i, art: 'absatz', text: t, daten: {} })), { titel: '' }));
      return { titel: e.titel, bloecke: e.bloecke.map(b => ({ art: b.art, text: b.text, daten: b.daten })) }; }""", zeilen)
    arten = [y["art"] for y in x["bloecke"]]
    assert arten == ["infokasten", "ueberschrift", "kennzahlen", "ueberschrift", "zeitleiste", "liste", "liste", "liste", "liste", "checkliste", "trennlinie", "tabelle", "zitat", "schritte", "infokasten", "fragen",
                     "ueberschrift", "karten", "ueberschrift", "zeitleiste"], arten
    r = await b.befehl("text_anlegen", x)
    assert "ok" in r, r
    r = await b.befehl("text_lesen", {"id": r["ok"]["id"]})
    assert "ok" in r, r

    def formate(d):
        # Der Kern ordnet die Formate nach ihrer Stelle.
        return {f: sorted((y["von"], y["bis"], y["art"], y.get("wert")) for y in l) for f, l in d.items()}
    for soll, ist in zip(x["bloecke"], r["ok"]["bloecke"], strict=True):
        assert (ist["art"], ist["text"]) == (soll["art"], soll["text"]), (soll, ist)
        for k, wert in soll["daten"].items():
            if k == "formate":
                assert formate(ist["daten"][k]) == formate(wert), (soll, ist)
            else:
                assert ist["daten"].get(k) == wert, (k, soll, ist)
    b.ohne_fehler("Text gestalten")


async def main():
    global ORDNER
    a = argumente()
    ORDNER = a.ordner
    basis = a.adresse.rstrip("/")
    os.makedirs(a.fotos, exist_ok=True)

    # Der Prüfserver ist bereit und liefert die Oberfläche ohne Umweg über eine Einrichtung.
    st, k, _ = holen(basis + "/admin/")
    assert st == 200, ("/admin/ des frischen Servers", st, k)

    async with async_playwright() as pw:
        start = {}
        pfad = chromium() if a.browser == "chromium" else None
        if pfad:
            start["executable_path"] = pfad
        browser = await getattr(pw, a.browser).launch(**start)
        # Die Vorschau kann über HTTPS mit einem Zertifikat der Test-CA kommen (in WebKit,
        # werkzeuge/browserablauf.sh); jeder Kontext dieses Laufs übergeht das Zertifikat.
        neuer_kontext = browser.new_context

        async def mit_test_ca(**o):
            o.setdefault("ignore_https_errors", True)
            return await neuer_kontext(**o)
        browser.new_context = mit_test_ca

        offen = []

        async def neuer_browser(name, **optionen):
            optionen.setdefault("viewport", {"width": 1280, "height": 900})
            k = await browser.new_context(locale="de-DE", **optionen)
            b = Browser(k, await k.new_page(), name, a.fotos)
            offen.append(b)
            return b

        alex = await neuer_browser("alex")

        async def website():
            from website_echt import pruefen as website_pruefen
            await website_pruefen(alex, basis, sys.modules[__name__])

        async def bibliothek():
            from bibliothek_echt import pruefen as bibliothek_pruefen
            await bibliothek_pruefen(alex, basis, sys.modules[__name__])

        async def bildmatrix():
            from bildmatrix_echt import pruefen as bildmatrix_pruefen
            await bildmatrix_pruefen(alex, basis, sys.modules[__name__], neuer_browser, a.fotos)

        async def briefkasten():
            from briefkasten_echt import pruefen as briefkasten_pruefen
            await briefkasten_pruefen(alex, basis, sys.modules[__name__], browser, a.webspace, a.fotos, a.browser)
        try:
            await einrichtung(alex, basis, a.ordner)
            schritt("Einrichtung im leeren Ordner: ohne Website 409 keine_website, Grundeinrichtung mit Name und Zustimmung (in werkstatt.json), erste Website still nach dem Namen, danach die leere Schreibwerkstatt mit Gruß und ohne Website (Schalter unter Alle Texte legt die ersten vier Seiten an und erklärt sie), Wiederherstellungsschlüssel genau einmal und danach nirgends (Antworten, Browser" + (", Dateien" if a.ordner else "") + "), Schlüsselbund im Arbeitsspeicher")
            await backend(alex, basis)
            await website_grundstock(alex)
            schritt("Backend ohne Anmeldung: /admin/ ist die Übersicht, ändernde Anfragen nur mit X-Publisher-Api; Theme und erste Veröffentlichung")
            if a.nur == "website":
                await website()
            elif a.nur == "bibliothek":
                await bibliothek()
            elif a.nur == "bildmatrix":
                await bildmatrix()
                schritt("Bildmatrix: jeder Baustein in jedem Theme bei 390, 768 und 1440 px, ohne waagrechtes Scrollen, fremde Quellen und Fehler")
            elif a.nur == "briefkasten":
                assert a.webspace, "--nur briefkasten braucht --webspace"
                await briefkasten()
            else:
                def modul(name):
                    return lambda: __import__(name).pruefen(alex, basis)
                # Je Teil eine Meldung: Scheitert einer, steht der letzte bestandene davor.
                teile = [
                    ("editor", modul("editor"), "Editor: H1 bis H4, Drucklayout, Tastaturausstiege und Rückgängig"),
                    ("editor_070", modul("editor_070"), "Editor 0.7.0: Formate, Links, Fußnoten, Menügrenzen und Galerie"),
                    ("editor_080", modul("editor_080"), "Editor 0.8.0: Erstklick, Fußnoten, schmale Werkzeuge und Ordner"),
                    ("editor_081", modul("editor_081"), "Editor 0.8.1: flache Navigation, Zitat, Verlauf und eine stabile globale Suche"),
                    ("editor_082", modul("editor_082"), "Editor 0.8.2: kompakte Leisten, Begriff-Farben, Projektbereiche und Ordnernavigation"),
                    ("website", website, None),
                    ("pruefung083", modul("pruefung083_echt"), "0.8.3: Text einer Seite verliert nach Netzfehler nichts, Fokus über Neuaufbau und nach Fenstern, alte Wege der Teile führen in den Editor, Abgleich der Seitenleiste"),
                    ("gestalten", lambda: gestalten(alex), "„Text gestalten …“: Der Kern nimmt jeden Baustein an, den die Regeln bauen, mit Fett und Links"),
                    ("themes", lambda: themes_oeffentlich(alex, neuer_browser, basis), "Sechs Themes öffentlich: Navigation mit Maus und Tastatur, 1440 und 390 px, nur eigene Quellen"),
                    ("beitragsschutz", lambda: beitragsschutz(alex, browser, a.fotos), "Verschlüsselter Beitrag in der statischen Website: im Blog nur Titel und Zeichen, Passwortfenster, falsches Passwort abgewiesen, richtiges öffnet im Browser, 1440 und 390 px"),
                    ("suche", lambda: suche(alex, basis, browser, a.fotos), "Suche der statischen Website: Menüpunkt über die Oberfläche, Treffer ohne Akzente, geschützter Beitrag nur mit Titel und Zeichen, ?q= nach dem Neuladen, 1440 und 390 px, keine Fehler"),
                    ("bibliothek", bibliothek, None),
                    ("bildmatrix", bildmatrix, "Bildmatrix: jeder Baustein in jedem Theme bei 390, 768 und 1440 px, ohne waagrechtes Scrollen, fremde Quellen und Fehler"),
                ]
                if a.webspace:
                    teile.append(("briefkasten", briefkasten, None))
                namen = [t[0] for t in teile]
                assert not a.ab or a.ab in namen, ("--ab kennt", namen)
                for name, lauf, meldung in teile[namen.index(a.ab) if a.ab else 0:]:
                    await lauf()
                    if meldung:
                        schritt(meldung)
        except Exception:
            # Fotos aller offenen Browser, nicht nur des ersten.
            for b in offen:
                try:
                    await b.foto("fehler")
                except Exception:
                    pass
            raise
        finally:
            await browser.close()
    print("Kernablauf bestanden.", flush=True)


if __name__ == "__main__":
    try:
        asyncio.run(main())
    except AssertionError as e:
        import traceback
        traceback.print_exc()
        print("✗ " + str(e), file=sys.stderr, flush=True)
        sys.exit(1)
