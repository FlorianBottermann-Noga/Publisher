"""Baut das Manifest der Updates (`werkstatt.json`, Format 1, docs/UPDATES.md) aus den Paketen eines
Ordners. Signiert wird es danach mit OpenSSL über genau diese Bytes (veroeffentlichen.yml).

Je System genau ein Paket, erkannt am Namen, wie `cargo tauri build` sie benennt:

    windows-x86_64     *-setup.exe        (NSIS)
    macos-aarch64      *_aarch64.dmg
    macos-x86_64       *_x64.dmg
    linux-x86_64-deb   *_amd64.deb
    linux-x86_64-rpm   *.x86_64.rpm

Die Regeln sind die der Werkstatt (`src/updates.rs`, `Manifest::lesen`); was sie ablehnen würde,
baut dieses Skript nicht. Die Neuerungen (Deutsch) kommen aus NEUERUNGEN.md
(werkzeuge/neuerungen.sh) und werden auf ganze Zeilen gekürzt, wenn sie länger sind als die 4000
Zeichen, die die Werkstatt annimmt.

    python3 -I werkzeuge/manifest-bauen.py --fassung 1.0.0 --datum 2026-12-31 \
        --neuerungen dist/neuerungen.txt --ordner dist/pakete --aus dist/werkstatt.json [--alle]
"""

import argparse
import datetime
import hashlib
import json
import re
import sys
from pathlib import Path

SYSTEME = {
    "windows-x86_64": "-setup.exe",
    "macos-aarch64": "_aarch64.dmg",
    "macos-x86_64": "_x64.dmg",
    "linux-x86_64-deb": "_amd64.deb",
    "linux-x86_64-rpm": ".x86_64.rpm",
}
NEUERUNGEN_MAX = 4000
PAKET_MAX = 4 * 1024 * 1024 * 1024
MANIFEST_MAX = 64 * 1024
DATEINAME = re.compile(r"[A-Za-z0-9._+-]{1,200}")
SEMVER = re.compile(
    r"(0|[1-9]\d*)\.(0|[1-9]\d*)\.(0|[1-9]\d*)"
    r"(?:-((?:0|[1-9]\d*|\d*[A-Za-z-][0-9A-Za-z-]*)(?:\.(?:0|[1-9]\d*|\d*[A-Za-z-][0-9A-Za-z-]*))*))?"
    r"(?:\+([0-9A-Za-z-]+(?:\.[0-9A-Za-z-]+)*))?"
)
WINDOWS_GERAETE = {"con", "prn", "aux", "nul"} | {f"com{i}" for i in range(10)} | {f"lpt{i}" for i in range(10)}
KUERZUNG = "- … und mehr; alle Neuerungen stehen bei den Paketen der Fassung."


def abbruch(text):
    print(f"Fehler: {text}", file=sys.stderr)
    sys.exit(1)


def dateiname_gueltig(name):
    if not DATEINAME.fullmatch(name) or name.startswith("."):
        return False
    return name.split(".")[0].lower() not in WINDOWS_GERAETE


def neuerungen_kuerzen(text):
    """Ohne Steuerzeichen außer Zeilenumbruch; zu lang: ganze Zeilen bis zur Grenze und ein Hinweis."""
    text = text.replace("\r\n", "\n").replace("\r", "\n").replace("\t", " ").strip()
    text = "".join(c for c in text if c == "\n" or not (ord(c) < 32 or 0x7F <= ord(c) <= 0x9F))
    if not text:
        abbruch("Die Neuerungen sind leer.")
    if len(text) <= NEUERUNGEN_MAX:
        return text
    platz = NEUERUNGEN_MAX - len(KUERZUNG) - 1
    zeilen, laenge = [], 0
    for z in text.split("\n"):
        if laenge + len(z) + 1 > platz:
            break
        zeilen.append(z)
        laenge += len(z) + 1
    return "\n".join(zeilen).rstrip() + "\n" + KUERZUNG


def sha256(pfad):
    h = hashlib.sha256()
    with open(pfad, "rb") as f:
        for stueck in iter(lambda: f.read(1024 * 1024), b""):
            h.update(stueck)
    return h.hexdigest()


def main():
    a = argparse.ArgumentParser(description=__doc__.split("\n\n")[0])
    a.add_argument("--fassung", required=True)
    a.add_argument("--datum", required=True, help="JJJJ-MM-TT")
    a.add_argument("--neuerungen", required=True, type=Path)
    a.add_argument("--ordner", required=True, type=Path)
    a.add_argument("--aus", required=True, type=Path)
    a.add_argument("--alle", action="store_true", help="jedes der fünf Systeme muss ein Paket haben")
    args = a.parse_args()

    if not SEMVER.fullmatch(args.fassung):
        abbruch(f"„{args.fassung}“ ist keine Fassung nach SemVer.")
    try:
        datetime.date.fromisoformat(args.datum)
    except ValueError:
        abbruch(f"„{args.datum}“ ist kein Tag (JJJJ-MM-TT).")
    if not re.fullmatch(r"\d{4}-\d{2}-\d{2}", args.datum):
        abbruch(f"„{args.datum}“ ist kein Tag (JJJJ-MM-TT).")

    pakete = [p for p in sorted(args.ordner.iterdir()) if p.is_file()]
    dateien = {}
    for system, endung in SYSTEME.items():
        passend = [p for p in pakete if p.name.lower().endswith(endung)]
        if len(passend) > 1:
            abbruch(f"Für {system} liegen mehrere Pakete im Ordner: {[p.name for p in passend]}")
        if not passend:
            if args.alle:
                abbruch(f"Für {system} fehlt ein Paket (*{endung}).")
            continue
        p = passend[0]
        if not dateiname_gueltig(p.name):
            abbruch(f"„{p.name}“ ist kein erlaubter Dateiname (A–Z a–z 0–9 . _ - +, höchstens 200 Zeichen).")
        groesse = p.stat().st_size
        if not 1 <= groesse <= PAKET_MAX:
            abbruch(f"„{p.name}“ hat {groesse} Bytes.")
        dateien[system] = {"datei": p.name, "groesse": groesse, "sha256": sha256(p)}
    if not dateien:
        abbruch("Im Ordner liegt kein Paket.")

    manifest = {
        "format": 1,
        "produkt": "publisher",
        "fassung": args.fassung,
        "datum": args.datum,
        "neuerungen": {"de": neuerungen_kuerzen(args.neuerungen.read_text(encoding="utf-8"))},
        "dateien": dateien,
    }
    roh = (json.dumps(manifest, ensure_ascii=False, indent=2) + "\n").encode("utf-8")
    if len(roh) > MANIFEST_MAX:
        abbruch(f"Das Manifest hat {len(roh)} Bytes; erlaubt sind {MANIFEST_MAX}.")
    args.aus.write_bytes(roh)
    for system, e in dateien.items():
        print(f"{system}: {e['datei']} ({e['groesse']} Bytes, {e['sha256']})")


if __name__ == "__main__":
    main()
