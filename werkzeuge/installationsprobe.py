"""Prüft die Installationsbefehle installieren.sh und installieren.ps1 (docs/INSTALLATION.md).

Das Skript des Systems kommt wie im Netz über einen Webserver, hier auf diesem Rechner, zusammen mit
Manifest, Signatur und Paket. Dafür ersetzt die Probe in einer Kopie genau Quelle, Protokoll und
Paketschlüssel (Testschlüssel aus vertrauen/test/); alles andere läuft, wie es ausgeliefert wird.

1. Ohne Angabe: Fälle, die scheitern müssen (veränderte, fremde, leere oder fehlende Signatur,
   verändertes oder fehlendes Paket, kein Eintrag für dieses System, ein Pfad statt eines Dateinamens).
   Installiert werden darf dabei nichts. Unter Linux stehen Ersatzprogramme für sudo, apt-get und dnf
   im Pfad, die nur mitschreiben; damit läuft dort auch der gute Fall für .deb und .rpm und der Fall,
   dass gerade eine andere Installation die Sperre von apt hält.
2. Mit --pakete <ordner>: dazu der gute Fall mit dem echten Paket aus dem Bau, das danach installiert
   ist (Pakete, Windows und Linux). Ein vorhandenes Publisher ersetzt die Probe.

    python3 -I werkzeuge/installationsprobe.py [--pakete dist]
"""

import argparse
import functools
import hashlib
import http.server
import json
import os
import shlex
import shutil
import subprocess
import sys
import tempfile
import threading
from pathlib import Path

WURZEL = Path(__file__).resolve().parent.parent
WINDOWS = sys.platform == "win32"
SKRIPT = "installieren.ps1" if WINDOWS else "installieren.sh"
QUELLE = "https://github.com/FlorianBottermann-Noga/Publisher/releases/latest/download"
NAMEN = {"windows-x86_64": "Publisher_9.9.9_x64-setup.exe", "linux-x86_64-deb": "Publisher_9.9.9_amd64.deb",
         "linux-x86_64-rpm": "Publisher-9.9.9-1.x86_64.rpm"}
# Nur ASCII: PowerShell 5.1 schreibt Umlaute in der Zeichentabelle der Konsole.
SIGNATUR, SUMME, KEIN_PAKET = "Die Signatur stimmt nicht", "fsumme des Pakets stimmt nicht", "nennt die neueste Fassung kein Paket"
WARTET, NOCH_BELEGT = "Publisher wartet, bis das fertig ist", "Linux installiert noch immer etwas anderes"


def abbruch(text):
    print(f"Fehler: {text}", file=sys.stderr)
    sys.exit(1)


def schluessel(pfad):
    zeilen = [z.strip() for z in pfad.read_text(encoding="utf-8").splitlines()]
    return "".join(zeilen[zeilen.index("-----BEGIN PUBLIC KEY-----") + 1:zeilen.index("-----END PUBLIC KEY-----")])


class Server(http.server.ThreadingHTTPServer):
    daemon_threads = True

    def __init__(self, ordner):
        class Antwort(http.server.SimpleHTTPRequestHandler):
            # Wie raw.githubusercontent.com: UTF-8 angesagt, sonst liest PowerShell 5.1 Umlaute falsch.
            extensions_map = {"": "application/octet-stream", ".ps1": "text/plain; charset=utf-8", ".sh": "text/plain; charset=utf-8"}

            def log_message(self, *_):
                pass

        super().__init__(("127.0.0.1", 0), functools.partial(Antwort, directory=str(ordner)))
        threading.Thread(target=self.serve_forever, daemon=True).start()


def skript_kopieren(ziel, adresse):
    """Die Kopie mit Testquelle und Testschlüssel; jede Stelle muss genau einmal vorkommen."""
    text = (WURZEL / SKRIPT).read_text(encoding="utf-8")
    echt, test = schluessel(WURZEL / "vertrauen/paketschluessel.pub"), schluessel(WURZEL / "vertrauen/test/paketschluessel-test.pub")
    ersetzen = [(QUELLE, adresse), (echt, test)] + ([] if WINDOWS else [('PROTOKOLL="=https"', 'PROTOKOLL="=http"')])
    for alt, neu in ersetzen:
        if text.count(alt) != 1:
            abbruch(f"In {SKRIPT} steht {alt!r} {text.count(alt)}-mal statt einmal. Passt der Paketschlüssel zu vertrauen/paketschluessel.pub?")
        text = text.replace(alt, neu)
    (ziel / SKRIPT).write_text(text, encoding="utf-8", newline="\n")


def signieren(manifest, privat, ordner):
    (ordner / "roh").write_bytes(manifest)
    subprocess.run(["openssl", "pkeyutl", "-sign", "-inkey", str(privat), "-rawin", "-in", str(ordner / "roh"), "-out", str(ordner / "sig")], check=True)
    return (ordner / "sig").read_bytes()


def faelle(system, paket, inhalt, manifest, arbeit):
    """(Name, Änderung am guten Stand, erwartete Meldung); None entfernt eine Datei."""
    test = WURZEL / "vertrauen/test/paketschluessel-test.key"
    fremd = arbeit / "fremd.key"
    subprocess.run(["openssl", "genpkey", "-algorithm", "ed25519", "-out", str(fremd)], check=True)
    gut = json.dumps(manifest, ensure_ascii=False, indent=2).encode()
    neu = lambda m: (lambda roh: {"werkstatt.json": roh, "werkstatt.json.sig": signieren(roh, test, arbeit)})(json.dumps(m, ensure_ascii=False, indent=2).encode())
    eintrag = manifest["dateien"][system]
    andere = {k: v for k, v in manifest["dateien"].items() if k != system}
    return gut, neu, [
        ("Manifest nachträglich verändert", {"werkstatt.json": gut + b"\n"}, SIGNATUR),
        ("Signatur mit fremdem Schlüssel", {"werkstatt.json.sig": signieren(gut, fremd, arbeit)}, SIGNATUR),
        ("Signatur aus Nullen", {"werkstatt.json.sig": bytes(64)}, SIGNATUR),
        ("Signatur zu kurz", {"werkstatt.json.sig": b"x"}, SIGNATUR),
        ("Signatur fehlt", {"werkstatt.json.sig": None}, "laden"),
        ("Paket verändert", {paket: inhalt[:-1] + bytes([inhalt[-1] ^ 1])}, SUMME),
        ("Paket fehlt", {paket: None}, "laden"),
        ("Kein Eintrag für dieses System", neu({**manifest, "dateien": andere}), KEIN_PAKET),
        ("Pfad statt Dateiname", neu({**manifest, "dateien": {**andere, system: {**eintrag, "datei": "../" + paket}}}), KEIN_PAKET),
    ]


def ersatzprogramme(ordner, art):
    """sudo, apt-get oder dnf, die nur mitschreiben, was sie bekommen (und ob das Paket lesbar ist).

    Liegt neben dem Buch die Datei `belegt`, scheitert apt-get wie bei einer fremden Sperre, bis jemand mit
    Lock::Timeout wartet; ist sie nicht leer, hilft auch das Warten nicht."""
    pfad, buch = ordner / f"bin-{art}", ordner / f"buch-{art}"
    pfad.mkdir()
    # Nur eine Paketverwaltung ist zu finden, und zwar die Attrappe: Das Skript läuft in einer Shell mit
    # diesem Suchpfad, nur die einzelnen Werkzeuge bekommen den des Systems.
    (pfad / "sh").symlink_to("/bin/sh")
    werkzeuge = ("uname", "id", "curl", "openssl", "mktemp", "chmod", "rm", "tr", "sed", "sha256sum", "cut", "true")
    system = shlex.quote(os.environ["PATH"])
    verwaltung = "apt-get" if art == "deb" else "dnf"
    belegt = shlex.quote(str(ordner / "belegt"))
    sperre = (f'if [ -e {belegt} ]; then case "$*" in *Lock::Timeout=*) [ -s {belegt} ] || rm {belegt};; esac; fi\n'
              f'if [ -e {belegt} ]; then echo "E: Sperre /var/lib/dpkg/lock-frontend konnte nicht erlangt werden." >&2; exit 100; fi\n')
    for name, inhalt in (*((w, f'PATH={system} exec {w} "$@"') for w in werkzeuge), ("sudo", 'exec "$@"'),
                         (verwaltung, (sperre if art == "deb" else "") + f'for a; do case "$a" in /*) sha256sum "$a";; esac; done >> "{buch}"')):
        (pfad / name).write_text(f"#!/bin/sh\n{inhalt}\n")
        (pfad / name).chmod(0o755)
    return pfad, buch


def ausfuehren(adresse, pfad=None):
    umgebung = {**os.environ, **({"PATH": str(pfad)} if pfad else {})}
    if WINDOWS:
        befehl = ["powershell", "-NoProfile", "-ExecutionPolicy", "Bypass", "-Command", f"irm {adresse}/{SKRIPT} | iex; exit $LASTEXITCODE"]
    else:
        befehl = ["/bin/sh", "-c", f"curl -fsSL {adresse}/{SKRIPT} | sh"]
    lauf = subprocess.run(befehl, env=umgebung, stdin=subprocess.DEVNULL, stdout=subprocess.PIPE, stderr=subprocess.STDOUT, timeout=900)
    return lauf.returncode, lauf.stdout.decode("utf-8", "replace")


def programm():
    if WINDOWS:
        return Path(os.environ.get("ProgramW6432") or os.environ["ProgramFiles"]) / "Publisher" / "publisher.exe"
    return Path("/usr/bin/publisher")


def main():
    a = argparse.ArgumentParser(description=__doc__.split("\n\n")[0])
    a.add_argument("--pakete", type=Path, help="Ordner mit den gebauten Paketen: das echte installieren")
    pakete = a.parse_args().pakete
    if sys.platform == "darwin":
        abbruch("Für macOS gibt es keinen Installationsbefehl.")
    sys.stdout.reconfigure(encoding="utf-8")
    schlecht = 0

    def melden(ok, name, ausgabe):
        nonlocal schlecht
        print(f"{'ok    ' if ok else 'FALSCH'} {name}")
        if not ok:
            schlecht += 1
            print("       " + ausgabe.strip().replace("\n", "\n       "))

    with tempfile.TemporaryDirectory(prefix="installationsprobe-") as tmp:
        arbeit = Path(tmp)
        for system in ["windows-x86_64"] if WINDOWS else ["linux-x86_64-deb", "linux-x86_64-rpm"]:
            netz = arbeit / system
            netz.mkdir()
            server = Server(netz)
            adresse = f"http://127.0.0.1:{server.server_address[1]}"
            skript_kopieren(netz, adresse)
            paket, inhalt = NAMEN[system], os.urandom(200_000)
            dateien = {s: {"datei": n, "groesse": len(inhalt), "sha256": hashlib.sha256(inhalt).hexdigest()} for s, n in NAMEN.items()}
            manifest = {"format": 1, "produkt": "publisher", "fassung": "9.9.9", "datum": "2026-12-28", "neuerungen": {"de": "Probe „mit“ {Klammern}"}, "dateien": dateien}
            gut, neu, liste = faelle(system, paket, inhalt, manifest, arbeit)
            stand = {**neu(manifest), paket: inhalt}
            pfad, buch = (None, None) if WINDOWS else ersatzprogramme(arbeit, system.rsplit("-", 1)[1])
            vorher = programm().stat().st_mtime_ns if programm().exists() else None

            def bereitstellen(aenderung):
                for name, daten in {**stand, **aenderung}.items():
                    if daten is None:
                        (netz / name).unlink(missing_ok=True)
                    else:
                        (netz / name).write_bytes(daten)

            for name, aenderung, meldung in liste:
                bereitstellen(aenderung)
                code, ausgabe = ausfuehren(adresse, pfad)
                unberuehrt = (programm().stat().st_mtime_ns if programm().exists() else None) == vorher and not (buch and buch.exists())
                melden(code != 0 and meldung in ausgabe and "Publisher wurde nicht installiert" in ausgabe and unberuehrt, f"{system}: {name}", ausgabe)
            if not WINDOWS:
                bereitstellen({})
                code, ausgabe = ausfuehren(adresse, pfad)
                gebucht = buch.read_text() if buch.exists() else ""
                melden(code == 0 and dateien[system]["sha256"] in gebucht and paket in gebucht, f"{system}: gutes Paket kommt bei der Paketverwaltung an", ausgabe + gebucht)
            if system == "linux-x86_64-deb":
                melden(WARTET not in ausgabe, f"{system}: ohne fremde Sperre kein Warten", ausgabe)
                for name, inhalt_sperre, klappt in (("fremde Sperre, der Befehl wartet und installiert", "", True),
                                                    ("fremde Sperre bleibt, nichts wird installiert", "bleibt", False)):
                    buch.unlink(missing_ok=True)
                    (arbeit / "belegt").write_text(inhalt_sperre)
                    code, ausgabe = ausfuehren(adresse, pfad)
                    installiert = buch.exists() and dateien[system]["sha256"] in buch.read_text()
                    melden(WARTET in ausgabe and installiert == klappt and (code == 0) == klappt and (NOCH_BELEGT in ausgabe) != klappt, f"{system}: {name}", ausgabe)
                (arbeit / "belegt").unlink(missing_ok=True)

            if pakete and system != "linux-x86_64-rpm":
                echt = [p for p in pakete.iterdir() if p.name.endswith("-setup.exe" if WINDOWS else "_amd64.deb")]
                if len(echt) != 1:
                    abbruch(f"In {pakete} liegt nicht genau ein Paket für {system}.")
                fassung = next(z.split('"')[1] for z in (WURZEL / "Cargo.toml").read_text(encoding="utf-8").splitlines() if z.startswith("version"))
                (arbeit / "neuerungen.txt").write_text("- Probe\n", encoding="utf-8")
                subprocess.run([sys.executable, "-I", str(WURZEL / "werkzeuge/manifest-bauen.py"), "--fassung", fassung, "--datum", "2026-12-28",
                                "--neuerungen", str(arbeit / "neuerungen.txt"), "--ordner", str(pakete), "--aus", str(netz / "werkstatt.json")], check=True)
                (netz / "werkstatt.json.sig").write_bytes(signieren((netz / "werkstatt.json").read_bytes(), WURZEL / "vertrauen/test/paketschluessel-test.key", arbeit))
                shutil.copy(echt[0], netz / echt[0].name)
                # Weg, was schon installiert ist: Danach muss es vom Befehl kommen.
                if WINDOWS:
                    programm().unlink(missing_ok=True)
                elif programm().exists():
                    subprocess.run(["sudo", "apt-get", "remove", "-y", "-q", "publisher"], check=True, stdout=subprocess.DEVNULL)
                code, ausgabe = ausfuehren(adresse)
                melden(code == 0 and programm().exists(), f"{system}: {echt[0].name} mit dem Befehl installiert", ausgabe)
                code, ausgabe = ausfuehren(adresse)
                melden(code == 0 and programm().exists(), f"{system}: derselbe Befehl noch einmal", ausgabe)
            server.shutdown()
    if schlecht:
        abbruch(f"{schlecht} Fälle sind nicht, wie sie sein sollen.")
    print("Die Installationsbefehle prüfen, bevor sie installieren.")


if __name__ == "__main__":
    main()
