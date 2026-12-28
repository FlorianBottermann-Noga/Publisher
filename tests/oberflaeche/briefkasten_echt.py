"""Webspace und Briefkasten gegen den echten Kern (Abnahme von Phase 3, docs/UMBAU.md 12.3).

Teil von kern.py („briefkasten“); braucht den Prüfserver mit `--webspace <ordner>`
(werkzeuge/browserablauf.sh startet ihn so). Dort laufen der SFTP-Server und der Webserver der
Tests auf 127.0.0.1 (`briefkasten.php` an `php -S`); `<ordner>/zugang.json` nennt Ports, Benutzer,
das Passwort und den Fingerabdruck, den „der Hoster“ angibt.

  1. Website › Webspace über den Assistenten (docs/VEREINFACHUNG.md 4.6): Fingerabdruck vergleichen
     und bestätigen; ein falsches Passwort lehnt der Server ab; mit dem richtigen trägt Publisher
     seinen SSH-Schlüssel in `.ssh/authorized_keys` ein und vergisst das Passwort; die Probedatei
     findet den Web-Ordner `html`; er ist belegt und wandert erst nach Bestätigung in die Quarantäne
     (`.well-known` bleibt); die Adresse antwortet über HTTPS (Test-CA), danach die Statuskarte.
  2. Gibt es schon eine Veröffentlichung, überträgt die Oberfläche sie nach der geprüften Adresse
     gleich (docs/VEREINFACHUNG.md › Etappe 0); „Erneut übertragen“ läuft danach ohne Fehler durch (ein
     Lauf zur Zeit, wer währenddessen bestellt, bekommt einen weiteren); was oben liegt, ist genau
     die Ausgabe der Werkstatt.
  3. Eine Seite mit Kontaktformular und „Veröffentlichen“: Die Übertragung läuft von selbst im
     Hintergrund, die Probe des Briefkastens gelingt, danach erst steht das Formular auf der Seite.
  4. Als Besucher in einem eigenen Browserkontext: die Seite unter https://beispiel.example.org
     (Playwright leitet die Anfragen an den Webserver im Test um). Ohne JavaScript steht nur der Hinweis
     da, kein Formular. Mit JavaScript löst das Formular die Rechenaufgabe im Browser und schickt die
     Nachricht; danach steht nur noch die Meldung da, und auf dem Webspace liegt nur ein
     verschlüsselter Brief.
  5. Briefkasten in der Werkstatt: „Jetzt abholen“, die Zahl der ungelesenen in der Navigation, der
     Brief nur als Text (HTML bleibt Text), danach ist der Eingang auf dem Webspace leer.
  6. Abgleich (Abnahme von Phase 4, 12.4): Auf dem Webspace ändert „ein Angreifer“ die Startseite bei
     gleicher Größe und legt `shell.php` ab. „Jetzt abgleichen“ zeigt rot und nennt `shell.php`; die
     Startseite ist repariert, `shell.php` liegt unverändert in der Quarantäne, und „Endgültig löschen“
     entfernt den Ordner nach Rückfrage.
  7. Sicherung: Einstellungen › Sicherung › „Jetzt sichern“; die neue Sicherung steht fertig in der
     Liste, und ihre Datei ist mit age verschlüsselt.
"""
import json, os, re
from playwright.async_api import expect
from fotos import foto, vom_foto

NACHRICHT = "Guten Tag,\n\nkommt <b>das hier</b> als Text an? <script>alert(1)</script>\n\nViele Grüße"


def _zugang(ordner):
    with open(os.path.join(ordner, "zugang.json"), encoding="utf-8") as f:
        return json.load(f)


async def _einzelheiten(p):
    """Klappt „Einzelheiten für Fachleute“ unter der Statuskarte auf (nach dem Laden sind sie zu)."""
    kopf = p.locator('[data-k="wsp-einzelheiten-kopf"]')
    await expect(kopf).to_be_visible(timeout=30000)
    if await kopf.get_attribute("aria-expanded") != "true":
        await kopf.click()
    await expect(kopf).to_have_attribute("aria-expanded", "true")


def _dateien(wurzel):
    """Alle Dateien unter `wurzel`, relativ und mit `/`."""
    aus = []
    for r, _, fs in os.walk(wurzel):
        for f in fs:
            aus.append(os.path.relpath(os.path.join(r, f), wurzel).replace(os.sep, "/"))
    return sorted(aus)


def _eingang(z):
    """Briefe im Eingang des Briefkastens auf dem Webspace (`publisher/` liegt neben `html`)."""
    o = os.path.join(z["platte"], "home", "web", "publisher", "eingang")
    return sorted(os.listdir(o)) if os.path.isdir(o) else []


async def _warten(b, bedingung, wie_lange=60, was=""):
    """Fragt `bedingung()` bis sie wahr ist (Hintergrundläufe der Werkstatt)."""
    for _ in range(wie_lange * 4):
        if await bedingung():
            return
        await b.p.wait_for_timeout(250)
    raise AssertionError("Nach %d s noch nicht: %s" % (wie_lange, was))


async def pruefen(b, basis, kern, browser, webspace, fotos, browsername):
    z = _zugang(webspace)
    p = b.p
    web = os.path.join(z["platte"], "home", "web", "html")

    # ------------------------------------------------ 1. Einrichten
    await p.goto(basis + "/admin/website/webspace")
    await expect(p.locator('[data-k="wsp-schritt-1"]')).to_have_attribute("data-offen", "1")
    # Die Adresse steht schon unter Website › Angaben: Schritt 1 nennt sie mit dem Weg dorthin.
    await expect(p.locator('[data-k="wsp-adresse-zeile"]')).to_contain_text(z["adresse"])
    await expect(p.locator('[data-k="wsp-adresse"]')).to_have_count(0)
    await p.locator('[data-k="wsp-host"]').fill("127.0.0.1")
    await p.locator('[data-k="wsp-port"]').fill(str(z["sftpPort"]))
    await p.locator('[data-k="wsp-benutzer"]').fill(z["benutzer"])
    await p.locator('[data-k="wsp-verbinden"]').click()
    await expect(p.locator('[data-k="wsp-fingerabdruck"]')).to_contain_text(z["fingerabdruck"])
    await expect(p.locator('[data-k="wsp-passwort"]')).to_have_count(0)
    await p.locator('[data-k="wsp-bestaetigen"]').click()
    await expect(p.locator('[data-k="wsp-schritt-1"]')).to_have_attribute("data-fertig", "1")
    await expect(p.locator('[data-k="wsp-schritt-2"]')).to_have_attribute("data-offen", "1")

    # Ein falsches Passwort lehnt der Server ab (424 anmeldung_abgelehnt); nichts wird eingetragen.
    heim = os.path.join(z["platte"], "home", "web")
    eingetragen = os.path.join(heim, ".ssh", "authorized_keys")
    b.erwarte(r"/api/befehl$", 424)
    await p.locator('[data-k="wsp-passwort"]').fill("ein-falsches-passwort")
    await p.locator('[data-k="wsp-anmelden-passwort"]').click()
    await expect(p.locator('[data-k="wsp-fehler-2"]')).to_be_visible()
    await expect(p.locator('[data-k="wsp-passwort"]')).to_have_value("")
    assert not os.path.exists(os.path.join(heim, ".ssh")), "ohne Anmeldung nichts eingetragen"

    # Mit dem richtigen trägt Publisher seinen Schlüssel ein und vergisst das Passwort. Gleich danach
    # sucht die Probedatei den Web-Ordner: html ist belegt (409), gewählt wird erst nach Bestätigung.
    b.erwarte(r"/api/befehl$", 409)
    await p.locator('[data-k="wsp-passwort"]').fill(z["passwort"])
    await p.locator('[data-k="wsp-anmelden-passwort"]').click()
    await expect(p.locator(".pb-toast")).to_contain_text("Publishers Schlüssel steht auf dem Webspace")
    await expect(p.locator('[data-k="wsp-schritt-2"]')).to_have_attribute("data-fertig", "1")
    w = (await b.befehl("webspace_lesen"))["ok"]
    assert w["anmeldung"] == "schluessel" and not w["passwortGemerkt"], w
    with open(eingetragen, encoding="utf-8") as f:
        zeilen = f.read().splitlines()
    assert [x.split()[:2] for x in zeilen] == [w["sshSchluessel"].split()[:2]], zeilen
    belegt = p.locator('[data-k="wsp-belegt"]')
    await expect(belegt.locator("code")).to_have_text(["index.php"], timeout=30000)
    assert os.path.isfile(os.path.join(web, "index.php")), "ohne Bestätigung bleibt alles"
    assert not [d for d in _dateien(web) if "probe" in d], "keine Probedatei bleibt liegen"
    await p.locator('[data-k="wsp-quarantaene"]').click()
    await expect(p.locator('[data-k="wsp-karte"]')).to_be_visible(timeout=30000)
    await expect(p.locator('[data-k="wsp-karte-titel"]')).to_have_text("Online unter " + z["adresse"])
    await expect(p.locator(".wsp")).to_have_attribute("data-eingerichtet", "1")
    assert not os.path.exists(os.path.join(web, "index.php")), "index.php ist in der Quarantäne"
    assert os.path.isfile(os.path.join(web, ".well-known", "acme-challenge", "x")), ".well-known bleibt"
    quarantaene = os.path.join(heim, "publisher", "quarantaene")
    assert any(d.endswith("/index.php") for d in _dateien(quarantaene)), _dateien(quarantaene)
    assert (await b.befehl("webspace_lesen"))["ok"]["webOrdner"] == z["webOrdner"]
    b.ohne_fehler("Webspace einrichten")
    kern.schritt("Webspace über den Assistenten gegen SFTP im Test: Fingerabdruck verglichen, falsches Passwort abgelehnt, mit dem richtigen den eigenen Schlüssel eingetragen und das Passwort vergessen, Web-Ordner über die Probedatei gefunden, belegt erst nach Bestätigung in der Quarantäne (.well-known bleibt), Adresse über HTTPS, Statuskarte")

    # ------------------------------------------------ 2. Übertragen
    # Gibt es schon eine Veröffentlichung, hat die Oberfläche sie nach der Adresse gleich
    # übertragen (Etappe 0); „Erneut übertragen“ bringt danach nichts Neues mehr, läuft aber ohne
    # Fehler durch. Es läuft immer nur ein Lauf; ruhig ist es, wenn keiner läuft.
    async def lesen():
        return (await b.befehl("webspace_lesen"))["ok"]
    def ruhig(w, nach=0):
        u = w["letzteUebertragung"]
        return not w.get("fortschritt") and bool(u and u.get("beendet")) and u["id"] > nach
    await _einzelheiten(p)
    a = (await b.befehl("website_veroeffentlichung"))["ok"].get("ausgabe") or {}
    if a.get("ordner") and not (a.get("veraltet") or a.get("fehler") or a.get("nichtHochladbar")):
        async def von_selbst():
            return os.path.isfile(os.path.join(web, "index.html")) and ruhig(await lesen())
        await _warten(b, von_selbst, 60, "von selbst übertragen nach der geprüften Adresse")
        u = (await lesen())["letzteUebertragung"]
        assert not u.get("fehler"), u
        await expect(p.locator('[data-k="wsp-zuletzt"]')).to_be_visible(timeout=10000)
    u = (await lesen())["letzteUebertragung"]
    vorher = u["id"] if u else 0
    await p.locator('[data-k="wsp-jetzt-hochladen"]').click()
    async def fertig():
        return ruhig(await lesen(), vorher)
    await _warten(b, fertig, 60, "„Erneut übertragen“ beendet")
    u = (await lesen())["letzteUebertragung"]
    assert not u.get("fehler"), u
    await expect(p.locator('[data-k="wsp-zuletzt"]')).to_be_visible(timeout=10000)
    await expect(p.locator('[data-k="wsp-fortschritt"]')).to_have_count(0, timeout=10000)
    assert os.path.isfile(os.path.join(web, "index.html")) and os.path.isfile(os.path.join(web, ".htaccess")), _dateien(web)[:20]
    await p.locator('[data-k="wsp-pruefen"]').click()
    await expect(p.locator('[data-k="wsp-punkt-startseite"]')).to_have_attribute("data-stufe", "gruen", timeout=60000)
    await expect(p.locator('.wsp-punkte > li[data-stufe="rot"]')).to_have_count(0)
    await b.foto("webspace-eingerichtet")
    b.ohne_fehler("Übertragen")
    kern.schritt("Nach der geprüften Adresse von selbst übertragen, „Erneut übertragen“ ohne Fehler, die Ausgabe liegt im Web-Ordner; Selbstprüfung ohne Rot, Startseite grün")

    # ------------------------------------------------ 3. Kontaktformular veröffentlichen
    # Ab Etappe 2c ist die Seite ein Text mit dem Ort „seite“ und der Adresse /schreiben.
    r = await b.befehl("text_anlegen", {"titel": "Schreiben", "bloecke": [
        {"art": "kontaktformular", "text": "", "daten": {"titel": "Schreib uns"}}]})
    assert "ok" in r, r
    r = await b.befehl("text_website_setzen", {"id": r["ok"]["id"], "ort": "seite", "adresse": "schreiben"})
    assert "ok" in r and r["ok"]["slug"] == "schreiben", r
    r = await b.befehl("website_veroeffentlichen", {})
    assert "ok" in r, r

    async def bereit():
        s = (await b.befehl("briefkasten_lesen"))["ok"]
        seite = os.path.join(web, "schreiben", "index.html")
        if not (s.get("bereit") and os.path.isfile(seite)):
            return False
        with open(seite, encoding="utf-8") as f:
            return 'data-briefkasten="/briefkasten.php"' in f.read()
    await _warten(b, bereit, 90, "Briefkasten bereit und Formular auf dem Webspace")
    s = (await b.befehl("briefkasten_lesen"))["ok"]
    assert s["probe"]["ausgang"] == "bestanden", s["probe"]
    assert os.path.isfile(os.path.join(web, "briefkasten.php"))
    assert _eingang(z) == [], "die Probe ist abgeholt"
    b.ohne_fehler("Veröffentlichen mit Kontaktformular")
    kern.schritt("Veröffentlichen lädt im Hintergrund hoch; die Probe des Briefkastens gelingt, erst danach steht das Formular auf der Seite")

    # ------------------------------------------------ 4. Als Besucher schreiben
    https = "https://%s" % z["adresse"]
    ziel = "https://127.0.0.1:%d" % z["httpsPort"]

    async def umleiten(route, request):
        # Wie DNS für beispiel.example.org: dieselbe Anfrage (mit Origin) an den Webserver im Test.
        koepfe = {n: w for n, w in (await request.all_headers()).items() if not n.startswith(":") and n != "content-length"}
        antwort = await route.fetch(url=ziel + request.url[len(https):], headers=koepfe, max_redirects=0)
        await route.fulfill(response=antwort)

    async def besucher(**optionen):
        k = await browser.new_context(locale="de-DE", ignore_https_errors=True, viewport={"width": 1280, "height": 900}, **optionen)
        await k.route(re.compile("^" + re.escape(https) + "/"), umleiten)
        return k

    # Ohne JavaScript: der Hinweis, kein Formular und keine leere Meldung.
    k = await besucher(java_script_enabled=False)
    v = await k.new_page()
    await v.goto(https + "/schreiben/")
    await expect(v.locator(".kontaktformular-ohne-skript")).to_be_visible()
    await expect(v.locator("form.kontaktformular-form")).to_be_hidden()
    await expect(v.locator(".kontaktformular-status")).to_be_hidden()
    await k.close()

    k = await besucher()
    besucher_fehler = []
    v = await k.new_page()
    v.on("pageerror", lambda e: besucher_fehler.append("Skriptfehler: " + str(e)))
    v.on("console", lambda m: besucher_fehler.append("Konsole: " + m.text) if m.type == "error" and not vom_foto(m) else None)
    await v.goto(https + "/schreiben/")
    form = v.locator("form.kontaktformular-form")
    await expect(form).to_be_visible()
    await expect(v.locator(".kontaktformular-ohne-skript")).to_be_hidden()
    await expect(v.locator(".kontaktformular-status")).to_be_hidden()
    await form.locator('input[name="name"]').fill("Robin Beispiel")
    await form.locator('input[name="email"]').fill("robin@example.org")
    await form.locator('input[name="betreff"]').fill("Frage aus dem Browser")
    await form.locator('textarea[name="nachricht"]').fill(NACHRICHT)
    await form.locator('button[type="submit"]').click()
    status = v.locator(".kontaktformular-status.kontaktformular-erfolg")
    await expect(status).to_be_visible(timeout=120000)
    await expect(form).to_be_hidden()
    await expect(v.get_by_role("link", name="Weitere Nachricht schreiben")).to_be_visible()
    await foto(v, os.path.join(fotos, "%s-briefkasten-gesendet.png" % browsername))
    assert not besucher_fehler, besucher_fehler[:3]
    await k.close()
    briefe = _eingang(z)
    assert len(briefe) == 1, briefe
    with open(os.path.join(z["platte"], "home", "web", "publisher", "eingang", briefe[0]), "rb") as f:
        roh = f.read()
    assert b"Robin" not in roh and b"robin@example.org" not in roh and "Grüße".encode() not in roh, "nur verschlüsselt"
    kern.schritt("Besucher: ohne JavaScript nur der Hinweis; mit JavaScript löst das Formular unter https://%s die Rechenaufgabe im Browser und sendet, danach nur die Meldung; auf dem Webspace liegt nur ein verschlüsselter Brief" % z["adresse"])

    # ------------------------------------------------ 5. Abholen und lesen
    await p.goto(basis + "/admin/briefkasten")
    await expect(p.locator('[data-k="bk-abholen"]')).to_be_enabled()
    await p.locator('[data-k="bk-abholen"]').click()
    zeile = p.locator("li.bk-zeile", has_text="Robin Beispiel")
    await expect(zeile).to_have_attribute("data-ungelesen", "1", timeout=30000)
    await expect(p.locator('[data-k="nav-briefkasten-zahl"]')).to_have_text("1")
    assert _eingang(z) == [], "abgeholt und auf dem Webspace gelöscht"
    await zeile.locator("a.bk-zeile-link").click()
    await expect(p.locator('[data-k="bk-nachricht"]')).to_have_text(NACHRICHT, use_inner_text=True)
    await expect(p.locator('[data-k="bk-nachricht"] b, [data-k="bk-nachricht"] script')).to_have_count(0)
    await expect(p.locator('[data-k="bk-email"]')).to_have_text("robin@example.org")
    # Der Betreff ist der Titel der Seite (und der Name des Briefs für Screenreader), nicht noch einmal im Brief.
    await expect(p.locator("h1.pb-seitentitel")).to_have_text("Frage aus dem Browser")
    await expect(p.locator("article.bk-brief")).to_have_attribute("aria-label", "Frage aus dem Browser")
    await expect(p.locator('[data-k="nav-briefkasten-zahl"]')).to_have_count(0)
    await b.foto("briefkasten-brief")
    b.ohne_fehler("Briefkasten")
    kern.schritt("Briefkasten: „Jetzt abholen“, eine ungelesene in der Navigation, der Brief nur als Text; der Eingang auf dem Webspace ist danach leer")

    # ------------------------------------------------ 6. Abgleich und Quarantäne (Phase 4)
    web = os.path.join(z["platte"], "home", "web", "html")
    quarantaene = os.path.join(z["platte"], "home", "web", "publisher", "quarantaene")
    vorher_q = set(os.listdir(quarantaene)) if os.path.isdir(quarantaene) else set()
    with open(os.path.join(web, "index.html"), "rb") as f:
        index = f.read()
    stelle = index.rfind(b"</html>")
    assert stelle > 0, "</html> in der Startseite"
    with open(os.path.join(web, "index.html"), "wb") as f:
        f.write(index[:stelle] + b"</HTML>" + index[stelle + 7:])
    shell = "<?php system($_GET['c']);"
    with open(os.path.join(web, "shell.php"), "w", encoding="utf-8") as f:
        f.write(shell)
    await p.goto(basis + "/admin/website/webspace")
    await _einzelheiten(p)
    stufe = p.locator('[data-k="wsp-abgleich-stufe"]')
    await expect(stufe).to_be_visible()
    # Läuft noch der Abgleich nach dem letzten Hochladen, wartet der Knopf.
    await expect(p.locator('[data-k="wsp-abgleichen"]')).to_be_enabled(timeout=60000)
    await p.locator('[data-k="wsp-abgleichen"]').click()
    await expect(stufe).to_have_attribute("data-stufe", "rot", timeout=60000)
    saetze = p.locator('[data-k="wsp-abgleich-saetze"]')
    await expect(saetze).to_contain_text("shell.php")
    await expect(saetze).to_contain_text("index.html")
    await expect(stufe).to_contain_text("2 repariert")
    with open(os.path.join(web, "index.html"), "rb") as f:
        assert f.read() == index, "Startseite repariert"
    assert not os.path.exists(os.path.join(web, "shell.php")), "shell.php nicht mehr im Web-Ordner"
    neu_q = sorted(set(os.listdir(quarantaene)) - vorher_q)
    assert len(neu_q) == 1 and neu_q[0].startswith("abgleich-"), neu_q
    with open(os.path.join(quarantaene, neu_q[0], "shell.php"), encoding="utf-8") as f:
        assert f.read() == shell, "unverändert in der Quarantäne"
    q = p.locator('[data-k="wsp-q-liste"] > li')
    erster = q.nth(0)
    await expect(erster).to_have_attribute("data-anlass", "abgleich")
    await expect(erster).to_contain_text(neu_q[0])
    await b.foto("abgleich-rot")
    await erster.locator('[data-k="wsp-q-loeschen-0"]').click()
    frage = p.locator('[data-k="wsp-q-frage"]')
    await expect(frage).to_contain_text(neu_q[0])
    await frage.locator('[data-k="wsp-q-ja"]').click()
    await expect(p.locator(".pb-toast")).to_contain_text("Aus der Quarantäne gelöscht.")
    await _warten(b, lambda: _fort(os.path.join(quarantaene, neu_q[0])), 30, "Ordner der Quarantäne gelöscht")
    await p.locator('[data-k="wsp-abgleichen"]').click()
    await expect(stufe).to_have_attribute("data-stufe", "gruen", timeout=60000)
    b.ohne_fehler("Abgleich")
    kern.schritt("Abgleich über die Oberfläche: veränderte Startseite und shell.php erkannt (rot), Startseite repariert, shell.php unverändert in der Quarantäne, „Endgültig löschen“ nach Rückfrage; danach grün")

    # ------------------------------------------------ 7. Sicherung (Phase 4)
    await p.goto(basis + "/admin/einstellungen/sicherung")
    zeilen = p.locator('[data-k="pe-sicherungen"] tbody tr[data-status="fertig"]')
    # Mit `--nur briefkasten` gibt es noch keine Sicherung: Dann fehlt die Liste, und sie kommt erst mit
    # der ersten. Ab Etappe 6 ist sie eingeklappt, „Jetzt sichern“ steht unter Sicherung und Schlüssel.
    jetzt = p.locator('#pe-sicherung [data-k="pe-jetzt-sichern"]')
    await expect(jetzt).to_be_visible()
    vorher = len([x for x in (await b.befehl("sicherung_liste"))["ok"]["sicherungen"] if x.get("status") == "fertig"])
    await jetzt.click()
    klappe = p.locator('[data-k="pe-sicherungen-klappe"]')
    await expect(klappe).to_be_visible(timeout=60000)
    if await klappe.get_attribute("aria-expanded") != "true":
        await klappe.click()
    await expect(zeilen).to_have_count(vorher + 1, timeout=60000)
    liste = await p.evaluate("() => Verbindung.befehl('sicherung_liste', {})")
    fertig = [x for x in liste["sicherungen"] if x.get("status") == "fertig" and x.get("download")]
    assert fertig, liste
    st, _, roh = kern.holen(basis + fertig[0]["download"])
    assert st == 200 and roh.startswith(b"age-encryption.org/v1"), (st, roh[:40])
    await b.foto("sicherung-neu")
    b.ohne_fehler("Sicherung")
    kern.schritt("Sicherung über die Oberfläche: „Jetzt sichern“, die neue Sicherung steht fertig in der Liste, ihre Datei ist mit age verschlüsselt")


async def _fort(pfad):
    return not os.path.exists(pfad)
