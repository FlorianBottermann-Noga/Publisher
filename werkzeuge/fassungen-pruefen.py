#!/usr/bin/env python3
"""Findet feste Fassungsnummern in Befehlen und Dateinamen der Anleitungen.

Aufruf:  python3 -I werkzeuge/fassungen-pruefen.py      (Exitcode 1 bei einem Fund)

Anleitungen liegen jedem Installationspaket bei und gelten für jede spätere Fassung. Steht darin
`publisher-installation-0.4.0.zip`, bekommt wer das Paket 0.8.2 hat beim Kopieren der Zeile
„cannot stat …“. Erlaubt sind Platzhalter (`<fassung>`, `@FASSUNG@`, das beim Bauen ersetzt
wird), Muster (`publisher-installation-*.zip`) und Fassungen im Fließtext („ab 0.1.6“).

Geprüft werden:
- überall in den Anleitungen und Skripten: Namen von Installations- und Update-Paketen mit
  fester Fassung (`publisher-installation-1.2.3`, `publisher-1.2.3.paket`);
- in Befehlszeilen (Codeblöcke in Markdown, eingerückte Zeilen in LIESMICH.txt): Aufrufe von
  Skripten mit fester Fassung als Argument (`werkzeuge/paket-bauen.sh 1.2.3`).
Dokumente mit einer Fassung im Namen (ENTWURF-0.5.0.md, SICHERHEIT-0.1.6.md, …) halten den Stand
ihrer Fassung fest und bleiben außen vor, ebenso NEUERUNGEN.md.
"""
import glob
import os
import re
import sys

WURZEL = os.path.abspath(os.path.join(os.path.dirname(__file__), ".."))
FASSUNG = r"\d+\.\d+\.\d+"
PAKETNAME = re.compile(r"publisher-installation-%s|publisher-%s\.paket" % (FASSUNG, FASSUNG))
SKRIPTAUFRUF = re.compile(r"\.(sh|ps1|py)\s+(--?\S+\s+)*v?%s\b" % FASSUNG)
HISTORISCH = re.compile(r"-%s" % FASSUNG)


def dateien():
    for muster in ("docs/*.md", "*.md", "betrieb/LIESMICH.txt", "betrieb/*.sh", "werkzeuge/*.sh"):
        for pfad in sorted(glob.glob(os.path.join(WURZEL, muster))):
            name = os.path.basename(pfad)
            if HISTORISCH.search(name) or name in ("NEUERUNGEN.md", "DRITTANBIETER.md"):
                continue
            yield pfad


def befehlszeilen(pfad, zeilen):
    """Je Zeile: steht sie in einem Befehl (Codeblock bzw. eingerückter Befehl)?"""
    if pfad.endswith(".md"):
        im_block = False
        for z in zeilen:
            if z.lstrip().startswith("```"):
                im_block = not im_block
                yield False
            else:
                yield im_block
    elif pfad.endswith(".txt"):
        for z in zeilen:
            yield z.startswith("       ")
    else:
        for z in zeilen:
            yield z.lstrip().startswith("#")


def main():
    funde = []
    for pfad in dateien():
        with open(pfad, encoding="utf-8") as f:
            zeilen = f.read().split("\n")
        for nr, (zeile, befehl) in enumerate(zip(zeilen, befehlszeilen(pfad, zeilen)), 1):
            ort = "%s:%d" % (os.path.relpath(pfad, WURZEL), nr)
            for m in PAKETNAME.finditer(zeile):
                funde.append("%s: feste Fassung im Paketnamen „%s“" % (ort, m.group(0)))
            if befehl:
                for m in SKRIPTAUFRUF.finditer(zeile):
                    funde.append("%s: Befehl mit fester Fassung „%s“" % (ort, m.group(0).strip()))
    for x in funde:
        print(x)
    if funde:
        print("Feste Fassungsnummern veralten mit der nächsten Fassung: Platzhalter (<fassung>, "
              "@FASSUNG@) oder Muster (publisher-installation-*.zip) verwenden.", file=sys.stderr)
        return 1
    print("Anleitungen ohne feste Fassungsnummern in Befehlen und Paketnamen.")
    return 0


if __name__ == "__main__":
    sys.exit(main())
