"""Website und Veröffentlichung (ab 0.25.0, docs/ENTWURF-0.25.0.md E12) gegen den echten Server, im Kernablauf
(kern.py).

Frischer Server nach den Editorabläufen: die Übersicht ist die Startseite (ab 1.0.0 eigene Wurzel,
die Startseite /admin/), rechts „Zur Website“ (neuer Tab) und die Hauptaktion „Veröffentlichen“; ab Etappe 2c
sind die Seiten Texte (Alle Texte nennt sie, ein alter Weg Website › Seiten › <Seite> öffnet den Text); die Hauptaktion der Übersicht führt auf Website › Veröffentlichen (Brotkrumen „Website /
Veröffentlichen“), dort wird über die Oberfläche veröffentlicht, die Übersicht meldet danach „Alles ist
veröffentlicht.“, und die erzeugte Website liefert die Startseite. Ab 1.0.0 liegt sie in der eigenen Herkunft
der Vorschau (`werkstatt_stand.vorschau`, beim Prüfserver der nächste Port); „Zur Website“ zeigt dorthin, und
die Oberfläche bettet die Vorschau ein, kann aber nicht in sie hineingreifen. In der Leiste gibt es keine dritte Ebene.
Das Paket der Website (SICHERHEIT 6.5) ist im Fenster „Veröffentlichen“ ein Link; das ZIP öffnet zipfile, mit
`_headers` und erzwungenem HTTPS.
Kein Befehl scheitert (die Fehlersammlung des Kernablaufs zählt jede Antwort ab 400). Ab 1.0.0 ohne KI-Prüfung
vor dem Veröffentlichen und ohne die Weiterleitungen der Wege bis 0.24.0 (sie standen in src/konten/).

Eine geschützte Seite (ab Etappe 2c ein Text mit Ort „seite“, Adresse und Passwort) erscheint in der erzeugten
Website nur verschlüsselt; „Nur hier“ nimmt sie mit der nächsten Veröffentlichung wieder heraus, damit die
folgenden Teile des Kernablaufs dieselbe Website sehen. Bis Etappe 2c prüfte dieser Teil das Löschen von Seiten
mit „Rückgängig“ (src/website/geloeschte_seiten.rs); Seiten kommen jetzt wie jeder Text in den Papierkorb.
"""
import io
import re
import urllib.parse
import zipfile
from ablauf_bereiche.gemeinsam import angaben_oeffnen
from playwright.async_api import expect

async def pruefen(b, basis, k):
    """`b`: Alex' Browser (kern.Browser), `k`: Hilfen aus kern.py (holen, schritt)."""
    p = b.p
    await p.set_viewport_size({"width": 1440, "height": 900})

    # ------------------------------------------------ Übersicht
    await p.goto(basis + "/admin/website")
    await expect(p.locator(".pb-seitenkopf h1")).to_have_text("Übersicht")
    await expect(p.locator('[data-k="wu-stand"]')).to_be_visible()
    vorschau = (await k.werkstatt_stand(p))["vorschau"]
    assert vorschau.startswith(("http://127.0.0.1:", "https://127.0.0.1:")) and vorschau != basis, (vorschau, basis)
    zw = p.locator('[data-k="wu-zur-website"]')
    assert (await zw.get_attribute("href"), await zw.get_attribute("target")) == (vorschau + "/", "_blank")
    # Ab Etappe 1 (docs/VEREINFACHUNG.md) steht „Veröffentlichen“ oben rechts auf jeder Seite.
    knopf = p.locator('[data-k="veroeff-knopf"]')
    await expect(knopf).to_have_text(re.compile(r"^Veröffentlichen"))
    leiste = await p.evaluate("() => P.nav.leiste().map(g => [g.id, g.kinder.map(k => k.id), g.kinder.filter(k => P.nav.kinder(k.id).length).length])")
    website = next(x for x in leiste if x[0] == "website")
    # Ab 1.0.0 ist die Übersicht eigene Wurzel (erster Eintrag der Leiste), nicht mehr Teil der Website.
    assert website[1] == ["website-seiten", "website-aussehen", "website-angaben", "website-webspace"], website
    assert leiste[0][0] == "uebersicht", leiste
    assert all(x[2] == 0 for x in leiste), ("dritte Ebene", leiste)
    await b.foto("uebersicht")
    b.ohne_fehler("Übersicht (Server)")

    # ------------------------------------------------ Seiten sind Texte (ab Etappe 2c)
    w = (await b.befehl("website_lesen"))["ok"]
    start = next(x for x in w["seiten"] if x["slug"] == "/")
    await p.goto(basis + "/admin/schreibwerkstatt/texte")
    await expect(p.locator(".tx-zeile", has_text=start["titel"]).first).to_be_visible()
    await p.goto(basis + "/admin/website/seiten/" + urllib.parse.quote(start["id"]))
    await expect(p).to_have_url(basis + "/admin/schreibwerkstatt/texte/" + urllib.parse.quote(start["id"]))
    await expect(p.locator(".ta-blatt")).to_be_visible()
    await expect(p.locator('[data-k="veroeff-knopf"]')).to_be_visible()
    b.ohne_fehler("Seiten als Texte (Server)")

    # ------------------------------------------------ Veröffentlichen im Fenster oben rechts
    await p.goto(basis + "/admin/website")
    await knopf.click()
    await expect(p.locator('[data-k="vf"]')).to_be_visible()
    await b.foto("website-veroeffentlichen")
    jetzt = p.locator('[data-k="web-veroeffentlichen"]')
    v = (await b.befehl("website_veroeffentlichung"))["ok"]
    if v["aenderungen"] or v["texte"]:
        await expect(jetzt).to_be_enabled()
        await jetzt.click()
        await expect(p.get_by_text(re.compile("^Veröffentlicht[.,] "))).to_be_visible()
    else:
        await p.keyboard.press("Escape")
    await expect(p.locator('[data-k="vf"]')).to_have_count(0)
    v = (await b.befehl("website_veroeffentlichung"))["ok"]
    assert v["zuletzt"] and v["aenderungen"] == [] and v["texte"] == [], v
    await p.goto(basis + "/admin/website")
    await expect(p.locator('[data-k="wu-stand"]')).to_contain_text("Alles ist veröffentlicht.")
    await expect(knopf).to_have_text("Veröffentlichen")
    st, kopf, inhalt = k.holen(vorschau + "/")
    assert st == 200 and b"<html" in inhalt, ("erzeugte Startseite", st)
    assert "frame-ancestors " + basis + ";" in kopf["content-security-policy"], kopf
    st, _, _ = k.holen(vorschau + "/api/befehl", {"Content-Type": "application/json", "X-Publisher-Api": "1"}, b"{}")
    assert st == 405, ("keine Schnittstelle in der Vorschau", st)
    b.ohne_fehler("Veröffentlichen (Server)")

    # ------------------------------------------------ Die Website als Paket (SICHERHEIT 6.5)
    # Ohne Programmfenster ein Link unter Website › Webspace; das ZIP ist gültig (zipfile), mit
    # `_headers`, HTTPS erzwungen (Weiterleitung und HSTS), ohne Skript und ohne `publisher/`.
    await p.goto(basis + "/admin/website/webspace")
    await expect(p.locator('[data-k="vf-paket"]')).to_have_attribute("href", "/api/website/paket")
    st, kopf, inhalt = k.holen(basis + "/api/website/paket")
    assert st == 200 and kopf["content-type"] == "application/zip", (st, kopf)
    assert re.fullmatch(r'attachment; filename="[A-Za-z0-9.-]+-\d{4}-\d{2}-\d{2}\.zip"', kopf["content-disposition"]), kopf
    paket = zipfile.ZipFile(io.BytesIO(inhalt))
    assert paket.testzip() is None, "ZIP beschädigt"
    namen = paket.namelist()
    assert {"_headers", ".htaccess", "index.html", "404.html"} <= set(namen), namen
    assert not any(n.endswith(".php") or n.startswith("publisher/") or "htpasswd" in n for n in namen), namen
    regeln = paket.read("_headers").decode()
    assert "\n  Strict-Transport-Security: max-age=31536000\n" in regeln and "upgrade-insecure-requests" in regeln, regeln
    assert "RewriteRule ^ https://%{HTTP_HOST}%{REQUEST_URI} [L,R=301]" in paket.read(".htaccess").decode()
    for n in (n for n in namen if n.endswith(".html")):
        assert b"upgrade-insecure-requests" in paket.read(n), n
    b.ohne_fehler("Paket (Server)")

    # ------------------------------------------------ Vorschau in eigener Herkunft
    seite = next(x for x in w["seiten"] if x["slug"] != "/" and not (x.get("schutz") or {}).get("aktiv"))
    await p.goto(basis + "/admin/website/vorschau/" + urllib.parse.quote(seite["id"]))
    rahmen = p.locator('iframe[data-k="web-vorschau-iframe"]')
    await expect(rahmen).to_have_attribute("src", vorschau + "/_entwurf" + seite["slug"] + "/?farbmodus=hell")
    inhalt = p.frame_locator('iframe[data-k="web-vorschau-iframe"]')
    await expect(inhalt.locator("main")).to_be_visible()
    # Fremde Herkunft: Die Oberfläche greift nicht hinein, die Seite darin nicht heraus.
    hinein = await rahmen.evaluate("i => { try { return !!i.contentDocument; } catch (e) { return false; } }")
    assert hinein is False, "die Oberfläche sieht in die Vorschau"

    async def im_rahmen():
        # Jede andere Adresse bekommt einen neuen Rahmen (sonst sammelte der Verlauf des Fensters Einträge).
        return await (await rahmen.element_handle()).content_frame()
    frame = await im_rahmen()
    hinaus = await frame.evaluate("""a => fetch(a + "/api/befehl", { method: "POST", headers: { "Content-Type": "application/json", "X-Publisher-Api": "1" }, body: "{}" })
      .then(r => "erreicht " + r.status, () => "gesperrt")""", basis)
    assert hinaus == "gesperrt", hinaus
    await p.locator('[data-k="web-vorschau-fassung-veroeffentlicht"]').click()
    await expect(rahmen).to_have_attribute("src", vorschau + seite["slug"] + "/?farbmodus=hell")
    await expect(inhalt.locator("main")).to_be_visible()
    frame = await im_rahmen()
    # Jede Seite trägt upgrade-insecure-requests (HTTPS ist immer erzwungen), die Vorschau liefert sie
    # Byte für Byte. Sie lädt ihre Stile trotzdem: Chromium rüstet http://127.0.0.1 nicht auf, und
    # für WebKit, das es täte, kommt die Vorschau im Prüfserver über HTTPS (wie im Programm, wo sie
    # vorschau://localhost heißt und nichts aufgerüstet wird).
    # Erst zählen, wenn die Stile geladen sind (main ist schon vorher sichtbar).
    await frame.wait_for_function("""() => [...document.styleSheets].reduce((n, s) => { try { return n + s.cssRules.length; } catch (e) { return Infinity; } }, 0) > 20""")
    stile = await frame.evaluate("""() => [...document.styleSheets].reduce((a, s) => {
      try { a.regeln += s.cssRules.length; } catch (e) { a.fremd.push(s.href); }
      return a; }, { regeln: 0, fremd: [] })""")
    assert stile["regeln"] > 20 and not stile["fremd"], ("die Vorschau ohne Stile", stile)
    # Hell oder dunkel (ab 1.0.0): Sentimental folgt auf der Website dem Gerät. Ist das Gerät dunkel
    # eingestellt, zeigt die Vorschau trotzdem die helle Fassung wie die Karten der Themes, und
    # „Dunkel“ zeigt die dunkle, auf derselben Seite und nach einem Link darin.
    # Gemessen wird erst, wenn die Seite samt ihren Stilen geladen ist: data-farbmodus steht schon im
    # ersten Stück HTML. Ohne Stile ist der Grund durchsichtig (rgba(0, 0, 0, 0)); das zählt weder als
    # hell noch als dunkel.
    hell_oder_dunkel = 'h => { const f = getComputedStyle(document.body).backgroundColor.match(/[\\d.]+/g).map(Number); return [document.documentElement.dataset.farbmodus || "", f[3] === 0 ? "ohne Stile" : f[0] + f[1] + f[2] < 150 ? "dunkel" : "hell"]; }'
    geladen = 'm => document.documentElement.dataset.farbmodus === m && document.readyState === "complete"'
    if any(t["kennung"] == w["theme"] and t.get("dunkel") for t in w["themes"]):
        await p.emulate_media(color_scheme="dark")
        assert await frame.evaluate(hell_oder_dunkel) == ["hell", "hell"], "die Vorschau folgt dem dunklen Gerät"
        await p.locator('[data-k="web-vorschau-farbmodus-dunkel"]').click()
        await expect(rahmen).to_have_attribute("src", vorschau + seite["slug"] + "/?farbmodus=dunkel")
        frame = await im_rahmen()
        await frame.wait_for_function(geladen, arg="dunkel")
        assert await frame.evaluate(hell_oder_dunkel) == ["dunkel", "dunkel"]
        await frame.locator('a[href="/"]').first.click()
        await frame.wait_for_function('() => location.pathname === "/" && document.readyState === "complete"')
        assert await frame.evaluate(hell_oder_dunkel) == ["dunkel", "dunkel"], "nach einem Link in der Vorschau"
        await b.foto("website-vorschau-dunkel")
        await p.locator('[data-k="web-vorschau-farbmodus-hell"]').click()
        await expect(rahmen).to_have_attribute("src", vorschau + seite["slug"] + "/?farbmodus=hell")
        frame = await im_rahmen()
        await frame.wait_for_function(geladen, arg="hell")
        assert await frame.evaluate(hell_oder_dunkel) == ["hell", "hell"]
        await p.emulate_media(color_scheme="light")
    await b.foto("website-vorschau-herkunft")
    # Der gesperrte Versuch erscheint nur als Meldung in der Konsole (CSP oder CORS).
    # WebKit meldet auch den abgewiesenen Blick der Oberfläche in den Rahmen (contentDocument oben).
    b.fehler[:] = [f for f in b.fehler if "/api/befehl" not in f and "CORS" not in f and "Content Security Policy" not in f and "Failed to fetch" not in f
                   and ("from accessing a frame with origin \"" + vorschau + "\"") not in f]
    b.ohne_fehler("Vorschau in eigener Herkunft (Server)")
    # „Vorschau“ in der Werkzeugleiste des Editors: Der Knopf sichert den Text und zeigt ihn dort, wo sonst
    # das Blatt steht, im Entwurf (auch nach „Veröffentlicht“ eben), gezeichnet vom Renderer des Kerns.
    await p.goto(basis + "/admin/schreibwerkstatt/texte/" + urllib.parse.quote(seite["id"]))
    await p.locator('[data-k="text-vorschau"]').click()
    await expect(p.locator('[data-k="text-vorschau"]')).to_have_attribute("aria-pressed", "true")
    await expect(rahmen).to_have_attribute("src", vorschau + "/_entwurf" + seite["slug"] + "/?farbmodus=hell")
    await expect(inhalt.locator("main")).to_be_visible()
    await expect(p.locator("[data-blatt]")).to_have_count(0)
    # Esc führt zurück ins Blatt; der Weg bleibt derselbe.
    await p.keyboard.press("Escape")
    await expect(p.locator("[data-blatt]")).to_be_visible()
    await expect(p.locator('[data-k="text-vorschau"]')).to_have_attribute("aria-pressed", "false")
    await expect(p).to_have_url(basis + "/admin/schreibwerkstatt/texte/" + urllib.parse.quote(seite["id"]))
    b.ohne_fehler("Vorschau aus dem Editor (Server)")

    k.schritt("Übersicht mit „Zur Website“ und „Veröffentlichen“, Seiten als Texte (alter Weg öffnet den Text), über Website › Veröffentlichen veröffentlicht, erzeugte Startseite in der Vorschau, Paket als gültiges ZIP mit erzwungenem HTTPS; Entwurf und erzeugte Website in eigener Herkunft (Stile trotz upgrade-insecure-requests) ohne Weg zur Schnittstelle; keine dritte Ebene")
    await geschuetzte_seite(b, basis, k, vorschau)


async def geschuetzte_seite(b, basis, k, vorschau):
    p = b.p
    t = (await b.befehl("text_anlegen", {"titel": "Mitglieder", "bloecke": [{"art": "absatz", "text": "NUR-FUER-MITGLIEDER"}]}))["ok"]
    sid = t["id"]
    r = (await b.befehl("text_website_setzen", {"id": sid, "ort": "seite", "adresse": "mitglieder"}))["ok"]
    assert r["slug"] == "mitglieder", r
    assert "ok" in await b.befehl("text_website_schutz_setzen", {"id": sid, "passwort": "mitglieder-2026"})
    await p.goto(basis + "/admin/schreibwerkstatt/texte/%s/veroeffentlichen" % urllib.parse.quote(sid))
    # Der alte Weg führt in den Editor; das Seitenfeld „Angaben“ merkt sich der Browser (mit
    # `--nur website` war es noch nie offen).
    await angaben_oeffnen(p, "ort")
    await expect(p.locator('[data-k="ei-ort-seite"]')).to_be_checked()
    await expect(p.locator('[data-k="ei-adresse-feld"]')).to_have_value(re.compile("mitglieder"))
    await b.foto("website-seite-als-text")
    assert "ok" in await b.befehl("website_veroeffentlichen", {})
    st, _, inhalt = k.holen(vorschau + "/mitglieder/")
    assert st == 200 and b"NUR-FUER-MITGLIEDER" not in inhalt and b"entschluesseln" in inhalt, ("verschlüsselt veröffentlicht", st)
    # „Nur hier“: Mit der nächsten Veröffentlichung ist die Seite weg, die Menüs sind wie vorher.
    await p.locator('[data-k="ei-ort-hier"]').check()
    await expect(p.locator('[data-k="ei-wartet"]')).to_have_attribute("data-aenderung", "entfernen")
    assert "ok" in await b.befehl("website_veroeffentlichen", {})
    assert k.holen(vorschau + "/mitglieder/")[0] == 404
    assert all(x["id"] != sid for x in (await b.befehl("website_lesen"))["ok"]["seiten"])
    b.ohne_fehler("Geschützte Seite (Server)")
    k.schritt("Etappe 2c: Ein Text als geschützte Seite mit Adresse erscheint in der erzeugten Website nur verschlüsselt; „Nur hier“ nimmt ihn mit der nächsten Veröffentlichung heraus")
