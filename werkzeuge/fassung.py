#!/usr/bin/env python3
"""Die Fassungsnummer von Publisher: überall dieselbe, und erhöhen mit einem Befehl.

    python3 -I werkzeuge/fassung.py pruefen [--marken <datei>]
        Nennen alle Stellen dieselbe Fassung? Mit --marken (eine Marke je Zeile, etwa aus
        `git tag -l 'v*'`, „-“ für die Standardeingabe) muss sie außerdem neuer sein als jede
        andere Marke. Gibt die Fassung aus.
    python3 -I werkzeuge/fassung.py setzen 1.2.3 [--neuerungen "Ein Satz"]
        Trägt die neue Fassung an allen Stellen ein. Aus dem Abschnitt „## Nächste Fassung“ in
        NEUERUNGEN.md wird „## 1.2.3“; ohne ihn legt --neuerungen einen Abschnitt mit einer Zeile an.
    python3 -I werkzeuge/fassung.py selbsttest
        Probiert beides in einer Kopie aus.

Steigt die Nummer auf `main`, baut, signiert und veröffentlicht GitHub die Fassung
(.github/workflows/veroeffentlichen.yml). Der Knopf „Neue Fassung“ (neue-fassung.yml) ruft dieses
Skript auf GitHub auf; so geht es von jedem Rechner (docs/UPDATES.md › Eine neue Fassung).
"""
import argparse
import json
import os
import re
import shutil
import sys
import tempfile
from pathlib import Path

FORM = re.compile(r"(0|[1-9]\d*)\.(0|[1-9]\d*)\.(0|[1-9]\d*)(-[0-9A-Za-z.-]+)?")
# Die erste Zeile `version = "…"` einer Cargo.toml ist die des Pakets.
TOML = re.compile(r'(?m)^version = "([^"]*)"$')
SPERRE = r'(\[\[package\]\]\nname = "%s"\nversion = ")([^"]*)(")'
JSON = re.compile(r'(?m)^(  "version": ")([^"]*)(")')
NAECHSTE = "## Nächste Fassung"


def abbruch(text):
    print(f"Fehler: {text}", file=sys.stderr)
    sys.exit(1)


def rang(fassung):
    """Zum Vergleichen; eine Vorabfassung steht vor der fertigen."""
    m = FORM.fullmatch(fassung)
    return m and (int(m[1]), int(m[2]), int(m[3]), m[4] is None, m[4] or "")


def lesen(datei):
    with open(datei, encoding="utf-8", newline="") as f:
        return f.read()


def schreiben(datei, text):
    with open(datei, "w", encoding="utf-8", newline="") as f:
        f.write(text)


def stellen(wurzel):
    """Jede Stelle mit der Fassung: (Name, Datei, Muster, Nummer der Gruppe)."""
    return [
        ("Cargo.toml", wurzel / "Cargo.toml", TOML, 1),
        ("werkstatt/Cargo.toml", wurzel / "werkstatt/Cargo.toml", TOML, 1),
        ("werkstatt/tauri.conf.json", wurzel / "werkstatt/tauri.conf.json", JSON, 2),
        ("Cargo.lock (publisher)", wurzel / "Cargo.lock", re.compile(SPERRE % "publisher"), 2),
        ("Cargo.lock (publisher-werkstatt)", wurzel / "Cargo.lock", re.compile(SPERRE % "publisher-werkstatt"), 2),
    ]


def fund(name, datei, muster):
    m = muster.search(lesen(datei))
    return m or abbruch(f"In {name} steht keine Fassung.")


def pruefen(wurzel, marken=()):
    gefunden = [(name, fund(name, datei, muster)[gruppe]) for name, datei, muster, gruppe in stellen(wurzel)]
    fassung = gefunden[0][1]
    if not rang(fassung):
        abbruch(f"Cargo.toml nennt „{fassung}“; die Fassung hat die Form 1.2.3.")
    falsch = [f"{name} nennt {f}" for name, f in gefunden if f != fassung]
    if falsch:
        abbruch(f"Cargo.toml nennt {fassung}, aber " + ", ".join(falsch) + f". Hilfe: python3 -I werkzeuge/fassung.py setzen <fassung>")
    for marke in marken:
        m = marke.strip()
        if m and m != f"v{fassung}" and rang(m[1:]) and rang(m[1:]) > rang(fassung):
            abbruch(f"Die Marke {m} ist neuer als {fassung}. Publisher geht nie auf eine ältere Fassung zurück.")
    return fassung


def setzen(wurzel, neu, neuerungen=None):
    if not rang(neu):
        abbruch(f"„{neu}“ hat nicht die Form 1.2.3.")
    bisher = pruefen(wurzel)
    if rang(neu) <= rang(bisher):
        abbruch(f"{neu} ist nicht neuer als {bisher}.")
    # Erst die Neuerungen: Fehlen sie, bleibt alles, wie es ist.
    datei = wurzel / "NEUERUNGEN.md"
    text = lesen(datei)
    abschnitt = re.search(rf"(?m)^## {re.escape(neu)}$", text)
    if not abschnitt and re.search(rf"(?m)^{NAECHSTE}$", text):
        text = re.sub(rf"(?m)^{NAECHSTE}$", f"## {neu}", text, count=1)
    elif not abschnitt and neuerungen and neuerungen.strip():
        satz = " ".join(neuerungen.split()).removeprefix("- ")
        erste = re.search(r"(?m)^## ", text) or abbruch("NEUERUNGEN.md hat keinen Abschnitt.")
        text = f"{text[:erste.start()]}## {neu}\n\n- {satz}\n\n{text[erste.start():]}"
    elif not abschnitt:
        abbruch(f"NEUERUNGEN.md braucht einen Abschnitt „{NAECHSTE}“ oder „## {neu}“, oder gib die Neuerungen mit an.")
    schreiben(datei, text)
    for name, d, muster, gruppe in stellen(wurzel):
        m, inhalt = fund(name, d, muster), lesen(d)
        schreiben(d, inhalt[:m.start(gruppe)] + neu + inhalt[m.end(gruppe):])
    return pruefen(wurzel)


def selbsttest(wurzel):
    def scheitert(tun):
        stumm, sys.stderr = sys.stderr, open(os.devnull, "w", encoding="utf-8")
        try:
            tun()
        except SystemExit:
            return
        finally:
            sys.stderr.close()
            sys.stderr = stumm
        abbruch("Selbsttest: Ein Fehler blieb unbemerkt.")

    with tempfile.TemporaryDirectory() as t:
        kopie = Path(t)
        (kopie / "werkstatt").mkdir()
        for d in ("Cargo.toml", "Cargo.lock", "NEUERUNGEN.md", "werkstatt/Cargo.toml", "werkstatt/tauri.conf.json"):
            shutil.copy(wurzel / d, kopie / d)
        bisher = pruefen(kopie)
        a, b, c = (int(x) for x in bisher.split("-")[0].split("."))
        neu, danach = f"{a}.{b}.{c + 1}", f"{a}.{b + 1}.0"
        vorher = {d: lesen(kopie / d) for d in ("Cargo.toml", "Cargo.lock")}
        schreiben(kopie / "NEUERUNGEN.md", lesen(kopie / "NEUERUNGEN.md").replace(f"{NAECHSTE}\n", "## 0.0.1\n"))
        scheitert(lambda: setzen(kopie, neu))
        scheitert(lambda: setzen(kopie, bisher, "x"))
        scheitert(lambda: setzen(kopie, "1.2", "x"))
        assert vorher == {d: lesen(kopie / d) for d in vorher}, "nach einem Fehler ist etwas geändert"
        assert setzen(kopie, neu, "Ein Satz.") == neu
        assert f"## {neu}\n\n- Ein Satz.\n\n## " in lesen(kopie / "NEUERUNGEN.md")
        assert json.loads(lesen(kopie / "werkstatt/tauri.conf.json"))["version"] == neu
        # In Cargo.lock ändern sich genau die zwei eigenen Zeilen.
        alt, jetzt = vorher["Cargo.lock"].splitlines(), lesen(kopie / "Cargo.lock").splitlines()
        assert len(alt) == len(jetzt) and sum(x != y for x, y in zip(alt, jetzt)) == 2
        schreiben(kopie / "NEUERUNGEN.md", lesen(kopie / "NEUERUNGEN.md").replace(f"## {neu}\n", f"{NAECHSTE}\n\n- Neu.\n\n## {neu}\n", 1))
        assert setzen(kopie, danach) == danach and f"## {danach}\n\n- Neu." in lesen(kopie / "NEUERUNGEN.md")
        assert pruefen(kopie, [f"v{danach}", f"v{neu}", "archiv"]) == danach
        scheitert(lambda: pruefen(kopie, [f"v{a + 1}.0.0"]))
        schreiben(kopie / "Cargo.lock", vorher["Cargo.lock"])
        scheitert(lambda: pruefen(kopie))
    print("Selbsttest bestanden.")


def main():
    p = argparse.ArgumentParser(description="Fassungsnummer von Publisher prüfen und erhöhen")
    was = p.add_subparsers(dest="was", required=True)
    was.add_parser("pruefen").add_argument("--marken")
    s = was.add_parser("setzen")
    s.add_argument("fassung")
    s.add_argument("--neuerungen")
    was.add_parser("selbsttest")
    a = p.parse_args()
    wurzel = Path(__file__).resolve().parent.parent
    if a.was == "selbsttest":
        return selbsttest(wurzel)
    if a.was == "setzen":
        return print(setzen(wurzel, a.fassung.removeprefix("v"), a.neuerungen))
    marken = [] if not a.marken else (sys.stdin.read() if a.marken == "-" else lesen(a.marken)).splitlines()
    print(pruefen(wurzel, marken))


if __name__ == "__main__":
    main()
