"""Werkstatt (docs/UMBAU.md 12.1; seiten/werkstatt.js, Attrappe 00-kern.js): die Einrichtung aus einer
leeren Werkstatt (Grundeinrichtung mit Name, Anrede, Ort der Daten und Zustimmung, Sprache von Publisher
im Menü oben rechts, Wiederherstellungsschlüssel genau einmal mit Kopieren, Druckblatt und Bestätigung,
daneben der Ordner für Sicherungen, danach die Schreibwerkstatt), der Wechsel zwischen Websites mit Neuladen und je Website
gemerkten Ansichten, das Anlegen und Entfernen (Publisher löscht nichts und nennt den Ordner), der
Schutz für Ungesichertes, die Meldung, wenn ein anderes Fenster die Website gewechselt hat, und das
Wiederherstellen als Assistent („Woher kommt die Sicherung?“: aus einer Sicherungsdatei oder vom
Webspace).

Jeder Teil in TEILE läuft in eigenen Browserkontexten und lässt sich einzeln starten:
`python3 tests/oberflaeche/ablauf.py --nur <teil>`. Die Attrappe beginnt mit `?einrichtung` als leere
Werkstatt, mit `?neu` als Beispielwerkstatt (eine Website „Alex Beispiel“).
"""
import re
from playwright.async_api import expect
from .einstellungen import klappe_auf
from .gemeinsam import ZIELE_JS, adresse, bereit, einst_oeffnen, element_foto, fotopfad, krumen_sind, ohne_waagrecht, schritt

SCHLUESSEL = re.compile(r"^AGE-SECRET-KEY-1[A-Z0-9]{58}$")
# Der Ordner der Werkstatt in der Attrappe (00-kern.js, WURZEL; erfunden).
WURZEL = "/Users/alex/Library/Application Support/Publisher"


async def kontext(b, basis, **o):
    werte = {"viewport": {"width": 1440, "height": 900}, "device_scale_factor": 1, "locale": "de-DE"}
    werte.update(o)
    k = await b.new_context(**werte)
    await k.grant_permissions(["clipboard-read", "clipboard-write"], origin=basis)
    return k


def beobachten(p, fehler):
    p.on("pageerror", lambda e: fehler.append("Skriptfehler: " + str(e)))
    p.on("console", lambda m: fehler.append("Konsole: " + m.text) if m.type == "error" else None)


async def stand(p):
    """Der Stand der Werkstatt, wie der Kern ihn meldet (werkstatt_stand)."""
    return await p.evaluate("() => Verbindung.werkstatt('werkstatt_stand', {})")


def gruppiert(s):
    """Wie das Druckblatt (werkstatt.js, gruppiert): der Anfang am Stück, der Rest in Fünfergruppen."""
    kopf = "AGE-SECRET-KEY-1"
    assert s.startswith(kopf), s
    rest = s[len(kopf):]
    return kopf + " " + " ".join(rest[i:i + 5] for i in range(0, len(rest), 5))


async def wechsler_oeffnen(p):
    """Öffnet das Menü unter dem Logo (auf dem Handy erst die Schublade) und gibt es zurück."""
    if await p.evaluate("() => matchMedia('(max-width: 599px)').matches") and await p.locator(".pb-nav-schublade").count() == 0:
        await p.locator('[data-k="nav-menue"]').click()
    knopf = p.locator('nav.pb-nav:not([hidden]) [data-k="wk-wechsler"]')
    await expect(knopf).to_be_visible()
    if await knopf.get_attribute("aria-expanded") != "true":
        await knopf.click()
    await expect(knopf).to_have_attribute("aria-expanded", "true")
    menue = p.get_by_role("menu", name="Website wechseln")
    await expect(menue).to_be_visible()
    return menue


async def wechsler_name(p):
    return p.locator('nav.pb-nav:not([hidden]) [data-k="wk-wechsler"] .wk-wechsler-name')


async def ohne_wechsler(p):
    """Mit einer Website zeigt die Seitenleiste keinen Wechsler (docs/UMBAU.md E37)."""
    await expect(p.locator("nav.pb-nav")).to_be_visible()
    await expect(p.locator('[data-k="wk-wechsler"]')).to_have_count(0)


async def neue_website_oeffnen(p, basis):
    """Öffnet „Neue Website“ aus Einstellungen › Du und Publisher (dort gibt es sie immer) und gibt das Fenster zurück."""
    await p.goto(adresse(basis, "einstellungen", "du"))
    await p.locator('[data-k="wk-neu"]').first.click()
    fenster = p.locator('[data-k="wk-neu-fenster"]')
    await expect(fenster).to_be_visible()
    return fenster


async def einrichtung_100(b, basis):
    """Einrichtung aus einer leeren Werkstatt: Ein tiefer Link führt zur Einrichtung unter /admin/.
    Schritt 1, die Grundeinrichtung: Name freiwillig, Du oder Sie gilt sofort, die Sprache von Publisher
    im Menü oben rechts gilt sofort und übersteht vor der Einrichtung ein Neuladen (die Anrede ebenso);
    keine Angaben einer Website; ohne Zustimmung kein Weiter (Meldung am Kästchen), Nutzungsbedingungen
    und Datenschutzhinweise im Fenster, ein Cloud-Ordner am Feld abgelehnt. Schritt 2: der
    Wiederherstellungsschlüssel genau einmal (Fokus auf „Kopieren“, Enter kopiert, Druckblatt mit dem
    Schlüssel in Gruppen, Fingerabdruck und Ordner, weiter erst nach „aufbewahrt“, ein Sprachwechsel
    lässt ihn stehen), nirgends gespeichert, daneben der Ordner für Sicherungen (ohne Programmfenster
    nur der Hinweis, dass er sich später wählen lässt; mit Programmfenster „Ordner wählen …“); danach die Schreibwerkstatt mit Gruß, die erste Website nach
    dem Namen im Wechsler, die gewählte Sprache für die ganze Werkstatt, Anrede und Name unter
    Einstellungen › Du und Publisher. Eine Werkstatt mit Website, aber ohne Schlüssel (etwa nach einer
    Wiederherstellung) zeigt die gespeicherten Angaben und erzeugt nur den Schlüssel. Auf dem Handy ohne
    waagrechtes Scrollen."""
    k = await kontext(b, basis)
    p = await k.new_page()
    fehler = []
    beobachten(p, fehler)

    def ohne_fehler(wo):
        assert not fehler, "%s: %s" % (wo, fehler[:3])

    async def foto(name):
        await bereit(p)
        await p.screenshot(path=fotopfad("werkstatt-" + name + ".png"))

    # ------------------------------------------------ Schritt 1: Grundeinrichtung
    await p.goto(adresse(basis, "schreibwerkstatt", "texte") + "?einrichtung")
    karte = p.locator('[data-k="wk-einrichtung"]')
    await expect(karte).to_be_visible()
    await expect(p).to_have_url(adresse(basis) + "?einrichtung")
    await expect(p.locator("nav.pb-nav")).to_have_count(0)
    await expect(p).to_have_title("Publisher")
    await expect(karte.locator(".wk-schritt")).to_have_text("Schritt 1 von 2 · Grundeinrichtung")
    await expect(karte.get_by_role("progressbar")).to_have_attribute("aria-valuenow", "1")
    await expect(karte.locator("h1")).to_have_text("Willkommen bei Publisher")
    await expect(karte.locator('[data-k="wk-info"] li')).to_have_count(3)
    name, weiter, zust = p.locator('[data-k="wk-ein-name"]'), p.locator('[data-k="wk-ein-weiter"]'), p.locator('[data-k="wk-ein-zustimmung"]')
    ordner = p.locator('[data-k="wk-ein-datenordner"]')
    await expect(name).to_be_focused()
    await expect(weiter).to_have_text("Weiter zu Schritt 2")
    await expect(weiter).to_be_enabled()
    await expect(zust).not_to_be_checked()
    s = await stand(p)
    assert not s["eingerichtet"] and s["websites"] == [] and s["offen"] is None, s
    assert not s["zugestimmt"] and s["zustimmung"] is None and s["datenordnerWaehlbar"] and s["datenordner"] == WURZEL, s
    # Publisher ist nicht nur für Websites da: Angaben einer Website fragt die Einrichtung nicht ab.
    await expect(p.locator('[data-k="wk-ein-adresse"], [data-k="wk-ein-theme"]')).to_have_count(0)
    # Der Ort der Daten: Vorgabe ist der Ordner der Werkstatt; ohne Programmfenster nur das Feld.
    await expect(ordner).to_have_value(WURZEL)
    await expect(p.locator('[data-k="wk-ein-datenordner-waehlen"]')).to_have_count(0)
    await foto("einrichtung")
    # Du oder Sie gilt sofort für alle Texte; vor der Einrichtung merkt sie sich dieser Browser.
    anrede = p.get_by_role("radiogroup", name="Anrede")
    await expect(anrede.get_by_role("radio", name="Du")).to_have_attribute("aria-checked", "true")
    await anrede.get_by_role("radio", name="Sie").click()
    await expect(karte.locator(".wk-text").first).to_have_text("Ihre lokale Schreibwerkstatt, Bibliothek und Website-Veröffentlichung.")
    await expect(name).to_have_attribute("placeholder", "Wie Publisher Sie nennen soll")
    await p.reload()
    await expect(name).to_have_attribute("placeholder", "Wie Publisher Sie nennen soll")
    await expect(anrede.get_by_role("radio", name="Sie")).to_have_attribute("aria-checked", "true")
    await anrede.get_by_role("radio", name="Du").click()
    await expect(name).to_have_attribute("placeholder", "Wie Publisher dich nennen soll")
    # Die Sprache von Publisher: das Menü oben rechts; sie gilt sofort und übersteht ein Neuladen.
    sprache = p.locator('[data-k="wk-sprache"]')
    await expect(sprache).to_have_attribute("aria-label", "Sprache von Publisher: Deutsch")
    await sprache.click()
    menue = p.get_by_role("menu", name="Sprache von Publisher")
    await expect(menue).to_be_visible()
    await expect(menue.get_by_role("menuitem")).to_have_count(4)
    await menue.locator('[data-k="wk-sprache-en"]').click()
    await expect(karte.locator("h1")).to_have_text("Welcome to Publisher")
    await expect(p.locator("html")).to_have_attribute("lang", "en")
    await expect(sprache).to_be_focused()
    await expect(sprache).to_have_attribute("aria-label", "Language of Publisher: English")
    # Das Englische kennt kein Du und Sie.
    await expect(p.locator('[data-k="wk-ein-anrede"]')).to_have_count(0)
    await p.reload()
    await expect(karte.locator("h1")).to_have_text("Welcome to Publisher")
    await expect(sprache).to_have_attribute("aria-label", "Language of Publisher: English")
    # Ohne Zustimmung geht es nicht weiter: die Meldung am Kästchen, der Fokus dorthin.
    await weiter.click()
    await expect(zust).to_have_attribute("aria-invalid", "true")
    await expect(p.locator("#wk-ein-zustimmung-fehler")).to_contain_text("Please agree to the terms of use.")
    await expect(zust).to_be_focused()
    assert not (await stand(p))["eingerichtet"], "Einrichtung ohne Zustimmung"
    # Beide Texte öffnen sich im Fenster (auf Deutsch, mit Hinweis); das Kästchen bleibt, wie es war.
    fenster = p.locator('[data-k="wk-rechtstext-fenster"]')
    for link, titel, abschnitt in (("wk-ein-nb", "Terms of use", "Deine Inhalte"),
                                   ("wk-ein-dh", "Privacy notice", "Was Publisher bei der Einrichtung speichert")):
        await p.locator('[data-k="%s"]' % link).click()
        await expect(fenster).to_be_visible()
        await expect(fenster.get_by_role("heading", name=titel)).to_be_visible()
        await expect(fenster).to_contain_text("exist")
        await expect(fenster).to_contain_text(abschnitt)
        await expect(p.locator('[data-k="wk-rechtstext-fertig"]')).to_be_focused()
        await p.locator('[data-k="wk-rechtstext-fertig"]').click()
        await expect(fenster).to_have_count(0)
        await expect(p.locator('[data-k="%s"]' % link)).to_be_focused()
    await expect(zust).not_to_be_checked()
    await zust.check()
    await expect(zust).not_to_have_attribute("aria-invalid", "true")
    await expect(p.locator("#wk-ein-zustimmung-fehler")).to_have_count(0)
    # Einen Ordner, den ein Cloud-Dienst abgleicht, lehnt der Kern am Feld ab (Fokus dorthin).
    await ordner.fill("/Users/alex/Library/CloudStorage/OneDrive-Privat/Publisher")
    await weiter.click()
    await expect(ordner).to_have_attribute("aria-invalid", "true")
    await expect(ordner).to_have_attribute("aria-describedby", "wk-ein-datenordner-fehler")
    await expect(p.locator("#wk-ein-datenordner-fehler")).to_contain_text("OneDrive")
    await expect(ordner).to_be_focused()
    s = await stand(p)
    assert not s["eingerichtet"] and not s["zugestimmt"] and s["datenordner"] == WURZEL, s
    await foto("einrichtung-fehler")
    await ordner.fill(WURZEL)
    await expect(ordner).not_to_have_attribute("aria-invalid", "true")
    await expect(p.locator("#wk-ein-datenordner-fehler")).to_have_count(0)
    await name.fill("Kim Beispiel")
    # Die Karte blendet nur beim Erscheinen ein, nicht bei jedem Neuaufbau (Tippen, Meldungen).
    await expect(karte).to_have_attribute("data-still", "1")
    assert await karte.evaluate("x => getComputedStyle(x).animationName") == "none"
    await ohne_waagrecht(p, 1440, "Einrichtung 1440")
    ohne_fehler("Einrichtung: Grundeinrichtung")
    schritt("Einrichtung, Schritt 1 (Grundeinrichtung): tiefer Link führt zur Einrichtung unter /admin/, keine Angaben einer Website, Du/Sie und die Sprache im Menü oben rechts gelten sofort und überstehen ein Neuladen, ohne Zustimmung kein Weiter (Meldung und Fokus am Kästchen), beide Rechtstexte im Fenster ohne Haken, Cloud-Ordner am Feld abgelehnt")

    # ------------------------------------------------ Schritt 2: der Wiederherstellungsschlüssel
    await weiter.click()
    schl = p.locator('[data-k="wk-schluessel"]')
    await expect(schl).to_be_visible()
    await expect(karte).to_have_count(0)
    await expect(schl.locator(".wk-schritt")).to_have_text("Step 2 of 2 · Security")
    await expect(schl.get_by_role("progressbar")).to_have_attribute("aria-valuenow", "2")
    await expect(schl.locator("h1")).to_have_text("Your recovery key")
    await expect(schl).to_contain_text("shows it only this once")
    geheim = p.locator('[data-k="wk-ein-schluessel-wert"]')
    await expect(geheim).to_have_text(SCHLUESSEL)
    await expect(p.locator('[data-k="wk-ein-schluessel-kopieren"]')).to_be_focused()
    s = await stand(p)
    assert s["eingerichtet"] and s["offen"] == "kim-beispiel" and s["sprache"] == "en" and s["zugestimmt"], s
    assert s["name"] == "Kim Beispiel" and s["anrede"] == "du" and s["zustimmung"]["fassung"] == s["rechtstexte"], s
    await expect(schl.locator(".wk-fp")).to_contain_text("Key ID " + s["schluessel"])
    schluessel = (await geheim.inner_text()).strip()
    # Das Menü der Sprache bleibt oben rechts; ein Wechsel lässt den Schlüssel stehen.
    await p.locator('[data-k="wk-sprache"]').click()
    await p.locator('[data-k="wk-sprache-fr"]').click()
    await expect(schl.locator("h1")).to_have_text("Ta clé de récupération")
    await expect(geheim).to_have_text(schluessel)
    await p.locator('[data-k="wk-sprache"]').click()
    await p.locator('[data-k="wk-sprache-en"]').click()
    await expect(schl.locator("h1")).to_have_text("Your recovery key")
    await expect(geheim).to_have_text(schluessel)
    await p.locator('[data-k="wk-ein-schluessel-kopieren"]').focus()
    # Ein schneller Druck auf die Eingabetaste kopiert, statt weiterzugehen.
    await p.keyboard.press("Enter")
    await expect(schl).to_be_visible()
    assert await p.evaluate("() => navigator.clipboard.readText()") == schluessel, "Schlüssel nicht kopiert"
    # HTML als Attribut (srcdoc) kommt nie in die Oberfläche: Die Prüfung der Quellen verbietet das
    # Wort, und kommt der Name doch einmal aus Daten, lehnen Trusted Types ihn zur Laufzeit ab. Eine
    # Adresse, die P.h nicht erlaubt, verwirft es mit einer Meldung in der Konsole.
    ohne_fehler("Einrichtung: vor der Probe der Laufzeitsperren")
    r = await p.evaluate("""() => {
        let html; try { P.h('iframe', {['src' + 'doc']: '<p>x</p>'}); html = 'gesetzt'; } catch (e) { html = e.name; }
        const f = P.h('iframe', {src: 'javascript:alert(1)'});
        return [html, f.hasAttribute('src')]; }""")
    assert r == ["TypeError", False], r
    assert any("TrustedHTML" in f for f in fehler) and any("nicht erlaubte Adresse" in f for f in fehler), fehler
    assert all("TrustedHTML" in f or "Trusted Type" in f or "nicht erlaubte Adresse" in f for f in fehler), fehler
    fehler.clear()
    # Der Schlüssel steht nirgends im Browser: weder in localStorage noch in sessionStorage.
    gespeichert = await p.evaluate("() => [localStorage, sessionStorage].map(s => Object.keys(s).map(k => s.getItem(k)).join(' ')).join(' ')")
    assert schluessel not in gespeichert, "Schlüssel im Speicher des Browsers"
    # Das Druckblatt: nur der Schlüssel in Gruppen, Fingerabdruck, Zeit, Ordner und Hinweis.
    await p.emulate_media(media="print")
    blatt = p.locator(".wk-druckblatt")
    await expect(blatt).to_be_visible()
    await expect(p.locator("#app")).to_be_hidden()
    await expect(blatt.locator("h1")).to_have_text("Recovery key")
    await expect(blatt.locator(".wk-druck-schluessel")).to_have_text(gruppiert(schluessel))
    await expect(blatt).to_contain_text(s["schluessel"])
    await expect(blatt).to_contain_text(WURZEL)
    await expect(blatt).to_contain_text("every website in Publisher")
    await p.screenshot(path=fotopfad("werkstatt-einrichtung-druck.png"))
    await p.emulate_media(media="screen")
    await expect(blatt).to_be_hidden()
    # Weiter erst nach der Bestätigung; der Knopf erklärt, was fehlt.
    fertig = p.locator('[data-k="wk-ein-fertig"]')
    await expect(fertig).to_have_attribute("aria-disabled", "true")
    # Daneben der Ordner für Sicherungen; ohne Programmfenster lässt er sich später wählen.
    ordner = schl.locator('[data-k="wk-ein-sicherung"]')
    await expect(ordner).to_contain_text("Publisher backs up every day.")
    await expect(ordner).to_contain_text("later under Settings › Backup and key")
    await expect(p.locator('[data-k="wk-ein-sicherung-waehlen"], [data-k="wk-ein-sicherungsordner"]')).to_have_count(0)
    await fertig.click(force=True)
    await expect(p.locator(".pb-toast")).to_contain_text("First confirm that you have stored the key.")
    await expect(schl).to_be_visible()
    await foto("einrichtung-schluessel")
    await p.locator('[data-k="wk-ein-schluessel-notiert"]').check()
    await expect(fertig).not_to_have_attribute("aria-disabled", "true")
    ohne_fehler("Einrichtung: Schlüssel")
    schritt("Einrichtung, Schritt 2: Wiederherstellungsschlüssel genau einmal (Fokus auf „Kopieren“, Enter kopiert), Sprachwechsel lässt ihn stehen, nicht im Speicher des Browsers, Druckblatt mit Schlüssel in Gruppen, Fingerabdruck und Ordner, weiter erst nach „aufbewahrt“; daneben der Ordner für Sicherungen mit dem Hinweis auf später")

    # ------------------------------------------------ Danach: die Schreibwerkstatt
    await fertig.click()
    # Publisher ist zuerst eine Schreibwerkstatt (ab 1.0.0 mit ausgeschalteter Website und ohne Seiten):
    # Alle Texte begrüßt mit Namen und bietet darunter die Website an. Der Schalter fragt ab 1.3.0
    # nach den ersten Seiten; angelegt werden nur die gewählten, danach stehen sie in der Liste.
    await expect(p).to_have_url(adresse(basis, "schreibwerkstatt", "texte"))
    await expect(p.locator('[data-k="tx-leer"]')).to_contain_text("Welcome, Kim Beispiel")
    await expect(p.locator(".tx-zeile")).to_have_count(0)
    await expect(p.locator("nav.pb-nav")).to_be_visible()
    await expect(p.locator('nav.pb-nav [data-k="nav-website"]')).to_have_count(0)
    assert (await stand(p))["websiteFunktion"] is False
    angebot = p.locator('[data-k="tx-website-angebot"]')
    await expect(angebot).to_contain_text("Publisher can also turn your texts into a website of your own.")
    schalter = angebot.locator('[data-k="tx-website-schalter"]')
    await expect(schalter).to_have_attribute("aria-checked", "false")
    await expect(schalter).to_have_attribute("aria-label", "Switch website on")
    await foto("schreibwerkstatt-leer")
    await schalter.click()
    neu = p.locator('[data-k="wk-seiten-frage"]')
    await expect(neu).to_be_visible()
    await expect(neu.locator(".pb-fenster-titel")).to_have_text("Create first pages?")
    await expect(neu.locator("label")).to_have_text(["Home", "Blog", "About me", "Contact", "Legal notice", "Privacy policy", "Terms of use"])
    await expect(neu).to_contain_text("You can rename, delete and add pages at any time under Website › Pages.")
    await expect(p.locator('[data-k="wk-seiten-anlegen"]')).to_be_focused()
    await expect(p.locator(".tx-zeile")).to_have_count(0)
    await foto("website-eingeschaltet")
    for x in ("impressum", "datenschutz", "nutzungsbedingungen"):
        await p.locator('[data-k="wk-seite-%s"]' % x).uncheck()
    await p.locator('[data-k="wk-seiten-anlegen"]').click()
    await expect(neu).to_have_count(0)
    await expect(p.locator('[data-k="tx-neu"]')).to_be_focused()
    await expect(p.locator(".pb-seitentitel")).to_have_text("All texts (4)")
    await expect(p.locator(".tx-zeile")).to_have_count(4)
    await expect(angebot).to_have_count(0)
    await expect(p.locator('nav.pb-nav [data-k="nav-website"]')).to_be_visible()
    assert (await stand(p))["websiteFunktion"] is True
    await ohne_wechsler(p)
    await expect(p.locator("html")).to_have_attribute("lang", "en")
    await expect(blatt).to_have_count(0)
    s = await stand(p)
    assert s["sprache"] == "en" and [w["kennung"] for w in s["websites"]] == ["kim-beispiel"], s
    w = s["websites"][0]
    assert (w["name"], w["sprache"], w["offen"]) == ("Kim Beispiel", "en", True) and not w["adresse"], w
    z = await p.evaluate("() => JSON.parse(localStorage.getItem('publisher.attrappe@kim-beispiel'))")
    assert z["website"]["theme"] == s["standardTheme"] and z["sicherung"]["schluessel"] == s["schluessel"], (z["website"], z["sicherung"])
    # Die Sprache gehört der Werkstatt: Ein abweichender Wert in diesem Browser ändert sie nicht.
    await p.evaluate("() => localStorage.setItem('publisher.sprache', 'de')")
    await p.reload()
    await expect(p.locator("nav.pb-nav")).to_be_visible()
    await expect(p.locator("html")).to_have_attribute("lang", "en")
    # Unter Einstellungen › Du und Publisher gewählt, gilt sie für die ganze Werkstatt.
    await einst_oeffnen(p, "du")
    await p.get_by_role("radiogroup", name="Interface language").get_by_role("radio", name="Deutsch").click()
    await expect(p.locator("html")).to_have_attribute("lang", "de")
    await expect(p.locator(".pb-toast")).to_be_visible()
    assert (await stand(p))["sprache"] == "de"
    # Anrede und Name stehen dort ebenfalls; die Anrede gilt sofort und gehört der Werkstatt.
    await expect(p.locator('[data-k="pe-name"]')).to_have_value("Kim Beispiel")
    # Ab 1.0.0 speichert sich der Name von selbst (Eingabetaste oder Verlassen des Felds): kein Knopf.
    await expect(p.locator('[data-k="pe-name-speichern"]')).to_have_count(0)
    await expect(p.locator("#pe-name-zeile button")).to_have_count(0)
    await p.get_by_role("radiogroup", name="Anrede").get_by_role("radio", name="Sie").click()
    await p.wait_for_function("() => P.zustand.werkstatt && P.zustand.werkstatt.anrede === 'sie'")
    await expect(p.locator('[data-k="pe-name"]')).to_have_attribute("placeholder", "Ohne Namen")
    await expect(p.locator("#pe-name-zeile")).to_contain_text("Damit begrüßt Sie Publisher")
    await p.locator('[data-k="pe-name"]').fill("Kim B.")
    await p.locator('[data-k="pe-name"]').press("Enter")
    await p.wait_for_function("() => P.zustand.werkstatt && P.zustand.werkstatt.name === 'Kim B.'")
    await expect(p.locator(".pb-toast")).to_contain_text("Gespeichert.")
    s = await stand(p)
    assert s["anrede"] == "sie" and s["name"] == "Kim B.", s
    # Verlassen des Felds speichert ebenso; unverändert verlassen speichert nichts.
    await p.locator(".pb-toast").wait_for(state="detached", timeout=15000)
    await p.locator('[data-k="pe-name"]').focus()
    await p.keyboard.press("Tab")
    await p.wait_for_timeout(300)
    await expect(p.locator(".pb-toast")).to_have_count(0)
    await p.locator('[data-k="pe-name"]').fill("Kim Beispiel")
    await p.keyboard.press("Tab")
    await p.wait_for_function("() => P.zustand.werkstatt && P.zustand.werkstatt.name === 'Kim Beispiel'")
    await expect(p.locator(".pb-toast")).to_contain_text("Gespeichert.")
    await expect(p.locator('[data-k="pe-name"]')).to_have_value("Kim Beispiel")
    await p.locator('[data-k="pe-name"]').fill("Kim B.")
    await p.locator('[data-k="pe-name"]').press("Enter")
    await p.wait_for_function("() => P.zustand.werkstatt && P.zustand.werkstatt.name === 'Kim B.'")
    await p.reload()
    await expect(p.locator("#pe-name-zeile")).to_contain_text("Damit begrüßt Sie Publisher")
    await p.get_by_role("radiogroup", name="Anrede").get_by_role("radio", name="Du").click()
    await expect(p.locator("#pe-name-zeile")).to_contain_text("Damit begrüßt dich Publisher")
    await p.wait_for_function("() => P.zustand.werkstatt && P.zustand.werkstatt.anrede === 'du'")
    assert (await stand(p))["anrede"] == "du"
    # Ein zweites Einrichten lehnt der Kern ab.
    r = await p.evaluate("() => Verbindung.werkstatt('werkstatt_einrichten', {sprache: 'de'}).then(() => 'ok', f => f.code)")
    assert r == "konflikt", r
    await foto("nach-einrichtung")
    ohne_fehler("Einrichtung: danach")
    schritt("Nach der Einrichtung: die leere Schreibwerkstatt mit Gruß und ohne Website (darunter das Angebot mit Schalter; Einschalten legt Startseite, Blog, Über mich und Kontakt an, ein Fenster erklärt sie, Enter schließt es, der Fokus geht zu „New text“), die erste Website nach dem Namen (ohne Adresse, Sprache von Publisher, Standard-Theme; mit einer Website kein Wechsler) und mit dem Schlüssel der Werkstatt; die Sprache gehört der Werkstatt (ein anderer Wert im Browser ändert sie nicht, Einstellungen › Sprache setzt sie), dort auch Anrede (sofort) und Name (Eingabetaste); zweites Einrichten abgelehnt")

    # ------------------------------------------------ Website da, Schlüssel fehlt
    await p.evaluate("""() => window.__PUBLISHER_ATTRAPPE__.werkstattAendern(w => { w.schluessel = null; w.schluesselSeit = null;
      w.dialog = true; w.dialogWahl = { ordner: 'E:/Sicherungen/Publisher' }; })""")
    await p.goto(adresse(basis, "website"))
    karte = p.locator('[data-k="wk-einrichtung"]')
    await expect(karte).to_be_visible()
    await expect(p).to_have_url(adresse(basis))
    await expect(p.locator('[data-k="wk-vorhanden"]')).to_contain_text("Es fehlt nur noch dein Wiederherstellungsschlüssel")
    # Die gespeicherten Angaben stehen schon da; der Ort der Daten ist fest, es gibt ja eine Website.
    await expect(p.locator('[data-k="wk-ein-name"]')).to_have_value("Kim B.")
    await expect(p.locator('[data-k="wk-ein-zustimmung"]')).to_be_checked()
    await expect(p.locator('[data-k="wk-ein-datenordner"]')).to_have_attribute("readonly", "")
    await weiter.click()
    await expect(geheim).to_have_text(SCHLUESSEL)
    # Mit Programmfenster wählt „Ordner wählen …“ den Ordner für Sicherungen gleich hier.
    waehlen = p.locator('[data-k="wk-ein-sicherung-waehlen"]')
    await expect(waehlen).to_have_text("Ordner wählen …")
    await waehlen.click()
    await expect(p.locator('[data-k="wk-ein-sicherungsordner"]')).to_have_text("E:/Sicherungen/Publisher")
    await expect(waehlen).to_have_text("Anderen Ordner wählen …")
    await expect(waehlen).to_be_focused()
    assert (await stand(p))["sicherungsordner"] == "E:/Sicherungen/Publisher"
    await expect(geheim).to_have_text(SCHLUESSEL)
    await p.locator('[data-k="wk-ein-schluessel-notiert"]').check()
    await fertig.click()
    await expect(p).to_have_url(adresse(basis, "schreibwerkstatt", "texte"))
    await ohne_wechsler(p)
    s2 = await stand(p)
    assert s2["eingerichtet"] and s2["schluessel"] != s["schluessel"] and len(s2["websites"]) == 1, s2
    ohne_fehler("Einrichtung: nur Schlüssel")
    schritt("Werkstatt mit Website, aber ohne Schlüssel: Die Einrichtung zeigt die gespeicherten Angaben (Ort der Daten fest), erzeugt nur den Schlüssel (daneben „Ordner wählen …“ mit Programmfenster) und öffnet danach die vorhandene Website")
    await k.close()

    # ------------------------------------------------ Handy 390
    k = await kontext(b, basis, viewport={"width": 390, "height": 844}, is_mobile=True, has_touch=True)
    p = await k.new_page()
    beobachten(p, fehler)
    await p.goto(adresse(basis) + "?einrichtung")
    await expect(p.locator('[data-k="wk-einrichtung"]')).to_be_visible()
    await bereit(p)
    await ohne_waagrecht(p, 390, "Einrichtung 390")
    klein = await p.evaluate(ZIELE_JS, ".wk")
    assert not klein, ("Einrichtung auf dem Handy: Ziele unter 44 px", klein)
    await p.screenshot(path=fotopfad("werkstatt-einrichtung-390.png"))
    # html und body rollen nicht (publisher.css); die Fläche unter dem Kopf rollt, „Weiter“ ist erreichbar.
    weiter = p.locator('[data-k="wk-ein-weiter"]')
    await p.locator('[data-k="wk-ein-name"]').fill("Kim Beispiel")
    await expect(weiter).not_to_be_in_viewport()
    await p.mouse.move(195, 500)
    await p.mouse.wheel(0, 2400)
    await expect(weiter).to_be_in_viewport()
    await expect(p.locator(".wk-kopf")).to_be_in_viewport()
    await expect(p.locator('[data-k="wk-sprache"]')).to_be_in_viewport()
    await p.locator('[data-k="wk-ein-zustimmung"]').check()
    await weiter.tap()
    await expect(p.locator('[data-k="wk-ein-schluessel-wert"]')).to_have_text(SCHLUESSEL)
    await bereit(p)
    await ohne_waagrecht(p, 390, "Schlüssel 390")
    # Nichts ragt aus der Karte, auch nicht die Überschrift „Dein Wiederherstellungsschlüssel“.
    raus = await p.evaluate("""() => { const k = document.querySelector('[data-k="wk-schluessel"]').getBoundingClientRect();
      return [...document.querySelectorAll('[data-k="wk-schluessel"] *')].filter(e => e.getBoundingClientRect().right > k.right + 0.5).map(e => e.tagName + ' ' + (e.textContent || '').slice(0, 30)); }""")
    assert not raus, ("Schlüssel 390: ragt aus der Karte", raus)
    await p.screenshot(path=fotopfad("werkstatt-schluessel-390.png"))
    await p.mouse.move(195, 500)
    await p.mouse.wheel(0, 2400)
    await expect(p.locator('[data-k="wk-ein-fertig"]')).to_be_in_viewport()
    ohne_fehler("Einrichtung: Handy")
    schritt("Einrichtung auf dem Handy (390 px): beide Schritte ohne waagrechtes Scrollen, die Fläche unter dem Kopf (mit dem Menü der Sprache) rollt bis „Weiter zu Schritt 2“ und „Los geht’s“, Ziele mindestens 44 px, nichts ragt aus der Karte")
    await k.close()


async def websites_100(b, basis):
    """Mehrere Websites: neue Website aus dem Wechsler (Esc gibt den Fokus an den Wechsler zurück,
    Anlegen öffnet sie und lädt neu), Ansichten je Website gemerkt, Wechsel zurück; Ungesichertes hält den
    Wechsel auf, nach dem Speichern nennt der Wechsler den neuen Namen; Einstellungen › Du und Publisher mit Liste,
    Ordner der Werkstatt und Entfernen nach Rückfrage (der Ordner bleibt und wird genannt, Ort kopieren);
    die geöffnete Website lässt sich nicht entfernen; auf dem Handy über die Schublade."""
    k = await kontext(b, basis)
    p = await k.new_page()
    fehler = []
    beobachten(p, fehler)

    def ohne_fehler(wo):
        assert not fehler, "%s: %s" % (wo, fehler[:3])

    async def foto(name):
        await bereit(p)
        await p.screenshot(path=fotopfad("werkstatt-" + name + ".png"))

    await p.goto(adresse(basis, "schreibwerkstatt", "texte") + "?neu")
    await ohne_wechsler(p)
    # Eine Ansicht dieser Website: nach Titel sortiert statt nach „Zuletzt bearbeitet“, gemerkt unter ihrer Kennung.
    await p.locator('[data-k="tx-sort-titel"]').click()
    await expect(p.locator('[data-k="tx-sort-titel"]')).to_have_attribute("data-an", "1")
    await bereit(p)
    assert await p.evaluate("() => JSON.parse(localStorage.getItem('publisher.ansichten@alex-beispiel')).texte.sortierung") == "titel"

    # ------------------------------------------------ Neue Website aus Einstellungen › Du und Publisher
    fenster = await neue_website_oeffnen(p, basis)
    await expect(fenster).to_contain_text("eigenen Ordner und ist danach geöffnet")
    await expect(p.locator('[data-k="wk-neu-name"]')).to_be_focused()
    anlegen = p.locator('[data-k="wk-neu-anlegen"]')
    await expect(anlegen).to_be_disabled()
    # Esc schließt ohne Spuren; der Fokus geht an „Neue Website“ zurück.
    await p.keyboard.press("Escape")
    await expect(fenster).to_have_count(0)
    await expect(p.locator('[data-k="wk-neu"]').first).to_be_focused()
    await p.locator('[data-k="wk-neu"]').first.click()
    await expect(fenster).to_be_visible()
    await p.locator('[data-k="wk-neu-name"]').fill("Atelier Sommer")
    await p.locator('[data-k="wk-neu-adresse"]').fill("sommer.example.org")
    await fenster.get_by_role("radiogroup", name="Sprache der Website").get_by_role("radio", name="Español").click()
    await expect(anlegen).to_be_enabled()
    await foto("neue-website")
    await anlegen.click()
    await expect(await wechsler_name(p)).to_have_text("Atelier Sommer")
    await expect(p).to_have_url(adresse(basis))
    s = await stand(p)
    assert s["offen"] == "atelier-sommer" and sorted(w["kennung"] for w in s["websites"]) == ["alex-beispiel", "atelier-sommer"], s
    neu = next(w for w in s["websites"] if w["kennung"] == "atelier-sommer")
    assert (neu["adresse"], neu["sprache"]) == ("sommer.example.org", "es"), neu
    # Die neue Website beginnt mit ihren eigenen Ansichten (die Sortierung nach Titel gehört zu Alex Beispiel).
    assert await p.evaluate("() => P.jeWebsite('publisher.ansichten')") == "publisher.ansichten@atelier-sommer"
    assert await p.evaluate("() => P.ansicht.lesen('texte')") == {}
    # Ab 1.3.0 hat sie noch keine Seiten; Publisher fragt danach.
    frage = p.locator('[data-k="wk-seiten-frage"]')
    await expect(frage).to_be_visible()
    await frage.locator('[data-k="wk-seiten-anlegen"]').click()
    await expect(frage).to_have_count(0)
    ohne_fehler("Neue Website")
    schritt("Mit einer Website kein Wechsler; „Neue Website“ in Einstellungen › Du und Publisher: Fenster mit Name, Adresse, Sprache und Theme, „Anlegen“ erst mit Namen, Esc gibt den Fokus zurück; danach geöffnet und neu geladen, Ansichten je Website")

    # ------------------------------------------------ Zurück wechseln (ab der zweiten Website mit Wechsler)
    menue = await wechsler_oeffnen(p)
    eintraege = await menue.locator("[data-k]").evaluate_all("l => l.map(x => x.dataset.k)")
    assert eintraege == ["wk-wechsel-alex-beispiel", "wk-wechsel-atelier-sommer", "wk-wechsel-neu", "wk-wechsel-verwalten"], eintraege
    await expect(p.locator('[data-k="wk-wechsler"]')).to_have_attribute("aria-label", "Geöffnete Website: Atelier Sommer. Website wechseln")
    await expect(menue.locator('[data-k="wk-wechsel-atelier-sommer"]')).to_contain_text("sommer.example.org")
    await foto("wechsler")
    await menue.locator('[data-k="wk-wechsel-alex-beispiel"]').click()
    await expect(await wechsler_name(p)).to_have_text("Alex Beispiel")
    assert (await stand(p))["offen"] == "alex-beispiel"
    await p.goto(adresse(basis, "schreibwerkstatt", "texte"))
    await expect(p.locator('[data-k="tx-sort-titel"]')).to_have_attribute("data-an", "1")
    ohne_fehler("Wechsel")
    schritt("Ab der zweiten Website der Wechsler unter dem Logo; Wechsel zurück über das Menü: Neuladen, Alex Beispiel geöffnet, ihre Ansicht (Sortierung nach Titel) gilt wieder")

    # ------------------------------------------------ Ungesichertes hält den Wechsel auf
    await p.goto(adresse(basis, "website", "angaben"))
    feld = p.locator('[data-k="ws-name"]')
    await expect(feld).to_have_value("Alex Beispiel")
    # Was sich noch speichern lässt, speichert sich beim Verlassen des Felds; der Wechsler nennt den neuen Namen.
    await feld.fill("Alex Beispiel Studio")
    await feld.press("Tab")
    await expect(await wechsler_name(p)).to_have_text("Alex Beispiel Studio")
    # Ein Wert, den der Kern nicht annimmt, steht nur im Feld: Er hält den Wechsel auf.
    email = p.locator('[data-k="an-email"]')
    await email.fill("alex-at-example")
    menue = await wechsler_oeffnen(p)
    await expect(p.locator('[data-k="an-email-fehler"]')).to_be_visible()
    await menue.locator('[data-k="wk-wechsel-atelier-sommer"]').click()
    # Ab 1.4.0 fragt Publisher vorher; „Speichern“ kann hier nicht gelingen, „Abbrechen“ lässt alles stehen.
    await expect(p.locator('[data-k="schluss"]')).to_contain_text("„Angaben der Website“")
    await p.locator('[data-k="schluss-ja"]').click()
    await expect(p.locator('[data-k="schluss-fehler"]')).to_contain_text("Ein Feld unter Website › Angaben lässt sich so nicht speichern.")
    await p.locator('[data-k="schluss-abbrechen"]').click()
    await expect(p.locator('[data-k="schluss"]')).to_have_count(0)
    await expect(p).to_have_url(adresse(basis, "website", "angaben"))
    await expect(email).to_have_value("alex-at-example")
    assert (await stand(p))["offen"] == "alex-beispiel"
    await email.fill("alex@example.org")
    await email.press("Tab")
    await expect(p.locator('[data-k="wan-stand"]')).to_have_text("Gespeichert")
    ohne_fehler("Ungesichertes")
    schritt("Angaben zur Website speichern sich selbst, der Wechsler nennt den neuen Namen; ein abgelehnter Wert im Feld hält den Wechsel mit der Frage „Änderungen speichern?“ auf")

    # ------------------------------------------------ Einstellungen › Du und Publisher: Websites, Ordner, Entfernen
    menue = await wechsler_oeffnen(p)
    await menue.locator('[data-k="wk-wechsel-verwalten"]').click()
    await expect(p).to_have_url(adresse(basis, "einstellungen", "du"))
    await expect(p.locator("#pe-du-titel")).to_be_focused()
    await krumen_sind(p, titel="Einstellungen")
    await expect(p.locator("#pe-du")).to_contain_text("Deine Websites")
    liste = p.locator('[data-k="wk-websites"] > li')
    await expect(liste).to_have_count(2)
    offen = p.locator('[data-k="wk-website-alex-beispiel"]')
    await expect(offen).to_have_attribute("data-offen", "1")
    await expect(offen).to_contain_text("geöffnet")
    await expect(offen.locator('[data-k^="wk-oeffnen-"], [data-k^="wk-mehr-"]')).to_have_count(0)
    andere = p.locator('[data-k="wk-website-atelier-sommer"]')
    await expect(andere).to_contain_text("sommer.example.org · ES")
    await expect(andere.locator('[data-k="wk-oeffnen-atelier-sommer"]')).to_have_attribute("aria-label", "Öffnen: Atelier Sommer")
    # Der Ordner von Publisher steht ab 1.0.0 unter „Erweitert“, eingeklappt.
    await expect(p.locator('[data-k="wk-ordner"]')).to_have_count(0)
    await klappe_auf(p, "pe-erweitert-du")
    await expect(p.locator('[data-k="wk-ordner"]')).to_have_text(WURZEL)
    await foto("websites")
    await andere.locator('[data-k="wk-mehr-atelier-sommer"]').click()
    await p.locator('[data-k="wk-entfernen-atelier-sommer"]').click()
    frage = p.locator('[data-k="wk-entfernen-fenster"]')
    await expect(frage).to_contain_text("„Atelier Sommer“ verschwindet aus Publisher")
    await expect(frage).to_contain_text("Gelöscht wird dabei nichts")
    # Der Fokus beginnt nicht auf „Entfernen“: Das ist eine bewusste zweite Bewegung.
    await expect(p.locator('[data-k="wk-entfernen-ja"]')).not_to_be_focused()
    assert await p.evaluate("() => !!document.activeElement.closest('[data-k=\"wk-entfernen-fenster\"]')"), "Fokus nicht im Fenster"
    await foto("entfernen")
    # Was die Oberfläche für die Website gemerkt hat, vergisst sie beim Entfernen (D8).
    await p.evaluate("() => { localStorage.setItem('publisher.offeneTexte@atelier-sommer', '[{\"id\":\"x\",\"titel\":\"Geheim\"}]'); localStorage.setItem('publisher.probe@alex-beispiel', '1'); }")
    await p.locator('[data-k="wk-entfernen-ja"]').click()
    ergebnis = p.locator('[data-k="wk-entfernt-fenster"]')
    await expect(ergebnis).to_contain_text("„Atelier Sommer“ ist nicht mehr in Publisher")
    ordner = p.locator('[data-k="wk-entfernt-ordner"]')
    await expect(ordner).to_have_text(re.compile(r"^" + re.escape(WURZEL) + r"/entfernt/atelier-sommer-\d{8}-\d{6}$"))
    await expect(p.locator('[data-k="wk-entfernt-fertig"]')).to_be_focused()
    gemerkt = await p.evaluate("() => Object.keys(localStorage).filter(k => k.endsWith('@atelier-sommer'))")
    assert gemerkt == [], gemerkt
    assert await p.evaluate("() => localStorage.getItem('publisher.probe@alex-beispiel')") == "1", "fremde Website vergessen"
    await p.locator('[data-k="wk-entfernt-kopieren"]').click()
    assert await p.evaluate("() => navigator.clipboard.readText()") == (await ordner.inner_text()).strip(), "Ort nicht kopiert"
    await foto("entfernt")
    await p.locator('[data-k="wk-entfernt-fertig"]').click()
    await expect(ergebnis).to_have_count(0)
    await expect(liste).to_have_count(1)
    s = await stand(p)
    assert [w["kennung"] for w in s["websites"]] == ["alex-beispiel"], s
    # Wieder nur eine Website: kein Wechsler mehr.
    await ohne_wechsler(p)
    # Die geöffnete Website entfernt der Kern nicht.
    r = await p.evaluate("() => Verbindung.werkstatt('werkstatt_website_entfernen', {kennung: 'alex-beispiel'}).then(() => 'ok', f => f.code)")
    assert r == "konflikt", r
    ohne_fehler("Entfernen")
    schritt("Einstellungen › Du und Publisher, Deine Websites: Liste mit der geöffneten Website (ohne Öffnen und Entfernen) und den übrigen, Ordner der Werkstatt; Entfernen nach Rückfrage (Fokus nicht auf „Entfernen“), danach nennt ein Fenster den Ordner unter „entfernt“ (Ort kopieren) und der Wechsler verschwindet; die geöffnete Website entfernt der Kern nicht")
    await k.close()

    # ------------------------------------------------ Handy 390
    k = await kontext(b, basis, viewport={"width": 390, "height": 844}, is_mobile=True, has_touch=True)
    p = await k.new_page()
    beobachten(p, fehler)
    await p.goto(adresse(basis) + "?neu")
    # Eine zweite Website, danach wieder die erste geöffnet: erst dann gibt es den Wechsler.
    await p.evaluate("""() => Verbindung.werkstatt('werkstatt_website_anlegen', {name: 'Atelier Sommer'})
      .then(() => Verbindung.werkstatt('werkstatt_website_oeffnen', {kennung: 'alex-beispiel'}))""")
    await p.goto(adresse(basis))
    menue = await wechsler_oeffnen(p)
    await expect(menue.locator('[data-k="wk-wechsel-atelier-sommer"]')).to_be_visible()
    await bereit(p)
    await ohne_waagrecht(p, 390, "Wechsler 390")
    await p.screenshot(path=fotopfad("werkstatt-wechsler-390.png"))
    await menue.locator('[data-k="wk-wechsel-neu"]').tap()
    await expect(p.locator('[data-k="wk-neu-fenster"]')).to_be_visible()
    await bereit(p)
    await ohne_waagrecht(p, 390, "Neue Website 390")
    await p.screenshot(path=fotopfad("werkstatt-neu-390.png"))
    await p.keyboard.press("Escape")
    await p.goto(adresse(basis, "einstellungen", "du"))
    await expect(p.locator('[data-k="wk-websites"]')).to_be_visible()
    await bereit(p)
    await ohne_waagrecht(p, 390, "Websites 390")
    await p.screenshot(path=fotopfad("werkstatt-websites-390.png"), full_page=True)
    ohne_fehler("Handy")
    schritt("Handy 390 px: Wechsler in der Schublade, Fenster „Neue Website“ und die Websites unter Einstellungen › Du und Publisher ohne waagrechtes Scrollen")
    await k.close()


async def andere_website_100(b, basis):
    """Zwei Fenster derselben Werkstatt: Wechselt das eine die Website, merkt das andere es beim
    Zurückkehren (Fokus) und bei der nächsten Anfrage (der Kern lehnt sie mit 409 `andere_website` ab,
    X-Publisher-Website); ein Fenster sagt es, „Neu laden“ zeigt die geöffnete Website."""
    k = await kontext(b, basis)
    a = await k.new_page()
    fehler = []
    beobachten(a, fehler)

    def ohne_fehler(wo):
        assert not fehler, "%s: %s" % (wo, fehler[:3])

    await a.goto(adresse(basis) + "?neu")
    await ohne_wechsler(a)
    # Eine zweite Website, danach wieder die erste geöffnet (wie nach dem Anlegen und Zurückwechseln).
    await a.evaluate("""() => Verbindung.werkstatt('werkstatt_website_anlegen', {name: 'Atelier Sommer'})
      .then(() => Verbindung.werkstatt('werkstatt_website_oeffnen', {kennung: 'alex-beispiel'}))""")
    # Ohne ?neu, das die Beispielwerkstatt wiederherstellte.
    await a.goto(adresse(basis))
    await expect(await wechsler_name(a)).to_have_text("Alex Beispiel")

    # Das zweite Fenster wechselt.
    zwei = await k.new_page()
    beobachten(zwei, fehler)
    await zwei.goto(adresse(basis))
    await expect(await wechsler_name(zwei)).to_have_text("Alex Beispiel")
    menue = await wechsler_oeffnen(zwei)
    await menue.locator('[data-k="wk-wechsel-atelier-sommer"]').click()
    await expect(await wechsler_name(zwei)).to_have_text("Atelier Sommer")

    # Zurück im ersten Fenster: Die Oberfläche fragt beim Zurückkehren nach.
    await a.bring_to_front()
    await a.evaluate("() => window.dispatchEvent(new Event('focus'))")
    fenster = a.locator('[data-k="wk-anders-fenster"]')
    await expect(fenster).to_be_visible()
    await expect(fenster).to_contain_text("In einem anderen Fenster wurde die Website gewechselt")
    await expect(a.locator('[data-k="wk-anders-laden"]')).to_be_focused()
    await bereit(a)
    await a.screenshot(path=fotopfad("werkstatt-andere-website.png"))
    # Geschlossen (etwa um etwas herauszukopieren), meldet die nächste Anfrage es wieder: Der Kern lehnt
    # jede Anfrage ab, die die vorige Website nennt.
    await a.keyboard.press("Escape")
    await expect(fenster).to_have_count(0)
    r = await a.evaluate("() => Verbindung.befehl('website_lesen', {}).then(() => 'ok', f => f.code)")
    assert r == "andere_website", r
    await expect(fenster).to_be_visible()
    await a.keyboard.press("Escape")
    await expect(fenster).to_have_count(0)
    # Die Einstellungen fragen den Kern; das Fenster meldet sich wieder und nimmt den Fokus.
    await a.locator('[data-k="nav-einst"]').click()
    await expect(fenster).to_be_visible()
    # Der Befehl der Werkstatt nennt keine Website und geht weiter durch.
    assert (await stand(a))["offen"] == "atelier-sommer"
    await a.locator('[data-k="wk-anders-laden"]').click()
    await expect(a).to_have_url(adresse(basis))
    await expect(await wechsler_name(a)).to_have_text("Atelier Sommer")
    await expect(fenster).to_have_count(0)
    ohne_fehler("Andere Website")
    schritt("Zwei Fenster: Wechselt eines die Website, zeigt das andere beim Zurückkehren und bei der nächsten Anfrage (409 andere_website) „Eine andere Website ist geöffnet“ mit Fokus auf „Neu laden“; danach steht die geöffnete Website da")
    await k.close()


async def wiederherstellen_100(b, basis):
    """Website aus einer Sicherung (werkstatt.js, „Aus einer Sicherung …“ öffnet ab Etappe 6 den Assistenten
    „Woher kommt die Sicherung?“; Attrappe 00-kern.js; docs/SICHERUNG.md): in der Einrichtung einer
    leeren Werkstatt (zuerst die Zustimmung, dann der Assistent mit Datei und Webspace; ohne Programmfenster nur das Feld
    für den Pfad; Fehler am Feld für Pfad und Schlüssel, das Schlüsselfeld ist danach leer; die Werkstatt
    übernimmt den Schlüssel der Sicherung und zeigt keinen neuen; danach die App mit der Website) und im
    Fenster „Neue Website“ (mit Dialog „Wählen …“; dieselbe Website ein zweites Mal abgelehnt)."""
    k = await kontext(b, basis)
    p = await k.new_page()
    fehler = []
    beobachten(p, fehler)

    def ohne_fehler(wo):
        assert not fehler, "%s: %s" % (wo, fehler[:3])

    richtig = "AGE-SECRET-KEY-1" + "QPZRY9X8GF2TVDW0S3JN54KHCE6MUA7L" + "Q" * 26

    # ------------------------------------------------ In der Einrichtung
    await p.goto(adresse(basis) + "?einrichtung")
    await expect(p.locator('[data-k="wk-einrichtung"]')).to_be_visible()
    # Auch fürs Wiederherstellen gilt zuerst die Zustimmung (Meldung am Kästchen, kein Fenster).
    woher = p.locator('[data-k="wk-woher-fenster"]')
    await expect(p.locator('[data-k="wk-ein-wieder"]')).to_have_attribute("aria-haspopup", "dialog")
    await p.locator('[data-k="wk-ein-wieder"]').click()
    await expect(p.locator("#wk-ein-zustimmung-fehler")).to_be_visible()
    await expect(woher).to_have_count(0)
    await expect(p.locator('[data-k="wk-ein-zustimmung"]')).to_be_focused()
    assert not (await stand(p))["zugestimmt"]
    await p.locator('[data-k="wk-ein-zustimmung"]').check()
    # Der Assistent fragt, woher die Sicherung kommt; einen früheren Stand gibt es hier nicht.
    await p.locator('[data-k="wk-ein-wieder"]').click()
    await expect(woher).to_contain_text("Woher kommt die Sicherung?")
    await expect(woher.locator("button.wk-woher-wahl")).to_have_count(2)
    await expect(woher.locator('[data-k="wk-woher-dieser"]')).to_have_count(0)
    await p.screenshot(path=fotopfad("werkstatt-woher.png"))
    await p.keyboard.press("Escape")
    await expect(woher).to_have_count(0)
    await expect(p.locator('[data-k="wk-ein-wieder"]')).to_be_focused()
    await p.locator('[data-k="wk-ein-wieder"]').click()
    await woher.locator('[data-k="wk-woher-datei"]').click()
    await expect(woher).to_have_count(0)
    fenster = p.locator('[data-k="wk-wieder-fenster"]')
    await expect(fenster).to_contain_text("Website aus einer Sicherung")
    await expect(p.locator('[data-k="wk-wieder-einrichten"]')).to_contain_text("übernimmt dabei diesen Schlüssel")
    pfad, schluessel, ja = p.locator('[data-k="wk-wieder-pfad"]'), p.locator('[data-k="wk-wieder-schluessel"]'), p.locator('[data-k="wk-wieder-ja"]')
    # Ohne Programmfenster kein Dialog: das Feld für den Pfad hat den Fokus.
    await expect(p.locator('[data-k="wk-wieder-waehlen"]')).to_have_count(0)
    await expect(pfad).to_be_focused()
    await expect(schluessel).to_have_attribute("type", "password")
    await expect(schluessel).to_have_attribute("autocomplete", "off")
    await expect(ja).to_be_disabled()
    await pfad.fill("sicherung.age")
    await schluessel.fill(richtig)
    await ja.click()
    await expect(p.locator("#wk-wieder-pfad-fehler")).to_contain_text("vollständigen Pfad")
    await expect(pfad).to_be_focused()
    # Scheitert es am Pfad, bleibt der Schlüssel im Feld; nur ein falscher Schlüssel ist neu einzugeben.
    await expect(schluessel).to_have_value(richtig)
    await pfad.fill("/Volumes/fehlt/atelier-sommer/x.age")
    await schluessel.fill(richtig)
    await ja.click()
    await expect(p.locator("#wk-wieder-pfad-fehler")).to_contain_text("gibt es nicht")
    await pfad.fill("/Volumes/Sicherung/Publisher/atelier-sommer/5b0c2e7a.age")
    await schluessel.fill("kein Schlüssel")
    await ja.click()
    await expect(p.locator("#wk-wieder-schluessel-fehler")).to_contain_text("kein gültiger Wiederherstellungsschlüssel")
    await expect(schluessel).to_have_attribute("aria-invalid", "true")
    await expect(schluessel).to_be_focused()
    await expect(schluessel).to_have_value("")
    await schluessel.fill(await p.evaluate("() => window.__PUBLISHER_ATTRAPPE__.FALSCHER_SCHLUESSEL"))
    await ja.click()
    await expect(p.locator("#wk-wieder-schluessel-fehler")).to_contain_text("passt nicht")
    assert not (await stand(p))["eingerichtet"], "eingerichtet trotz Fehler"
    await p.screenshot(path=fotopfad("werkstatt-wiederherstellen.png"))
    await schluessel.fill(richtig)
    await ja.click()
    # Danach die App mit der wiederhergestellten Website; einen neuen Schlüssel zeigt niemand.
    await ohne_wechsler(p)
    await expect(p.locator('[data-k="wk-schluessel"]')).to_have_count(0)
    s = await stand(p)
    assert s["eingerichtet"] and s["offen"] == "atelier-sommer" and s["schluessel"], s
    gespeichert = await p.evaluate("() => JSON.stringify(Object.assign({}, localStorage)) + JSON.stringify(Object.assign({}, sessionStorage)) + document.documentElement.outerHTML")
    assert richtig not in gespeichert, "Schlüssel im Browser gespeichert"
    ohne_fehler("Einrichtung aus einer Sicherung")
    schritt("Aus einer Sicherung in der Einrichtung: erst die Zustimmung, dann „Woher kommt die Sicherung?“ mit Datei und Webspace (Esc gibt den Fokus zurück); ohne Programmfenster nur das Feld (Fokus), relativ und fehlend am Feld des Pfads, ungültiger und falscher Schlüssel am Schlüsselfeld (danach leer), dann die App mit der Website, die Werkstatt mit dem Schlüssel der Sicherung eingerichtet, kein neuer gezeigt, kein Schlüssel im Browser")

    # ------------------------------------------------ Neben „Neue Website“, mit Dialog
    await p.goto(adresse(basis, "schreibwerkstatt", "texte") + "?neu")
    await ohne_wechsler(p)
    await p.evaluate("""() => window.__PUBLISHER_ATTRAPPE__.werkstattAendern(w => { w.dialog = true; w.dialogWahl = { sicherung: "/Volumes/Sicherung/Publisher/alex-beispiel/9e41d3b8.age" }; })""")
    # Neu laden ohne ?neu (das setzte die Werkstatt zurück): Erst dann kennt die Oberfläche den Dialog.
    await neue_website_oeffnen(p, basis)
    await p.locator('[data-k="wk-neu-wieder"]').click()
    await expect(p.locator('[data-k="wk-neu-fenster"]')).to_have_count(0)
    await expect(woher.locator("button.wk-woher-wahl")).to_have_count(2)
    await woher.locator('[data-k="wk-woher-datei"]').click()
    await expect(fenster).to_be_visible()
    await expect(p.locator('[data-k="wk-wieder-einrichten"]')).to_have_count(0)
    waehlen = p.locator('[data-k="wk-wieder-waehlen"]')
    await expect(waehlen).to_be_focused()
    await waehlen.click()
    await expect(pfad).to_have_value("/Volumes/Sicherung/Publisher/alex-beispiel/9e41d3b8.age")
    await expect(schluessel).to_be_focused()
    await schluessel.fill(richtig)
    await ja.click()
    # Dieselbe Website gibt es schon: Zurücksetzen statt Wiederherstellen.
    await expect(p.locator('[data-k="wk-wieder-meldung"]')).to_contain_text("gibt es in Publisher schon")
    # Der Schlüssel war nicht der Fehler: Er bleibt stehen, bis das Fenster schließt.
    await expect(schluessel).to_have_value(richtig)
    assert [w["kennung"] for w in (await stand(p))["websites"]] == ["alex-beispiel"]
    # Esc schließt und gibt den Fokus an „Neue Website“ zurück.
    await p.keyboard.press("Escape")
    await expect(fenster).to_have_count(0)
    await expect(p.locator('[data-k="wk-neu"]').first).to_be_focused()
    ohne_fehler("Aus einer Sicherung neben Neue Website")
    schritt("Aus einer Sicherung neben „Neue Website“ (über den Assistenten): mit Programmfenster „Wählen …“ (Fokus darauf, danach auf dem Schlüssel), dieselbe Website ein zweites Mal mit klarem Satz abgelehnt, Esc gibt den Fokus an „Neue Website“ zurück")
    await k.close()


async def vom_webspace_100(b, basis):
    """Website vom Webspace (werkstatt.js mit den Teilen von Website › Webspace; Attrappe 00-kern.js;
    docs/SICHERUNG.md): in der Einrichtung einer leeren Werkstatt Schritt für Schritt (Fingerabdruck
    bestätigen, Passwort zuerst und der Schlüssel zum Selbsteintragen, Passwort abgelehnt und danach
    leer, mit dem richtigen trägt Publisher seinen Schlüssel ein; die Suche findet kein publisher/, dann
    die Ordnerliste, ein Ordner ohne publisher/ mit klarem Satz, drei Notfallsicherungen mit der neuesten
    gewählt, falscher Schlüssel am Feld und danach leer), dann die App mit der Website und eingerichteter
    Werkstatt, kein Geheimnis im Browser. Neben „Neue Website“: ein abgelaufener Vorgang beginnt wieder
    beim Server (über den Assistenten „Woher kommt die Sicherung?“), die Suche findet publisher/ gleich, „Anderer Ordner“ zeigt die Liste, Esc schließt;
    390 px ohne waagrechtes Rollen. Bei ausgeschalteter Website-Funktion erklärt das Fenster in einem Satz,
    dass sie dafür an sein muss, schaltet sie auf Knopfdruck ein und geht weiter."""
    k = await kontext(b, basis)
    p = await k.new_page()
    fehler = []
    beobachten(p, fehler)

    def ohne_fehler(wo):
        assert not fehler, "%s: %s" % (wo, fehler[:3])

    richtig = "AGE-SECRET-KEY-1" + "QPZRY9X8GF2TVDW0S3JN54KHCE6MUA7L" + "Q" * 26
    passwort = "Nur-fuer-den-Ablauf-7"

    # ------------------------------------------------ In der Einrichtung: Server und Fingerabdruck
    await p.goto(adresse(basis) + "?einrichtung")
    await expect(p.locator('[data-k="wk-einrichtung"]')).to_be_visible()
    await p.locator('[data-k="wk-ein-zustimmung"]').check()
    await p.locator('[data-k="wk-ein-wieder"]').click()
    await p.locator('[data-k="wk-woher-vom"]').click()
    fenster = p.locator('[data-k="wk-vom-fenster"]')
    await expect(fenster).to_contain_text("Website vom Webspace")
    await expect(p.locator('[data-k="wk-vom-schritt"]')).to_contain_text("Webspace")
    host, benutzer, verbinden = p.locator('[data-k="wk-vom-host"]'), p.locator('[data-k="wk-vom-benutzer"]'), p.locator('[data-k="wk-vom-verbinden"]')
    await expect(host).to_be_focused()
    await expect(verbinden).to_be_disabled()
    await host.fill("sftp.example.org")
    await benutzer.fill("alex")
    await verbinden.click()
    fp = p.locator('[data-k="wk-vom-fingerabdruck"]')
    await expect(fp).to_contain_text("SHA256:k3XbS0mGq1n7Vw9cTzQ2pLr8eYhJ4uAfD6sNoE5iKxw")
    await expect(p.locator('[data-k="wk-vom-gezeigt"]')).to_be_focused()
    await p.locator('[data-k="wk-vom-bestaetigen"]').click()
    schritt("Vom Webspace in der Einrichtung: Rechner und Benutzer, „Verbinden“ zeigt den Fingerabdruck, der Fokus liegt auf „Stimmt mit der Angabe des Hosters überein“")

    # ------------------------------------------------ Anmeldung: Passwort zuerst, Schlüssel selbst eintragen geht auch
    await expect(p.locator('[data-k="wk-vom-schritt"]')).to_contain_text("Anmeldung")
    await expect(p.locator('[data-k="wk-vom-erledigt-server"]')).to_contain_text("alex@sftp.example.org, Port 22")
    feld = p.locator('[data-k="wk-vom-passwort"]')
    await expect(feld).to_be_focused()
    await p.locator('[data-k="wk-vom-selbst-eintragen"]').click()
    await expect(p.locator('[data-k="wk-vom-ssh-oeffentlich"]')).to_contain_text(re.compile(r"^ssh-ed25519 AAAA\S+ publisher$"))
    await expect(p.locator('[data-k="wk-vom-anmelden-schluessel"]')).to_be_enabled()
    await p.locator('[data-k="wk-vom-mit-passwort"]').click()
    await expect(feld).to_have_attribute("type", "password")
    await expect(feld).to_have_attribute("autocomplete", "off")
    await feld.fill("falsch")
    await p.locator('[data-k="wk-vom-anmelden-passwort"]').click()
    await expect(p.locator('[data-k="wk-vom-meldung"]')).to_contain_text("abgelehnt")
    await expect(feld).to_have_value("")
    await expect(feld).to_be_focused()
    await p.evaluate("() => window.__PUBLISHER_ATTRAPPE__.werkstattAendern(w => { w.testVomNichtGefunden = true; })")
    await feld.fill(passwort)
    await feld.press("Enter")
    await expect(p.get_by_text("Publishers Schlüssel steht auf dem Webspace")).to_be_visible()
    schritt("Anmeldung: Passwort zuerst, der Schlüssel zum Selbsteintragen auf Wunsch; ein abgelehntes Passwort mit Satz, das Feld danach leer und im Fokus; Enter meldet an, Publisher trägt seinen Schlüssel ein")

    # ------------------------------------------------ Web-Ordner: nicht gefunden, ohne publisher/, dann der richtige
    await expect(p.locator('[data-k="wk-vom-schritt"]')).to_contain_text("Web-Ordner")
    await expect(p.locator('[data-k="wk-vom-meldung"]')).to_contain_text("In den üblichen Web-Ordnern und daneben liegt kein Ordner publisher/")
    await expect(p.locator('[data-k="wk-vom-erledigt-anmeldung"]')).to_contain_text("SSH-Schlüssel")
    await expect(p.locator('[data-k="wk-vom-ordner-pfad"]')).to_have_text("/home/alex")
    # Ein Ordnername ist fremder Text: Anführungszeichen, Klammer und Markup bleiben Zeichen.
    fies = 'Alt "2019"] <b>fett'
    await p.locator('[data-k="wk-vom-ordner"]').get_by_role("button", name=fies, exact=True).click()
    await expect(p.locator('[data-k="wk-vom-ordner-pfad"]')).to_have_text("/home/alex/" + fies)
    await expect(p.locator('[data-k="wk-vom-ordner"] b, .wsp-ordner-kopf b')).to_have_count(0)
    await p.locator('[data-k="wk-vom-ordner-hoeher"]').click()
    ohne_fehler("Web-Ordner mit fremdem Namen")
    await p.locator('[data-k="wk-vom-ordner"]').get_by_role("button", name="alte-seite", exact=True).click()
    await expect(p.locator('[data-k="wk-vom-ordner-pfad"]')).to_have_text("/home/alex/alte-seite")
    await p.locator('[data-k="wk-vom-ordner-waehlen"]').click()
    await expect(p.locator('[data-k="wk-vom-meldung"]')).to_contain_text("In diesem Ordner und daneben liegt kein Ordner publisher/")
    await p.locator('[data-k="wk-vom-ordner-hoeher"]').click()
    await p.locator('[data-k="wk-vom-ordner"]').get_by_role("button", name="public_html", exact=True).click()
    await expect(p.locator('[data-k="wk-vom-ordner-pfad"]')).to_have_text("/home/alex/public_html")
    await p.locator('[data-k="wk-vom-ordner-waehlen"]').click()
    schritt("Web-Ordner: Die Suche findet kein publisher/ und sagt es, dann die Liste ab dem Heimatordner; ein Ordnername mit Anführungszeichen und Markup bleibt Text, ein Ordner ohne publisher/ mit klarem Satz, dann public_html")

    # ------------------------------------------------ Notfallsicherung und Schlüssel
    await expect(p.locator('[data-k="wk-vom-schritt"]')).to_contain_text("Notfallsicherung")
    await expect(p.locator('[data-k="wk-vom-erledigt-ordner"]')).to_contain_text("/home/alex/publisher")
    await expect(p.locator('[data-k="wk-vom-einrichten"]')).to_contain_text("übernimmt dabei diesen Schlüssel")
    await expect(p.locator('[data-k="wk-vom-sicherungen"] input[type="radio"]')).to_have_count(3)
    await expect(p.locator('[data-k="wk-vom-datei-0"]')).to_be_checked()
    await expect(p.locator('[data-k="wk-vom-sicherungen"]')).to_contain_text(re.compile(r"notfall-\d{8}-\d{6}-3f2a9c1e\.age"))
    schluessel, ja = p.locator('[data-k="wk-vom-schluessel"]'), p.locator('[data-k="wk-vom-ja"]')
    await expect(schluessel).to_be_focused()
    await expect(schluessel).to_have_attribute("type", "password")
    await expect(ja).to_be_disabled()
    await schluessel.fill(await p.evaluate("() => window.__PUBLISHER_ATTRAPPE__.FALSCHER_SCHLUESSEL"))
    await ja.click()
    await expect(p.locator("#wk-vom-schluessel-fehler")).to_contain_text("passt nicht")
    await expect(schluessel).to_have_attribute("aria-invalid", "true")
    await expect(schluessel).to_have_value("")
    await expect(schluessel).to_be_focused()
    assert not (await stand(p))["eingerichtet"], "eingerichtet trotz Fehler"
    await p.locator('[data-k="wk-vom-datei-1"]').check()
    await p.locator('[data-k="wk-vom-datei-0"]').check()
    await schluessel.fill(richtig)
    await bereit(p)
    await element_foto(fenster, "werkstatt-vom-webspace.png")
    await ja.click()
    await ohne_wechsler(p)
    await expect(p.locator('[data-k="wk-schluessel"]')).to_have_count(0)
    s = await stand(p)
    assert s["eingerichtet"] and s["offen"] == "stadtgarten-beispiel" and s["schluessel"], s
    gespeichert = await p.evaluate("() => JSON.stringify(Object.assign({}, localStorage)) + JSON.stringify(Object.assign({}, sessionStorage)) + document.documentElement.outerHTML")
    assert richtig not in gespeichert and passwort not in gespeichert, "Geheimnis im Browser gespeichert"
    ohne_fehler("Vom Webspace in der Einrichtung")
    schritt("Notfallsicherung: drei zur Wahl, die neueste gewählt; ein falscher Schlüssel am Feld (danach leer, im Fokus), dann die App mit der Website, die Werkstatt eingerichtet, kein Schlüssel und kein Passwort im Browser")

    # ------------------------------------------------ Neben „Neue Website“: abgelaufen, Esc
    await p.goto(adresse(basis, "schreibwerkstatt", "texte") + "?neu")
    await ohne_wechsler(p)
    await neue_website_oeffnen(p, basis)
    await p.locator('[data-k="wk-neu-wieder"]').click()
    await p.locator('[data-k="wk-woher-vom"]').click()
    await expect(p.locator('[data-k="wk-neu-fenster"]')).to_have_count(0)
    await expect(fenster).to_be_visible()
    await host.fill("sftp.example.org")
    await benutzer.fill("alex")
    await verbinden.click()
    await expect(fp).to_be_visible()
    await p.evaluate("() => window.__PUBLISHER_ATTRAPPE__.werkstattAendern(w => { w.testVomAbgelaufen = true; })")
    await p.locator('[data-k="wk-vom-bestaetigen"]').click()
    await expect(p.locator('[data-k="wk-vom-meldung"]')).to_contain_text("nach 30 Minuten abgelaufen")
    await expect(p.locator('[data-k="wk-vom-schritt"]')).to_contain_text("Webspace")
    await expect(fp).to_have_count(0)
    await expect(host).to_have_value("sftp.example.org")
    schritt("Neben „Neue Website“: ein abgelaufener Vorgang meldet es und beginnt wieder beim Server, die Angaben bleiben")

    await verbinden.click()
    await p.locator('[data-k="wk-vom-bestaetigen"]').click()
    await feld.fill(passwort)
    await feld.press("Enter")
    await expect(p.locator('[data-k="wk-vom-schritt"]')).to_contain_text("Notfallsicherung")
    await expect(p.locator('[data-k="wk-vom-erledigt-ordner"]')).to_contain_text("/home/alex/public_html")
    await expect(p.locator('[data-k="wk-vom-schluessel"]')).to_be_focused()
    await p.locator('[data-k="wk-vom-anderer"]').click()
    await expect(p.locator('[data-k="wk-vom-ordner-pfad"]')).to_have_text("/home/alex/public_html")
    schritt("Die Suche findet publisher/ gleich und zeigt die Notfallsicherungen, der Fokus liegt am Wiederherstellungsschlüssel; „Anderer Ordner“ zeigt die Liste ab dem gefundenen Web-Ordner")

    await p.set_viewport_size({"width": 390, "height": 844})
    await bereit(p)
    await ohne_waagrecht(p, 390, "Vom Webspace auf dem Handy")
    await p.keyboard.press("Escape")
    await expect(fenster).to_have_count(0)
    assert [w["kennung"] for w in (await stand(p))["websites"]] == ["alex-beispiel"]
    ohne_fehler("Vom Webspace neben Neue Website")
    schritt("390 px ohne waagrechtes Rollen; Esc schließt das Fenster, nichts kommt dazu")

    # ------------------------------------------------ Bei ausgeschalteter Website-Funktion
    # Der Kern lehnt dann jeden Schritt ab (409 website_aus): Das Fenster sagt es zuerst, statt es
    # nach „Verbinden“ scheitern zu lassen, und schaltet auf Wunsch ein.
    await p.evaluate("() => window.__PUBLISHER_ATTRAPPE__.werkstattAendern(w => { w.websiteAus = true; })")
    await p.goto(adresse(basis, "einstellungen", "du"))
    await p.reload()
    assert (await stand(p))["websiteFunktion"] is False
    await neue_website_oeffnen(p, basis)
    await p.locator('[data-k="wk-neu-wieder"]').click()
    await p.locator('[data-k="wk-woher-vom"]').click()
    aus, ein = p.locator('[data-k="wk-vom-aus"]'), p.locator('[data-k="wk-vom-einschalten"]')
    await expect(aus).to_contain_text("nur mit eingeschalteter Website-Funktion")
    await expect(fenster).to_have_count(0)
    await expect(ein).to_be_focused()
    await ohne_waagrecht(p, 390, "Vom Webspace bei ausgeschalteter Website auf dem Handy")
    # Esc lässt alles, wie es war.
    await p.keyboard.press("Escape")
    await expect(aus).to_have_count(0)
    assert (await stand(p))["websiteFunktion"] is False
    await neue_website_oeffnen(p, basis)
    await p.locator('[data-k="wk-neu-wieder"]').click()
    await p.locator('[data-k="wk-woher-vom"]').click()
    await expect(ein).to_be_focused()
    await bereit(p)
    await element_foto(aus, "werkstatt-vom-webspace-aus.png")
    await p.keyboard.press("Enter")
    await expect(fenster).to_be_visible()
    await expect(aus).to_have_count(0)
    await expect(host).to_be_focused()
    await expect(p.locator(".pb-toast").last).to_contain_text("Die Website ist eingeschaltet.")
    assert (await stand(p))["websiteFunktion"] is True
    await host.fill("sftp.example.org")
    await benutzer.fill("alex")
    await verbinden.click()
    await expect(fp).to_be_visible()
    ohne_fehler("Vom Webspace bei ausgeschalteter Website")
    schritt("Website-Funktion aus: „Vom Webspace“ sagt in einem Satz, dass sie dafür an sein muss; Esc ändert nichts, der Knopf schaltet sie ein und geht zum Webspace weiter")
    await k.close()


async def hintergrund_100(b, basis):
    """Einstellungen › Du und Publisher › Beim Schließen: „Im Hintergrund weiterlaufen“ (UMBAU 12.4, Schritt 6).
    Ohne Symbol im Infobereich (Browser, Prüfserver) ist der Schalter gesperrt und sagt warum; mit Symbol
    (wie im Programmfenster) fragt Veröffentlichen mit Kontaktformular einmal danach (docs/VEREINFACHUNG.md
    4.7), der Schalter schaltet um, meldet es, steht im Stand der Werkstatt und bleibt nach dem Neuladen;
    zurück auf aus. Auf dem Handy ohne waagrechtes Rollen."""
    k = await kontext(b, basis)
    p = await k.new_page()
    fehler = []
    beobachten(p, fehler)

    def ohne_fehler(wo):
        assert not fehler, "%s: %s" % (wo, fehler[:3])

    await p.goto(adresse(basis, "einstellungen", "du") + "?neu")
    zeile = p.locator('[data-k="wk-hintergrund-zeile"]')
    schalter = p.locator('[data-k="wk-hintergrund"]')
    # „Im Hintergrund weiterlaufen“ steht ab 1.0.0 unter „Erweitert“, eingeklappt.
    await expect(p.locator('[data-k="pe-erweitert-du"]')).to_have_attribute("aria-expanded", "false")
    await expect(zeile).to_have_count(0)
    await klappe_auf(p, "pe-erweitert-du")
    await expect(zeile).to_be_visible()
    await expect(zeile).to_contain_text("Im Hintergrund weiterlaufen")
    await expect(zeile).to_contain_text("Das gibt es hier nicht, deshalb beendet Schließen Publisher.")
    await expect(zeile).to_contain_text("Aufgaben laufen nur, solange Publisher läuft; mit dem Rechner startet es nicht von selbst.")
    await expect(schalter).to_be_disabled()
    await expect(schalter).to_have_attribute("aria-checked", "false")
    await expect(schalter).to_have_attribute("role", "switch")
    await expect(schalter).to_have_attribute("aria-label", "Im Hintergrund weiterlaufen")
    s = await stand(p)
    assert (s["hintergrund"], s["infobereich"]) == (False, False), s
    schritt("Einstellungen › Du und Publisher: „Im Hintergrund weiterlaufen“ ohne Symbol im Infobereich gesperrt, mit Grund")

    await p.evaluate("() => window.__PUBLISHER_ATTRAPPE__.werkstattAendern(w => { w.infobereich = true; })")
    # Ohne „?neu“: Das finge wieder mit der Beispielwerkstatt an.
    await p.goto(adresse(basis, "einstellungen", "du"))
    await klappe_auf(p, "pe-erweitert-du")
    await expect(zeile).to_contain_text("bleibt Publisher mit seinem Symbol im Infobereich")

    # Veröffentlichen mit Kontaktformular fragt einmal (docs/VEREINFACHUNG.md 4.7); „Nein“ beantwortet
    # die Frage ebenso, der Schalter bleibt aus. Dafür eine neue Seite mit Kontaktformular.
    await p.evaluate("""async () => { const t = await Verbindung.befehl('text_anlegen', {titel: 'Schreiben',
        bloecke: [{art: 'kontaktformular', text: '', daten: {titel: 'Schreib uns'}}]});
      await Verbindung.befehl('text_website_setzen', {id: t.id, ort: 'seite', adresse: 'schreiben'}); }""")
    await p.reload()
    await p.locator('[data-k="veroeff-knopf"]').click()
    await p.locator('[data-k="web-veroeffentlichen"]').click()
    frage = p.locator('[data-k="wk-hg-frage"]')
    await expect(frage).to_contain_text("Briefe des Kontaktformulars holt Publisher alle 30 Minuten ab, solange es läuft.")
    await expect(frage).to_contain_text("Einstellungen › Du und Publisher")
    await bereit(p)
    await frage.screenshot(path=fotopfad("werkstatt-hintergrund-frage.png"))
    await p.locator('[data-k="wk-hg-nein"]').click()
    await expect(frage).to_have_count(0)
    for _ in range(20):
        s = await stand(p)
        if s["hintergrundGefragt"]:
            break
        await p.wait_for_timeout(100)
    assert (s["hintergrund"], s["hintergrundGefragt"]) == (False, True), s
    await klappe_auf(p, "pe-erweitert-du")
    await expect(schalter).to_have_attribute("aria-checked", "false")
    await p.locator('[data-k="veroeff-knopf"]').click()
    if await p.locator('[data-k="web-veroeffentlichen"]').is_enabled():
        await p.locator('[data-k="web-veroeffentlichen"]').click()
    else:
        await p.keyboard.press("Escape")
    await p.wait_for_timeout(500)
    await expect(frage).to_have_count(0)
    schritt("Veröffentlichen mit Kontaktformular fragt einmal nach dem Hintergrund; „Nein“ beantwortet die Frage, sie kommt nicht wieder")
    await klappe_auf(p, "pe-erweitert-du")
    await expect(schalter).to_be_enabled()
    await schalter.click()
    await expect(schalter).to_have_attribute("aria-checked", "true")
    await expect(p.locator(".pb-toast")).to_contain_text("Publisher läuft nach dem Schließen im Hintergrund weiter.")
    assert (await stand(p))["hintergrund"] is True
    await bereit(p)
    await zeile.screenshot(path=fotopfad("werkstatt-hintergrund.png"))
    await p.reload()
    await klappe_auf(p, "pe-erweitert-du")
    await expect(schalter).to_have_attribute("aria-checked", "true")
    await schalter.click()
    await expect(schalter).to_have_attribute("aria-checked", "false")
    await expect(p.locator(".pb-toast").last).to_contain_text("Schließen beendet Publisher wieder.")
    assert (await stand(p))["hintergrund"] is False
    schritt("Mit Symbol im Infobereich: an (Meldung, Stand, nach dem Neuladen gemerkt) und wieder aus")

    await p.set_viewport_size({"width": 390, "height": 844})
    await expect(zeile).to_be_visible()
    await ohne_waagrecht(p, 390, "Hintergrund auf dem Handy")
    await bereit(p)
    await p.screenshot(path=fotopfad("werkstatt-hintergrund-390.png"))
    ohne_fehler("Hintergrund")
    await k.close()


TEILE = [einrichtung_100, websites_100, andere_website_100, wiederherstellen_100, vom_webspace_100, hintergrund_100]
