"""Bibliothek gegen den echten Prüfserver (Abnahme von Phase 1, docs/UMBAU.md 12.1), im Kernablauf
(kern.py, Teil 7; allein mit `--nur bibliothek`).

Hochladen über die Oberfläche (Dateiwahl hinter „Hochladen“), drei Dateien auf einmal:
- ein Bild, dessen Name auf `.txt` endet: Der Kern erkennt es am Inhalt als PNG, die Zeile zeigt
  das Vorschaubild, `/api/medien/<id>/vorschau` liefert dasselbe PNG ohne Metadaten (Publisher
  erzeugt keine Bilder; verkleinert zeigt es nur CSS);
- HTML mit Skript, dessen Name auf `.png` endet: einfacher Text, kein Bild, keine Vorschau (404),
  das Original nur als `text/plain` mit `sandbox` in der CSP;
- eine Textdatei mit einem Wort, das nur in ihr steht.
Dieselben Bytes noch einmal hochgeladen ergeben keinen zweiten Eintrag. Die globale Suche (Strg + K)
findet die Textdatei über ihren Namen, nicht über ihren Inhalt (ab Etappe 7 ohne Volltextsuche), und
öffnet ihre Angaben zum Herunterladen. Papierkorb mit „Rückgängig“, Wiederherstellen aus dem
Papierkorb und endgültig Löschen nach Rückfrage; mit
`--ordner` ist danach auch die Datei in der Ablage der Website fort, das Bild bleibt.
"""
import hashlib
import os
import struct
import tempfile
import zlib
from playwright.async_api import expect


def png(breite, hoehe, text=None):
    """Ein gültiges PNG (RGB, ohne Bibliothek), wahlweise mit einem Text-Chunk (Metadaten)."""
    def stueck(art, daten):
        return struct.pack(">I", len(daten)) + art + daten + struct.pack(">I", zlib.crc32(art + daten) & 0xFFFFFFFF)
    zeilen = b"".join(b"\x00" + bytes(v for x in range(breite) for v in ((x * 9) % 256, (y * 13) % 256, 140)) for y in range(hoehe))
    return (b"\x89PNG\r\n\x1a\n" + stueck(b"IHDR", struct.pack(">IIBBBBB", breite, hoehe, 8, 2, 0, 0, 0))
            + (stueck(b"tEXt", text) if text else b"")
            + stueck(b"IDAT", zlib.compress(zeilen)) + stueck(b"IEND", b""))


# Mit Metadaten (Autor im Text-Chunk); die Vorschau ist dasselbe PNG ohne sie.
BILD = ("Fassade Hofgarten.txt", png(48, 32, b"Author\x00Alex Beispiel"))
BILD_OHNE_METADATEN = png(48, 32)
PLAKAT = ("Plakat.png", b"<!doctype html><script>alert(1)</script><p>Plakat zum Sommerfest</p>\n")
NOTIZ = ("Notiz Hofgarten.txt", "Notizen aus dem Hofgarten\n\nDie Zitronenmelisse wächst am Brunnen, gleich neben der Bank.\n\n"
         "Im Herbst schneiden wir die Hecke.\n".encode())


async def liste(b, papierkorb=False):
    r = await b.befehl("bibliothek_liste", {"papierkorb": True} if papierkorb else {})
    assert "ok" in r, r
    return {d["name"]: d for d in r["ok"]}


async def pruefen(b, basis, k):
    """`b`: Alex' Browser (kern.Browser), `k`: Hilfen aus kern.py (holen, schritt, ORDNER)."""
    p = b.p
    await p.set_viewport_size({"width": 1440, "height": 900})
    toast = p.locator(".pb-toast")
    tmp = tempfile.mkdtemp()
    pfade = []
    for name, inhalt in (BILD, PLAKAT, NOTIZ):
        pfade.append(os.path.join(tmp, name))
        with open(pfade[-1], "wb") as f:
            f.write(inhalt)
    vorher = await liste(b)
    assert not {BILD[0], PLAKAT[0], NOTIZ[0]} & set(vorher), sorted(vorher)

    # ------------------------------------------------ Hochladen über die Oberfläche
    await p.goto(basis + "/admin/")
    await p.locator('nav.pb-nav [data-k="nav-bibliothek"]').click()
    await expect(p).to_have_url(basis + "/admin/bibliothek")
    async with p.expect_file_chooser() as wahl:
        await p.locator('[data-k="bib-hinzu"]').click()
    await (await wahl.value).set_files(pfade)
    await expect(toast.filter(has_text="3 Dateien hochgeladen.")).to_be_visible()
    for name, _ in (BILD, PLAKAT, NOTIZ):
        await expect(p.locator(".bib-zeile", has_text=name)).to_have_count(1)
    jetzt = await liste(b)
    assert len(jetzt) == len(vorher) + 3, sorted(jetzt)

    # Am Inhalt erkannt, nicht an der Endung.
    bild, plakat, notiz = jetzt[BILD[0]], jetzt[PLAKAT[0]], jetzt[NOTIZ[0]]
    assert (bild["typ"], bild["art"]) == ("image/png", "bild"), bild
    assert plakat["typ"] == "text/plain" and plakat["art"] != "bild", plakat
    assert notiz["typ"] == "text/plain" and "status" not in notiz, notiz
    # Das Vorschaubild der Zeile kommt aus dem Kern und ist geladen; das Plakat hat keins.
    mini = p.locator(".bib-zeile", has_text=BILD[0]).locator("img")
    await expect(mini).to_have_attribute("src", "/api/medien/%s/vorschau" % bild["id"])
    await p.wait_for_function("i => i.complete && i.naturalWidth > 0", arg=await mini.element_handle())
    await expect(p.locator(".bib-zeile", has_text=PLAKAT[0]).locator("img")).to_have_count(0)
    st, kopf, vorschau = k.holen(basis + "/api/medien/%s/vorschau" % bild["id"])
    assert st == 200 and kopf["content-type"] == "image/png" and vorschau == BILD_OHNE_METADATEN, (st, kopf.get("content-type"))
    st, kopf, _ = k.holen(basis + "/api/medien/%s/vorschau" % plakat["id"])
    assert st == 404, ("keine Vorschau für Text", st)
    st, kopf, roh = k.holen(basis + "/api/medien/%s" % plakat["id"])
    assert st == 200 and kopf["content-type"].startswith("text/plain") and "sandbox" in kopf["content-security-policy"], (st, kopf)
    assert roh == PLAKAT[1]
    await b.foto("bibliothek-hochgeladen")
    b.ohne_fehler("Bibliothek: Hochladen")

    # Dieselben Bytes noch einmal: kein zweiter Eintrag.
    async with p.expect_file_chooser() as wahl:
        await p.locator('[data-k="bib-hinzu"]').click()
    await (await wahl.value).set_files(pfade[2])
    await expect(toast.filter(has_text="1 Datei hochgeladen.")).to_be_visible()
    assert len(await liste(b)) == len(jetzt), "gleiche Bytes ergeben einen zweiten Eintrag"
    await expect(p.locator(".bib-zeile", has_text=NOTIZ[0])).to_have_count(1)
    b.ohne_fehler("Bibliothek: gleiche Bytes")
    k.schritt("Bibliothek: drei Dateien über die Oberfläche hochgeladen, am Inhalt erkannt (PNG namens .txt ist ein Bild mit Vorschau aus dem Kern, HTML namens .png ist Text ohne Vorschau und nur mit sandbox), gleiche Bytes ohne zweiten Eintrag")

    # ------------------------------------------------ Suche nach dem Namen
    await p.keyboard.press("Control+k")
    feld = p.locator('[data-k="palette"]')
    await expect(feld).to_be_focused()
    treffer = p.locator('[data-suchgruppe="dateien"] [role="option"]')
    await feld.fill("Zitronenmelisse")
    # Ohne Treffer in den Dateien fehlt ihre Gruppe (ab 1.0.0 zeigt die Suche nur Gruppen mit Treffern
    # und sagt „Nichts gefunden“ einmal, wenn es gar keinen gibt).
    await expect(p.locator('[data-suchgruppe="dateien"]')).to_have_count(0)
    await expect(treffer).to_have_count(0)
    await feld.fill("Notiz Hof")
    await expect(treffer).to_have_count(1)
    await expect(treffer).to_contain_text(NOTIZ[0])
    await treffer.click()
    ansicht = p.locator('[data-k="bib-datei"]')
    await expect(ansicht.locator('[data-k="bib-name"]')).to_have_value(NOTIZ[0])
    await expect(ansicht.locator('[data-k="bib-vorschau"]')).to_have_count(0)
    await expect(ansicht).not_to_contain_text("Zitronenmelisse")
    await expect(p.get_by_role("link", name="Herunterladen")).to_have_attribute("href", "/api/medien/%s" % notiz["id"])
    await b.foto("bibliothek-datei")
    await p.keyboard.press("Escape")
    await expect(ansicht).to_have_count(0)
    b.ohne_fehler("Bibliothek: Suche")
    k.schritt("Bibliothek: die globale Suche findet die Textdatei über ihren Namen, nicht über ihren Inhalt, und öffnet ihre Angaben zum Herunterladen")

    # ------------------------------------------------ Papierkorb, Rückgängig, Wiederherstellen, endgültig
    await p.locator('nav.pb-nav [data-k="nav-bibliothek"]').click()
    await expect(p).to_have_url(basis + "/admin/bibliothek")
    zeile = p.locator(".bib-zeile", has_text=NOTIZ[0])

    async def in_den_papierkorb():
        # Ab 1.0.0 über das Menü „⋯“ der Zeile (bis dahin ein Knopf, der beim Überfahren erschien).
        await zeile.get_by_role("button", name="Weitere Aktionen: " + NOTIZ[0]).click()
        await p.get_by_role("menuitem", name="In den Papierkorb").click()
        await expect(toast.filter(has_text="„%s“ in den Papierkorb verschoben." % NOTIZ[0])).to_be_visible()
        await expect(zeile).to_have_count(0)

    await in_den_papierkorb()
    assert NOTIZ[0] in await liste(b, papierkorb=True)
    await toast.filter(has_text="in den Papierkorb verschoben").get_by_role("button", name="Rückgängig").click()
    await expect(zeile).to_have_count(1)
    assert NOTIZ[0] not in await liste(b, papierkorb=True)

    # Ab Etappe 6 ein Papierkorb für Texte und Dateien; der frühere Weg der Bibliothek führt dorthin.
    await in_den_papierkorb()
    await p.goto(basis + "/admin/bibliothek/papierkorb")
    await expect(p).to_have_url(basis + "/admin/schreibwerkstatt/papierkorb")
    korb = p.locator(".pk-zeile", has_text=NOTIZ[0])
    await expect(korb.locator(".pk-zelle-titel")).to_have_attribute("data-art", "datei")
    await p.get_by_role("button", name="Wiederherstellen: " + NOTIZ[0]).click()
    await expect(toast.filter(has_text="„%s“ wiederhergestellt." % NOTIZ[0])).to_be_visible()
    await expect(korb).to_have_count(0)
    assert NOTIZ[0] in await liste(b)

    await p.locator('nav.pb-nav [data-k="nav-bibliothek"]').click()
    await expect(zeile).to_have_count(1)
    await in_den_papierkorb()
    await p.goto(basis + "/admin/schreibwerkstatt/papierkorb")
    await korb.locator('[data-k^="pk-mehr-"]').click()
    await p.locator('[data-k^="pk-endgueltig-"]').click()
    await expect(p.get_by_text("„%s“ endgültig löschen?" % NOTIZ[0])).to_be_visible()
    await b.foto("bibliothek-endgueltig")
    await p.locator('[data-k="pk-loeschen-ja"]').click()
    await expect(toast.filter(has_text="„%s“ endgültig gelöscht." % NOTIZ[0])).to_be_visible()
    await expect(korb).to_have_count(0)
    assert NOTIZ[0] not in await liste(b) and NOTIZ[0] not in await liste(b, papierkorb=True)
    ordner = getattr(k, "ORDNER", None)
    if ordner:
        ablage = os.path.join(ordner, "websites", "alex-beispiel", "dateien")
        assert not os.path.exists(os.path.join(ablage, hashlib.sha256(NOTIZ[1]).hexdigest())), "gelöschte Datei liegt noch in der Ablage"
        assert os.path.isfile(os.path.join(ablage, hashlib.sha256(BILD[1]).hexdigest())), "Bild fehlt in der Ablage"
    b.ohne_fehler("Bibliothek: Papierkorb")
    k.schritt("Bibliothek: Papierkorb mit „Rückgängig“, Wiederherstellen aus dem einen Papierkorb (früherer Weg führt hin), endgültig Löschen nach Rückfrage" + (" (danach auch aus der Ablage der Website fort)" if ordner else ""))
