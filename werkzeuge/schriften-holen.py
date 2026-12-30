#!/usr/bin/env python3
"""Holt die Schriften der Website in das Repository (Website › Aussehen › Farben und Schrift).

    python3 -I werkzeuge/schriften-holen.py            holen und Dateien schreiben
    python3 -I werkzeuge/schriften-holen.py --pruefen  nur prüfen: Liegt alles da, was der Katalog nennt?

Die Schriften liegen bei Publisher und kommen von dort auf den Webspace. Weder Publisher noch eine Website
aus Publisher ruft je Google Fonts oder einen anderen fremden Server auf (AGENTS.md › Sicherheitsregeln 3).
Dieses Werkzeug läuft nur von Hand, wenn eine Schrift dazukommt oder eine neue Fassung bekommt.

Quelle sind die Pakete `@fontsource-variable/…` der npm-Registry: dieselben Dateien, die Google Fonts
ausliefert, mit fester Fassung und Prüfsumme. Es wird nichts verändert, nur ausgewählt (Lateinisch und
Lateinisch erweitert). Nur Schriften unter der SIL Open Font License 1.1 ohne „Reserved Font Name“: Bei
denen dürfen auch verkleinerte Fassungen den Namen tragen.

Geschrieben werden, alle unter oberflaeche/gemeinsam/:
  schriften/<id>-<teil>-<achse>-<lage>.woff2   die Dateien
  schriften/LIZENZ-<id>.txt                    der Lizenztext mit dem Urhebervermerk
  schriften/katalog.json                       der Katalog (Quelle für src/website/schriften.rs)
  stil/schriften.css                           dieselben Schriften für die Oberfläche
"""
import base64
import hashlib
import io
import json
import pathlib
import re
import sys
import tarfile
import urllib.request

WURZEL = pathlib.Path(__file__).resolve().parent.parent
ZIEL = WURZEL / "oberflaeche" / "gemeinsam" / "schriften"
STIL = WURZEL / "oberflaeche" / "gemeinsam" / "stil" / "schriften.css"
TEILE = ("latin-ext", "latin")  # Browser nehmen die letzte passende Regel; „latin“ steht darum zuletzt.

# id, Name, Art (sans, serif: Überschriften und Text; titel: nur Überschriften), Ersatz bis zum Laden,
# Achse (wght; opsz: mit optischen Größen, wo sie den Charakter ausmachen), Größe in Prozent (gleicht
# Schriften mit kleinen Buchstaben aus, size-adjust), Fassung und Prüfsumme des Pakets.
SCHRIFTEN = [
    ("inter", "Inter", "sans", "sans", "wght", 100, "6.0.2", "sha512-uAlj+iKhhJb1UCISBoaEvsUrZXHK/ku2MP63EB9jTkODXic6Huob0PSAkXhWLuGEN7Ug5lpjDtGF/T56ku3tNA=="),
    ("dm-sans", "DM Sans", "sans", "sans", "wght", 100, "6.0.2", "sha512-YUmSt85eXsQp4d9QtHAVQcXWaPfL9YSSTeF2P1wIcBJZ6XbcczKXuif+/r8tW7IFpk7hgtbugrqCRNv5160fFA=="),
    ("figtree", "Figtree", "sans", "sans", "wght", 100, "6.0.1", "sha512-F85BdAajd8zdEcFGm+98Po8N64bls9ME7SfFD+YJzi983zN0Kzps5r8oiQTqpq5hmOHMVIet4wKMUwpPVtzUiw=="),
    ("hanken-grotesk", "Hanken Grotesk", "sans", "sans", "wght", 100, "6.0.2", "sha512-+Gfh8xjP4Tn5gUDwGA10Bi/eA15Wr31ywQFbDasXr15nxsHOnLVivy6BghXwZvsNLNP+L2t4HVSi4igkV0nxdA=="),
    ("instrument-sans", "Instrument Sans", "sans", "sans", "wght", 100, "6.0.1", "sha512-ocgEPLQhB7DOhRef2dcpiYK53HbBRkQHb7FAEpQFsJYyzqiFUzeKQoynfO0wMUUlgY9iRV3blS8AzhKXQWXacA=="),
    ("montserrat", "Montserrat", "sans", "sans", "wght", 100, "6.0.2", "sha512-wZyTUO/f89LlCxYGyTeRG51fHI1m8wc6rQHMnxHRZbpndT+3F7jp2gNCYxQXYUixxomFjV4oon7G9ZPRiM1doA=="),
    ("nunito-sans", "Nunito Sans", "sans", "sans", "wght", 102, "6.0.2", "sha512-Xc5PmdwAFX85y5vWPNwBERvmb8bbNpo9Ln5dLzytUUU1PN106IshrEih45aRahM9DdsnF8X2+Nom666LWgQpdw=="),
    ("open-sans", "Open Sans", "sans", "sans", "wght", 100, "6.0.2", "sha512-RIFfs2pNp6IEMdZPE+IGYaLseOPw2quN1HqcTc70Z5H1GBSykE3QahsikrPMKJUYx3lZrbztGWEPAZz5PZHM4Q=="),
    ("work-sans", "Work Sans", "sans", "sans", "wght", 100, "6.0.2", "sha512-s4Z9VONPszVPUZCZSSPEgjS59aXqfNEAAsJbdk4EkS7tAD109X/LQFuf5Drdi8/M4CItRx92MIb3Eo/RYwd74Q=="),
    ("atkinson-hyperlegible-next", "Atkinson Hyperlegible Next", "sans", "sans", "wght", 102, "6.0.1", "sha512-otWIsmqLws0zFW/rWBAbwx4O12u3w+Q9qqY8O63YOGrmVGxJ02bdqBLsbxsI4L6jZdq8tbd+9XwxB56tr8/QaA=="),
    ("literata", "Literata", "serif", "serif", "wght", 100, "6.0.3", "sha512-WEN+d/U9qlnGgQKlkqvzsGt8/g597AjN5rz2zWXiFykJFkqBV3yndy9kJjsE/o7BgU6mqcikxcv9/wrtIuZJ9A=="),
    ("newsreader", "Newsreader", "serif", "serif", "opsz", 108, "6.0.3", "sha512-Fnlorab32O2xWW3mfOSOHkgKdWSNQiXZmtFu6gSnStET/n8AdLNe0VV7SJOj84xpqExI7WJj33VZlrgkv3IO9A=="),
    ("eb-garamond", "EB Garamond", "serif", "serif", "wght", 114, "6.0.2", "sha512-uUvd8sj8zhO2TimzlLRN1AacoS2MBf0n/A4TJ9t6zpay4XZUa3Q3Zar96ugekM6wAch0YJ2JYhwSvhp9GbUllw=="),
    ("vollkorn", "Vollkorn", "serif", "serif", "wght", 105, "6.0.2", "sha512-G2srJyfxJQUSMBlP5tiEF4KmOFcYebK1b3s7FoTCJNGXpcIhOV9I6wXcAFnmgY3ueRnhXesL54PPQ22yBgWoqw=="),
    ("libre-caslon-text", "Libre Caslon Text", "serif", "serif", "wght", 95, "6.0.1", "sha512-ZiaIvo/8fuiuLF/Vc4JTdy432CoV/8ifkHp2BMK3ZHAJmlnIf2ExakR8Ku8S7aVG8aLMrQd4+OgkHVTWOg3Kaw=="),
    ("aleo", "Aleo", "serif", "serif", "wght", 100, "6.0.2", "sha512-bOStW1TSppQCVN5QQlTeFLdj0FoT4olsWtgWvMkHVmcLwssF9e8e+oKP+eCStoc7LN6tAfpYxPSgkfUn8IxVxw=="),
    ("fraunces", "Fraunces", "titel", "serif", "opsz", 100, "6.0.3", "sha512-7FDBqTuk3bvI0sSIMpTalWKRHuJQNdjKIdb7Sxq4lbS6CFOnNm85P/Mr+7ly+GRq3EpNZmXo2+uyf+wcf/SNew=="),
    ("playfair", "Playfair", "titel", "serif", "opsz", 112, "6.0.3", "sha512-tbaeonmtdRGsXyC+XQNa1cD+VsYjQiK88OWNm77pNMQ3sQNQe9MVnwy5K/006ZcZQoHFrPKKYb8P6WtKWDqYEg=="),
    ("cormorant-garamond", "Cormorant Garamond", "titel", "serif", "wght", 114, "6.0.2", "sha512-tSnr65jjoqNBD+QL7pfouw439yol1bFlR/VZeXwjOnpvXadcMbUFXpfa6VfZKyrfxSbf1uc1fCwnuFsZ+kUbqw=="),
    ("bodoni-moda", "Bodoni Moda", "titel", "serif", "opsz", 104, "6.0.1", "sha512-UAfIw5UF2zgN5xoF18dmIuZvfz/sryhgNmPubrrKVnKTk1ofbvqX4OAeUhlDlqZdzhFqaR0t96cuzLTY+eBr9Q=="),
    ("space-grotesk", "Space Grotesk", "titel", "sans", "wght", 100, "6.0.2", "sha512-B/2qx6F1pzgXU4BMWgTbX/dM9Na5NVTta/TjmTIKgRxkKZ883tGG2FhjIWxUQzii2hbRK8pWeqRAhk0RDEif6w=="),
    ("bricolage-grotesque", "Bricolage Grotesque", "titel", "sans", "opsz", 100, "6.0.3", "sha512-vaPBb1TRsju5c9G6yrDN/ALR3qn3TTZYCl7SqBS0Z8kxi4Fok8N8UQWs6kPwExitAiYR+T6Mjz7RzxmQ2nUntg=="),
]


def paket(kennung, fassung, pruefsumme):
    """Das Paket als {Name: Bytes}, nur mit der festen Prüfsumme."""
    adresse = f"https://registry.npmjs.org/@fontsource-variable/{kennung}/-/{kennung}-{fassung}.tgz"
    with urllib.request.urlopen(adresse, timeout=60) as antwort:
        roh = antwort.read()
    ist = "sha512-" + base64.b64encode(hashlib.sha512(roh).digest()).decode()
    if ist != pruefsumme:
        sys.exit(f"{kennung} {fassung}: Prüfsumme {ist} statt {pruefsumme or '(keine)'}")
    with tarfile.open(fileobj=io.BytesIO(roh), mode="r:gz") as t:
        return {m.name.removeprefix("package/"): t.extractfile(m).read() for m in t if m.isfile()}


def regeln(css, kennung, achse, lage):
    """Je Teil (latin, latin-ext) Gewichte und Zeichenbereich aus dem Stylesheet des Pakets."""
    aus = {}
    for regel in re.findall(r"@font-face\s*{(.*?)}", css, re.S):
        name = re.search(rf"files/{re.escape(kennung)}-([a-z-]+)-{achse}-{lage}\.woff2", regel)
        if not name or name[1] not in TEILE:
            continue
        gewicht = re.search(r"font-weight:\s*(\d+) (\d+);", regel)
        bereich = re.search(r"unicode-range:\s*([^;]+);", regel)
        aus[name[1]] = ([int(gewicht[1]), int(gewicht[2])], re.sub(r"\s+", " ", bereich[1]).strip())
    return aus


def regel(s, lage, teil):
    """Eine @font-face-Regel für die Oberfläche; src/website/schriften.rs schreibt dieselbe für die Website."""
    groesse = "" if s["groesse"] == 100 else f" size-adjust: {s['groesse']}%;"
    return (
        f"@font-face {{ font-family: \"{s['name']}\"; font-style: {lage}; font-display: swap; font-weight: {s['gewicht'][0]} {s['gewicht'][1]};{groesse} "
        f"src: url(\"/admin/gemeinsam/schriften/{s['id']}-{teil}-{s['achse']}-{lage}.woff2\") format(\"woff2\"); unicode-range: {s['bereiche'][teil]}; }}"
    )


def lagen(s):
    return ("normal", "italic") if s["kursiv"] else ("normal",)


def holen():
    katalog = []
    for kennung, name, art, ersatz, achse, groesse, fassung, pruefsumme in SCHRIFTEN:
        p = paket(kennung, fassung, pruefsumme)
        lizenz = p["LICENSE"].decode("utf-8")
        vermerk = lizenz.splitlines()[0].strip()
        if "SIL OPEN FONT LICENSE Version 1.1" not in lizenz:
            sys.exit(f"{kennung}: nicht unter der SIL Open Font License 1.1")
        if "reserved font name" in vermerk.lower():
            sys.exit(f"{kennung}: mit „Reserved Font Name“, siehe oben")
        normal = regeln(p[f"{achse}.css" if achse == "opsz" else "index.css"].decode(), kennung, achse, "normal")
        kursiv = f"files/{kennung}-latin-{achse}-italic.woff2" in p
        s = {"id": kennung, "name": name, "art": art, "ersatz": ersatz, "achse": achse, "groesse": groesse, "gewicht": normal["latin"][0], "kursiv": kursiv,
             "lizenz": vermerk, "quelle": f"@fontsource-variable/{kennung} {fassung}", "bereiche": {t: normal[t][1] for t in TEILE}}
        for lage in lagen(s):
            for teil in TEILE:
                datei = f"{kennung}-{teil}-{achse}-{lage}.woff2"
                (ZIEL / datei).write_bytes(p[f"files/{datei}"])
        (ZIEL / f"LIZENZ-{kennung}.txt").write_text(lizenz, encoding="utf-8", newline="\n")
        katalog.append(s)
        print(f"{name}: {fassung}")
    (ZIEL / "katalog.json").write_text(json.dumps(katalog, ensure_ascii=False, indent=1) + "\n", encoding="utf-8", newline="\n")
    kopf = ("/* Publisher · die Schriften der Website für die Oberfläche (Auswahl und Blatt der Seiten).\n"
            " * Erzeugt von werkzeuge/schriften-holen.py aus schriften/katalog.json, nicht von Hand ändern. Die Web-Engine\n"
            " * lädt eine Schrift erst, wenn etwas sie zeigt, und immer aus Publisher selbst. */\n")
    STIL.write_text(kopf + "\n".join(regel(s, lage, teil) for s in katalog for lage in lagen(s) for teil in TEILE) + "\n", encoding="utf-8", newline="\n")


def pruefen():
    katalog = json.loads((ZIEL / "katalog.json").read_text(encoding="utf-8"))
    soll = {f"{s['id']}-{teil}-{s['achse']}-{lage}.woff2" for s in katalog for lage in lagen(s) for teil in TEILE}
    soll |= {f"LIZENZ-{s['id']}.txt" for s in katalog}
    eigene = {"katalog.json"} | {p.name for p in ZIEL.iterdir() if "source-serif-4" in p.name}
    ist = {p.name for p in ZIEL.iterdir() if p.is_file()}
    fehler = [f"fehlt: {n}" for n in sorted(soll - ist)] + [f"nicht im Katalog: {n}" for n in sorted(ist - soll - eigene)]
    if [s["id"] for s in katalog] != [s[0] for s in SCHRIFTEN]:
        fehler.append("katalog.json nennt andere Schriften als dieses Werkzeug")
    for f in fehler:
        print("✗ " + f, file=sys.stderr)
    if fehler:
        sys.exit(1)
    print(f"{len(katalog)} Schriften vollständig, {sum((ZIEL / n).stat().st_size for n in soll) / 1e6:.1f} MB")


if __name__ == "__main__":
    if "--pruefen" not in sys.argv:
        holen()
    pruefen()
