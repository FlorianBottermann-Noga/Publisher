#!/usr/bin/env python3
"""Prüft `rust-version` in Cargo.toml gegen die gesperrten Abhängigkeiten.

Aufruf:  python3 -I werkzeuge/rust-fassung-pruefen.py      (Exitcode 1, wenn sie nicht passt)

Cargo.toml nennt mit `rust-version` die älteste Rust-Fassung, mit der Publisher baut. Jede
Abhängigkeit in Cargo.lock nennt ihre eigene. Liegt eine davon höher, baut der Stand mit der
angegebenen Fassung nicht, und weil die CI mit „stable“ baut, fällt das sonst nicht auf. Gezählt
werden die Pakete, die für eines der Systeme der Werkstatt (Windows, macOS, Linux) tatsächlich
gebaut werden. Die Werkstatt (werkstatt/Cargo.toml) muss dieselbe `rust-version` nennen wie der Kern.
"""
import json
import os
import re
import subprocess
import sys

WURZEL = os.path.abspath(os.path.join(os.path.dirname(__file__), ".."))
# Dieselben Systeme wie in deny.toml.
ZIELE = ["x86_64-pc-windows-msvc", "aarch64-apple-darwin", "x86_64-apple-darwin",
         "x86_64-unknown-linux-gnu", "aarch64-unknown-linux-gnu"]
MANIFESTE = ["Cargo.toml", os.path.join("werkstatt", "Cargo.toml")]


def fassung(text):
    return tuple(int(x) for x in (text.split(".") + ["0", "0"])[:3])


def angegeben(pfad):
    with open(os.path.join(WURZEL, pfad), encoding="utf-8") as f:
        m = re.search(r'^rust-version\s*=\s*"([0-9.]+)"', f.read(), re.M)
    return m.group(1) if m else None


def main():
    fassungen = {p: angegeben(p) for p in MANIFESTE}
    fehlt = [p for p, f in fassungen.items() if not f]
    if fehlt:
        print("Ohne rust-version: %s" % ", ".join(fehlt))
        return 1
    eigene = fassungen["Cargo.toml"]
    abweichend = [p for p, f in fassungen.items() if f != eigene]
    if abweichend:
        print("rust-version weicht vom Kern (%s) ab: %s" % (eigene, ", ".join("%s (%s)" % (p, fassungen[p]) for p in abweichend)))
        return 1
    hoeher = {}
    for ziel in ZIELE:
        roh = subprocess.run(["cargo", "metadata", "--format-version", "1", "--locked", "--filter-platform", ziel],
                             cwd=WURZEL, check=True, capture_output=True, text=True, encoding="utf-8").stdout
        daten = json.loads(roh)
        gebaut = {k["id"] for k in daten["resolve"]["nodes"]}
        for p in daten["packages"]:
            if p["id"] in gebaut and p.get("rust_version") and fassung(p["rust_version"]) > fassung(eigene):
                hoeher[(p["name"], p["version"])] = fassung(p["rust_version"])
    if hoeher:
        print("rust-version = \"%s\" ist zu alt; diese Abhängigkeiten brauchen mehr:" % eigene)
        for (name, version), f in sorted(hoeher.items(), key=lambda x: (x[1], x[0]), reverse=True):
            print("  %s %s: %s" % (name, version, ".".join(map(str, f))))
        return 1
    print("rust-version %s deckt alle gesperrten Abhängigkeiten auf allen Systemen." % eigene)
    return 0


if __name__ == "__main__":
    sys.exit(main())
