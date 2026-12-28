"""Schreibt LIZENZTEXTE.txt: die Lizenztexte mit Urhebervermerken aller Rust-Bibliotheken, die in der
Werkstatt für ein System mitkommen. MIT, BSD, Apache-2.0 und ihre Verwandten verlangen, dass diese
Texte jeder weitergegebenen Kopie beiliegen, auch einem fertigen Programm; DRITTANBIETER.md nennt nur
Paket und Lizenz.

Gesammelt wird aus den Quellen, die Cargo für den Bau geladen hat: je Paket die Dateien LICENSE*,
LICENCE*, COPYING*, COPYRIGHT*, NOTICE*, UNLICENSE und der Ordner LICENSES/, dazu `license-file` aus
den Angaben des Pakets. Gleiche Texte stehen einmal, mit allen Paketen, für die sie gelten.

Manche Pakete bringen keinen Lizenztext mit. Für sie gilt der Standardtext der Lizenz, die
DRITTANBIETER.md für sie nennt (bei „A OR B“ die erste aus VORZUG), aus werkzeuge/lizenzen/ (MIT ohne
Urheberzeile aus serde, Apache-2.0 aus serde, MPL-2.0 aus cssparser). Bei MIT kommt die Urheberzeile aus
den Angaben des Pakets (`authors`, sonst „die Urheber von <paket>“ mit der Quelle). Für eine andere
Lizenz ohne mitgelieferten Text bricht das Skript ab.

    cargo fetch --locked --target <ziel>
    python3 -I werkzeuge/lizenztexte.py --ziel <ziel> --aus LIZENZTEXTE.txt

Läuft in pakete.yml vor dem Bau; tauri.conf.json legt die Datei jedem Paket bei. Im Repository liegt nur
ein Platzhalter (MARKE), den die Paketprobe in keinem Paket duldet.
"""

import argparse
import hashlib
import json
import re
import subprocess
import sys
from pathlib import Path

WURZEL = Path(__file__).resolve().parent.parent
MARKE = "PLATZHALTER-LIZENZTEXTE"
NAMEN = re.compile(r"(licen[cs]e|copying|copyright|notice|unlicense)([-._].*)?", re.IGNORECASE)
TEXT_MAX = 256 * 1024
STANDARD = WURZEL / "werkzeuge" / "lizenzen"
# Wie DRITTANBIETER.md (werkzeuge/drittanbieter.sh): Bei „A OR B“ gilt die erste aus dieser Liste.
VORZUG = ["MIT", "Apache-2.0", "BSD-3-Clause", "BSD-2-Clause", "ISC", "Zlib", "0BSD", "Unicode-3.0", "BSL-1.0", "CDLA-Permissive-2.0", "MPL-2.0", "Unlicense", "CC0-1.0"]


def abbruch(text):
    print(f"Fehler: {text}", file=sys.stderr)
    sys.exit(1)


def metadaten(ziel, manifest):
    befehl = ["cargo", "metadata", "--format-version", "1", "--locked", "--filter-platform", ziel, "--manifest-path", str(manifest)]
    return json.loads(subprocess.run(befehl, check=True, capture_output=True, text=True, encoding="utf-8").stdout)


def mitgeliefert(daten):
    """Pakete mit Quelle (keine eigenen), die als normale Abhängigkeit eines Mitglieds mitkommen."""
    alle = {p["id"]: p for p in daten["packages"]}
    knoten = {n["id"]: n for n in daten["resolve"]["nodes"]}
    gesehen, stapel = set(), list(daten["workspace_members"])
    while stapel:
        i = stapel.pop()
        for d in knoten[i]["deps"]:
            arten = {k.get("kind") for k in d.get("dep_kinds", [])}
            if None in arten and d["pkg"] not in gesehen:
                gesehen.add(d["pkg"])
                stapel.append(d["pkg"])
    return sorted((alle[i] for i in gesehen if alle[i].get("source") is not None), key=lambda p: (p["name"], p["version"]))


def lizenzdateien(paket):
    ordner = Path(paket["manifest_path"]).parent
    if not ordner.is_dir():
        abbruch(f"Die Quellen von {paket['name']} {paket['version']} fehlen ({ordner}); vorher `cargo fetch --locked --target <ziel>`.")
    dateien = {p for p in ordner.iterdir() if p.is_file() and NAMEN.fullmatch(p.name)}
    for unter in ("LICENSES", "licenses"):
        if (ordner / unter).is_dir():
            dateien |= {p for p in (ordner / unter).iterdir() if p.is_file()}
    if paket.get("license_file"):
        p = (ordner / paket["license_file"]).resolve()
        if p.is_file() and ordner.resolve() in p.parents:
            dateien.add(p)
    return sorted(dateien, key=lambda p: str(p.relative_to(ordner)).lower()), ordner


def text_lesen(pfad):
    if pfad.stat().st_size > TEXT_MAX:
        abbruch(f"{pfad} ist größer als {TEXT_MAX} Bytes.")
    text = pfad.read_bytes().decode("utf-8", errors="replace").replace("\r\n", "\n").replace("\r", "\n")
    text = "".join(c for c in text if c in "\n\t" or not (ord(c) < 32 or 0x7F <= ord(c) <= 0x9F))
    return "\n".join(z.rstrip() for z in text.strip("\n").split("\n"))


def standardtext(paket):
    """Der Standardtext für ein Paket ohne eigenen Lizenztext, mit einem Vorsatz, woher er stammt."""
    ausdruck = (paket.get("license") or "").replace("/", " OR ").replace("(", " ").replace(")", " ")
    if " AND " in ausdruck or " WITH " in ausdruck:
        abbruch(f"{paket['name']} {paket['version']}: „{paket.get('license')}“ ohne mitgelieferten Text.")
    zur_wahl = [x.strip() for x in ausdruck.split(" OR ") if x.strip()]
    lizenz = next((x for x in VORZUG if x in zur_wahl), None)
    if lizenz not in ("MIT", "Apache-2.0", "MPL-2.0"):
        abbruch(f"{paket['name']} {paket['version']}: kein Lizenztext im Paket und kein Standardtext für „{paket.get('license')}“.")
    quelle = paket.get("repository") or paket.get("homepage") or "crates.io"
    text = text_lesen(STANDARD / f"{lizenz}.txt")
    vorsatz = f"Das Paket bringt keinen Lizenztext mit. Es steht unter {lizenz}; Quelle: {quelle}."
    if lizenz == "MIT":
        urheber = ", ".join(re.sub(r"\s*<[^>]*>", "", a).strip() for a in paket.get("authors") or []) or f"die Urheber von {paket['name']}"
        text = f"Copyright (c) {urheber}\n\n{text}"
    return f"{vorsatz}\n\n{text}", f"Standardtext {lizenz}"


def main():
    a = argparse.ArgumentParser(description=__doc__.split("\n\n")[0])
    a.add_argument("--ziel", required=True, help="Zielsystem, etwa x86_64-pc-windows-msvc")
    a.add_argument("--aus", required=True, type=Path)
    a.add_argument("--manifest-path", type=Path, default=WURZEL / "Cargo.toml")
    args = a.parse_args()

    pakete = mitgeliefert(metadaten(args.ziel, args.manifest_path))
    texte, ohne = {}, []
    for p in pakete:
        dateien, ordner = lizenzdateien(p)
        funde = [(text_lesen(d), d.relative_to(ordner).as_posix()) for d in dateien]
        funde = [(t, n) for t, n in funde if t]
        if not funde:
            funde = [standardtext(p)]
            ohne.append(p["name"])
        for text, name in funde:
            kennung = hashlib.sha256(" ".join(text.split()).encode("utf-8")).hexdigest()
            eintrag = texte.setdefault(kennung, {"text": text, "pakete": []})
            eintrag["pakete"].append(f"{p['name']} {p['version']} ({name})")

    gruppen = sorted(texte.values(), key=lambda e: sorted(e["pakete"])[0].lower())
    trenner = "=" * 78
    aus = [
        "Lizenztexte der Rust-Bibliotheken in SlowAutomatics Publisher",
        f"Zielsystem: {args.ziel}. {len(pakete)} Pakete, {len(gruppen)} verschiedene Texte.",
        "",
        "Erzeugt mit werkzeuge/lizenztexte.py aus Cargo.lock und den Quellen der Pakete. Welche",
        "Lizenz für ein Paket gilt, wenn es mehrere zur Wahl stellt, steht in DRITTANBIETER.md.",
        "Die Schriften und Symbole der Oberfläche haben ihren Lizenztext neben den Dateien",
        "(oberflaeche/gemeinsam/). SQLite ist gemeinfrei (https://sqlite.org/copyright.html).",
    ]
    for n, e in enumerate(gruppen, 1):
        aus += ["", trenner, f"Text {n} von {len(gruppen)}, gilt für:"]
        aus += [f"  {x}" for x in sorted(e["pakete"], key=str.lower)]
        aus += ["-" * 78, e["text"]]
    args.aus.write_text("\n".join(aus) + "\n", encoding="utf-8", newline="\n")
    print(f"{args.aus}: {len(pakete)} Pakete, {len(gruppen)} Texte, {args.aus.stat().st_size} Bytes.")
    if ohne:
        print(f"Mit Standardtext (kein Lizenztext im Paket): {', '.join(ohne)}")


if __name__ == "__main__":
    main()
