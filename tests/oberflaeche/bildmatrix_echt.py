"""Bildmatrix (Etappe 3 von docs/VEREINFACHUNG.md, E30): jeder Baustein in jedem Theme bei 390, 768
und 1440 px, gegen den echten Kern im Kernablauf (kern.py, Teil „bildmatrix“; allein mit
`--nur bildmatrix`).

Eine Seite „Bausteine“ (/bausteine/) trägt jede Blockart einmal, ein Beitrag dieselben Bausteine
(was nur Seiten zeigen, fehlt dort). Je Theme: veröffentlichen, dann als Besucher in der Herkunft
der Vorschau die Seite und den Beitrag öffnen; ein Theme mit dunklem Schema (Sentimental) auch
dunkel, als eigene Spalte `<theme>-dunkel`. Fotos unter `<fotos>/bildmatrix/<breite>/` (alte werden
zuerst entfernt): je Baustein `<baustein>-<theme>.png`, dazu `seite-<theme>.png` und
`beitrag-<theme>.png` (ganze Seite). `bildmatrix/index.html` stellt sie als Tabelle Baustein ×
Theme je Breite nebeneinander: die Abnahme des Gestaltungsdurchgangs (Etappe 3).

Ab 1.0.0 trägt die Seite die Gliederung über dem Text, der Beitrag links neben dem Text (docs/TEXTE.md,
`text_gliederung_setzen`): Zeile „gliederung“ und die ganzen Seiten zeigen sie in jedem Theme. Dazu
kommen eine kurze Seite mit der Gliederung links (`seite_links`, /gliederung-links/) und ein kurzer
Beitrag mit ihr oben (`beitrag_oben`), damit jede Wahl in jedem Theme zu sehen ist.

Geprüft wird je Theme und Breite: kein waagrechtes Scrollen, keine Anfrage an fremde Quellen, keine
Fehler, jeder Baustein steht mit seinem Text im Inhalt, die Gliederung steht an ihrem Platz (ab
1000 px links neben dem Text, der dann mindestens 480 px breit bleibt, schmaler darüber) und führt zu
den Überschriften. Fehlt etwas, schlägt der Test erst nach
allen Fotos fehl, damit die Matrix vollständig ist. Zuletzt gelten Theme und Inhalte wie vorher.
"""
import base64
import html
import os
import shutil
import struct
import zlib
from playwright.async_api import expect
from fotos import foto, vom_foto

BREITEN = ((390, 844), (768, 1024), (1440, 900))

# (Zeile der Matrix, Selektor des Bausteins auf der Seite, Merkmal im Text, auch im Beitrag)
ZEILEN = [
    ("aufmacher", "section.block-aufmacher", "Bausteine im Überblick", False),
    ("gliederung", "nav.gliederung", None, True),
    ("text", "section.block-text", "Ein gewöhnlicher Absatz", True),
    ("liste", "main ul:not(.checkliste):not(.galerie-raster)", "Zweiter Punkt der Liste", True),
    ("tabelle", ".tabelle-rahmen", "Geruch", True),
    ("schritte", "ol.schritte", "Abrichten", True),
    ("checkliste", "ul.checkliste", "Klingen schärfen", True),
    ("zeitleiste_schritte", "ol.schritte-eintraege", "Leimen und pressen", True),
    ("abschnitt", ".abschnitt:not(.abschnitt-kraeftig)", "Auf sanftem Grund", True),
    ("abschnitt_kraeftig", ".abschnitt.abschnitt-kraeftig", "Auf kräftigem Grund", True),
    ("infokasten", ".infokasten", "Alle Maße in Millimetern", True),
    ("zitat", "figure.zitat", "Wer langsam hobelt", True),
    ("spalten", ".zwei-spalten.oben:not(.spalten-3)", "Rechts steht, was daraus wurde", True),
    ("spalten_3", ".zwei-spalten.spalten-3", "In der Mitte der Weg", True),
    ("bild_text", ".bild-und-text:not(.bild-rechts)", "Hobelbank im Morgenlicht", True),
    ("bild_text_rechts", ".bild-und-text.bild-rechts", "Späne auf dem Boden", True),
    ("abbildung", "figure.abbildung", "Eine Abbildung über die Breite", True),
    ("galerie", ".galerie.galerie-spalten-3", "Eiche, frisch gesägt", True),
    ("galerie_streifen", ".galerie.galerie-streifen", "Kante im Streifen", True),
    ("galerie_folge", ".bildfolge", "Das wird ein Tisch", True),
    ("einbettung", "figure.einbettung", "Rundgang durch die Werkstatt", True),
    ("karten", ".karten", "Zäh und elastisch", True),
    ("kennzahlen", ".textsammlung-kennzahlen", "Wochen", True),
    ("fragen", ".textsammlung-fragen", "Wie lange trocknen?", True),
    ("zeitleiste", ".textsammlung-zeitleiste", "Geölt und aufgestellt", True),
    ("stimmen", "section.block-stimmen", "Endlich ein Tisch, der bleibt", True),
    ("personen", "section.block-personen", "Kim Beispiel", True),
    ("angebote", "section.block-angebote", "Werkstattkurs", True),
    ("gestaltung_dunkel", "section.g-hg-dunkel", "Zufriedene Kunden", False),
    ("trennlinie", "hr.umbruch", None, True),
    ("aufruf", "section.block-aufruf", "Lust auf mehr?", False),
    ("gestaltung_akzent", "section.g-hg-akzent", "Termin vereinbaren", False),
    ("textliste", "section.block-textliste", "Bausteine im Beitrag", False),
]


def png(breite, hoehe, farbe):
    """Ein PNG (RGB, ohne Bibliothek): ein weicher Verlauf in Tönen von `farbe`."""
    def stueck(art, daten):
        return struct.pack(">I", len(daten)) + art + daten + struct.pack(">I", zlib.crc32(art + daten) & 0xFFFFFFFF)
    r, g, b = farbe
    zeilen = bytearray()
    for y in range(hoehe):
        zeilen.append(0)
        for x in range(breite):
            s = 0.45 + 0.55 * (0.65 * x / breite + 0.35 * (1 - y / hoehe))
            zeilen += bytes((min(255, int(r * s)), min(255, int(g * s)), min(255, int(b * s))))
    return (b"\x89PNG\r\n\x1a\n" + stueck(b"IHDR", struct.pack(">IIBBBBB", breite, hoehe, 8, 2, 0, 0, 0))
            + stueck(b"IDAT", zlib.compress(bytes(zeilen))) + stueck(b"IEND", b""))


async def hochladen(b, name, daten):
    """Ein Bild über `POST /api/medien` aus der Oberfläche (wie „Hinzufügen“ in der Bibliothek)."""
    r = await b.p.evaluate("""async ([name, b64]) => {
      const roh = Uint8Array.from(atob(b64), c => c.charCodeAt(0));
      const fd = new FormData(); fd.append("datei", new Blob([roh], { type: "image/png" }), name);
      const a = await fetch("/api/medien", { method: "POST", headers: { "X-Publisher-Api": "1" }, body: fd });
      return { status: a.status, json: await a.json().catch(() => null) };
    }""", [name, base64.b64encode(daten).decode()])
    assert r["status"] in (200, 201) and r["json"], (name, r)
    return r["json"][0]["id"]


def bausteine(m):
    """Jede Blockart einmal, mit Merkmalen aus ZEILEN."""
    return [
        {"art": "aufmacher", "text": "Ein großer Einstieg mit Bild und Knopf.",
         "daten": {"titel": "Bausteine im Überblick", "cta": "Zu den Beiträgen", "link": "/blog", "medien": m["quer"], "alt": "Weites Feld"}},
        {"art": "ueberschrift", "text": "Text und Listen", "daten": {"ebene": 2}},
        {"art": "absatz", "text": "Ein gewöhnlicher Absatz mit etwas Text, lang genug, dass er auf schmalen Bildschirmen umbricht und man Zeilenhöhe und Satzbreite sieht."},
        {"art": "liste", "text": "Erster Punkt der Liste"},
        {"art": "liste", "text": "Zweiter Punkt der Liste"},
        {"art": "liste", "text": "Anzeichnen", "daten": {"nummeriert": True}},
        {"art": "liste", "text": "Sägen", "daten": {"nummeriert": True}},
        {"art": "ueberschrift", "text": "Eine Zwischenüberschrift dritter Ebene", "daten": {"ebene": 3}},
        {"art": "tabelle", "text": "Holz\tHärte\tGeruch\nEiche\thart\therb\nLinde\tweich\tmild"},
        {"art": "schritte", "text": "Brett aussuchen\nAbrichten\nDickenhobeln"},
        {"art": "zeitleiste", "daten": {"form": "schritte", "eintraege": [
            {"titel": "Zuschnitt", "text": "Bretter auf Länge sägen."}, {"titel": "Leimen und pressen", "text": "Über Nacht trocknen lassen."}]}},
        {"art": "abschnitt", "text": "Auf sanftem Grund steht ein ruhiger Absatz.", "daten": {"titel": "Werkstatt"}},
        {"art": "abschnitt", "text": "Auf kräftigem Grund steht, was auffallen soll.", "daten": {"titel": "Offene Tür", "hintergrund": "kraeftig"}},
        {"art": "checkliste", "text": "Leim kaufen\nKlingen schärfen\nBoden fegen", "daten": {"erledigt": [True, False, True]}},
        {"art": "infokasten", "text": "Ein Hinweis: Alle Maße in Millimetern."},
        {"art": "zitat", "text": "Wer langsam hobelt, sieht mehr.", "daten": {"von": "Eine alte Tischlerin"}},
        {"art": "spalten", "text": "Links steht der Plan.", "daten": {"rechts": "Rechts steht, was daraus wurde."}},
        {"art": "spalten", "text": "Links der Anfang.", "daten": {"spalten": 3, "mitte": "In der Mitte der Weg.", "rechts": "Rechts das Ziel."}},
        {"art": "bild_text", "text": "Bild links, Text rechts: die Hobelbank im Morgenlicht.", "daten": {"medien": m["quadrat"], "alt": "Hobelbank"}},
        {"art": "bild_text", "text": "Text links, Bild rechts: Späne auf dem Boden.", "daten": {"medien": m["hoch"], "alt": "Späne", "bildseite": "rechts"}},
        {"art": "abbildung", "text": "Eine Abbildung über die Breite, mit Bildunterschrift.", "daten": {"medien": m["quer"], "alt": "Werkstatt von außen"}},
        {"art": "galerie", "text": "", "daten": {"spalten": 3, "bilder": [
            {"medien": m["g1"], "alt": "Brett", "unterschrift": "Eiche, frisch gesägt"},
            {"medien": m["g2"], "alt": "Kante", "unterschrift": "Die Kante"},
            {"medien": m["g3"], "alt": "Zwingen", "unterschrift": "Zwingen"}]}},
        {"art": "galerie", "text": "", "daten": {"anordnung": "streifen", "bilder": [
            {"medien": m["quer"], "alt": "Werkstatt", "unterschrift": "Die Werkstatt"},
            {"medien": m["hoch"], "alt": "Späne", "unterschrift": "Kante im Streifen"},
            {"medien": m["quadrat"], "alt": "Hobelbank", "unterschrift": "Die Hobelbank"},
            {"medien": m["g3"], "alt": "Zwingen", "unterschrift": "Zwingen"}]}},
        {"art": "galerie", "text": "", "daten": {"anordnung": "folge", "spalten": 2, "bilder": [
            {"medien": m["g1"], "unterschrift": "Erst so", "blasen": [{"art": "sprache", "text": "Das wird ein Tisch."}]},
            {"medien": m["g2"], "unterschrift": "dann so", "blasen": [{"art": "gedanke", "text": "Oder ein Regal?"}, {"art": "erzaehlung", "text": "Zwei Wochen später."}]}]}},
        {"art": "einbettung", "text": "", "daten": {"adresse": "https://www.youtube.com/watch?v=dQw4w9WgXcQ", "titel": "Rundgang durch die Werkstatt"}},
        {"art": "karten", "text": "", "daten": {"eintraege": [
            {"titel": "Eiche", "text": "Hart und schwer.", "medien": m["g1"], "alt": "Brett", "link": "/blog"},
            {"titel": "Linde", "text": "Weich und hell.", "medien": m["g2"], "alt": "Kante"},
            {"titel": "Esche", "text": "Zäh und elastisch."}]}},
        {"art": "kennzahlen", "text": "", "daten": {"eintraege": [{"wert": "12", "text": "Bretter"}, {"wert": "3", "text": "Wochen"}, {"wert": "1", "text": "Tisch"}]}},
        {"art": "fragen", "text": "", "daten": {"eintraege": [
            {"frage": "Welcher Leim?", "antwort": "Weißleim, wasserfest."}, {"frage": "Wie lange trocknen?", "antwort": "Über Nacht, besser einen Tag."}]}},
        {"art": "zeitleiste", "text": "", "daten": {"eintraege": [
            {"zeit": "März", "titel": "Holz gekauft", "text": "Beim Sägewerk um die Ecke."}, {"zeit": "April", "titel": "Fertig", "text": "Geölt und aufgestellt."}]}},
        # Ab dem Baukasten: Stimmen, Personen, Angebote und die Gestaltung je Abschnitt (nur auf Seiten).
        {"art": "stimmen", "text": "Was Kundinnen und Kunden sagen.", "daten": {"titel": "Stimmen", "gestaltung": {"hintergrund": "sanft"}, "eintraege": [
            {"zitat": "Endlich ein Tisch, der bleibt.", "name": "Alex Beispiel", "rolle": "Kunde", "medien": m["quadrat"], "alt": "Alex Beispiel"},
            {"zitat": "Sorgfältig, pünktlich und mit gutem Rat.", "name": "Kim Beispiel"},
            {"zitat": "Der Kurs hat mir Mut gemacht, selbst zu hobeln.", "name": "Sam Beispiel", "rolle": "Kursteilnehmerin"}]}},
        {"art": "personen", "text": "", "daten": {"titel": "Die Werkstatt", "eintraege": [
            {"name": "Kim Beispiel", "rolle": "Tischlermeisterin", "text": "Baut seit zwanzig Jahren Möbel aus heimischem Holz.", "medien": m["hoch"], "alt": "Kim Beispiel", "link": "/blog"},
            {"name": "Alex Beispiel", "rolle": "Geselle", "medien": m["g1"], "alt": "Alex Beispiel"},
            {"name": "Sam Beispiel", "rolle": "Auszubildende", "text": "Im zweiten Lehrjahr."}]}},
        {"art": "angebote", "text": "", "daten": {"titel": "Angebote", "eintraege": [
            {"titel": "Beratung", "preis": "kostenlos", "text": "Ein erstes Gespräch.", "punkte": ["Vor Ort", "Mit Skizze"]},
            {"titel": "Werkstattkurs", "preis": "180 €", "text": "Ein Wochenende an der Hobelbank.", "punkte": ["Zwei Tage", "Material inklusive", "Höchstens sechs Personen"],
             "knopf": {"beschriftung": "Anmelden", "link": "/blog"}, "hervorgehoben": True},
            {"titel": "Möbel nach Maß", "preis": "auf Anfrage", "punkte": ["Entwurf", "Bau", "Lieferung"], "knopf": {"beschriftung": "Anfragen", "link": ""}}]}},
        {"art": "kennzahlen", "text": "", "daten": {"gestaltung": {"hintergrund": "dunkel", "breite": "voll", "ausrichtung": "mitte"},
            "eintraege": [{"wert": "240", "text": "Zufriedene Kunden"}, {"wert": "18", "text": "Jahre"}, {"wert": "6", "text": "Plätze je Kurs"}]}},
        {"art": "trennlinie", "text": ""},
        {"art": "aufruf", "text": "Ein Aufruf mit Knopf am Ende der Seite.", "daten": {"titel": "Lust auf mehr?", "cta": "Zum Blog", "link": "/blog"}},
        {"art": "aufruf", "text": "Ein Aufruf auf dem Akzent, mittig und mit viel Luft.", "daten": {"titel": "Termin vereinbaren", "cta": "Zum Blog", "link": "/blog",
            "gestaltung": {"hintergrund": "akzent", "abstand": "gross", "ausrichtung": "mitte"}}},
        {"art": "textliste", "text": "", "daten": {"titel": "Neueste Beiträge"}},
    ]


def kurz_gegliedert(art, titel=None):
    """Ein kurzer Text mit drei Abschnitten und einer Unterüberschrift, für die zweite Wahl der Gliederung.
    Eine Seite beginnt wie üblich mit ihrer Hauptüberschrift (`titel`); sie zählt nicht zur Gliederung."""
    satz = ("Ein Absatz, lang genug, dass er in der Spalte neben oder unter der Gliederung mehrere Zeilen füllt "
            "und man sieht, wie breit der Text bleibt.")
    l = [{"art": "ueberschrift", "text": titel, "daten": {"ebene": 1}}] if titel else []
    l += [{"art": "absatz", "text": "Eine kurze %s mit einer Gliederung. %s" % (art, satz)}]
    for n, titel in enumerate(("Erster Abschnitt", "Zweiter Abschnitt", "Dritter Abschnitt")):
        l += [{"art": "ueberschrift", "text": titel, "daten": {"ebene": 2}}, {"art": "absatz", "text": satz}]
        if n == 1:
            l += [{"art": "ueberschrift", "text": "Eine Unterüberschrift", "daten": {"ebene": 3}}, {"art": "absatz", "text": satz}]
    return l


def uebersicht(ordner, themes, fehlt):
    """`index.html`: je Breite eine Tabelle Baustein × Theme, die ganzen Seiten zuerst."""
    zeilen = ["seite", "beitrag", "seite_links", "beitrag_oben"] + [z[0] for z in ZEILEN]
    t = ['<!doctype html><html lang="de"><head><meta charset="utf-8"><title>Bildmatrix</title><style>',
         "body{font:14px/1.4 system-ui,sans-serif;margin:16px;color:#222}table{border-collapse:collapse}",
         "th,td{border:1px solid #ccc;padding:4px;vertical-align:top}thead th{position:sticky;top:0;background:#fff}",
         "img{display:block;max-width:240px;height:auto}.b390 img{max-width:150px}tbody th{text-align:left;white-space:nowrap}",
         "td.leer{color:#999;text-align:center}</style></head><body><h1>Bildmatrix: Baustein × Theme × Breite</h1>",
         "<p>" + " · ".join('<a href="#b%d">%d px</a>' % (b, b) for b, _ in BREITEN) + "</p>"]
    for breite, _ in BREITEN:
        t.append('<h2 id="b%d">%d px</h2><table class="b%d"><thead><tr><th>Baustein</th>%s</tr></thead><tbody>'
                 % (breite, breite, breite, "".join("<th>%s</th>" % html.escape(n) for _, n in themes)))
        for z in zeilen:
            zellen = []
            for kennung, _ in themes:
                datei = "%d/%s-%s.png" % (breite, z, kennung)
                if os.path.exists(os.path.join(ordner, datei)):
                    zellen.append('<td><a href="%s"><img src="%s" alt="" loading="lazy"></a></td>' % (datei, datei))
                else:
                    zellen.append('<td class="leer">%s</td>' % ("fehlt" if (z, kennung, breite) in fehlt else "–"))
            t.append("<tr><th>%s</th>%s</tr>" % (html.escape(z), "".join(zellen)))
        t.append("</tbody></table>")
    t.append("</body></html>")
    with open(os.path.join(ordner, "index.html"), "w", encoding="utf-8", newline="\n") as f:
        f.write("\n".join(t))


async def pruefen(b, basis, k, neuer_browser, fotos):
    """`b`: Alex' Browser (kern.Browser), `k`: kern.py (werkstatt_stand), `neuer_browser` wie dort."""
    p = b.p
    await p.goto(basis + "/admin/")
    vorschau = (await k.werkstatt_stand(p))["vorschau"]
    w = (await b.befehl("website_lesen"))["ok"]
    vorher = w["theme"]
    themes = [(t["kennung"], t["name"]) for t in w["themes"]]

    m = {}
    for name, (br, ho, farbe) in {"quer": (960, 600, (196, 140, 92)), "quadrat": (640, 640, (88, 132, 150)), "hoch": (480, 720, (150, 110, 160)),
                                  "g1": (720, 480, (120, 150, 96)), "g2": (720, 480, (190, 160, 90)), "g3": (720, 480, (110, 120, 170))}.items():
        m[name] = await hochladen(b, "matrix-%s.png" % name, png(br, ho, farbe))
    angelegt = []
    for titel, ort, adresse, gliederung in (("Bausteine", "seite", "bausteine", "oben"), ("Bausteine im Beitrag", "beitrag", None, "links")):
        r = await b.befehl("text_anlegen", {"titel": titel, "beschreibung": "Jeder Baustein einmal.", "bloecke": bausteine(m)})
        assert "ok" in r, r
        wunsch = {"id": r["ok"]["id"], "ort": ort}
        if adresse:
            wunsch["adresse"] = adresse
        r2 = await b.befehl("text_website_setzen", wunsch)
        assert "ok" in r2, r2
        r3 = await b.befehl("text_gliederung_setzen", {"id": r["ok"]["id"], "gliederung": gliederung})
        assert "ok" in r3 and r3["ok"]["gliederung"] == gliederung, r3
        angelegt.append(r["ok"])
    for titel, ort, adresse, gliederung in (("Gliederung links", "seite", "gliederung-links", "links"), ("Gliederung oben", "beitrag", None, "oben")):
        bloecke = kurz_gegliedert("Seite", titel) if ort == "seite" else kurz_gegliedert("Geschichte")
        r = await b.befehl("text_anlegen", {"titel": titel, "beschreibung": "Die Gliederung %s." % gliederung, "bloecke": bloecke})
        assert "ok" in r, r
        wunsch = {"id": r["ok"]["id"], "ort": ort}
        if adresse:
            wunsch["adresse"] = adresse
        assert "ok" in await b.befehl("text_website_setzen", wunsch)
        assert "ok" in await b.befehl("text_gliederung_setzen", {"id": r["ok"]["id"], "gliederung": gliederung})
        angelegt.append(r["ok"])
    beitrag = "/beitraege/%s/" % (await b.befehl("text_lesen", {"id": angelegt[1]["id"]}))["ok"]["slug"]
    beitrag_oben = "/beitraege/%s/" % (await b.befehl("text_lesen", {"id": angelegt[3]["id"]}))["ok"]["slug"]
    gliederung_ort = {"seite": "oben", "beitrag": "links", "seite_links": "links", "beitrag_oben": "oben"}

    ordner = os.path.join(fotos, "bildmatrix")
    shutil.rmtree(ordner, ignore_errors=True)
    fehlt, probleme, spalten = set(), [], []
    for kennung, name in themes:
        r = await b.befehl("website_theme_setzen", {"theme": kennung})
        assert "ok" in r, r
        r = await b.befehl("website_veroeffentlichen", {})
        assert "ok" in r, r
        hell = None
        for breite, hoehe, schema in [(br, ho, s) for s in ("light", "dark") for br, ho in BREITEN]:
            os.makedirs(os.path.join(ordner, str(breite)), exist_ok=True)
            v = await neuer_browser("matrix-%s-%d-%s" % (kennung, breite, schema), viewport={"width": breite, "height": hoehe}, color_scheme=schema)
            spalte, titel = (kennung, name) if schema == "light" else (kennung + "-dunkel", name + " (dunkel)")
            if schema == "dark":
                # Nur wo das Theme ein dunkles Schema hat: Der Grund der Seite ändert sich.
                await v.p.goto(vorschau + "/bausteine/")
                if await v.p.evaluate("() => getComputedStyle(document.body).backgroundColor") == hell:
                    await v.k.close()
                    continue
            fremd = []
            v.p.on("request", lambda q: fremd.append(q.url) if not q.url.startswith(vorschau) and not q.url.startswith("data:") else None)
            v.p.on("console", lambda c: v.fehler.append("CSP: " + c.text) if "Content Security Policy" in c.text and not vom_foto(c) else None)
            for art, adresse in (("seite", "/bausteine/"), ("beitrag", beitrag), ("seite_links", "/gliederung-links/"), ("beitrag_oben", beitrag_oben)):
                await v.p.goto(vorschau + adresse)
                await expect(v.p.locator("main")).to_be_visible()
                await v.p.evaluate("() => document.fonts.ready.then(() => true)")
                inhalt = await v.p.locator("main").text_content() or ""
                for zeile, _, merkmal, im_beitrag in ZEILEN:
                    if merkmal and (art == "seite" or im_beitrag and art == "beitrag") and merkmal not in inhalt:
                        probleme.append("%s %d px, %s: „%s“ fehlt (%s)" % (titel, breite, art, merkmal, zeile))
                # Die Gliederung: an ihrem Platz, jeder Eintrag führt zu einer Überschrift der Seite.
                g = await v.p.evaluate("""ort => {
                  const n = document.querySelector('nav.gliederung'); if (!n) return 'fehlt';
                  if (n.dataset.ort !== ort) return 'Ort ' + n.dataset.ort;
                  const ziele = [...n.querySelectorAll('a')].map(a => document.getElementById(a.getAttribute('href').slice(1)));
                  if (ziele.length < 2 || ziele.some(z => !z || !/^H[1-3]$/.test(z.tagName))) return 'Ziele';
                  // Der Text: links die Spalte daneben, auf der Seite oben der Baustein danach.
                  const t = document.querySelector('.gliederung-rumpf, .beitrag-text') || (n.closest('.block-gliederung') || n).nextElementSibling;
                  if (!t) return 'ohne Text';
                  const nr = n.getBoundingClientRect(), tr = t.getBoundingClientRect();
                  if (ort === 'links' && innerWidth >= 1000 && nr.right > tr.left) return 'nicht links';
                  if (ort === 'links' && innerWidth >= 1000 && tr.width < 480) return 'Text nur ' + Math.round(tr.width) + ' px breit';
                  if ((ort === 'oben' || innerWidth < 1000) && nr.bottom > tr.top) return 'nicht darüber';
                  return null; }""", gliederung_ort[art])
                if g:
                    probleme.append("%s %d px, %s: Gliederung %s" % (titel, breite, art, g))
                breit = await v.p.evaluate("() => document.documentElement.scrollWidth - document.documentElement.clientWidth")
                if breit > 0:
                    # Die Kästen nennen, die die Seite verbreitern: die äußersten, die rechts überstehen und in
                    # keinem Rollbereich liegen, mit der Breite ihrer Eltern und den Spalten eines Rasters darüber.
                    weit = await v.p.evaluate("""() => { const w = document.documentElement.clientWidth;
                      const name = e => e.tagName.toLowerCase() + [...e.classList].map(c => '.' + c).join('');
                      const gerollt = e => { for (let a = e.parentElement; a && a !== document.body; a = a.parentElement)
                        if (getComputedStyle(a).overflowX !== 'visible') return true; return false; };
                      const raus = [...document.body.querySelectorAll('*')].filter(e => e.getBoundingClientRect().right > w + 0.5 && !gerollt(e));
                      return raus.filter(e => !raus.some(a => a !== e && a.contains(e))).slice(0, 3).map(e => {
                        const r = e.getBoundingClientRect(), el = e.parentElement, pr = el.getBoundingClientRect();
                        let raster = el; while (raster && raster !== document.body && getComputedStyle(raster).display !== 'grid') raster = raster.parentElement;
                        if (raster === document.body) raster = null;
                        return name(e) + ' ' + Math.round(r.left) + '–' + Math.round(r.right) + ' in ' + name(el) + ' ' + getComputedStyle(el).display + ' '
                          + Math.round(pr.left) + '–' + Math.round(pr.right) + (raster ? ' Raster ' + name(raster) + ': ' + getComputedStyle(raster).gridTemplateColumns : ''); }); }""")
                    probleme.append("%s %d px, %s: waagrechtes Scrollen (%d px) %s" % (titel, breite, art, breit, weit))
                await foto(v.p, os.path.join(ordner, str(breite), "%s-%s.png" % (art, spalte)), full_page=True)
                if art != "seite":
                    continue
                for zeile, auswahl, _, _ in ZEILEN:
                    el = v.p.locator(auswahl).first
                    if await el.count() and await el.is_visible():
                        await foto(v.p, os.path.join(ordner, str(breite), "%s-%s.png" % (zeile, spalte)), el)
                    else:
                        fehlt.add((zeile, spalte, breite))
            if fremd:
                probleme.append("%s %d px: Anfragen an fremde Quellen %s" % (titel, breite, fremd[:3]))
            if v.fehler:
                probleme.append("%s %d px: %s" % (titel, breite, v.fehler[:3]))
            if schema == "light":
                hell = await v.p.evaluate("() => getComputedStyle(document.body).backgroundColor")
            v.fehler.clear()
            await v.k.close()
            if (spalte, titel) not in spalten:
                spalten.append((spalte, titel))
    uebersicht(ordner, spalten, fehlt)

    # Wie vorher: Theme zurück, Seite und Beitrag nur noch in der Werkstatt.
    r = await b.befehl("website_theme_setzen", {"theme": vorher})
    assert "ok" in r, r
    for t in angelegt:
        r = await b.befehl("text_website_setzen", {"id": t["id"], "ort": "hier"})
        assert "ok" in r, r
    r = await b.befehl("website_veroeffentlichen", {})
    assert "ok" in r, r
    b.ohne_fehler("Bildmatrix")
    assert not probleme, "Bildmatrix (%d Funde): %s" % (len(probleme), probleme[:12])
