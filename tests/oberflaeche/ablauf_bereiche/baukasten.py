"""Baukasten der Website: Schrift, Kopfzeile und Feinheiten unter Website › Aussehen, die Galerie „Einfügen“,
die Gestaltung eines Abschnitts, Stimmen, Personen und Angebote, die Gestalt der Bausteine im Blatt, die
Vorschau im Editor und das Ganze auf dem Handy.

Jeder Teil in TEILE läuft in einem eigenen Browserkontext mit den Beispieldaten der Attrappe (`?neu`)
und lässt sich einzeln starten: `python3 tests/oberflaeche/ablauf.py --nur <teil>`. Was der Kern
gespeichert hätte, lesen die Teile aus dem Zustand der Attrappe und aus ihrem Mitschnitt der Befehle
(`__PUBLISHER_ATTRAPPE__.mitschnitt`).
"""
import json
import os
import re
from playwright.async_api import expect
from .gemeinsam import (WURZEL, ZIELE_JS, adresse, angaben_oeffnen, baustein_einfuegen, bereit, fotopfad, kasten, leiste_messen, ohne_waagrecht, schritt, versionen_oeffnen, warte_auf,
    werkzeug, zustand)


async def kontext(b, basis, breite=1440, hoehe=900, **mehr):
    k = await b.new_context(viewport={"width": breite, "height": hoehe}, device_scale_factor=1, locale="de-DE", **mehr)
    p = await k.new_page()
    fehler = []
    p.on("pageerror", lambda e: fehler.append("Skriptfehler: " + str(e)))
    p.on("console", lambda m: fehler.append("Konsole: " + m.text) if m.type == "error" else None)
    await p.goto(adresse(basis) + "?neu")
    await expect(p.locator(".pb-nav, .pb-kopf").first).to_be_attached()

    def ohne_fehler(wo):
        assert not fehler, "%s: %s" % (wo, fehler[:3])
    return k, p, ohne_fehler


async def mitschnitt(p, name):
    """Die Argumente der Befehle `name`, die die Oberfläche an die Attrappe geschickt hat (älteste zuerst)."""
    return await p.evaluate("n => window.__PUBLISHER_ATTRAPPE__.mitschnitt.filter(x => x.name === n).map(x => x.argumente)", name)


def bloecke_von(z, tid):
    return next(t for t in z["texte"] if t["id"] == tid)["bloecke"]


async def seite_oeffnen(p, basis, tid):
    await p.goto(adresse(basis, "schreibwerkstatt", "texte", tid))
    await expect(p.locator(".ta-blatt").first).to_be_visible()
    await bereit(p)


async def werkzeug_am_block(blatt, k):
    """Ein Werkzeug am Eintrag, Bild oder Knopf (Link, Bildbeschreibung, Menü): sichtbar mit Zeiger oder Fokus."""
    knopf = blatt.locator('[data-k="%s"]' % k)
    await knopf.focus()
    await expect(knopf).to_be_focused()
    await knopf.click()


# ------------------------------------------------------------ Schrift, Kopfzeile, Feinheiten
async def eigenes_design(b, basis):
    """Website › Aussehen: Schrift und Feinheiten (Ecken, Knöpfe, Abstände, Breite; eingeklappt) unter
    „Farben und Schrift“, die Kopfzeile unter „Kopf und Menü“, zusammen sechs Gruppen mit Kacheln, jede Wahl
    gespeichert (website_design_setzen mit nur der geänderten Angabe), die Vorschau lädt neu; was ein Theme
    selbst festlegt (hier eigens gesperrt: Kopfzeile bei Sentimental), ist gesperrt und nennt den Grund; Pfeiltasten wandern zwischen den
    Kacheln; Zurücksetzen stellt die Vorgaben der Feinheiten wieder her, Schrift und Kopfzeile bleiben; Veröffentlichen nennt die Änderung."""
    k, p, ohne_fehler = await kontext(b, basis)
    # Im Kern lassen alle Themes alle sieben Teile zu. Damit die gesperrte Gruppe geprüft wird,
    # sperrt die Attrappe hier die Kopfzeile für Sentimental.
    await k.add_init_script("window.__attrappeDesignOhne = { sentimental: ['kopf'] };")
    await p.goto(adresse(basis, "website", "aussehen", "farben"))
    teil, klappe = p.locator(".wae-abschnitte"), p.locator('[data-k="wae-fein-kopf"]')
    await expect(p.locator('[data-k="wae-schrift"]').get_by_role("heading", name="Schrift", exact=True).first).to_be_visible()
    # Die Feinheiten sind zu und sagen, was darin steckt; die Tastatur klappt sie auf.
    await expect(klappe).to_have_attribute("aria-expanded", "false")
    await expect(klappe).to_contain_text("Ecken, Knöpfe, Abstände, Breite")
    await expect(teil.locator(".wds-gruppe:visible")).to_have_count(1)
    await klappe.focus()
    await p.keyboard.press("Enter")
    await expect(klappe).to_have_attribute("aria-expanded", "true")
    await expect(teil.locator(".wds-gruppe")).to_have_count(5)
    for name in ("Schrift", "Ecken", "Knöpfe", "Abstände", "Breite"):
        await expect(teil.get_by_role("radiogroup", name=name, exact=True)).to_be_visible()
    # Vorgaben: Theme, Theme, Theme, Normal, Normal, Standard.
    for k_ in ("schrift-theme", "ecken-theme", "knoepfe-theme", "abstand-normal", "breite-normal"):
        await expect(teil.locator('[data-k="wds-%s"]' % k_)).to_have_attribute("aria-checked", "true")
    await expect(teil.locator('[data-k="wds-zuruecksetzen"]')).to_be_disabled()
    # Sentimental legt hier die Kopfzeile selbst fest (für diesen Ablauf gesperrt, siehe oben).
    await p.locator('[data-k="reiter-kopf"]').click()
    await expect(teil.locator(".wds-gruppe")).to_have_count(1)
    await expect(teil.locator('[data-k="wds-kopf-standard"]')).to_have_attribute("aria-checked", "true")
    await expect(teil.locator('[data-k="wds-kopf"]')).to_have_attribute("data-fest", "1")
    await expect(teil.locator('[data-k="wds-kopf-fest"]')).to_have_text("„Sentimental“ legt das selbst fest.")
    await expect(teil.locator('[data-k="wds-kopf-mitte"]')).to_be_disabled()
    await expect(teil.get_by_role("radiogroup", name="Kopfzeile", exact=True)).to_have_attribute("aria-describedby", "wds-kopf-fest")
    # Zurück unter „Farben und Schrift“ sind die Feinheiten noch offen.
    await p.locator('[data-k="reiter-farben"]').click()
    await expect(teil.locator(".wds-gruppe")).to_have_count(5)
    schritt("Schrift, Feinheiten (aufgeklappt per Tastatur) und Kopfzeile: sechs Gruppen mit Vorgaben, Kopfzeile bei Sentimental gesperrt mit Grund")

    live = p.locator('iframe[data-k="web-vorschau-iframe"]')
    await expect(live).to_be_visible()
    await live.evaluate("i => { window.__ladungen = 0; i.addEventListener('load', () => { window.__ladungen++; }); }")
    await teil.locator('[data-k="wds-schrift-modern"]').click()
    await warte_auf(p, "z.website.design.kopfschrift === 'inter' && z.website.design.textschrift === 'inter'")
    await expect(teil.locator('[data-k="wds-schrift-modern"]')).to_have_attribute("aria-checked", "true")
    await expect(teil.locator('[data-k="wds-schrift-theme"]')).to_have_attribute("aria-checked", "false")
    await p.wait_for_function("() => window.__ladungen >= 1")
    assert (await mitschnitt(p, "website_design_setzen"))[-1] == {"design": {"kopfschrift": "inter", "textschrift": "inter"}}
    await teil.locator('[data-k="wds-knoepfe-pille"]').click()
    await warte_auf(p, "z.website.design.knoepfe === 'pille'")
    await expect(teil.locator('[data-k="wds-zuruecksetzen"]')).to_be_enabled()
    # Tastatur: Der gewählte Eintrag ist der einzige in der Tab-Reihenfolge, Pfeile wandern, Leertaste wählt.
    await teil.locator('[data-k="wds-ecken-theme"]').focus()
    await p.keyboard.press("ArrowRight")
    await expect(teil.locator('[data-k="wds-ecken-eckig"]')).to_be_focused()
    await p.keyboard.press("Space")
    await warte_auf(p, "z.website.design.ecken === 'eckig'")
    await expect(teil.locator('[data-k="wds-ecken-eckig"]')).to_have_attribute("tabindex", "0")
    await expect(teil.locator('[data-k="wds-ecken-theme"]')).to_have_attribute("tabindex", "-1")
    await p.screenshot(path=fotopfad("baukasten-design.png"))
    ohne_fehler("Schrift und Feinheiten wählen")
    schritt("Schrift, Knöpfe und Ecken gewählt (auch mit Pfeiltasten und Leertaste), gespeichert mit nur der geänderten Angabe, die Vorschau lädt neu")

    # Ein Fehler des Kerns nimmt die Wahl zurück (unbekannter Wert, direkt an der Oberfläche vorbei).
    fehler = await p.evaluate("() => Verbindung.befehl('website_design_setzen', { design: { kopf: 'schief' } }).then(() => null, f => f.details && f.details.feld)")
    assert fehler == "kopf", fehler
    # Linie setzt die Kopfzeile um: die Gruppe ist frei.
    await p.locator('[data-k="reiter-theme"]').click()
    await p.get_by_role("radiogroup", name="Theme", exact=True).locator('[role="radio"][title="Linie aktivieren"]').click()
    await warte_auf(p, "z.website.theme === 'linie'")
    await p.locator('[data-k="reiter-kopf"]').click()
    await expect(teil.locator('[data-k="wds-kopf"]')).not_to_have_attribute("data-fest", "1")
    await teil.locator('[data-k="wds-kopf-mitte"]').click()
    await warte_auf(p, "z.website.design.kopf === 'mitte'")
    schritt("Unbekannte Werte lehnt der Befehl mit dem Feld ab; mit Linie ist die Kopfzeile frei und „Mitte“ gespeichert")

    await p.locator('[data-k="reiter-farben"]').click()
    # Der Kopf der Klappe sagt es, auch wenn sie zu ist.
    await klappe.click()
    await expect(klappe).to_contain_text("angepasst")
    await klappe.click()
    await teil.locator('[data-k="wds-zuruecksetzen"]').click()
    await warte_auf(p, "z.website.design.knoepfe === 'theme' && z.website.design.ecken === 'theme'")
    await expect(p.locator(".pb-toast")).to_contain_text("Die Feinheiten folgen wieder dem Theme.")
    await expect(teil.locator('[data-k="wds-zuruecksetzen"]')).to_be_disabled()
    letzte = (await mitschnitt(p, "website_design_setzen"))[-1]
    assert letzte == {"design": {"ecken": "theme", "knoepfe": "theme", "abstand": "normal", "breite": "normal"}}, letzte
    # Schrift und Kopfzeile sind eigene Entscheidungen und bleiben; „Wie im Theme“ nimmt die Schrift zurück.
    await expect(teil.locator('[data-k="wds-schrift-modern"]')).to_have_attribute("aria-checked", "true")
    await warte_auf(p, "z.website.design.kopfschrift === 'inter' && z.website.design.kopf === 'mitte'")
    await teil.locator('[data-k="wds-schrift-theme"]').click()
    await warte_auf(p, "z.website.design.kopfschrift === 'theme' && z.website.design.textschrift === 'theme'")
    schritt("Zurücksetzen stellt die vier Feinheiten auf die Vorgaben des Themes; Schrift und Kopfzeile bleiben und lassen sich einzeln zurücknehmen")

    await teil.locator('[data-k="wds-abstand-grosszuegig"]').click()
    await warte_auf(p, "z.website.design.abstand === 'grosszuegig'")
    await p.goto(adresse(basis, "website"))
    await p.locator('[data-k="veroeff-knopf"]').click()
    await expect(p.locator('[data-k="vf"]')).to_be_visible()
    await expect(p.locator(".web-aenderung", has_text="Schrift, Formen oder Kopfzeile geändert")).to_be_visible()
    ohne_fehler("Schrift, Kopfzeile, Feinheiten")
    schritt("Veröffentlichen nennt „Schrift, Formen oder Kopfzeile geändert“")
    await k.close()


async def schriften_waehlen(b, basis):
    """Website › Aussehen › Farben und Schrift: acht Kacheln in ihren eigenen Schriften, darunter je ein Feld für
    Überschriften und Text mit einer Liste, in der jede Schrift in sich selbst steht; Tastatur (Pfeile, Buchstaben,
    Ende, Esc), Schriften mit Charakter nur für Überschriften; das Blatt im Editor nimmt die Wahl; alles
    kommt von Publisher selbst, keine Anfrage geht an einen fremden Server."""
    k, p, ohne_fehler = await kontext(b, basis)
    fremd, geladen = [], []
    p.on("request", lambda r: fremd.append(r.url) if not r.url.startswith((basis, "data:", "blob:")) else None)
    p.on("response", lambda r: geladen.append((r.status, r.url.rsplit("/", 1)[-1])) if ".woff2" in r.url else None)
    await p.goto(adresse(basis, "website", "aussehen", "farben"))
    teil = p.locator(".wae-abschnitte")
    await expect(teil.locator('[data-k^="wds-schrift-"][role="radio"]')).to_have_count(8)
    await expect(teil.locator('[data-k="wds-schrift-lokal"]')).to_contain_text("lädt keine von Google")
    await p.evaluate("() => document.fonts.ready")
    # Die Kacheln laden die Schriften ihrer Paare; die übrigen erst, wenn die Liste sie zeigt.
    assert any(n.startswith("fraunces-latin-") for _, n in geladen), geladen
    assert not any(n.startswith("bodoni-moda-") for _, n in geladen), geladen
    schritt("Acht Kacheln: „Wie im Theme“ und sieben Paare, geladen sind nur ihre Schriften")

    # Ein Paar füllt beide Felder.
    await teil.locator('[data-k="wds-schrift-warm"]').click()
    await warte_auf(p, "z.website.design.kopfschrift === 'fraunces' && z.website.design.textschrift === 'dm-sans'")
    kopf, text = teil.locator('[data-k="wds-kopfschrift"]'), teil.locator('[data-k="wds-textschrift"]')
    await expect(kopf).to_have_text("Fraunces")
    await expect(text).to_have_text("DM Sans")
    await expect(kopf).to_have_attribute("aria-label", "Überschriften: Fraunces. Andere Schrift wählen")

    # Die Liste per Tastatur: beginnt bei der gewählten, Buchstaben springen, Eingabe wählt und schließt.
    await kopf.focus()
    await p.keyboard.press("ArrowDown")
    liste = p.get_by_role("listbox", name="Überschriften", exact=True)
    await expect(liste).to_be_visible()
    await expect(liste.locator('[data-wert="fraunces"]')).to_be_focused()
    await expect(liste.get_by_role("option")).to_have_count(25)
    for gruppe in ("Ohne Serifen", "Mit Serifen", "Mit Charakter"):
        await expect(liste.get_by_role("group", name=gruppe, exact=True)).to_be_visible()
    # Holen und Messen in einem Schritt (wie in leiste_messen): Zeichnet die Seite dazwischen neu, etwa nach dem
    # Speichern des Entwurfs, hätte das alte Element keinen Stil mehr.
    familie = await p.evaluate("""() => getComputedStyle(document.querySelector('[role="listbox"] [data-wert="bodoni-moda"] > span')).fontFamily""")
    assert familie.startswith('"Bodoni Moda"'), familie
    await p.keyboard.press("p")
    await expect(liste.locator('[data-wert="playfair"]')).to_be_focused()
    await p.screenshot(path=fotopfad("baukasten-schriften.png"))
    await p.keyboard.press("Enter")
    await warte_auf(p, "z.website.design.kopfschrift === 'playfair'")
    await expect(liste).to_have_count(0)
    await expect(kopf).to_be_focused()
    assert (await mitschnitt(p, "website_design_setzen"))[-1] == {"design": {"kopfschrift": "playfair"}}
    # Keines der Paare: Keine Kachel ist gewählt, die erste bleibt mit der Tabulatortaste erreichbar.
    await expect(teil.locator('[data-k^="wds-schrift-"][aria-checked="true"]')).to_have_count(0)
    await expect(teil.locator('[data-k="wds-schrift-theme"]')).to_have_attribute("tabindex", "0")
    schritt("Liste der Überschriften per Tastatur: 25 Einträge in drei Gruppen, jede in ihrer Schrift, gespeichert nur die geänderte Angabe")

    # Text: ohne die Schriften mit Charakter; Esc schließt, ohne zu wählen.
    await text.click()
    liste = p.get_by_role("listbox", name="Text", exact=True)
    await expect(liste.get_by_role("option")).to_have_count(19)
    await expect(liste.locator('[data-wert="playfair"]')).to_have_count(0)
    await p.keyboard.press("End")
    await expect(liste.locator('[data-wert="aleo"]')).to_be_focused()
    await p.keyboard.press("Escape")
    await expect(liste).to_have_count(0)
    await expect(text).to_be_focused()
    await expect(text).to_have_text("DM Sans")
    await text.click()
    await liste.locator('[data-wert="literata"]').click()
    await warte_auf(p, "z.website.design.textschrift === 'literata'")
    fehler = await p.evaluate("() => Verbindung.befehl('website_design_setzen', { design: { textschrift: 'playfair' } }).then(() => null, f => f.details && f.details.feld)")
    assert fehler == "textschrift", fehler
    schritt("Text: 19 Einträge ohne die Schriften mit Charakter, Esc schließt ohne Wahl, der Klick wählt")

    # Das Blatt einer Seite zeigt die gewählten Schriften.
    tid = await p.evaluate("() => JSON.parse(localStorage.getItem('publisher.attrappe')).texte.find(t => t.ort === 'seite').id")
    await seite_oeffnen(p, basis, tid)
    # Das Blatt übernimmt das Aussehen, sobald die Einstellungen der Website gelesen sind.
    await p.wait_for_function("""() => { const e = document.querySelector("[data-website]"), w = n => getComputedStyle(e).getPropertyValue(n).trim();
        return e && w("--web-kopf").startsWith('"Playfair", Georgia') && w("--web-schrift").startsWith('"Literata", Georgia'); }""")
    assert not fremd, fremd[:3]
    assert geladen and all(s == 200 for s, _ in geladen), geladen
    ohne_fehler("Schriften wählen")
    schritt("Alle Schriften kommen von Publisher selbst, keine Anfrage an fremde Server")
    await k.close()

    # Auf dem Handy passt die Liste in die Breite, jeder Eintrag ist mit dem Daumen zu treffen.
    k, p, ohne_fehler = await kontext(b, basis, 390, 844, has_touch=True)
    await p.goto(adresse(basis, "website", "aussehen", "farben"))
    await p.locator('[data-k="wds-textschrift"]').tap()
    liste = p.get_by_role("listbox", name="Text", exact=True)
    await expect(liste).to_be_visible()
    masse = await liste.evaluate("e => { const r = e.closest('[popover]').getBoundingClientRect(), o = e.querySelector('[role=option]').getBoundingClientRect(); return [r.left, r.right, o.height, document.documentElement.scrollWidth]; }")
    assert masse[0] >= 0 and masse[1] <= 390 and masse[2] >= 44 and masse[3] <= 390, masse
    ohne_fehler("Schriften auf dem Handy")
    schritt("Handy: Liste innerhalb der Breite, Einträge 44 px hoch")
    await k.close()


# ------------------------------------------------------------ Einfügen: Abschnitte der Website
async def abschnitte_bibliothek(b, basis):
    """Die Galerie „Einfügen“ auf einer Seite der Website (ab 1.0.0 der eine Weg; bis dahin die Bausteine, die
    Gruppe im Menüband und das Fenster „Abschnitt einfügen“): fünf Gruppen mit Pfeiltasten, darin die 22
    fertigen Abschnitte und die Vorlagen; ein Abschnitt mit Enter eingefügt, danach gewählt; gespeichert mit
    Beispieltext und Gestaltung; Esc schließt."""
    k, p, ohne_fehler = await kontext(b, basis)
    await seite_oeffnen(p, basis, "forschung")
    vorher = len(bloecke_von(await zustand(p), "forschung"))
    fenster = p.get_by_role("dialog", name="Einfügen")
    knopf = p.locator('[data-k="text-baustein"]')
    await expect(knopf).to_have_count(1)
    await expect(p.locator('[data-k="text-abschnitte"], [data-k="text-band-abschnitte"], [data-k="text-abschnitte-leiste"]')).to_have_count(0)
    await knopf.click()
    await expect(fenster).to_be_visible()
    reiter = {x: fenster.get_by_role("tab", name=x, exact=True) for x in ("Text", "Bilder", "Gestaltung", "Abschnitte der Website", "Vorlagen")}
    await expect(fenster.get_by_role("tab")).to_have_text(list(reiter))
    await expect(reiter["Text"]).to_be_focused()
    # Jede Sache steht nur einmal da: kein Name in zwei Gruppen, kein leerer Baustein neben seinem fertigen Abschnitt.
    namen = []
    for x in reiter.values():
        await x.click()
        await expect(x).to_have_attribute("aria-selected", "true")
        await bereit(p)
        namen += await fenster.locator(".abs-muster .abs-muster-text > strong").all_inner_texts()
    assert len(namen) > 40 and len(namen) == len(set(namen)), sorted(x for x in namen if namen.count(x) > 1)
    await reiter["Abschnitte der Website"].click()
    await expect(fenster.locator(".abs-muster")).to_have_count(22)
    await expect(fenster.locator(".abs-muster[data-muster]")).to_have_count(22)
    for art in ("stimmen", "personen", "angebote"):
        await expect(fenster.locator('[data-k="abs-muster-%s"]' % art)).to_be_visible()
    await expect(fenster.locator('[data-k="abs-nur-seiten"]')).to_have_count(0)
    await bereit(p)
    await p.mouse.move(0, 0)
    await p.screenshot(path=fotopfad("baukasten-bibliothek.png"))
    schritt("Einfügen: fünf Gruppen, %d Einträge ohne doppelten Namen; „Abschnitte der Website“ zeigt 22 fertige Abschnitte mit Skizze" % len(namen))

    # Gruppen mit Pfeiltasten (Reiter wie üblich: Pfeil wählt), dann in die Einträge mit Tab.
    await reiter["Abschnitte der Website"].focus()
    await p.keyboard.press("ArrowRight")
    await expect(reiter["Vorlagen"]).to_be_focused()
    await expect(reiter["Vorlagen"]).to_have_attribute("aria-selected", "true")
    await expect(fenster.locator(".abs-muster")).to_have_count(6)
    await p.keyboard.press("ArrowRight")
    await expect(reiter["Text"]).to_be_focused()
    await p.keyboard.press("End")
    await p.keyboard.press("ArrowLeft")
    await expect(reiter["Abschnitte der Website"]).to_be_focused()
    await expect(fenster.locator(".abs-muster")).to_have_count(22)
    reihe = await fenster.locator(".abs-muster").evaluate_all("l => l.map(x => x.dataset.muster)")
    assert reihe[:3] == ["aufmacherBild", "aufmacherMitte", "aufmacherDunkel"] and reihe[-2:] == ["kontakt", "neuigkeiten"], reihe
    await p.keyboard.press("Tab")
    await expect(fenster.locator('[data-k="abs-muster-aufmacherBild"]')).to_be_focused()
    await p.keyboard.press("ArrowRight")
    await expect(fenster.locator('[data-k="abs-muster-aufmacherMitte"]')).to_be_focused()
    await p.keyboard.press("Escape")
    await expect(fenster).to_have_count(0)
    await expect(knopf).to_be_focused()
    schritt("Gruppen mit Pfeiltasten und Klick, Einträge mit Tab und Pfeiltasten erreichbar, Esc schließt und gibt den Fokus zurück")

    # Wieder geöffnet steht die Gruppe von vorhin da; ein Abschnitt mit Enter.
    await knopf.click()
    await expect(reiter["Abschnitte der Website"]).to_have_attribute("aria-selected", "true")
    # Klick auf die Gruppe und sofort Tab, noch bevor das Fenster neu gezeichnet hat: Tab führt trotzdem
    # zum ersten Eintrag der neuen Gruppe (auf langsamen Rechnern sprang er zur alten).
    await reiter["Vorlagen"].evaluate("k => { k.click(); k.focus(); k.dispatchEvent(new KeyboardEvent('keydown', { key: 'Tab', bubbles: true, cancelable: true })); }")
    await expect(fenster.locator('[data-k="text-vorlage-startseite"]')).to_be_focused()
    await reiter["Abschnitte der Website"].click()
    await p.keyboard.press("Tab")
    await expect(fenster.locator('[data-k="abs-muster-aufmacherBild"]')).to_be_focused()
    for _ in range(reihe.index("angebote")):
        await p.keyboard.press("ArrowRight")
    await expect(fenster.locator('[data-k="abs-muster-angebote"]')).to_be_focused()
    await p.keyboard.press("Enter")
    await expect(fenster).to_have_count(0)
    await warte_auf(p, "z.texte.find(t => t.id === 'forschung').bloecke.length === a[0] + 1", vorher)
    neu = [x for x in bloecke_von(await zustand(p), "forschung") if x["art"] == "angebote"]
    assert len(neu) == 1, neu
    d = neu[0]["daten"]
    assert d["titel"] == "Angebote" and len(d["eintraege"]) == 3 and d["eintraege"][1].get("hervorgehoben") is True, d
    assert d["eintraege"][0]["punkte"] == ["Erstgespräch", "Konzept auf einer Seite"] and d["eintraege"][0]["knopf"] == {"beschriftung": "Anfragen", "link": "/kontakt"}, d["eintraege"][0]
    assert d["gestaltung"] == {"breite": "breit", "ausrichtung": "mitte"}, d["gestaltung"]
    zeile = p.locator('[data-blatt] [data-bid="%s"]' % neu[0]["id"])
    await expect(zeile).to_have_attribute("data-gewaehlt", "1")
    # Der Abschnitt steht im Bild und hat den Fokus; das sagt genug, eine Meldung gibt es ab 1.0.0 nicht mehr.
    await expect(zeile).to_be_in_viewport()
    assert await zeile.evaluate("z => z.contains(document.activeElement)"), "Fokus im eingefügten Abschnitt"
    await expect(p.locator(".pb-toast")).to_have_count(0)
    # Die Leiste des gewählten Abschnitts schwebt neben dem Blatt auf seiner Höhe (ab 1.0.0; bis dahin über
    # ihm, wo sie die Zeile davor verdeckte), sie steht nicht im Blatt.
    leiste = p.locator('[data-blockleiste][data-fuer="%s"]' % neu[0]["id"])
    await expect(leiste.locator(".ta-abschnitt-leiste")).to_be_visible()
    await expect(leiste).to_have_attribute("data-gesetzt", "1")
    await expect(leiste.locator('[data-k="abs-kurz-%s"]' % neu[0]["id"])).to_have_text("Breit · Mitte")
    await expect(p.locator("[data-blatt] .ta-abschnitt-leiste")).to_have_count(0)
    lage = await p.evaluate("""id => { const l = document.querySelector('[data-blockleiste]').getBoundingClientRect(), z = document.querySelector('[data-blatt] [data-bid="' + id + '"]').getBoundingClientRect(), r = document.querySelector('[data-blatt-rahmen]').getBoundingClientRect(), f = document.querySelector('[data-flaeche]').getBoundingClientRect(); return [l.left, r.right, l.top, z.top, l.right, f.right]; }""", neu[0]["id"])
    assert lage[0] >= lage[1] and lage[4] <= lage[5] and abs(lage[2] - lage[3]) <= 1, ("Leiste neben dem Abschnitt", lage)
    ohne_fehler("Abschnitt einfügen")
    schritt("Einfügen › Abschnitte der Website: „Preise und Pakete“ mit Enter eingefügt, gespeichert mit Beispieltexten und Gestaltung, danach gewählt")

    # Rückgängig nimmt den ganzen Abschnitt zurück.
    await p.locator('[data-k="text-band-rueck"]').click()
    await warte_auf(p, "z.texte.find(t => t.id === 'forschung').bloecke.length === a[0]", vorher)
    schritt("Rückgängig nimmt den eingefügten Abschnitt zurück")

    # In einem Beitrag gibt es die Abschnitte auch, mit Hinweis.
    beitrag = next(t for t in (await zustand(p))["texte"] if t.get("ort") == "beitrag" and not t.get("geloescht"))
    await seite_oeffnen(p, basis, beitrag["id"])
    await knopf.click()
    await reiter["Abschnitte der Website"].click()
    await expect(fenster.locator('[data-k="abs-nur-seiten"]')).to_contain_text("In Beiträgen gilt der Satz des Themes.")
    await p.keyboard.press("Escape")
    await expect(fenster).to_have_count(0)
    ohne_fehler("Abschnitt einfügen im Beitrag")
    schritt("Im Beitrag sagt die Gruppe „Abschnitte der Website“, dass die Gestaltung nur auf Seiten wirkt")
    await k.close()


# ------------------------------------------------------------ Gestaltung des Abschnitts
async def abschnitt_gestaltung(b, basis):
    """„Gestaltung“ in der Leiste des gewählten Abschnitts (nicht in der Seitenleiste, nicht im Blatt):
    Hintergrund und Breite ändern daten.gestaltung (Vorgaben fallen weg), das Blatt zeigt sie; Nach oben,
    Duplizieren und Zurücksetzen; im Beitrag keine Leiste des Abschnitts."""
    k, p, ohne_fehler = await kontext(b, basis)
    await seite_oeffnen(p, basis, "start")
    feld = await angaben_oeffnen(p)
    await expect(p.locator(".ta-abschnitt-leiste")).to_have_count(0)
    # Den Aufruf wählen (Klick in seinen Titel): Die Leiste ist da, das Fenster erst auf Klick.
    zeile = p.locator('[data-blatt] [data-bid="b-s4"]')
    await zeile.locator('[data-k="bau-b-s4-0"]').click()
    knopf = p.locator('[data-blockleiste][data-fuer="b-s4"] [data-k="abs-leiste-gestaltung"]')
    await expect(knopf).to_be_visible()
    await expect(feld.locator('[data-k="text-ang-gestaltung"]')).to_have_count(0)
    karte = p.locator('[data-k="abs-gestaltung"]')
    await expect(karte).to_have_count(0)
    await knopf.click()
    await expect(karte).to_be_visible()
    await expect(p.locator('[data-blatt] [data-k="abs-gestaltung"]')).to_have_count(0)
    hg = karte.get_by_role("radiogroup", name="Hintergrund", exact=True)
    await expect(hg.locator('[data-k="abs-g-hintergrund-keiner"]')).to_have_attribute("aria-checked", "true")
    await hg.locator('[data-k="abs-g-hintergrund-dunkel"]').click()
    await expect(zeile).to_have_attribute("data-hg", "dunkel")
    await karte.get_by_role("radiogroup", name="Breite", exact=True).get_by_role("radio", name="Voll").click()
    await warte_auf(p, "(z.texte.find(t => t.id === 'start').bloecke.find(x => x.id === 'b-s4').daten.gestaltung || {}).breite === 'voll'")
    g = next(x for x in bloecke_von(await zustand(p), "start") if x["id"] == "b-s4")["daten"]["gestaltung"]
    assert g == {"hintergrund": "dunkel", "breite": "voll"}, g
    gesendet = [a for a in await mitschnitt(p, "text_speichern") if any(x.get("id") == "b-s4" and (x.get("daten") or {}).get("gestaltung") for x in a.get("bloecke", []))]
    assert gesendet, "text_speichern ohne Gestaltung"
    # Mit den Pfeiltasten in der Gruppe: Ausrichtung Mitte.
    au = karte.get_by_role("radiogroup", name="Ausrichtung", exact=True)
    await au.get_by_role("radio", name="Links").focus()
    await p.keyboard.press("ArrowRight")
    await expect(au.get_by_role("radio", name="Mitte")).to_be_focused()
    await expect(au.get_by_role("radio", name="Mitte")).to_have_attribute("aria-checked", "true")
    await expect(zeile).to_have_attribute("data-ausrichtung", "mitte")
    # Zurück auf die Vorgabe: der Schlüssel fällt weg.
    await hg.get_by_role("radio", name="Keiner").click()
    await warte_auf(p, "!('hintergrund' in (z.texte.find(t => t.id === 'start').bloecke.find(x => x.id === 'b-s4').daten.gestaltung || {})) && (z.texte.find(t => t.id === 'start').bloecke.find(x => x.id === 'b-s4').daten.gestaltung || {}).ausrichtung === 'mitte'")
    await p.screenshot(path=fotopfad("baukasten-gestaltung.png"))
    ohne_fehler("Gestaltung")
    schritt("„Gestaltung“ in der Leiste des Abschnitts: Hintergrund, Breite und Ausrichtung (auch mit Pfeiltasten) gespeichert in daten.gestaltung, Vorgaben fallen weg, das Blatt zeigt die Gestaltung")

    reihe = lambda z: [x["id"] for x in bloecke_von(z, "start")]
    vorher = reihe(await zustand(p))
    i = vorher.index("b-s4")
    await p.keyboard.press("Escape")
    await expect(karte).to_have_count(0)
    await p.locator('[data-blockleiste][data-fuer="b-s4"] [data-k="abs-leiste-hoch"]').click()
    await warte_auf(p, "z.texte.find(t => t.id === 'start').bloecke.findIndex(x => x.id === 'b-s4') === a[0]", i - 1)
    await p.locator('[data-blockleiste][data-fuer="b-s4"] [data-k="abs-leiste-duplizieren"]').click()
    await warte_auf(p, "z.texte.find(t => t.id === 'start').bloecke.length === a[0]", len(vorher) + 1)
    z = await zustand(p)
    kopie = bloecke_von(z, "start")[i]
    assert kopie["art"] == "aufruf" and kopie["id"] != "b-s4" and kopie["daten"].get("gestaltung") == {"breite": "voll", "ausrichtung": "mitte"}, kopie
    await expect(p.locator('[data-blatt] [data-bid="%s"]' % kopie["id"])).to_have_attribute("data-gewaehlt", "1")
    await p.locator('[data-blockleiste][data-fuer="%s"] [data-k="abs-leiste-gestaltung"]' % kopie["id"]).click()
    await karte.locator('[data-k="abs-zuruecksetzen"]').click()
    await warte_auf(p, "!('gestaltung' in z.texte.find(t => t.id === 'start').bloecke.find(x => x.id === a[0]).daten)", kopie["id"])
    await expect(karte.locator('[data-k="abs-zuruecksetzen"]')).to_be_disabled()
    ohne_fehler("Verschieben und Duplizieren")
    schritt("Nach oben verschiebt den Abschnitt, Duplizieren legt eine gewählte Kopie mit Gestaltung an, Zurücksetzen entfernt die Gestaltung")

    beitrag = next(t for t in z["texte"] if t.get("ort") == "beitrag" and not t.get("geloescht") and any(x["art"] in ("karten", "abbildung", "zitat", "spalten") for x in t["bloecke"]))
    await seite_oeffnen(p, basis, beitrag["id"])
    feld = await angaben_oeffnen(p)
    b0 = next(x for x in beitrag["bloecke"] if x["art"] in ("karten", "abbildung", "zitat", "spalten"))
    await p.locator('[data-blatt] [data-bid="%s"]' % b0["id"]).click()
    await expect(feld.locator('[data-k="text-ang-gestaltung"]')).to_have_count(0)
    await expect(p.locator(".ta-abschnitt-leiste")).to_have_count(0)
    ohne_fehler("Beitrag")
    schritt("Im Beitrag keine Gestaltung des Abschnitts und keine Leiste")
    await k.close()


# ------------------------------------------------------------ Stimmen, Personen, Angebote
async def neue_abschnittsarten(b, basis):
    """Stimmen, Personen und Angebote: einfügen aus der Gruppe „Abschnitte der Website“, Felder ausfüllen, Einträge
    hinzufügen, umsortieren und entfernen, ein Angebot hervorheben, Bild aus der Bibliothek; was die
    Attrappe speichert, hat die Form des Kerns."""
    k, p, ohne_fehler = await kontext(b, basis)
    await seite_oeffnen(p, basis, "lehre")
    for art in ("stimmen", "personen", "angebote"):
        await baustein_einfuegen(p, art, "website")
        await warte_auf(p, "z.texte.find(t => t.id === 'lehre').bloecke.some(x => x.art === a[0])", art)
    z = await zustand(p)
    ids = {x["art"]: x["id"] for x in bloecke_von(z, "lehre") if x["art"] in ("stimmen", "personen", "angebote")}
    for art, bid in ids.items():
        d = next(x for x in bloecke_von(z, "lehre") if x["id"] == bid)["daten"]
        assert len(d["eintraege"]) == 3, (art, d)
        await expect(p.locator('[data-blatt] [data-bid="%s"] .ta-sammlung-eintrag' % bid)).to_have_count(3)
    schritt("Stimmen, Personen und Angebote aus den Abschnitten der Website eingefügt, je drei Einträge mit Beispieltext")

    s = ids["stimmen"]
    blatt = p.locator("[data-blatt]")
    await blatt.locator('[data-k="bau-%s-e0-zitat"]' % s).fill("Sehr hilfreich und klar erklärt.")
    await blatt.locator('[data-k="bau-%s-e0-name"]' % s).fill("Alex Beispiel")
    await blatt.locator('[data-k="bau-%s-e0-rolle"]' % s).fill("Seminar 2026")
    await blatt.locator('[data-k="bau-%s-e1-name"]' % s).fill("Kim Beispiel")
    # Entfernen und Verschieben stehen im Menü des Eintrags, nicht offen im Blatt.
    await expect(blatt.locator('[data-k="bau-%s-e2-weg"]' % s)).to_have_count(0)
    await werkzeug_am_block(blatt, "bau-%s-e2-menue" % s)
    await blatt.locator('[data-k="bau-%s-e2-weg"]' % s).click()
    await expect(blatt.locator('[data-bid="%s"] .ta-sammlung-eintrag' % s)).to_have_count(2)
    await werkzeug_am_block(blatt, "bau-%s-e1-menue" % s)
    await blatt.locator('[data-k="bau-%s-e1-hoch"]' % s).click()
    await expect(blatt.locator('[data-k="bau-%s-e0-name"]' % s)).to_have_value("Kim Beispiel")
    # Bild aus der Bibliothek für die erste Stimme.
    await blatt.locator('[data-k="bau-bild-%s-1"]' % s).click()
    wahl = p.get_by_role("dialog", name="Bilder wählen")
    await wahl.locator('[data-k="bl-wahl-m-station"]').click()
    await wahl.locator('[data-k="bl-wahl-ok"]').click()
    await warte_auf(p, "(e => e.length === 2 && e[0].name === 'Kim Beispiel' && e[1].name === 'Alex Beispiel' && e[1].zitat === 'Sehr hilfreich und klar erklärt.' && e[1].rolle === 'Seminar 2026' && e[1].medien === 'm-station' && !!e[1].alt)(z.texte.find(t => t.id === 'lehre').bloecke.find(x => x.id === a[0]).daten.eintraege)", s)
    schritt("Stimmen: Zitat, Name und Rolle ausgefüllt, ein Eintrag entfernt, umsortiert, Bild aus der Bibliothek")

    pe = ids["personen"]
    await blatt.locator('[data-k="bau-%s-e0-name"]' % pe).fill("Sam Beispiel")
    # Das Ziel steht hinter „Link“ am Eintrag.
    await expect(blatt.locator('[data-k="bau-%s-e0-link"]' % pe)).to_have_count(0)
    await werkzeug_am_block(blatt, "bau-%s-e0-link-oeffnen" % pe)
    await blatt.locator('[data-k="bau-%s-e0-link"]' % pe).fill("ftp://falsch")
    await expect(blatt.locator('[data-bid="%s"] .bl-fehler' % pe)).to_be_visible()
    await blatt.locator('[data-k="bau-%s-e0-link"]' % pe).fill("/kontakt")
    await blatt.locator('[data-k="bau-%s-e0-link"]' % pe).press("Tab")
    await expect(blatt.locator('[data-bid="%s"] .bl-fehler' % pe)).to_have_count(0)
    await warte_auf(p, "(e => e[0].name === 'Sam Beispiel' && e[0].link === '/kontakt')(z.texte.find(t => t.id === 'lehre').bloecke.find(x => x.id === a[0]).daten.eintraege)", pe)
    schritt("Personen: Name und Link, ein falsches Ziel meldet sich, ein Pfad ist gültig")

    an = ids["angebote"]
    await blatt.locator('[data-k="bau-%s-e1-titel"]' % an).fill("Projekt")
    await blatt.locator('[data-k="bau-%s-e1-preis"]' % an).fill("ab 1.200 €")
    punkte = blatt.locator('[data-k="bau-%s-e1-punkte"]' % an)
    await punkte.fill("Beratung\n\nUmsetzung ")
    await punkte.press("Tab")
    await blatt.locator('[data-k="bau-%s-e1-knopf-beschriftung"]' % an).fill("Anfragen")
    await werkzeug_am_block(blatt, "bau-%s-e1-knopf-link-oeffnen" % an)
    await blatt.locator('[data-k="bau-%s-e1-knopf-link"]' % an).fill("/kontakt")
    await blatt.locator('[data-k="bau-%s-e1-knopf-link"]' % an).press("Tab")
    await werkzeug_am_block(blatt, "bau-%s-e1-menue" % an)
    # Das mittlere Angebot ist in „Preise und Pakete“ schon hervorgehoben: aus und wieder an.
    empfohlen = blatt.locator('[data-k="bau-%s-e1-karte"]' % an)
    await expect(empfohlen).to_have_attribute("data-hervorgehoben", "1")
    await blatt.locator('[data-k="bau-%s-e1-hervorgehoben"]' % an).click()
    await expect(empfohlen).not_to_have_attribute("data-hervorgehoben", "1")
    if not await blatt.locator('[data-k="bau-%s-e1-hervorgehoben"]' % an).count():
        await werkzeug_am_block(blatt, "bau-%s-e1-menue" % an)
    await blatt.locator('[data-k="bau-%s-e1-hervorgehoben"]' % an).click()
    await expect(empfohlen).to_have_attribute("data-hervorgehoben", "1")
    await warte_auf(p, "(e => e[1].titel === 'Projekt' && e[1].preis === 'ab 1.200 €' && JSON.stringify(e[1].punkte) === '[\"Beratung\",\"Umsetzung\"]' && e[1].knopf.beschriftung === 'Anfragen' && e[1].knopf.link === '/kontakt' && e[1].hervorgehoben === true)(z.texte.find(t => t.id === 'lehre').bloecke.find(x => x.id === a[0]).daten.eintraege)", an)
    # Höchstens sechs Angebote: dann fehlt „Eintrag hinzufügen“.
    for _ in range(3):
        await blatt.locator('[data-k="bau-%s-neu"]' % an).click()
    await expect(blatt.locator('[data-bid="%s"] .ta-sammlung-eintrag' % an)).to_have_count(6)
    await expect(blatt.locator('[data-k="bau-%s-neu"]' % an)).to_have_count(0)
    await bereit(p)
    await p.locator('[data-blatt] [data-bid="%s"]' % an).scroll_into_view_if_needed()
    await p.screenshot(path=fotopfad("baukasten-arten.png"))
    ohne_fehler("Neue Arten")
    schritt("Angebote: Titel, Preis, Punkte (leere Zeilen fallen weg), Knopf mit Ziel, hervorgehoben; höchstens sechs Einträge")
    await k.close()


# ------------------------------------------------------------ Bausteine im Blatt wie auf der Website
KONTRAST_JS = """k => { const c = (() => { const x = document.createElement('canvas'); x.width = x.height = 1; const g = x.getContext('2d', { willReadFrequently: true });
    return f => { g.clearRect(0, 0, 1, 1); g.fillStyle = f; g.fillRect(0, 0, 1, 1); return [...g.getImageData(0, 0, 1, 1).data]; }; })();
  const el = document.querySelector(k); let g = null;
  for (let e = el; e && !g; e = e.parentElement) { const f = c(getComputedStyle(e).backgroundColor); if (f[3] === 255) g = f; }
  const l = f => { const [r, y, b] = f.slice(0, 3).map(v => { v /= 255; return v <= 0.04045 ? v / 12.92 : ((v + 0.055) / 1.055) ** 2.4; }); return 0.2126 * r + 0.7152 * y + 0.0722 * b; };
  const s = l(c(getComputedStyle(el).color)), h = l(g); return { grund: h, schrift: s, kontrast: (Math.max(s, h) + 0.05) / (Math.min(s, h) + 0.05) }; }"""


# Je gemischter Farbe der Abstand (0 bis 255) zwischen dem Blatt im Editor (--web-…) und der Formel, die
# themes/basis.css für die Website nennt; gemischt von derselben Web-Engine.
FARBEN_WIE_WEBSITE_JS = """formeln => {
  const malen = f => { const c = document.createElement('canvas').getContext('2d', { willReadFrequently: true }); c.fillStyle = f; c.fillRect(0, 0, 1, 1); return [...c.getImageData(0, 0, 1, 1).data]; };
  const probe = document.body.appendChild(document.createElement('i'));
  const farbe = f => { probe.style.color = 'transparent'; probe.style.color = f; return malen(getComputedStyle(probe).color); };
  const aus = Object.entries(formeln).map(([n, f]) => { const x = farbe(`var(--web-${n})`), y = farbe(f); return { n, editor: x, website: y, abstand: Math.max(...x.map((v, i) => Math.abs(v - y[i]))) }; });
  probe.remove(); return aus; }"""


def farbformeln():
    """Die Formeln aus themes/basis.css, mit den Grundfarben des Editors: {Name nach --web-: color-mix(…)}."""
    with open(os.path.join(WURZEL, "themes", "basis.css"), encoding="utf-8") as f:
        css = f.read()
    aus = {}
    for name, stelle in (("knopf", "--f-a700"), ("akzent-grund", "--g-akzent-grund"), ("dunkel-grund", "--g-dunkel-grund"), ("dunkel-text", "--g-dunkel-text"), ("dunkel-akzent", "--g-dunkel-akzent")):
        m = re.search(re.escape(stelle) + r": (color-mix\(in oklch, .+\));", css)
        assert m, stelle + " fehlt in basis.css"
        aus[name] = m.group(1).replace("--f-", "--web-")
    return aus


async def bausteine_im_blatt(b, basis):
    """Ein Baustein sieht im Blatt einer Seite aus wie auf der Website: Karten nebeneinander, Hintergründe mit
    lesbarer Schrift, Felder ohne Kasten; Werkzeuge und Einstellungen nur am gewählten Baustein, auch mit der
    Tastatur; Einträge hinzufügen, verschieben und entfernen; die Leiste verdeckt nichts; gespeichert wird,
    was eingegeben wurde."""
    k, p, ohne_fehler = await kontext(b, basis)
    # Eine Seite mit je einem Baustein als Ausgangspunkt, wie sie der Kern gespeichert hätte.
    karten = [{"titel": "Messnetz", "text": "Vierzehn Stationen."}, {"titel": "Stadtgrün", "text": "Parks und Höfe."}, {"titel": "Vorsorge", "text": "Daten für die Planung."}]
    seite = [{"id": "x-auf", "art": "aufmacher", "text": "Was hier entsteht.", "daten": {"titel": "Guten Tag", "cta": "Weiter", "link": "/kontakt"}},
             {"id": "x-ka", "art": "karten", "text": "", "daten": {"spalten": 3, "eintraege": karten}},
             {"id": "x-an", "art": "angebote", "text": "", "daten": {"titel": "Angebote", "eintraege": [{"titel": "Kurs", "preis": "20 €", "text": "Ein Abend."}, {"titel": "Paket", "preis": "80 €", "text": "Fünf Abende.", "hervorgehoben": True}]}},
             {"id": "x-ruf", "art": "aufruf", "text": "Schreib uns.", "daten": {"titel": "Fragen?", "cta": "Kontakt", "link": "/kontakt"}}]
    await p.evaluate("""bl => { const z = JSON.parse(localStorage.getItem('publisher.attrappe')), t = z.texte.find(t => t.id === 'lehre');
        t.bloecke = bl; t.versionen[0].bloecke = bl; localStorage.setItem('publisher.attrappe', JSON.stringify(z)); }""", seite)
    await seite_oeffnen(p, basis, "lehre")
    blatt = p.locator("[data-blatt]")
    kartenfeld = lambda i, name: blatt.locator('[data-k="bau-x-ka-e%d-karte"] [aria-label="%s"]' % (i, name))

    # Aufbau: drei Karten in einer Reihe, gleich hoch; Titel und Text ohne Kasten in der Schrift des Texts.
    lage = await p.evaluate("() => [...document.querySelectorAll('[data-bid=\"x-ka\"] .ta-sammlung-eintrag')].map(e => { const r = e.getBoundingClientRect(); return [r.left, r.top, r.right, r.height]; })")
    assert len(lage) == 3 and all(abs(x[1] - lage[0][1]) <= 1 and abs(x[3] - lage[0][3]) <= 1 for x in lage) and lage[0][2] < lage[1][0] and lage[1][2] < lage[2][0], ("Karten nebeneinander", lage)
    art = await p.evaluate("""() => { const s = k => { const c = getComputedStyle(document.querySelector(k)); return { gross: parseFloat(c.fontSize), rand: c.borderTopWidth, grund: c.backgroundColor, fett: +c.fontWeight, lage: c.textAlign }; };
        return { h1: s('[data-k="bau-x-auf-0"]'), karte: s('[data-k="bau-x-ka-e0-karte"] [aria-label="Titel"]'), text: s('[data-k="bau-x-ka-e0-karte"] [aria-label="Text"]'), knopf: s('[data-k="bau-x-auf-1"]') }; }""")
    assert all(x["rand"] == "0px" and x["grund"] == "rgba(0, 0, 0, 0)" for x in art.values()), art
    assert art["h1"]["gross"] >= 1.8 * art["karte"]["gross"] > 1.8 * art["text"]["gross"] and art["karte"]["fett"] >= 600 and art["knopf"]["lage"] == "center", art
    # Die Abschrift hält die Höhe: Ein langer Titel bricht um, ohne im Feld zu rollen.
    titel = blatt.locator('[data-k="bau-x-auf-0"]')
    hoch = (await kasten(titel))["height"]
    await titel.fill("Guten Tag und willkommen in unserem Quartier an der Beispielstraße")
    await bereit(p)
    masse = await titel.evaluate("e => [e.clientHeight, e.scrollHeight, e.scrollWidth - e.clientWidth]")
    assert masse[0] > hoch * 1.8 and masse[1] <= masse[0] + 1 and masse[2] <= 0, (hoch, masse)
    schritt("Karten stehen bei 1440 px zu dritt nebeneinander, Felder haben die Schrift ihres Texts und keinen Kasten, ein langer Titel wächst mit")

    # Nichts gewählt: keine Einstellung und kein Werkzeug sichtbar.
    await p.locator("[data-blatt] .ta-titel").first.click()
    await expect(p.locator("[data-blockleiste]")).to_have_count(0)
    await p.mouse.move(2, 2)
    offen = await p.evaluate("""() => [...document.querySelectorAll('[data-blatt] .ta-zeile [data-bedien]')].filter(e => { let o = 1; for (let x = e; x; x = x.parentElement) o *= +getComputedStyle(x).opacity; return o > 0.01 && e.getClientRects().length; }).map(e => e.className)""")
    assert await p.locator("[data-blatt] .ta-zeile [data-bedien]").count() >= 5
    for _ in range(20):
        if not offen:
            break
        await p.wait_for_timeout(50)  # Die Werkzeuge blenden in 140 ms aus.
        offen = await p.evaluate("""() => [...document.querySelectorAll('[data-blatt] .ta-zeile [data-bedien]')].filter(e => { let o = 1; for (let x = e; x; x = x.parentElement) o *= +getComputedStyle(x).opacity; return o > 0.01 && e.getClientRects().length; }).map(e => e.className)""")
    assert not offen, ("Werkzeuge ohne Auswahl", offen)
    await expect(blatt.get_by_role("radiogroup")).to_have_count(0)

    # Mit der Tastatur: In den Titel des Aufrufs, Umschalt+Tab zum Griff, Tab in seine Leiste, Enter öffnet „Gestaltung“.
    await blatt.locator('[data-k="bau-x-ruf-0"]').focus()
    leiste = p.locator('[data-blockleiste][data-fuer="x-ruf"]')
    await expect(leiste).to_have_attribute("data-gesetzt", "1")
    await p.keyboard.press("Shift+Tab")
    await expect(p.locator('[data-bid="x-ruf"] .ta-griff')).to_be_focused()
    await p.keyboard.press("Tab")
    await expect(leiste.locator('[data-k="abs-leiste-gestaltung"]')).to_be_focused()
    await p.keyboard.press("Enter")
    await expect(p.locator('[data-k="abs-g-hintergrund-keiner"]')).to_be_focused()
    grund = {}
    for taste, name in (("ArrowRight", "sanft"), ("ArrowRight", "akzent"), ("ArrowRight", "dunkel")):
        await p.keyboard.press(taste)
        await expect(p.locator('[data-bid="x-ruf"]')).to_have_attribute("data-hg", name)
        await expect(p.locator('[data-k="abs-g-hintergrund-%s"]' % name)).to_be_focused()
        grund[name] = [await p.evaluate(KONTRAST_JS, '[data-bid="x-ruf"] [data-k="bau-x-ruf-%s"]' % f) for f in ("0", "1")] + [await p.evaluate(KONTRAST_JS, '[data-bid="x-ruf"] .ta-ed')]
    assert all(x["kontrast"] >= 4.5 for l in grund.values() for x in l), grund
    # Die gemischten Farben sind die der Website: Der Browser mischt sie mit den Formeln aus themes/basis.css.
    farben = await p.evaluate(FARBEN_WIE_WEBSITE_JS, farbformeln())
    assert len(farben) == 5 and all(x["website"][3] == 255 for x in farben) and all(x["abstand"] <= 1 for x in farben), farben
    assert grund["dunkel"][0]["grund"] < 0.05 and grund["dunkel"][0]["schrift"] > 0.7 and grund["sanft"][0]["grund"] > 0.6, grund
    await p.keyboard.press("Escape")
    await expect(p.locator('[data-k="abs-gestaltung"]')).to_have_count(0)
    schritt("Ohne Auswahl steht keine Einstellung und kein Werkzeug im Blatt; mit der Tastatur über Griff und Leiste zur Gestaltung: Sanft, Akzent und Dunkel mit Kontrast ab %.1f : 1, Dunkel ist dunkel" % min(x["kontrast"] for l in grund.values() for x in l))

    # Die Leiste steht neben dem Blatt: Sie schneidet weder den eigenen noch einen anderen Baustein, und nichts springt.
    oben = lambda: p.evaluate("() => [...document.querySelectorAll('[data-blatt] [data-bid]')].map(z => { const f = document.querySelector('[data-flaeche]'); return Math.round((z.getBoundingClientRect().top + f.scrollTop) * 10) / 10; })")
    ruhig = None
    for bid, feld in (("x-ka", kartenfeld(0, "Titel")), ("x-an", blatt.locator('[data-k="bau-x-an-0"]')), ("x-ruf", blatt.locator('[data-k="bau-x-ruf-0"]')), ("x-auf", blatt.locator('[data-k="bau-x-auf-0"]'))):
        await feld.click()
        await expect(p.locator('[data-blockleiste][data-fuer="%s"]' % bid)).to_have_attribute("data-gesetzt", "1")
        await bereit(p)
        verdeckt = await p.evaluate("""() => { const l = document.querySelector('[data-blockleiste]').getBoundingClientRect();
            return [...document.querySelectorAll('[data-blatt] [data-bid]')].filter(z => { const r = z.getBoundingClientRect(); return r.left < l.right && r.right > l.left && r.top < l.bottom && r.bottom > l.top; }).map(z => z.dataset.bid); }""")
        assert not verdeckt, ("Leiste verdeckt Inhalt", bid, verdeckt)
        jetzt = await oben()
        assert ruhig is None or jetzt == ruhig, ("Das Blatt springt beim Wählen", bid, ruhig, jetzt)
        ruhig = jetzt
    schritt("Die Leiste des gewählten Abschnitts steht neben dem Blatt, verdeckt keinen Baustein, und beim Wählen verschiebt sich nichts")

    # Einträge: „+“ am Ende, der Fokus steht im neuen Eintrag; verschieben und entfernen über das Menü.
    # Neu ist „+“ sichtbar, solange der Baustein gewählt ist.
    await kartenfeld(2, "Titel").click()
    await blatt.locator('[data-k="bau-x-ka-neu"]').click()
    await expect(blatt.locator('[data-bid="x-ka"] .ta-sammlung-eintrag')).to_have_count(4)
    await expect(kartenfeld(3, "Titel")).to_be_focused()
    await p.keyboard.type("Lehre")
    # Enter führt zum nächsten Feld, dort steht der Text.
    await p.keyboard.press("Enter")
    await p.keyboard.type("Seminare und Material.")
    await blatt.locator('[data-k="bau-x-ka-e0-karte"]').hover()
    menue = blatt.locator('[data-k="bau-x-ka-e0-menue"]')
    await menue.click()
    await blatt.locator('[data-k="bau-x-ka-e0-runter"]').click()
    await expect(kartenfeld(1, "Titel")).to_have_text("Messnetz")
    await werkzeug_am_block(blatt, "bau-x-ka-e2-menue")
    await blatt.locator('[data-k="bau-x-ka-e2-weg"]').click()
    await expect(blatt.locator('[data-bid="x-ka"] .ta-sammlung-eintrag')).to_have_count(3)

    # Das Ziel des Knopfs im Aufklappfeld; Esc schließt es und gibt den Fokus zurück.
    await werkzeug_am_block(blatt, "bau-x-auf-2-oeffnen")
    ziel = blatt.locator('[data-k="bau-x-auf-2"]')
    await expect(ziel).to_have_value("/kontakt")
    await ziel.fill("/forschung")
    await p.keyboard.press("Escape")
    await expect(ziel).to_have_count(0)
    await expect(blatt.locator('[data-k="bau-x-auf-2-oeffnen"]')).to_be_focused()
    await blatt.locator('[data-k="bau-x-auf-1"]').fill("Zur Forschung")

    # Gespeichert ist genau das Eingegebene, ohne neue Schlüssel.
    await warte_auf(p, "(b => b && b.daten.cta === 'Zur Forschung')(z.texte.find(t => t.id === 'lehre').bloecke.find(x => x.id === 'x-auf'))")
    gesendet = {x["id"]: x for x in (await mitschnitt(p, "text_speichern"))[-1]["bloecke"]}
    assert gesendet["x-auf"]["daten"] == {"titel": "Guten Tag und willkommen in unserem Quartier an der Beispielstraße", "cta": "Zur Forschung", "link": "/forschung"} and gesendet["x-auf"]["text"] == "Was hier entsteht.", gesendet["x-auf"]
    assert gesendet["x-ka"]["daten"] == {"spalten": 3, "eintraege": [karten[1], karten[0], {"titel": "Lehre", "text": "Seminare und Material."}]}, gesendet["x-ka"]
    assert gesendet["x-an"]["daten"] == seite[2]["daten"], gesendet["x-an"]
    assert gesendet["x-ruf"]["daten"] == {"titel": "Fragen?", "cta": "Kontakt", "link": "/kontakt", "gestaltung": {"hintergrund": "dunkel"}}, gesendet["x-ruf"]
    await p.screenshot(path=fotopfad("baukasten-blatt.png"))
    ohne_fehler("Bausteine im Blatt")
    schritt("Eintrag hinzugefügt, mit Enter weitergeschrieben, verschoben und entfernt; Ziel des Knopfs im Aufklappfeld; gespeichert ist genau das Eingegebene")
    await k.close()


# ------------------------------------------------------------ Website-Vorschau im Editor
async def website_vorschau_editor(b, basis):
    """„Vorschau“ in der Werkzeugleiste (ab 1.0.0 die eine Vorschau; bis dahin eine Spalte neben dem Blatt, ein
    Knopf zur großen Vorschau und das Menüband › Ansicht): zeigt statt des Blatts die Seite, wie die Website
    sie zeichnet, in der Breite von Handy, Tablet und Computer (iframe 390, 768 und 1280 px, verkleinert, wo
    der Platz fehlt), speichert vorher, lädt nach jedem Speichern neu; Esc und ein zweiter Klick führen zurück."""
    k, p, ohne_fehler = await kontext(b, basis)
    await seite_oeffnen(p, basis, "forschung")
    knopf, blatt = p.locator('[data-k="text-vorschau"]'), p.locator("[data-blatt]")
    await expect(knopf).to_have_count(1)
    await expect(knopf).to_have_text("Vorschau")
    await expect(knopf).to_have_attribute("aria-pressed", "false")
    await expect(p.locator('[data-k="text-band-webvorschau"], [data-k="text-webvorschau"]')).to_have_count(0)
    # Eben Getipptes, noch nicht gespeichert: „Vorschau“ speichert zuerst und zeigt dann.
    absatz = blatt.locator(".ta-p").first
    await absatz.click()
    await p.keyboard.press("End")
    await p.keyboard.type(" Eben getippt.")
    await p.evaluate("() => { window.__reihe = []; const o = Verbindung.befehl; Verbindung.befehl = function (n) { return o.apply(this, arguments).then(r => { if (n === 'text_speichern') window.__reihe.push(document.querySelector('[data-k=\"text-webvorschau\"]') ? 'gezeigt' : 'vorher'); return r; }); }; }")
    await knopf.click()
    flaeche = p.locator('[data-k="text-webvorschau"]')
    await expect(flaeche).to_be_visible()
    assert await p.evaluate("() => window.__reihe") == ["vorher"], "erst speichern, dann zeigen"
    assert "Eben getippt." in json.dumps(bloecke_von(await zustand(p), "forschung"), ensure_ascii=False)
    await expect(blatt).to_have_count(0)
    await expect(knopf).to_have_attribute("aria-pressed", "true")
    await expect(knopf).to_be_focused()
    live = p.locator('iframe[data-k="web-vorschau-iframe"]')
    await expect(live).to_be_visible()
    await expect(live).to_have_attribute("src", "/_entwurf/forschung/?farbmodus=hell")
    # Die Werkzeuge des Texts weichen der Wahl des Geräts; am Computer beginnt sie mit „Computer“.
    await expect(p.locator('[data-k="text-band-fett"], [data-k="text-baustein"], [data-k="text-band-vorlage"]')).to_have_count(0)
    geraete = p.get_by_role("group", name="Gerät").get_by_role("button")
    await expect(geraete).to_have_text(["Handy", "Tablet", "Computer"])
    await expect(p.locator('[data-k="text-webvorschau-computer"]')).to_have_attribute("aria-pressed", "true")
    platz = await kasten(flaeche.locator(".ta-webvorschau-platz"))
    masse = lambda: live.evaluate("i => { const r = i.getBoundingClientRect(); return [Math.round(i.offsetWidth), Math.round(r.width), Math.round(r.left), Math.round(r.right)]; }")
    for geraet, breite in (("handy", 390), ("tablet", 768), ("computer", 1280)):
        await p.locator('[data-k="text-webvorschau-%s"]' % geraet).click()
        await expect(p.locator('[data-k="text-webvorschau-%s"]' % geraet)).to_have_attribute("aria-pressed", "true")
        await p.wait_for_function("b => document.querySelector('iframe[data-k=\"web-vorschau-iframe\"]').offsetWidth === b", arg=breite)
        await bereit(p)
        # In echter Breite, wo der Platz reicht, sonst verkleinert auf den Platz; immer ganz im Bild.
        w = await masse()
        assert w[0] == breite and abs(w[1] - min(breite, platz["width"])) <= 1, (geraet, w, platz)
        assert w[2] >= platz["x"] - 1 and w[3] <= platz["x"] + platz["width"] + 1, (geraet, w, platz)
        assert abs((w[2] + w[3]) / 2 - (platz["x"] + platz["width"] / 2)) <= 1, (geraet, "mittig", w, platz)
        await leiste_messen(p, "Vorschau " + geraet)
        await p.screenshot(path=fotopfad("baukasten-vorschau-%s.png" % geraet))
    schritt("„Vorschau“ speichert erst, dann steht statt des Blatts der Entwurf der Seite: Handy 390 px, Tablet 768 px, Computer 1280 px, mittig; die Leiste zeigt die Geräte statt der Werkzeuge des Texts")

    # Nach dem Speichern lädt sie neu (die Angaben rechts lassen sich auch in der Vorschau ändern).
    feld = await angaben_oeffnen(p, "kurz")
    await live.evaluate("i => { window.__ladungen = 0; i.addEventListener('load', () => { window.__ladungen++; }); }")
    await feld.locator('[data-k="text-ang-kurz"] textarea').first.fill("Was wir im Quartier messen.")
    await p.wait_for_function("() => window.__ladungen >= 1", timeout=10000)
    await warte_auf(p, "JSON.stringify(z.texte.find(t => t.id === 'forschung')).includes('Was wir im Quartier messen.')")
    schritt("Nach dem automatischen Speichern lädt die Vorschau neu")

    # Ein Fenster verdeckt sie; geschlossen ist sie wieder da.
    await versionen_oeffnen(p)
    await expect(p.locator(".web-vorschau-portal")).to_have_css("visibility", "hidden")
    await p.keyboard.press("Escape")
    await expect(p.locator('[data-k="text-versionen"]')).to_have_count(0)
    await expect(p.locator(".web-vorschau-portal")).to_have_css("visibility", "visible")
    # Esc führt zurück zum Text; das Gerät merkt sich der Browser, die Vorschau selbst nicht: Ein Text öffnet
    # sich immer zum Schreiben.
    await p.locator('[data-k="text-webvorschau-tablet"]').click()
    await p.keyboard.press("Escape")
    await expect(blatt).to_be_visible()
    await expect(flaeche).to_have_count(0)
    await expect(p.locator(".web-vorschau-portal")).to_be_hidden()
    await expect(knopf).to_have_attribute("aria-pressed", "false")
    await expect(knopf).to_be_focused()
    await p.keyboard.press("Enter")
    await expect(p.locator('[data-k="text-webvorschau-tablet"]')).to_have_attribute("aria-pressed", "true")
    await p.reload()
    await expect(blatt).to_be_visible()
    await expect(flaeche).to_have_count(0)
    await knopf.click()
    await expect(p.locator('[data-k="text-webvorschau-tablet"]')).to_have_attribute("aria-pressed", "true")
    await knopf.click()
    await expect(blatt).to_be_visible()
    await expect(p).to_have_url(adresse(basis, "schreibwerkstatt", "texte", "forschung"))
    ohne_fehler("Website-Vorschau")
    schritt("Fenster verdecken die Vorschau, das Gerät bleibt gemerkt, Esc und ein zweiter Klick führen zurück zum Text")
    await k.close()


# ------------------------------------------------------------ Handy
async def baukasten_handy(b, basis):
    """Auf dem Handy (390 px, Touch): Schrift und Feinheiten der Website und die Galerie „Einfügen“ ohne waagrechtes Scrollen,
    Kacheln, Reiter und Abschnitte mindestens 44 px; ein eingefügter Abschnitt zeigt seine Leiste mit
    Touchzielen; die Vorschau füllt die Breite und beginnt mit „Handy“."""
    k, p, ohne_fehler = await kontext(b, basis, 390, 844, has_touch=True, is_mobile=True)
    await p.goto(adresse(basis, "website", "aussehen", "farben"))
    teil = p.locator('[data-k="wae-fein"]')
    await expect(teil).to_be_visible()
    await teil.locator('[data-k="wae-fein-kopf"]').click()
    await expect(teil.locator(".wds-gruppe")).to_have_count(4)
    # Die Seite zeichnet nach dem Laden noch einmal (website_lesen): erst danach rollen.
    await bereit(p)
    await p.evaluate("() => document.querySelector('[data-k=\"wae-fein\"]').scrollIntoView({ block: 'start' })")
    await ohne_waagrecht(p, 390, "Feinheiten")
    for bereich in ("wae-schrift", "wae-fein"):
        klein = await p.evaluate(ZIELE_JS, '[data-k="%s"]' % bereich)
        assert not klein, (bereich, klein)
    await teil.locator('[data-k="wds-breite-schmal"]').click()
    await warte_auf(p, "z.website.design.breite === 'schmal'")
    await p.screenshot(path=fotopfad("baukasten-design-390.png"), full_page=False)
    ohne_fehler("Design 390")
    schritt("Handy: Schrift und Feinheiten ohne waagrechtes Scrollen, alle Kacheln mindestens 44 px")

    await seite_oeffnen(p, basis, "forschung")
    await p.locator('[data-k="text-baustein"]').click()
    fenster = p.get_by_role("dialog", name="Einfügen")
    await p.locator('[data-k="text-palette-tab-website"]').click()
    await expect(fenster.locator(".abs-muster")).to_have_count(22)
    await ohne_waagrecht(p, 390, "Einfügen")
    klein = await p.evaluate(ZIELE_JS, '.abs-fenster')
    assert not klein, klein
    await bereit(p)
    await p.screenshot(path=fotopfad("baukasten-bibliothek-390.png"))
    await fenster.locator('[data-k="abs-muster-stimmen"]').click()
    await expect(fenster).to_have_count(0)
    await warte_auf(p, "z.texte.find(t => t.id === 'forschung').bloecke.some(x => x.art === 'stimmen' && x.daten.titel === 'Das sagen andere')")
    leiste = p.locator(".ta-abschnitt-leiste")
    await expect(leiste).to_be_visible()
    klein = await p.evaluate(ZIELE_JS, '.ta-abschnitt-leiste')
    assert not klein, klein
    await ohne_waagrecht(p, 390, "Abschnitt im Blatt")
    await expect(p.locator('[data-k="text-webvorschau"]')).to_have_count(0)
    await bereit(p)
    await p.screenshot(path=fotopfad("baukasten-seite-390.png"))
    await werkzeug(p, "text-vorschau")
    await expect(p.locator('[data-k="text-webvorschau-handy"]')).to_have_attribute("aria-pressed", "true")
    platz, live = await kasten(p.locator(".ta-webvorschau-platz")), p.locator('iframe[data-k="web-vorschau-iframe"]')
    await expect(live).to_be_visible()
    assert platz["width"] == 390 and await live.evaluate("i => [i.offsetWidth, Math.round(i.getBoundingClientRect().left)]") == [390, 0], platz
    await ohne_waagrecht(p, 390, "Vorschau")
    await leiste_messen(p, "Vorschau 390 px")
    ohne_fehler("Handy")
    schritt("Handy: „Einfügen“ ohne waagrechtes Scrollen mit Touchzielen, eingefügte Stimmen mit Leiste, die Vorschau in voller Breite")
    await k.close()


TEILE = [eigenes_design, schriften_waehlen, abschnitte_bibliothek, abschnitt_gestaltung, neue_abschnittsarten, bausteine_im_blatt, website_vorschau_editor, baukasten_handy]
