"""Schreibwerkstatt 0.25.0 (docs/ENTWURF-0.25.0.md E4, E11, E13; Paket SW; ab 1.0.0 ohne Freigaben und
Timeline Story) mit der Attrappe: Alle Texte (Symbol, Spalten, Status, Sortieren mit Merken im Browser,
`?sortierung=bearbeitet`, Menü ⋯, eine Chip-Zeile „Alle · Texte · Seiten · Beiträge · Kategorie ▾“ mit der
Auswahl in der Adresse), Kategorien verwalten (ein Fenster über Alle Texte: Anlegen, Umbenennen,
Zusammenführen, Löschen mit Rückfrage; die alten Adressen führen dorthin) und Papierkorb (gelöschte Texte mit Frist, Leeren mit
Rückfrage). Bildschirmfotos bei 1440 und 390 px (`sw-*.png`).

Einzeln: `python3 tests/oberflaeche/ablauf.py --nur schreibwerkstatt`.
"""
import re

from playwright.async_api import expect
from .gemeinsam import (SUCHKNOPF, TEXTKONTRAST_JS, ZIELE_JS, adresse, bereit, fotopfad, krumen_sind, ohne_waagrecht, palette_oeffnen, schritt, texte_ansicht,
                        texte_ansichten, warte_auf, zustand)

# Die Beispieltexte der Attrappe (05-texte.js), nach „Zuletzt bearbeitet“ (neueste zuerst).
NACH_BEARBEITET = ["Hitzetelefon im Quartier", "Höfe, die kühlen", "Glossar Stadtklima", "Newsletter November", "Stadtklima im Quartier",
                   "Seminar Stadtökologie", "Notizen zur Lesung", "Förderantrag 2027"]


async def kontext(b, basis, breite=1440, hoehe=900, weg=None):
    # Schmal mit dem Finger (pointer: coarse), wie auf einem Telefon.
    k = await b.new_context(viewport={"width": breite, "height": hoehe}, device_scale_factor=1, locale="de-DE", timezone_id="Europe/Berlin", has_touch=breite < 600)
    p = await k.new_page()
    fehler = []
    p.on("pageerror", lambda e: fehler.append("Skriptfehler: " + str(e)))
    p.on("console", lambda m: fehler.append("Konsole: " + m.text) if m.type == "error" and "404" not in m.text and "503" not in m.text else None)

    def ohne_fehler(wo):
        assert not fehler, "%s: %s" % (wo, fehler[:3])
    await p.goto(adresse(basis) + "?neu")
    await expect(p.locator(SUCHKNOPF).first).to_be_visible()
    # Ab Etappe 2c sind die Seiten der Website Texte (texte_kopf_032 zählt sie mit); diese Teile prüfen die
    # Mechanik der Liste an den acht Beispieltexten und nehmen die Seiten heraus.
    await p.evaluate("() => window.__PUBLISHER_ATTRAPPE__.testAendern(z => { z.texte = z.texte.filter(t => t.ort !== 'seite'); })")
    if weg:
        await p.goto(adresse(basis, *weg.split("/")))
    return k, p, ohne_fehler


async def titel_der_zeilen(p):
    return await p.locator('[data-k="tx-tabelle"] tbody .tx-titel').evaluate_all("l => l.map(x => x.firstChild.textContent.trim())")


async def ziele_44(p, sel, wo):
    klein = [x for x in await p.evaluate(ZIELE_JS, sel) if not x["abgeschnitten"]]
    assert not klein, (wo, "Ziele unter 44 px", klein[:4])


async def kontrast(p, wo):
    schlecht = await p.evaluate(TEXTKONTRAST_JS)
    assert not schlecht, (wo, "Kontrast unter 4,5 : 1", schlecht[:4])


# ------------------------------------------------------------ Alle Texte
async def alle_texte_0250(b, basis):
    """Alle Texte nach E11: Titel „Alle Texte (8)“ nur einmal (kein gleichnamiger Reiter), daneben eine
    Chip-Zeile (Alle · Texte · Seiten · Beiträge · Kategorie ▾; die Auswahl steht in der Adresse; keine
    Kacheln, kein zweiter Reiter, keine Filterspalte); Symbol nach der Art vor jedem Titel (Text: das
    Glyph der Suche; 18 px, gedämpft, an der ersten Zeile); Spalten Titel · Kategorie · Status · Wörter ·
    Zuletzt bearbeitet · ⋯ mit „Ohne Kategorie“ und den zwei Stati; Sortieren über die Spaltenköpfe (aria-sort),
    im Browser gemerkt über Neuladen; `?sortierung=bearbeitet`; Menü ⋯ vollständig (Öffnen, Umbenennen,
    Angaben, Verlauf, In den Papierkorb ohne Rückfrage mit „Rückgängig“); schmal „Sortieren“ als Menü; Bildschirmfotos
    1440 und 390 px."""
    k, p, ohne_fehler = await kontext(b, basis, weg="schreibwerkstatt/texte")
    tabelle = p.locator('[data-k="tx-tabelle"]')
    await expect(tabelle.locator("tbody tr")).to_have_count(8)
    await expect(p.locator(".pb-seitentitel")).to_have_text("Alle Texte (8)")
    await krumen_sind(p, titel="Alle Texte")
    # „Alle Texte“ steht nur einmal da: als Titel. Daneben eine Chip-Zeile: die Arten und „Kategorie“.
    await expect(texte_ansichten(p)).to_have_text(["Alle", "Texte", "Seiten", "Beiträge", "Kategorie"])
    await expect(p.locator('[data-k="tx-art-alle"]')).to_have_attribute("aria-pressed", "true")
    # Kein zweiter Reiter, keine Kacheln, keine Filterspalte.
    await expect(p.locator('[data-k^="tx-register-"], [data-k="tx-kacheln"], [data-k="tx-liste"], [data-k="tx-filter-spalte"], .tx-kachel')).to_have_count(0)
    assert await p.locator(".pb-seitenkopf").get_by_text("Alle Texte", exact=True).count() == 0
    # Spalten und Zellen.
    kopf = [x.strip() for x in await tabelle.locator("thead th[data-spalte]").all_inner_texts() if x.strip()]
    assert kopf == ["Titel", "Kategorie", "Status", "Wörter", "Zuletzt bearbeitet"], kopf
    reihe = await titel_der_zeilen(p)
    assert reihe == NACH_BEARBEITET, reihe
    await expect(tabelle.locator('thead th[data-spalte="bearbeitet"]')).to_have_attribute("aria-sort", "descending")
    await expect(tabelle.locator('thead th[data-spalte="titel"]')).to_have_attribute("aria-sort", "none")
    notizen = p.locator('[data-k="tx-zeile-t-entwurf-jo"]')
    await expect(notizen.locator('[data-spalte="kategorie"]')).to_have_text("Ohne Kategorie")
    gedaempft = await p.evaluate("() => { const x = document.createElement('span'); x.style.color = 'var(--pub-text-muted)'; document.body.appendChild(x); const c = getComputedStyle(x).color; x.remove(); return c; }")
    await expect(notizen.locator(".tx-ohne-kat")).to_have_css("color", gedaempft)
    await expect(p.locator('[data-k="tx-status-t-entwurf-jo"]')).to_have_text("Nicht veröffentlicht")
    await expect(p.locator('[data-k="tx-status-t-seminar"]')).to_have_text("Auf der Website")
    await expect(p.locator('[data-k="tx-zeile-t-stadtklima"] [data-spalte="woerter"]')).to_have_text(re.compile(r"^\d[\d.]*$"))
    # Das Symbol vor dem Titel nennt die Art (Text: das Glyph der Suche; Beitrag; Seite), ab Gestaltung 2
    # 18 px, gedämpft, an der ersten Zeile.
    # Erst messen, wenn jeder Titel gesetzt ist (unter Last kann die Schrift noch nachladen).
    await p.wait_for_function("""() => { const l = [...document.querySelectorAll('[data-k="tx-tabelle"] tbody .tx-dok')]; return l.length === 8 && l.every(i => {
      const t = i.parentElement.querySelector('.tx-titel-link'); if (!t) return false; const r = document.createRange(); r.selectNodeContents(t); return r.getClientRects().length > 0; }); }""")
    symbole = await tabelle.locator("tbody .tx-dok").evaluate_all("""l => l.map(i => { const t = i.parentElement.querySelector('.tx-titel-link'), a = i.getBoundingClientRect(), r = document.createRange();
      r.selectNodeContents(t); const z = r.getClientRects()[0]; const cs = getComputedStyle(i);
      return { id: i.closest('tr').getAttribute('data-k').slice('tx-zeile-'.length), art: i.closest('.tx-zelle-titel').dataset.art, klasse: i.className, groesse: cs.fontSize, farbe: cs.color, mitte: a.top + a.height / 2, zeile: z.top + z.height / 2 }; })""")
    assert len(symbole) == 8, symbole
    orte = await p.evaluate("() => Verbindung.befehl('texte_liste', {}).then(l => Object.fromEntries(l.map(x => [x.id, x.ort])))")
    for s in symbole:
        art = {"seite": "seiten", "beitrag": "beitraege"}.get(orte[s["id"]], "texte")
        zeichen = {"texte": "sym-file-text", "beitraege": "sym-article", "seiten": "sym-globe-simple"}[art]
        assert s["art"] == art and zeichen in s["klasse"] and "pb-symbol" in s["klasse"] and s["groesse"] == "18px" and s["farbe"] == gedaempft, (s, orte[s["id"]])
        assert abs(s["mitte"] - s["zeile"]) <= 3, ("an der ersten Zeile", s)
    assert "texte" in [s["art"] for s in symbole] and "beitraege" in [s["art"] for s in symbole], symbole
    await bereit(p)
    await kontrast(p, "Alle Texte")
    await p.screenshot(path=fotopfad("sw-alle-texte-1440.png"))
    ohne_fehler("Alle Texte: Kopf und Spalten")
    schritt("Alle Texte: „Alle Texte (8)“ einmal als Titel, eine Chip-Zeile (Alle · Texte · Seiten · Beiträge · Kategorie) ohne Reiter, Kacheln und Filterspalte, Spalten Titel · Kategorie · Status · Wörter · Zuletzt bearbeitet, „Ohne Kategorie“ gedämpft, zwei Stati, Symbol nach der Art (Text, Beitrag; 18 px, gedämpft, erste Zeile)")

    # ------------------------------------------------ Sortieren, im Browser gemerkt über Neuladen
    await tabelle.locator('[data-k="tx-sort-titel"]').click()
    await expect(tabelle.locator('thead th[data-spalte="titel"]')).to_have_attribute("aria-sort", "ascending")
    await expect(tabelle.locator('thead th[data-spalte="bearbeitet"]')).to_have_attribute("aria-sort", "none")
    a_z = sorted(NACH_BEARBEITET, key=lambda x: x.lower().replace("ö", "o").replace("ü", "u"))
    assert await titel_der_zeilen(p) == a_z, await titel_der_zeilen(p)
    await tabelle.locator('[data-k="tx-sort-titel"]').click()
    await expect(tabelle.locator('thead th[data-spalte="titel"]')).to_have_attribute("aria-sort", "descending")
    assert await titel_der_zeilen(p) == list(reversed(a_z))
    await tabelle.locator('[data-k="tx-sort-woerter"]').click()
    await expect(tabelle.locator('thead th[data-spalte="woerter"]')).to_have_attribute("aria-sort", "descending")
    woerter = [int(x.replace(".", "")) for x in await tabelle.locator('tbody [data-spalte="woerter"]').all_inner_texts()]
    assert woerter == sorted(woerter, reverse=True), woerter
    await tabelle.locator('[data-k="tx-sort-status"]').focus()
    await p.keyboard.press("Enter")
    await expect(tabelle.locator('thead th[data-spalte="status"]')).to_have_attribute("aria-sort", "ascending")
    stati = await tabelle.locator('tbody [data-spalte="status"] .tx-stand:first-child').all_inner_texts()
    assert stati == sorted(stati, key=["Nicht veröffentlicht", "Auf der Website"].index), stati
    await tabelle.locator('[data-k="tx-sort-kategorie"]').click()
    await expect(tabelle.locator('thead th[data-spalte="kategorie"]')).to_have_attribute("aria-sort", "ascending")
    kategorien = [x.strip() for x in await tabelle.locator('tbody [data-spalte="kategorie"]').all_inner_texts()]
    assert kategorien[-1] == "Ohne Kategorie" and kategorien[:-1] == sorted(kategorien[:-1]), kategorien
    # Die Sortierung bleibt nach dem Neuladen, in diesem Browser je Website gemerkt
    # (app/ansichten.js, localStorage „publisher.ansichten@<kennung>“).
    await bereit(p)
    await p.reload()
    await expect(tabelle.locator('thead th[data-spalte="kategorie"]')).to_have_attribute("aria-sort", "ascending")
    gemerkt = await p.evaluate("() => JSON.parse(localStorage.getItem('publisher.ansichten@alex-beispiel') || '{}').texte")
    assert gemerkt == {"sortierung": "kategorie", "richtung": "auf"}, gemerkt
    # „Sortieren“ als Menü gibt es nur, wo die Spaltenköpfe fehlen (schmal; unten bei 390 px geprüft).
    await expect(p.locator('[data-k="tx-sortieren"]')).to_be_hidden()
    await tabelle.locator('[data-k="tx-sort-titel"]').click()
    await expect(tabelle.locator('thead th[data-spalte="titel"]')).to_have_attribute("aria-sort", "ascending")
    assert await titel_der_zeilen(p) == a_z, await titel_der_zeilen(p)
    await bereit(p)
    ohne_fehler("Alle Texte: Sortieren")
    schritt("Alle Texte: jede Spalte sortiert (Klick und Tastatur, aria-sort, zweiter Klick kehrt um, „Ohne Kategorie“ hinten); die Sortierung im Browser gemerkt, über Neuladen; breit kein Menü „Sortieren“")

    # ------------------------------------------------ ?sortierung=bearbeitet
    await p.goto(adresse(basis, "schreibwerkstatt", "texte") + "?sortierung=bearbeitet")
    await expect(tabelle.locator('thead th[data-spalte="bearbeitet"]')).to_have_attribute("aria-sort", "descending")
    assert await titel_der_zeilen(p) == NACH_BEARBEITET
    # Das Gemerkte (Titel A–Z) bleibt; ein Klick auf einen Spaltenkopf nimmt den Parameter aus der Adresse.
    assert (await p.evaluate("() => P.ansicht.lesen('texte')")) == {"sortierung": "titel", "richtung": "auf"}
    await tabelle.locator('[data-k="tx-sort-woerter"]').click()
    await expect(p).to_have_url(adresse(basis, "schreibwerkstatt", "texte"))
    await bereit(p)
    await p.goto(adresse(basis, "schreibwerkstatt", "texte") + "?sortierung=unbekannt")
    await expect(tabelle.locator('thead th[data-spalte="woerter"]')).to_have_attribute("aria-sort", "descending")
    ohne_fehler("?sortierung")
    schritt("Alle Texte: ?sortierung=bearbeitet sortiert nach „Zuletzt bearbeitet“, ohne das Gemerkte zu ändern; ein Klick nimmt den Parameter weg; ein unbekannter Wert gilt nicht")

    # ------------------------------------------------ Menü ⋯ vollständig
    await p.goto(adresse(basis, "schreibwerkstatt", "texte") + "?sortierung=bearbeitet")
    mehr = p.locator('[data-k="tx-mehr-t-glossar"]')
    await expect(mehr).to_have_attribute("aria-label", "Weitere Aktionen: Glossar Stadtklima")
    await mehr.click()
    menue = p.get_by_role("menu")
    await expect(menue.get_by_role("menuitem")).to_have_text(["Öffnen", "Umbenennen", "Angaben", "Verlauf", "Duplizieren", "In den Papierkorb"])
    await bereit(p)
    await p.screenshot(path=fotopfad("sw-alle-texte-menue-1440.png"))
    await p.keyboard.press("Escape")
    await expect(menue).to_have_count(0)
    await expect(mehr).to_be_focused()
    # Öffnen
    await mehr.click()
    await p.get_by_role("menuitem", name="Öffnen").click()
    await expect(p).to_have_url(adresse(basis, "schreibwerkstatt", "texte", "t-glossar"))
    await p.go_back()
    # Umbenennen direkt im Eintrag
    await p.locator('[data-k="tx-mehr-t-glossar"]').click()
    await p.get_by_role("menuitem", name="Umbenennen").click()
    feld = p.locator('[data-k="tx-umbenennen"]')
    await expect(feld).to_be_focused()
    await feld.fill("Glossar Stadtklima, zweite Auflage")
    await feld.press("Enter")
    await expect(p.locator(".pb-toast")).to_contain_text("Umbenannt in „Glossar Stadtklima, zweite Auflage“")
    await warte_auf(p, "z.texte.find(t => t.id === 't-glossar').titel === a[0]", "Glossar Stadtklima, zweite Auflage")
    # Angaben: der Editor mit dem Seitenfeld „Angaben“ (bis 1.0.0 hieß der Eintrag „Einordnen“)
    await p.locator('[data-k="tx-mehr-t-glossar"]').click()
    await p.get_by_role("menuitem", name="Angaben").click()
    await expect(p).to_have_url(adresse(basis, "schreibwerkstatt", "texte", "t-glossar"))
    # Die Seitenleiste ist dann offen; ihre Karten sagen zugeklappt, was gilt, ein Klick öffnet sie.
    await expect(p.locator('[data-k="text-angaben-feld"]')).to_be_visible()
    await p.locator('[data-k="text-ang-einordnung-klappe"]').click()
    await expect(p.locator('[data-k="text-angaben-feld"] [data-k="text-kategorien"]')).to_be_visible()
    await p.go_back()
    # Verlauf: das Fenster mit dem ganzen Verlauf (bis 1.0.0 ein Symbol an der Kachel); Esc gibt den Fokus an ⋯.
    await p.locator('[data-k="tx-mehr-t-glossar"]').click()
    await p.get_by_role("menuitem", name="Verlauf").click()
    await expect(p.get_by_role("dialog", name="Verlauf · Glossar Stadtklima, zweite Auflage")).to_be_visible()
    await expect(p.locator('[data-k="ei-verlauf-fenster-zu"]')).to_be_focused()
    await p.keyboard.press("Escape")
    await expect(p.get_by_role("dialog")).to_have_count(0)
    await expect(p.locator('[data-k="tx-mehr-t-glossar"]')).to_be_focused()
    # In den Papierkorb: ohne Rückfrage (wie die Dateien der Bibliothek); die Meldung bietet „Rückgängig“.
    await p.locator('[data-k="tx-mehr-t-glossar"]').click()
    await p.get_by_role("menuitem", name="In den Papierkorb").click()
    await expect(p.locator(".pb-toast")).to_contain_text("liegt im Papierkorb")
    await expect(p.get_by_role("dialog")).to_have_count(0)
    await expect(tabelle.locator("tbody tr")).to_have_count(7)
    await expect(p.locator(".pb-seitentitel")).to_have_text("Alle Texte (7)")
    # Der Fokus geht an die Zeile, die nachrückt, nicht ins Leere.
    await p.wait_for_function("() => { const a = document.activeElement; return !!(a && a.matches('[data-k^=\"tx-oeffnen-\"]')); }")
    await p.locator(".pb-toast").get_by_role("button", name="Rückgängig").click()
    await expect(tabelle.locator("tbody tr")).to_have_count(8)
    ohne_fehler("Menü ⋯")
    schritt("Alle Texte: Menü ⋯ vollständig in dieser Reihenfolge (Öffnen, Umbenennen, Angaben, Verlauf, Duplizieren, zuletzt In den Papierkorb; ab Etappe 2d das Titelbild nur in „Angaben“); jeder Eintrag tut, was er sagt; in den Papierkorb ohne Rückfrage, Fokus auf der nächsten Zeile, „Rückgängig“ holt den Text zurück")

    # ------------------------------------------------ Chip-Zeile: Art und Kategorie, die Auswahl in der Adresse
    ziel = adresse(basis, "schreibwerkstatt", "texte")
    await p.goto(ziel)
    await expect(tabelle.locator("tbody tr")).to_have_count(8)
    liste = await p.evaluate("() => Verbindung.befehl('texte_liste', {}).then(l => l.map(x => ({ ort: x.ort, kategorien: x.kategorien || [] })))")
    n_beitraege, n_seiten = sum(1 for x in liste if x["ort"] == "beitrag"), sum(1 for x in liste if x["ort"] == "seite")
    n_lehre, n_essay = sum(1 for x in liste if "k-lehre" in x["kategorien"]), sum(1 for x in liste if "k-essay" in x["kategorien"])
    assert n_beitraege >= 1 and n_seiten == 0 and n_lehre >= 1 and n_essay >= 1 and len(liste) == 8, liste
    await texte_ansicht(p, "beitraege")
    await expect(p).to_have_url(ziel + "?art=beitraege")
    await expect(tabelle.locator("tbody tr")).to_have_count(n_beitraege)
    await expect(p.locator(".pb-seitentitel")).to_have_text("Alle Texte (%d)" % n_beitraege)
    assert set(await tabelle.locator("tbody .tx-zelle-titel").evaluate_all("l => l.map(x => x.dataset.art)")) == {"beitraege"}
    # Neuladen behält die Auswahl: Sie steht in der Adresse.
    await p.reload()
    await expect(p.locator('[data-k="tx-art-beitraege"]')).to_have_attribute("aria-pressed", "true")
    await expect(tabelle.locator("tbody tr")).to_have_count(n_beitraege)
    await texte_ansicht(p, "texte")
    await expect(tabelle.locator("tbody tr")).to_have_count(8 - n_beitraege)
    await texte_ansicht(p, "alle")
    await expect(p).to_have_url(ziel)
    await expect(tabelle.locator("tbody tr")).to_have_count(8)
    # „Kategorie ▾“: ein Menü mit allen Kategorien und ihrer Zahl; mehrere wählbar, es bleibt dabei offen.
    kat = p.locator('[data-k="tx-kategorie"]')
    await expect(kat).to_have_attribute("aria-haspopup", "menu")
    await kat.click()
    menue = p.get_by_role("menu", name="Kategorien")
    namen = await p.evaluate("() => Verbindung.befehl('taxonomie_liste', {}).then(x => x.kategorien.map(k => k.name))")
    await expect(menue.get_by_role("menuitemcheckbox")).to_have_text([re.compile("^" + re.escape(x)) for x in namen])
    lehre = menue.get_by_role("menuitemcheckbox", name=re.compile("^Lehre"))
    await expect(lehre).to_have_attribute("aria-checked", "false")
    await expect(lehre.locator(".tx-kat-zahl")).to_have_text(str(n_lehre))
    await lehre.click()
    await expect(lehre).to_have_attribute("aria-checked", "true")
    await expect(lehre).to_be_focused()
    await expect(kat).to_have_text("Kategorie: Lehre")
    await expect(kat).to_have_attribute("data-an", "1")
    await expect(p).to_have_url(ziel + "?kategorie=k-lehre")
    await expect(tabelle.locator("tbody tr")).to_have_count(n_lehre)
    # Pfeil nach unten geht zum nächsten Eintrag, Leertaste schaltet: eine der gewählten Kategorien genügt.
    essay = menue.get_by_role("menuitemcheckbox", name=re.compile("^Essay"))
    await essay.focus()
    await p.keyboard.press("Space")
    await expect(essay).to_have_attribute("aria-checked", "true")
    await expect(kat).to_have_text("Kategorie · 2")
    await expect(tabelle.locator("tbody tr")).to_have_count(n_lehre + n_essay)
    await p.keyboard.press("ArrowDown")
    assert await p.evaluate("() => document.activeElement.getAttribute('role')") == "menuitemcheckbox"
    await bereit(p)
    await p.screenshot(path=fotopfad("sw-alle-texte-kategorie-1440.png"))
    # „Alle Kategorien“ setzt zurück, schließt und gibt den Fokus an den Chip.
    await menue.get_by_role("menuitem", name="Alle Kategorien").click()
    await expect(menue).to_have_count(0)
    await expect(kat).to_be_focused()
    await expect(kat).to_have_text("Kategorie")
    await expect(p).to_have_url(ziel)
    await expect(tabelle.locator("tbody tr")).to_have_count(8)
    # Art und Kategorie zusammen, nichts passt: Leerzustand mit „Filter zurücksetzen“; die Chips bleiben.
    await p.goto(ziel + "?art=seiten&kategorie=k-lehre")
    await expect(p.locator('[data-k="tx-leer-filter"]')).to_contain_text("Kein Text passt")
    await expect(p.locator('[data-k="tx-art-seiten"]')).to_have_attribute("aria-pressed", "true")
    await expect(p.locator(".pb-seitentitel")).to_have_text("Alle Texte (0)")
    await p.locator('[data-k="tx-leer-filter-weg"]').click()
    await expect(tabelle.locator("tbody tr")).to_have_count(8)
    await expect(p).to_have_url(ziel)
    # Eine Kategorie, die es nicht gibt, fällt aus der Auswahl und aus der Adresse.
    await p.goto(ziel + "?kategorie=k-gibt-es-nicht")
    await expect(tabelle.locator("tbody tr")).to_have_count(8)
    await expect(p).to_have_url(ziel)
    await expect(kat).to_have_text("Kategorie")
    ohne_fehler("Chip-Zeile")
    schritt("Alle Texte: Chips „Alle · Texte · Seiten · Beiträge“ grenzen die eine Liste ein, „Kategorie ▾“ als Menü mit Zahl und Mehrfachwahl (Tastatur, bleibt offen, „Alle Kategorien“ setzt zurück); die Auswahl steht in der Adresse und übersteht das Neuladen; Leerzustand mit „Filter zurücksetzen“; unbekannte Kategorie fällt weg")
    await k.close()

    # ------------------------------------------------ Handy 390 px
    k, p, ohne_fehler = await kontext(b, basis, breite=390, hoehe=844, weg="schreibwerkstatt/texte")
    await expect(p.locator('[data-k="tx-tabelle"] tbody tr')).to_have_count(8)
    await bereit(p)
    await ohne_waagrecht(p, 390, "Alle Texte 390 px")
    # Gestapelt fehlt der Spaltenkopf: „Sortieren“ steht im Kopf, die Wörter mit Einheit.
    await expect(p.locator('[data-k="tx-sortieren"]')).to_be_visible()
    # Die Chips stehen in einer Zeile (zum Wischen), nicht in mehreren.
    assert await p.locator('.tx-seite .pb-seitenkopf > .pb-reiter').evaluate("x => x.getBoundingClientRect().height") <= 48
    await expect(p.locator('[data-k="tx-zeile-t-glossar"] .tx-woerter')).to_be_visible()
    await ziele_44(p, ".tx-seite .pb-seiteninhalt", "Alle Texte 390 px")
    await p.screenshot(path=fotopfad("sw-alle-texte-390.png"), full_page=True)
    await p.locator('[data-k="tx-sortieren"]').click()
    menue = p.get_by_role("menu", name="Sortieren")
    await expect(menue.get_by_role("menuitemradio")).to_have_text([re.compile("^" + x) for x in ("Titel", "Kategorie", "Status", "Wörter", "Zuletzt bearbeitet")])
    await expect(menue.get_by_role("menuitemradio", name=re.compile("^Zuletzt bearbeitet"))).to_contain_text("absteigend")
    await expect(menue.get_by_role("menuitemradio", name=re.compile("^Zuletzt bearbeitet"))).to_have_attribute("aria-checked", "true")
    await p.get_by_role("menuitemradio", name=re.compile("^Titel")).click()
    # Die Liste wird nach der Wahl neu gezeichnet: erst auf die neue erste Zeile warten, dann die Reihe lesen.
    await expect(p.locator('[data-k="tx-tabelle"] tbody .tx-titel').first).to_contain_text("Förderantrag 2027")
    reihe = await titel_der_zeilen(p)
    assert reihe[0] == "Förderantrag 2027", reihe
    ohne_fehler("Alle Texte 390 px")
    schritt("Alle Texte auf dem Handy (390 px): ohne waagrechtes Scrollen, Chips in einer Zeile, „Sortieren“ statt Spaltenköpfen (Menü mit Richtung), Ziele 44 px")
    await k.close()


# ------------------------------------------------------------ Kategorien
async def kategorien_fenster(b, basis):
    """Kategorien verwalten: keine Seite mehr, sondern ein Fenster über Alle Texte („Kategorie ▾“ ›
    „Kategorien verwalten …“). Anlegen, Umbenennen in der Zeile, Zusammenführen mit Wahl des Ziels und
    Löschen, immer mit Rückfrage; Meldungen stehen im Fenster; die Liste dahinter zieht nach. Esc schließt
    immer nur das Oberste, der Fokus kehrt an seinen Platz zurück. Die Adressen …/kategorien und
    …/einordnung führen zu Alle Texte und öffnen es, ebenso die Suche. Leerzustand; 1440 und 390 px."""
    k, p, ohne_fehler = await kontext(b, basis, weg="schreibwerkstatt/texte")
    fenster = p.locator('[data-k="tax-fenster"]')
    kat = p.locator('[data-k="tax-kategorien"]')
    feld = p.locator('[data-k="tax-neu-kategorie"]')
    chip = p.locator('[data-k="tx-kategorie"]')
    texte = adresse(basis, "schreibwerkstatt", "texte")

    async def namen():
        return await kat.locator(".kat-zeile .kat-name").all_inner_texts()

    async def menue_eintrag(kid, name):
        await p.locator('[data-k="tax-mehr-%s"]' % kid).click()
        await p.get_by_role("menuitem", name=name, exact=True).click()

    # ------------------------------------------------ Öffnen über den Chip, Aufbau, Fokus
    await chip.click()
    await p.get_by_role("menu", name="Kategorien").get_by_role("menuitem", name="Kategorien verwalten …").click()
    await expect(fenster).to_be_visible()
    await expect(fenster).to_have_attribute("aria-modal", "true")
    await expect(p.get_by_role("dialog", name="Kategorien", exact=True)).to_have_count(1)
    await expect(p).to_have_url(texte)
    await expect(p.locator('[data-k="tx-tabelle"]')).to_be_visible()
    await expect(feld).to_be_focused()
    await expect(feld).to_have_attribute("placeholder", "Neue Kategorie …")
    await expect(p.locator('[data-k="tax-hinzu-kategorie"]')).to_have_text("Anlegen")
    await expect(p.locator('[data-k="tax-hinzu-kategorie"]')).to_be_disabled()
    await expect(kat.locator(".kat-zeile")).to_have_count(5)
    vor = await namen()
    assert vor == sorted(vor), vor
    lehre = kat.locator('.kat-zeile[data-begriff="k-lehre"]')
    await expect(lehre.locator(".kat-name")).to_have_text("Lehre")
    await expect(lehre.locator(".kat-anzahl")).to_have_text("2 Texte")
    await expect(p.locator('[data-k="tax-spalte-tag"], [data-k="tax-neu-tag"]')).to_have_count(0)
    await bereit(p)
    await kontrast(p, "Kategorien")
    await p.screenshot(path=fotopfad("sw-kategorien-1440.png"))
    # Das Menü ⋯ einer Zeile; Esc schließt erst das Menü, das Fenster bleibt.
    await p.locator('[data-k="tax-mehr-k-lehre"]').click()
    await expect(p.get_by_role("menu").get_by_role("menuitem")).to_have_text(["Umbenennen", "Zusammenführen …", "Löschen"])
    await p.keyboard.press("Escape")
    await expect(p.get_by_role("menu")).to_have_count(0)
    await expect(fenster).to_be_visible()
    await expect(p.locator('[data-k="tax-mehr-k-lehre"]')).to_be_focused()
    # Esc schließt das Fenster, der Fokus geht an den Chip zurück.
    await p.keyboard.press("Escape")
    await expect(fenster).to_have_count(0)
    await expect(chip).to_be_focused()
    ohne_fehler("Kategorien: Öffnen")
    schritt("Kategorien: Fenster über „Kategorie ▾ › Kategorien verwalten …“ (Feld mit „Anlegen“, je Zeile Name, Zahl und Menü ⋯), Esc schließt erst das Menü, dann das Fenster, Fokus zurück am Chip")

    # ------------------------------------------------ Alte Adressen und Suche
    for weg in ("einordnung", "kategorien"):
        await p.goto(adresse(basis, "schreibwerkstatt", weg))
        await expect(fenster).to_be_visible()
        await expect(p).to_have_url(texte)
        await expect(p.locator('[data-k="tx-tabelle"] tbody tr')).to_have_count(8)
        await krumen_sind(p, titel="Alle Texte")
        await expect(feld).to_be_focused()
    await p.locator('[data-k="tax-fenster-zu"]').click()
    await expect(fenster).to_have_count(0)
    # Neu geladen kommt es nicht wieder: Die Adresse ist die von Alle Texte.
    await p.reload()
    await expect(p.locator('[data-k="tx-tabelle"]')).to_be_visible()
    await expect(fenster).to_have_count(0)
    suche = await palette_oeffnen(p)
    await suche.fill("Kategorien")
    await p.locator('[data-suchgruppe="bereiche"] [data-suchziel="/admin/schreibwerkstatt/einordnung"]').click()
    await expect(fenster).to_be_visible()
    await expect(p).to_have_url(texte)
    # Ein Wechsel der Seite schließt es.
    await p.evaluate("() => P.navigiere('bibliothek')")
    await expect(p).to_have_url(adresse(basis, "bibliothek"))
    await expect(fenster).to_have_count(0)
    # Eine alte Adresse mit ?schlagwort= filtert nichts; ?kategorie= filtert weiter.
    await p.goto(texte + "?schlagwort=g-daten")
    await expect(p.locator('[data-k="tx-tabelle"] tbody tr').first).to_be_visible()
    await expect(chip).to_have_text("Kategorie")
    await p.goto(texte + "?kategorie=k-lehre")
    await expect(chip).to_have_text("Kategorie: Lehre")
    await expect(p.locator('[data-k="tx-tabelle"] tbody tr')).to_have_count(2)
    await expect(p.locator(".pb-seitentitel")).to_have_text("Alle Texte (2)")
    ohne_fehler("Kategorien: Adressen")
    schritt("Kategorien: …/einordnung und …/kategorien führen zu Alle Texte und öffnen das Fenster, ebenso die Suche; Neuladen öffnet es nicht wieder, ein Seitenwechsel schließt es; ?kategorie= filtert weiter")

    # ------------------------------------------------ Anlegen, doppelter Name
    await p.goto(adresse(basis, "schreibwerkstatt", "kategorien"))
    await expect(kat.locator(".kat-zeile")).to_have_count(5)
    await feld.fill("Quartier")
    await p.locator('[data-k="tax-hinzu-kategorie"]').click()
    await expect(kat.locator(".kat-zeile")).to_have_count(6)
    nach = await namen()
    assert "Quartier" in nach and nach == sorted(nach), nach
    await expect(feld).to_have_value("")
    await expect(feld).to_be_focused()
    await expect(p.locator("#tax-meldung")).to_have_text("„Quartier“ angelegt")
    await expect(p.locator(".pb-toast")).to_have_count(0)
    await feld.fill("Quartier")
    await feld.press("Enter")
    # Was der Kern ablehnt, steht als Fehler am Feld, die Eingabe bleibt.
    await expect(p.locator("#tax-meldung[role=alert]")).to_be_visible()
    await expect(feld).to_have_value("Quartier")
    await expect(feld).to_have_attribute("aria-describedby", "tax-meldung")
    await expect(kat.locator(".kat-zeile")).to_have_count(6)
    await feld.fill("")
    ohne_fehler("Kategorien: Anlegen")
    schritt("Kategorien: Anlegen reiht alphabetisch ein und leert das Feld, ein doppelter Name steht als Fehler im Fenster")

    # ------------------------------------------------ Umbenennen in der Zeile
    await menue_eintrag("k-antrag", "Umbenennen")
    um = p.locator('[data-k="tax-umbenennen"]')
    await expect(um).to_be_focused()
    await um.fill("Verworfen")
    await um.press("Escape")
    await expect(um).to_have_count(0)
    await expect(fenster).to_be_visible()
    antrag = kat.locator('.kat-zeile[data-begriff="k-antrag"] .kat-name')
    alt = await antrag.inner_text()
    assert alt != "Verworfen", alt
    await expect(p.locator('[data-k="tax-mehr-k-antrag"]')).to_be_focused()
    await menue_eintrag("k-antrag", "Umbenennen")
    await um.fill("Anträge")
    await um.press("Enter")
    await expect(antrag).to_have_text("Anträge")
    await expect(p.locator("#tax-meldung")).to_have_text("Umbenannt in „Anträge“")
    await warte_auf(p, "z.kategorien.find(k => k.id === 'k-antrag').name === 'Anträge'")
    ohne_fehler("Kategorien: Umbenennen")
    schritt("Kategorien: Umbenennen in der Zeile, Esc verwirft nur die Eingabe, Enter übernimmt")

    # ------------------------------------------------ Zusammenführen
    await menue_eintrag("k-essay", "Zusammenführen …")
    dialog = p.get_by_role("dialog", name="„Essay“ zusammenführen")
    await expect(dialog).to_contain_text("Alle Texte mit „Essay“ bekommen die gewählte Kategorie; „Essay“ wird danach gelöscht.")
    ja = dialog.locator('[data-k="tax-zusammen-ja"]')
    await expect(ja).to_be_disabled()
    await expect(dialog.locator('[data-k^="tax-ziel-"]')).to_have_count(5)
    # Esc schließt nur diesen Dialog, das Fenster darunter bleibt.
    await p.keyboard.press("Escape")
    await expect(dialog).to_have_count(0)
    await expect(fenster).to_be_visible()
    await menue_eintrag("k-essay", "Zusammenführen …")
    await dialog.locator('[data-k="tax-ziel-k-fach"]').check()
    await bereit(p)
    await p.screenshot(path=fotopfad("sw-kategorien-zusammenfuehren-1440.png"))
    vorher = {x["id"]: x["revision"] for x in (await zustand(p))["texte"] if "k-essay" in (x.get("kategorien") or [])}
    assert vorher, "Beispieltext mit Essay"
    await ja.click()
    await expect(dialog).to_have_count(0)
    await expect(p.locator("#tax-meldung")).to_contain_text("„Essay“ ist in „Fachtext“ aufgegangen")
    await expect(kat.locator('.kat-zeile[data-begriff="k-essay"]')).to_have_count(0)
    await expect(kat.locator('.kat-zeile[data-begriff="k-fach"] .kat-anzahl')).to_have_text("2 Texte")
    await expect(p.locator('[data-k="tax-mehr-k-fach"]')).to_be_focused()
    z = await zustand(p)
    for x in z["texte"]:
        if x["id"] in vorher:
            assert "k-fach" in x["kategorien"] and "k-essay" not in x["kategorien"] and x["revision"] == vorher[x["id"]] + 1, x["kategorien"]
            # Die Liste hinter dem Fenster nennt die neue Kategorie.
            await expect(p.locator('[data-k="tx-tabelle"] tr', has=p.locator('[data-k="tx-mehr-%s"]' % x["id"]))).to_contain_text("Fachtext")
    assert not any(x["id"] == "k-essay" for x in z["kategorien"])
    ohne_fehler("Kategorien: Zusammenführen")
    schritt("Kategorien: Zusammenführen wählt das Ziel (Knopf erst dann aktiv), die Texte tragen danach das Ziel mit neuer Revision, die Kategorie ist weg, Fokus am Ziel, die Liste dahinter zieht nach")

    # ------------------------------------------------ Löschen, immer mit Rückfrage
    await menue_eintrag("k-antrag", "Löschen")
    frage = p.get_by_role("dialog", name="„Anträge“ löschen?")
    await expect(frage).to_contain_text("Die Kategorie wird bei 1 Text entfernt.")
    await p.keyboard.press("Escape")
    await expect(frage).to_have_count(0)
    await expect(fenster).to_be_visible()
    await expect(kat.locator('.kat-zeile[data-begriff="k-antrag"]')).to_have_count(1)
    await expect(p.locator('[data-k="tax-mehr-k-antrag"]')).to_be_focused()
    await menue_eintrag("k-antrag", "Löschen")
    await p.locator('[data-k="tax-loeschen-ja"]').click()
    await expect(kat.locator('.kat-zeile[data-begriff="k-antrag"]')).to_have_count(0)
    await expect(p.locator("#tax-meldung")).to_have_text("Kategorie „Anträge“ gelöscht")
    await warte_auf(p, "!z.kategorien.some(k => k.id === 'k-antrag') && !z.texte.some(x => (x.kategorien || []).includes('k-antrag'))")
    # Auch eine Kategorie ohne Texte fragt nach und sagt, dass nichts verloren geht.
    quartier = await kat.locator(".kat-zeile", has_text="Quartier").get_attribute("data-begriff")
    await menue_eintrag(quartier, "Löschen")
    await expect(p.get_by_role("dialog", name="„Quartier“ löschen?")).to_contain_text("Kein Text trägt diese Kategorie.")
    await p.locator('[data-k="tax-loeschen-ja"]').click()
    await expect(kat.locator(".kat-zeile")).to_have_count(3)
    # Schließen über das Kreuz; Chip und Liste kennen den neuen Stand.
    await p.locator('[data-k="tax-fenster-zu"]').click()
    await chip.click()
    await expect(p.locator('[data-k^="tx-kategorie-k-"]')).to_have_count(3)
    await p.keyboard.press("Escape")
    ohne_fehler("Kategorien: Löschen")
    schritt("Kategorien: Löschen immer mit Rückfrage (Esc bricht ab), auch ohne Texte; der Chip „Kategorie“ zeigt danach den neuen Stand")
    await k.close()

    # ------------------------------------------------ Schmal, Leerzustand
    k, p, ohne_fehler = await kontext(b, basis, breite=390, hoehe=844, weg="schreibwerkstatt/kategorien")
    fenster = p.locator('[data-k="tax-fenster"]')
    kat = p.locator('[data-k="tax-kategorien"]')
    await expect(kat.locator(".kat-zeile")).to_have_count(5)
    await bereit(p)
    await ohne_waagrecht(p, 390, "Kategorien 390 px")
    await ziele_44(p, '[data-k="tax-fenster"]', "Kategorien 390 px")
    await p.screenshot(path=fotopfad("sw-kategorien-390.png"))
    await p.evaluate("() => window.__PUBLISHER_ATTRAPPE__.testAendern(z => { z.kategorien = []; z.texte.forEach(t => { t.kategorien = []; }); })")
    await p.set_viewport_size({"width": 1440, "height": 900})
    await p.goto(adresse(basis, "schreibwerkstatt", "texte"))
    # Ohne Kategorien führt der Chip trotzdem zum Fenster.
    await p.locator('[data-k="tx-kategorie"]').click()
    await p.locator('[data-k="tx-kategorie-verwalten"]').click()
    leer = p.locator('[data-k="tax-leer-kategorie"]')
    await expect(leer).to_contain_text("Noch keine Kategorien")
    await expect(leer).to_contain_text("Lege oben die erste an.")
    # Das Feld für die erste steht direkt darüber und hat den Fokus: kein zweiter Knopf dafür.
    await expect(p.locator('[data-k="tax-neu-kategorie"]')).to_be_focused()
    await expect(leer.locator("button, a")).to_have_count(0)
    await bereit(p)
    await p.screenshot(path=fotopfad("sw-kategorien-leer-1440.png"))
    await p.keyboard.type("Quartier")
    await p.keyboard.press("Enter")
    await expect(kat.locator(".kat-zeile")).to_have_count(1)
    await expect(kat.locator(".kat-anzahl")).to_have_text("0 Texte")
    await expect(leer).to_have_count(0)
    ohne_fehler("Kategorien schmal und leer")
    schritt("Kategorien: 390 px ohne waagrechtes Scrollen, Ziele 44 px; Leerzustand; Anlegen mit der Eingabetaste")
    await k.close()


# ------------------------------------------------------------ Papierkorb
async def papierkorb_0250(b, basis):
    """Papierkorb nach E11 und § 6 (ab Etappe 6 einer für Texte und Dateien): gelöschte Texte und die
    gelöschte Datei der Bibliothek (neueste zuerst) mit der festen Frist von 30 Tagen; Leeren mit
    Rückfrage; Bildschirmfotos 1440 und 390 px."""
    k, p, ohne_fehler = await kontext(b, basis)
    for tid in ("t-hofgruen", "t-entwurf-jo"):
        await p.evaluate("id => Verbindung.befehl('text_loeschen', { id: id })", tid)
    await p.goto(adresse(basis, "schreibwerkstatt", "papierkorb"))
    tabelle = p.locator('[data-k="pk-tabelle"]')
    await expect(tabelle.locator("tbody tr")).to_have_count(3)
    await expect(p.locator(".pb-seitentitel")).to_have_text("Papierkorb (3)")
    reihe = await tabelle.locator("tbody tr").evaluate_all("l => l.map(x => x.getAttribute('data-k'))")
    assert reihe == ["pk-zeile-t-entwurf-jo", "pk-zeile-t-hofgruen", "pk-zeile-m-alt"], reihe
    await expect(p.locator('[data-k="pk-rest-t-entwurf-jo"]')).to_contain_text("in 30 Tagen")
    await expect(p.locator('[data-k="pk-rest-m-alt"]')).to_contain_text("in 29 Tagen")
    # Ab 1.0.0 eine Frist für alles (bis 0.29 „Was du löschst, bleibt …“ neben den Fristen anderer Konten).
    await expect(p.locator('[data-k="pk-intro"]')).to_contain_text("Gelöschte Texte und Dateien bleiben hier 30 Tage; dann löscht Publisher sie automatisch endgültig.")
    await bereit(p)
    await kontrast(p, "Papierkorb")
    await p.screenshot(path=fotopfad("sw-papierkorb-1440.png"))
    ohne_fehler("Papierkorb: Liste")
    schritt("Papierkorb: gelöschte Texte und eine Datei, neueste zuerst, mit Restzeit (in 30 und 29 Tagen)")

    # ------------------------------------------------ Leeren mit Rückfrage
    await p.locator('[data-k="pk-leeren"]').click()
    frage = p.get_by_role("dialog", name="Papierkorb leeren?")
    await expect(frage).to_contain_text("Die 3 Einträge im Papierkorb werden")
    await p.locator('[data-k="pk-leeren-frage-ja"]').click()
    await expect(p.locator(".pb-toast")).to_contain_text("3 Einträge endgültig gelöscht.")
    await expect(p.locator('[data-k="pk-leer"]')).to_contain_text("Der Papierkorb ist leer")
    ohne_fehler("Leeren")
    schritt("Papierkorb: Leeren löscht alle Texte und Dateien im Papierkorb mit Rückfrage")
    await k.close()

    # ------------------------------------------------ Handy 390 px
    k, p, ohne_fehler = await kontext(b, basis, breite=390, hoehe=844)
    await p.evaluate("() => Verbindung.befehl('text_loeschen', { id: 't-hofgruen' })")
    await p.goto(adresse(basis, "schreibwerkstatt", "papierkorb"))
    await expect(p.locator('[data-k="pk-tabelle"] tbody tr')).to_have_count(2)
    await bereit(p)
    await ohne_waagrecht(p, 390, "Papierkorb 390 px")
    await ziele_44(p, ".pk-seite .pb-seiteninhalt", "Papierkorb 390 px")
    await p.screenshot(path=fotopfad("sw-papierkorb-390.png"), full_page=True)
    ohne_fehler("Papierkorb 390 px")
    schritt("Papierkorb auf dem Handy (390 px) ohne waagrechtes Scrollen, Ziele 44 px")
    await k.close()


TEILE = [alle_texte_0250, kategorien_fenster, papierkorb_0250]
