"""Ablauftest der Oberfläche mit der Test-Attrappe (erfundene Daten, kein Server).

Aufruf:
  python3 tests/oberflaeche/ablauf.py [--fotos ORDNER] [--nur NAME[,NAME…]] [--ab NAME] [-j N]
  python3 tests/oberflaeche/ablauf.py --liste
Braucht:  Node (für werkzeuge/oberflaeche-pruefen.mjs) und Python-Playwright mit Chromium.

Der Test baut dist-vorschau/, liefert es mit derselben CSP wie der Server aus (nur eigene
Skripte) und spielt die Teile aus tests/oberflaeche/ablauf_bereiche/ durch:

  hauptablauf     ein gemeinsamer Browserkontext vom Start ohne Anmeldung bis zum Sprachwechsel
                  (Schritte 1 bis 8 im Kopf von hauptablauf.py)
  werkstatt       Werkstatt (docs/UMBAU.md 12.1): Einrichtung aus einer leeren Werkstatt mit dem
                  Wiederherstellungsschlüssel, Wechsel zwischen Websites, Anlegen und Entfernen, Schutz
                  für Ungesichertes, „eine andere Website ist geöffnet“, Wiederherstellen als Assistent
  einstellungen   Einstellungen ab Etappe 6: eine Seite mit Du und Publisher, Sicherung und Schlüssel,
                  Updates und Über Publisher, Zeilen und Karten, 1024/820/390 px; Protokoll (eingeklappt,
                  Prüfung der Kette, Details, „Weitere laden“); Sicherung (fester Zeitplan, neuer
                  Wiederherstellungsschlüssel der Werkstatt, Ordner für Sicherungen, Zurücksetzen,
                  Wiederherstellen) und der Zustand
  navigation      Seitenleiste (Schreibwerkstatt, Bibliothek, Website; Papierkorb im Fuß), Brotkrumen,
                  Handy, Kopf, Suchpalette, Hilfe (Kapitelliste), Nutzungsbedingungen, Datenschutzhinweise,
                  eingeklappte Leiste
  schreiben       Texte, Editor, Kategorien, Übersicht, Textkacheln, Papierkorb (Texte und Dateien),
                  Werkzeugleiste, ruhiger Start, Einfügen, Word, Lesemodus
  druck           Drucklayout der Schreibwerkstatt: der Satz der Seitenansicht (zeilengenauer Umbruch,
                  Umbruchregeln), Druckbogen und PDF Wort für Wort gleich, Blöcke ohne Bedienelemente im Text
  schreibwerkstatt Schreibwerkstatt: Alle Texte (Spalten, Status, Sortieren mit Merken, ?sortierung,
                  Menü ⋯), Ansicht, Fenster „Kategorien verwalten“, Papierkorb;
                  Bildschirmfotos sw-*
  website         Aufbau, Themes, Beitragsschutz, Website ab 0.5.0, Veröffentlichung, Bibliothek
                  (Ordner, Fenster einer Datei)
  baukasten       Baukasten der Website: Eigenes Design, Abschnitt einfügen, Gestaltung des Abschnitts,
                  Stimmen, Personen, Angebote, Vorschau im Editor, Handy
  schaufenster    Website › Webspace (Einrichtung, Hochladen, Selbstprüfung, Abgleich, Quarantäne) und
                  Briefkasten (Briefe, Abholen, Probe; Schlüssel unter Einstellungen), Zustand und Benachrichtigung des
                  Kontaktformulars
  pruefung083     Nachweise der Prüfung 0.8.3 (Schritte in tests/oberflaeche/pruefung083.py)

Ab 1.0.0 (Einzelplatz) entfallen die Teile zu Anmeldung, Heute, Kollaboration, Quellen und Eingang,
Diensten, Apps, Timeline Story, KI und Wissen (bis dahin anmeldung, heute, kollaboration,
konnektoren, eingang, dienste, apps, timeline_story, ki_0210, wissen_0220, ki_0230, kern_0230,
kern_0270, ki_0600).

Jeder Teil außer dem Hauptablauf startet mit den Beispieldaten der Attrappe in eigenen
Browserkontexten; Teile hängen nicht voneinander ab. `--nur` nimmt Bereiche oder einzelne Teile
(Namen wie in `--liste`), `--ab` beginnt in der Reihenfolge des vollständigen Laufs bei einem
Teil, `-j N` spielt N Teile gleichzeitig (je ein eigenes Chromium). Ohne `--fotos` landen die
Bildschirmfotos in tests/bildschirmfotos-oberflaeche/ (nicht eingecheckt).

Jeder Teil bricht bei seinem ersten Fehler ab; die übrigen Teile laufen weiter. Am Ende steht je
Teil grün oder rot, der Exitcode ist 1, sobald ein Teil rot ist. Skriptfehler im Browser zählen als
Fehler. Ein roter Teil hinterlässt ein Foto `fehler-<teil>-<n>.png` jeder offenen Seite.
"""
import argparse
import asyncio
import inspect
import os
import shutil
import sys
import tempfile
import time
import traceback

from playwright.async_api import async_playwright

from ablauf_bereiche import baukasten, druck, editor, einstellungen, gemeinsam, hauptablauf, navigation, pruefung083, schaufenster, schreiben, schreibwerkstatt, website, werkstatt

# Reihenfolge des vollständigen Laufs: erst der Hauptablauf, dann die Bereiche.
BEREICHE = {
    "hauptablauf": hauptablauf.TEILE,
    "werkstatt": werkstatt.TEILE,
    "einstellungen": einstellungen.TEILE,
    "navigation": navigation.TEILE,
    "schreiben": schreiben.TEILE,
    "editor": editor.TEILE,
    "druck": druck.TEILE,
    "schreibwerkstatt": schreibwerkstatt.TEILE,
    "website": website.TEILE,
    "baukasten": baukasten.TEILE,
    "schaufenster": schaufenster.TEILE,
    "pruefung083": pruefung083.TEILE,
}
ALLE = [(bereich, f) for bereich, teile in BEREICHE.items() for f in teile]


def auswahl(nur, ab):
    teile = ALLE
    if ab:
        namen = [f.__name__ for _, f in teile]
        if ab not in namen:
            sys.exit("Unbekannter Teil für --ab: %s (siehe --liste)" % ab)
        teile = teile[namen.index(ab):]
    if nur:
        gewuenscht = {x.strip() for x in nur.split(",") if x.strip()}
        bekannt = set(BEREICHE) | {f.__name__ for _, f in ALLE}
        falsch = sorted(gewuenscht - bekannt)
        if falsch:
            sys.exit("Unbekannt für --nur: %s (siehe --liste)" % ", ".join(falsch))
        teile = [(b, f) for b, f in teile if b in gewuenscht or f.__name__ in gewuenscht]
    return teile


# Was die Seite beim Fehler zeigt: Fokus und Text des obersten Fensters (sonst der Seite), gekürzt.
STAND_JS = """() => {
  const a = document.activeElement;
  const fokus = a ? a.tagName.toLowerCase() + (a.dataset && a.dataset.k ? '[data-k=' + a.dataset.k + ']' : '') : '-';
  const fenster = [...document.querySelectorAll('[role=dialog],[role=alertdialog]')].filter(x => x.offsetParent !== null);
  const oben = fenster.length ? fenster[fenster.length - 1] : document.body;
  return {fokus, text: (oben.innerText || '').replace(/\\s+/g, ' ').trim().slice(0, 700)};
}"""


async def teil_spielen(pw, start, basis, bereich, f):
    """Ein Teil mit eigenem Chromium: so lassen sich Teile gleichzeitig spielen, und nach einem
    Fehler gehören alle offenen Seiten zu genau diesem Teil (Fotos zur Fehlersuche)."""
    b = await pw.chromium.launch(**start)
    beginn = time.monotonic()
    # Skriptfehler und Konsolenfehler aller Kontexte dieses Teils, damit ein Fehler im CI auch ohne
    # die Fotos nachvollziehbar ist (die Teile prüfen ihre Fehler selbst, oft erst am Schrittende).
    protokoll = []
    kontext_neu = b.new_context

    async def new_context(*args, **kw):
        k = await kontext_neu(*args, **kw)
        k.on("console", lambda m: protokoll.append("Konsole (%s): %s" % (m.type, m.text)) if m.type == "error" else None)
        k.on("weberror", lambda e: protokoll.append("Skriptfehler: %s" % e.error))
        return k
    b.new_context = new_context
    # b.new_page legt seinen Kontext ohne b.new_context an: diese Seiten eigens beobachten.
    seite_neu = b.new_page

    async def new_page(*args, **kw):
        s = await seite_neu(*args, **kw)
        s.on("console", lambda m: protokoll.append("Konsole (%s): %s" % (m.type, m.text)) if m.type == "error" else None)
        s.on("pageerror", lambda e: protokoll.append("Skriptfehler: %s" % e))
        return s
    b.new_page = new_page
    try:
        if "geraete" in inspect.signature(f).parameters:
            await f(b, basis, pw.devices)
        else:
            await f(b, basis)
        # Ab 1.0.0 zeichnet ein unbekannter Symbolname nichts (kern.js P.icon): in jedem Teil ein Fehler.
        fehlend = sorted({x for x in protokoll if "Symbol fehlt" in x})
        assert not fehlend, "Symbole fehlen im Satz (gemeinsam/symbole.js): %s" % fehlend
        return (bereich, f.__name__, None, time.monotonic() - beginn)
    except Exception:
        meldung = traceback.format_exc()
        meldung += "\nChromium %s\n" % b.version
        n = 0
        for k in b.contexts:
            for p in k.pages:
                n += 1
                try:
                    await p.screenshot(path=gemeinsam.fotopfad("fehler-%s-%d.png" % (f.__name__, n)))
                except Exception:
                    pass
                try:
                    bild = await p.evaluate(STAND_JS)
                    meldung += "Seite %d: %s\n  Fokus: %s\n  Oben: %s\n" % (n, p.url, bild["fokus"], bild["text"])
                except Exception as e:
                    meldung += "Seite %d: %s (Stand nicht lesbar: %s)\n" % (n, p.url, e)
        if protokoll:
            meldung += "Fehler im Browser (letzte 10):\n" + "".join("  %s\n" % x[:400] for x in protokoll[-10:])
        return (bereich, f.__name__, meldung, time.monotonic() - beginn)
    finally:
        await b.close()


async def main():
    ap = argparse.ArgumentParser(description="Ablauftest der Oberfläche mit der Attrappe")
    ap.add_argument("fotos_alt", nargs="?", help=argparse.SUPPRESS)  # bis 0.8.2: Fotoordner als erstes Argument
    ap.add_argument("--fotos", help="Ordner für Bildschirmfotos")
    ap.add_argument("--nur", help="Bereiche oder Teile, durch Komma getrennt")
    ap.add_argument("--ab", help="mit diesem Teil beginnen")
    ap.add_argument("--liste", action="store_true", help="Bereiche und Teile anzeigen")
    ap.add_argument("-j", type=int, default=1, help="so viele Teile gleichzeitig")
    ap.add_argument("--ohne-bau", action="store_true", help="dist-vorschau/ nicht neu bauen (schon gebaut)")
    a = ap.parse_args()
    if a.liste:
        for bereich, teile in BEREICHE.items():
            print(bereich + ": " + ", ".join(f.__name__ for f in teile))
        return 0
    teile = auswahl(a.nur, a.ab)
    if not teile:
        sys.exit("Keine Teile ausgewählt.")
    gemeinsam.fotos_setzen(a.fotos or a.fotos_alt or os.path.join(gemeinsam.WURZEL, "tests", "bildschirmfotos-oberflaeche"))
    if not a.ohne_bau:
        gemeinsam.bauen()
    # Ausgeliefert wird eine Kopie: Baut ein zweiter Lauf dist-vorschau/ neu, fehlen diesem Lauf
    # sonst für einen Moment die Dateien.
    kopie = tempfile.mkdtemp(prefix="ablauf-vorschau-")
    shutil.copytree(gemeinsam.DIST, kopie, dirs_exist_ok=True)
    s = gemeinsam.server(kopie)
    basis = "http://127.0.0.1:%d" % s.server_address[1]
    start = {}
    pfad = gemeinsam.chromium()
    if pfad and not os.environ.get("CI"):
        start["executable_path"] = pfad
    sperre = asyncio.Semaphore(max(1, a.j))
    gleichzeitig = a.j > 1
    beginn = time.monotonic()

    async with async_playwright() as pw:
        async def einer(bereich, f):
            async with sperre:
                if gleichzeitig:
                    print("… %s/%s" % (bereich, f.__name__), flush=True)
                return await teil_spielen(pw, start, basis, bereich, f)
        ergebnisse = []
        if gleichzeitig:
            ergebnisse = await asyncio.gather(*(einer(b, f) for b, f in teile))
        else:
            for bereich, f in teile:
                print("== %s/%s" % (bereich, f.__name__), flush=True)
                r = await einer(bereich, f)
                if r[2]:
                    print(r[2], flush=True)
                ergebnisse.append(r)
    s.shutdown()
    shutil.rmtree(kopie, ignore_errors=True)

    rot = [r for r in ergebnisse if r[2]]
    print("\n---- Ergebnis je Teil ----")
    for bereich, name, meldung, dauer in ergebnisse:
        print("%s %s/%s (%.0f s)" % ("ROT  " if meldung else "grün ", bereich, name, dauer))
    if gleichzeitig:
        for bereich, name, meldung, _ in rot:
            print("\n---- %s/%s ----\n%s" % (bereich, name, meldung))
    print("%d von %d Teilen grün, %.0f s." % (len(ergebnisse) - len(rot), len(ergebnisse), time.monotonic() - beginn))
    if rot:
        return 1
    print("Ablauftest der Oberfläche bestanden.")
    return 0


if __name__ == "__main__":
    sys.exit(asyncio.run(main()))
