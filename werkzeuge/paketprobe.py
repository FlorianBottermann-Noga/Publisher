"""Paketprobe (docs/UMBAU.md › 12.5, Schritt 2): ein gebautes Installationspaket so prüfen, wie es
ausgeliefert wird.

1. Inhalt: Im Paket steckt kein Prüfserver (keine Datei mit „pruefserver“ im Namen), Oberfläche und
   Themes sind dabei, und das Programm enthält den echten Paketschlüssel, aber nicht den
   Testschlüssel aus vertrauen/test/ (AGENTS.md › Prüfen, docs/UPDATES.md). Unter Linux meldet der
   Starter Publisher als Programm für Word-Dokumente und verwandte an.
2. Mit --starten: installieren, starten und prüfen, dass das laufende Programm mit allen seinen
   Kindprozessen (Web-Engine) keinen Netzwerkanschluss offen hat, weder TCP im Zustand LISTEN noch
   ein gebundenes UDP (AGENTS.md, Regel 6 „Kein offener Port“). Startet das Programm nicht oder
   endet es vorzeitig, ist die Probe rot.
3. Mit --starten ein zweiter Lauf mit den Variablen, mit denen ein anderes Programm die Web-Engine
   fernsteuern wollte (WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS=--remote-debugging-port=9222,
   WEBKIT_INSPECTOR_SERVER=127.0.0.1:9222, WEBKIT_INSPECTOR_HTTP_SERVER=127.0.0.1:9223,
   TAURI_WEBVIEW_AUTOMATION=true): Auch dann ist kein Anschluss offen, und an 9222 und 9223
   antwortet niemand. Publisher entfernt diese Variablen, bevor die Web-Engine startet
   (`fremde_steuerung_entfernen` in werkstatt/src/main.rs, docs/SICHERHEIT.md 10).

Nur für die CI: Unter Windows und Linux installiert die Probe das Paket für das ganze System. Ohne
Bibliotheken außerhalb der Standardbibliothek; Aufruf mit `python3 -I`.

    python3 -I werkzeuge/paketprobe.py <paket> [--starten]
    python3 -I werkzeuge/paketprobe.py --trockenlauf

--trockenlauf prüft die Probe selbst, ohne Paket und ohne Publisher: Ein kleines Ersatzprogramm in
einem eigenen Ordner läuft einmal wie Publisher (öffnet nichts) und einmal so, als folgte es der
Variablen (öffnet den Port). Das erste muss die Probe bestehen, das zweite nicht.
"""

import argparse
import base64
import json
import os
import plistlib
import re
import shutil
import signal
import socket
import subprocess
import sys
import tempfile
import time
from pathlib import Path

WURZEL = Path(__file__).resolve().parent.parent
# So lange darf das Programm brauchen, bis es seine Werkstatt geöffnet hat (Sperrdatei da), und danach
# noch einmal, bis die Web-Engine die Oberfläche geladen hat (auf den Rechnern der CI beim ersten Start
# unter Windows meist 5 bis 12 Sekunden).
START_FRIST = 90
# Erst danach zählt der Nachlauf, damit auch die Web-Engine und die ersten Hintergrundaufgaben
# (Updates prüfen erst nach 30 Sekunden und nur mit Adresse) ihre Anschlüsse öffnen könnten. Ab dem
# Öffnen der Werkstatt gezählt, bliebe einer langsam startenden Web-Engine kaum Zeit dafür.
NACHLAUF = 20
# Die Ports, auf denen eine ferngesteuerte Web-Engine lauschen würde (Chromium und WebKitGTK nehmen
# 9222 üblicherweise; WEBKIT_INSPECTOR_HTTP_SERVER den nächsten).
FERN_PORT = 9222


def fernsteuerung(port):
    """Die Variablen, mit denen ein anderes Programm die Web-Engine fernsteuern wollte."""
    return {
        "WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS": f"--remote-debugging-port={port}",
        "WEBKIT_INSPECTOR_SERVER": f"127.0.0.1:{port}",
        "WEBKIT_INSPECTOR_HTTP_SERVER": f"127.0.0.1:{port + 1}",
        "TAURI_WEBVIEW_AUTOMATION": "true",
    }


def port_offen(port):
    """Antwortet jemand an 127.0.0.1:port?"""
    with socket.socket(socket.AF_INET, socket.SOCK_STREAM) as s:
        s.settimeout(1)
        return s.connect_ex(("127.0.0.1", port)) == 0


def fehler(text):
    print(f"::error::{text}", flush=True)
    return text


def schluessel_base64(pfad):
    """Die Base64-Zeile eines PEM-Schlüssels, so wie `include_str!` sie ins Programm bringt."""
    zeilen = [z.strip() for z in pfad.read_text(encoding="utf-8").splitlines()]
    anfang = zeilen.index("-----BEGIN PUBLIC KEY-----")
    ende = zeilen.index("-----END PUBLIC KEY-----")
    b64 = "".join(zeilen[anfang + 1:ende])
    roh = base64.b64decode(b64, validate=True)
    return b64.encode("ascii"), roh[-32:]


def programm_pruefen(programm, dateien):
    """Inhalt des Pakets: Schlüssel im Programm, kein Prüfserver, Oberfläche und Themes dabei."""
    probleme = []
    daten = Path(programm).read_bytes()
    echt_b64, _ = schluessel_base64(WURZEL / "vertrauen" / "paketschluessel.pub")
    test_b64, test_roh = schluessel_base64(WURZEL / "vertrauen" / "test" / "paketschluessel-test.pub")
    if echt_b64 not in daten:
        probleme.append(fehler(f"{programm}: Der echte Paketschlüssel (vertrauen/paketschluessel.pub) fehlt im Programm."))
    if test_b64 in daten or test_roh in daten:
        probleme.append(fehler(f"{programm}: Das Programm enthält den Testschlüssel aus vertrauen/test/."))
    namen = [str(d).replace("\\", "/") for d in dateien]
    pruefserver = [n for n in namen if "pruefserver" in n.lower()]
    if pruefserver:
        probleme.append(fehler(f"Der Prüfserver steckt im Paket: {pruefserver}"))
    for teil in ("oberflaeche/backend/index.html", "themes/"):
        if not any(teil in n for n in namen):
            probleme.append(fehler(f"Im Paket fehlt {teil}"))
    # Die Lizenztexte der Rust-Bibliotheken (werkzeuge/lizenztexte.py), nicht der Platzhalter.
    lizenzen = [Path(d) for d in dateien if Path(d).name == "LIZENZTEXTE.txt"]
    if len(lizenzen) != 1:
        probleme.append(fehler(f"Im Paket liegt nicht genau eine LIZENZTEXTE.txt: {lizenzen}"))
    else:
        text = lizenzen[0].read_text(encoding="utf-8", errors="replace")
        if "PLATZHALTER-LIZENZTEXTE" in text or "Text 1 von" not in text:
            probleme.append(fehler("LIZENZTEXTE.txt ist der Platzhalter aus dem Repository; werkzeuge/lizenztexte.py lief nicht."))
    print(f"Programm {programm}: {len(daten)} Bytes, {len(namen)} Dateien im Paket geprüft.", flush=True)
    return probleme


def update_pruefen(dateien):
    """Ohne diese Datei fragt Linux nicht nach dem Passwort, und Publisher kann sich nicht selbst aktualisieren."""
    name = "com.slowautomatics.publisher.policy"
    soll = (WURZEL / "werkstatt" / "linux" / name).read_bytes()
    da = [Path(d) for d in dateien if str(d).endswith(f"/usr/share/polkit-1/actions/{name}")]
    if len(da) != 1 or da[0].read_bytes() != soll:
        return [fehler(f"Die Erlaubnis für das Installieren von Updates fehlt im Paket oder ist eine andere: {da}")]
    return []


def dokumente_pruefen(dateien):
    """Der Starter meldet jeden Typ aus der Einstellung an und nimmt Dokumente im Aufruf entgegen (%F).
    Nur so steht Publisher unter „Öffnen mit“ und lässt sich als Standard wählen."""
    starter = [Path(d) for d in dateien if Path(d).suffix == ".desktop"]
    if len(starter) != 1:
        return [fehler(f"Im Paket liegt nicht genau ein Starter (.desktop): {starter}")]
    eintraege = dict(z.split("=", 1) for z in starter[0].read_text(encoding="utf-8").splitlines() if "=" in z)
    soll = {a["mimeType"] for a in json.loads((WURZEL / "werkstatt" / "tauri.linux.conf.json").read_text(encoding="utf-8"))["bundle"]["fileAssociations"]}
    probleme = []
    fehlt = soll - set(eintraege.get("MimeType", "").split(";"))
    if fehlt:
        probleme.append(fehler(f"Der Starter meldet diese Dokumente nicht an: {sorted(fehlt)}"))
    if eintraege.get("Exec") != "publisher %F":
        probleme.append(fehler(f"Der Starter nimmt keine Dokumente entgegen: Exec={eintraege.get('Exec')}"))
    return probleme


def alle_dateien(ordner):
    return [p for p in Path(ordner).rglob("*") if p.is_file()]


# --- Auspacken und installieren -----------------------------------------------------------------

def windows_installieren(paket):
    """NSIS still installieren (für das ganze System, docs/INSTALLATION.md) und das Programm finden."""
    subprocess.run([str(paket), "/S"], check=True, timeout=600)
    ordner = Path(os.environ.get("ProgramW6432") or os.environ["ProgramFiles"]) / "Publisher"
    for _ in range(60):
        exe = [p for p in ordner.glob("*.exe") if p.name.lower() not in ("uninstall.exe",)]
        if exe:
            return exe[0], alle_dateien(ordner), ordner
        time.sleep(1)
    raise SystemExit(fehler(f"Nach der Installation liegt kein Programm in {ordner}"))


def macos_auspacken(paket):
    """Die .dmg einhängen, Publisher.app in einen eigenen Ordner kopieren und das Programm finden."""
    # Aufgelöst: Der Zwischenordner liegt unter /var, und /var ist auf macOS ein Symlink auf
    # /private/var. Ein Programmpfad über einen Symlink lässt Tauri nicht gelten (StartingBinary),
    # Publisher fände dann seine Ressourcen nicht („unknown path“). Installiert liegt es in
    # /Applications, ohne Symlink.
    ziel = Path(tempfile.mkdtemp(prefix="paketprobe-")).resolve()
    punkt = Path(tempfile.mkdtemp(prefix="paketprobe-dmg-"))
    subprocess.run(["hdiutil", "attach", "-nobrowse", "-readonly", "-mountpoint", str(punkt), str(paket)], check=True, timeout=300)
    try:
        apps = list(punkt.glob("*.app"))
        if len(apps) != 1:
            raise SystemExit(fehler(f"In der .dmg liegt nicht genau ein Programm: {apps}"))
        subprocess.run(["ditto", str(apps[0]), str(ziel / apps[0].name)], check=True, timeout=300)
    finally:
        subprocess.run(["hdiutil", "detach", str(punkt)], check=False, timeout=120)
    app = ziel / apps[0].name
    # Ohne Signatur von Apple (F2), aber ad hoc versiegelt (tauri.conf.json, signingIdentity „-“):
    # Ist das Bündel nicht ganz versiegelt, meldet macOS ein geladenes Programm als „beschädigt“,
    # und auf dem Apple-Chip läuft es gar nicht.
    pruefung = subprocess.run(["codesign", "--verify", "--deep", "--strict", "--verbose=2", str(app)], capture_output=True, text=True, timeout=300)
    if pruefung.returncode != 0:
        raise SystemExit(fehler(f"Das Programm ist nicht vollständig versiegelt: {pruefung.stderr.strip()}"))
    info = plistlib.loads((app / "Contents" / "Info.plist").read_bytes())
    return app / "Contents" / "MacOS" / info["CFBundleExecutable"], alle_dateien(app), app


def deb_installieren(paket):
    """Das .deb mit seinen Abhängigkeiten installieren und das Programm in /usr/bin finden."""
    name = subprocess.run(["dpkg-deb", "-f", str(paket), "Package"], check=True, capture_output=True, text=True).stdout.strip()
    subprocess.run(["sudo", "apt-get", "install", "-y", "-q", str(Path(paket).resolve())], check=True, timeout=900)
    dateien = [Path(z) for z in subprocess.run(["dpkg", "-L", name], check=True, capture_output=True, text=True).stdout.splitlines()]
    dateien = [d for d in dateien if d.is_file()]
    programme = [d for d in dateien if d.parent == Path("/usr/bin")]
    if len(programme) != 1:
        raise SystemExit(fehler(f"Das Paket {name} legt nicht genau ein Programm nach /usr/bin: {programme}"))
    return programme[0], dateien, None


def rpm_inhalt(paket):
    """Nur der Inhalt (das Programm ist dasselbe wie im .deb): Dateien auflisten und das Programm auspacken."""
    if not all(shutil.which(w) for w in ("rpm", "rpm2cpio", "cpio")):
        raise SystemExit(fehler("rpm, rpm2cpio und cpio fehlen (apt-get install rpm rpm2cpio cpio)"))
    ziel = Path(tempfile.mkdtemp(prefix="paketprobe-rpm-"))
    # Erst die Prüfsummen von Kopf und Inhalt (das Paket ist nicht signiert, F2).
    k = subprocess.run(["rpm", "-K", "--nosignature", str(Path(paket).resolve())], capture_output=True, text=True)
    if k.returncode != 0 or "digests OK" not in k.stdout:
        raise SystemExit(fehler(f"Die Prüfsummen des rpm stimmen nicht: {(k.stdout + k.stderr).strip()}"))
    # Der Rückgabewert von rpm2cpio sagt hier nichts: Das Bauwerkzeug (rpm-rs) schreibt keine
    # Archivgröße in den Kopf, und rpm2cpio vergleicht die ausgepackten Bytes mit ihr. Ob der Inhalt
    # ganz ist, sagen die Prüfsummen oben und cpio.
    cpio = subprocess.run(["rpm2cpio", str(Path(paket).resolve())], capture_output=True).stdout
    if not cpio:
        raise SystemExit(fehler("rpm2cpio gibt keinen Inhalt aus."))
    subprocess.run(["cpio", "-idm", "--quiet"], input=cpio, cwd=ziel, check=True)
    dateien = alle_dateien(ziel)
    programme = [d for d in dateien if d.parent == ziel / "usr" / "bin"]
    if len(programme) != 1:
        raise SystemExit(fehler(f"Das rpm legt nicht genau ein Programm nach /usr/bin: {programme}"))
    return programme[0], dateien, None


# --- Starten und Anschlüsse prüfen --------------------------------------------------------------

def werkstatt_wurzel():
    """Wo die Werkstatt ihre Wurzel anlegt (werkstatt/src/main.rs, `oeffnen`)."""
    if sys.platform == "win32":
        return Path(os.environ["LOCALAPPDATA"]) / "Publisher"
    if sys.platform == "darwin":
        return Path.home() / "Library" / "Application Support" / "Publisher"
    daten = os.environ.get("XDG_DATA_HOME") or str(Path.home() / ".local" / "share")
    return Path(daten) / "publisher"


def prozesse():
    """{pid: (ppid, name)} aller Prozesse."""
    alle = {}
    if sys.platform == "win32":
        befehl = ["powershell", "-NoProfile", "-Command",
                  "Get-CimInstance Win32_Process | ForEach-Object { \"$($_.ProcessId) $($_.ParentProcessId) $($_.Name)\" }"]
    else:
        befehl = ["ps", "-A", "-o", "pid=", "-o", "ppid=", "-o", "comm="]
    for zeile in subprocess.run(befehl, check=True, capture_output=True, text=True).stdout.splitlines():
        teile = zeile.split(None, 2)
        if len(teile) >= 2 and teile[0].isdigit() and teile[1].isdigit():
            alle[int(teile[0])] = (int(teile[1]), teile[2] if len(teile) > 2 else "")
    return alle


def befehlszeile(pid):
    """Die Befehlszeile eines Prozesses (bei der Web-Engine steht dort `--type=…`), zur Erklärung
    eines Fundes; leer, wenn sie sich nicht lesen lässt."""
    if sys.platform == "win32":
        befehl = ["powershell", "-NoProfile", "-Command", f"(Get-CimInstance Win32_Process -Filter 'ProcessId={int(pid)}').CommandLine"]
    else:
        befehl = ["ps", "-o", "args=", "-p", str(int(pid))]
    try:
        return subprocess.run(befehl, capture_output=True, text=True, timeout=60).stdout.strip()
    except (OSError, subprocess.SubprocessError):
        return ""


# Diese Zeile schreibt Publisher (PUBLISHER_LOG=info), sobald seine Oberfläche über das eigene
# Protokoll eine Anfrage an den Kern gestellt hat (werkstatt/src/main.rs, `bedienen`).
OBERFLAECHE_LAEUFT = "Oberfläche: erste Anfrage über das eigene Protokoll"


def oberflaeche_laeuft(ausgabe_datei):
    return OBERFLAECHE_LAEUFT in ausgabe_datei.read_bytes().decode("utf-8", "replace")


def nachkommen(wurzel_pid):
    alle = prozesse()
    menge = {wurzel_pid}
    neu = True
    while neu:
        neu = False
        for pid, (ppid, _) in alle.items():
            if ppid in menge and pid not in menge:
                menge.add(pid)
                neu = True
    return {pid: alle.get(pid, (0, "?"))[1] for pid in menge}


def offene_anschluesse():
    """[(pid, art, adresse)] für TCP im Zustand LISTEN und gebundenes UDP, je System mit seinem Werkzeug."""
    gefunden = []
    if sys.platform == "win32":
        aus = subprocess.run(["netstat", "-ano"], check=True, capture_output=True, text=True).stdout
        for z in aus.splitlines():
            t = z.split()
            # Den Zustand schreibt netstat in der Sprache des Systems („ABHÖREN“); ein lauschender
            # Anschluss hat aber immer die Gegenstelle 0.0.0.0:0 oder [::]:0.
            lauscht = len(t) == 5 and (t[3] == "LISTENING" or t[2] in ("0.0.0.0:0", "[::]:0"))
            if lauscht and t[0] == "TCP" and t[4].isdigit():
                gefunden.append((int(t[4]), "TCP", t[1]))
            elif len(t) == 4 and t[0] == "UDP" and t[3].isdigit():
                gefunden.append((int(t[3]), "UDP", t[1]))
    elif sys.platform == "darwin":
        for art, args in (("TCP", ["-iTCP", "-sTCP:LISTEN"]), ("UDP", ["-iUDP"])):
            aus = subprocess.run(["lsof", "-nP", *args], capture_output=True, text=True).stdout
            for z in aus.splitlines()[1:]:
                t = z.split()
                if len(t) >= 9 and t[1].isdigit():
                    gefunden.append((int(t[1]), art, t[8]))
    else:
        aus = subprocess.run(["ss", "-H", "-tulnp"], check=True, capture_output=True, text=True).stdout
        for z in aus.splitlines():
            t = z.split()
            for pid in re.findall(r"pid=(\d+)", z):
                gefunden.append((int(pid), t[0].upper(), t[4] if len(t) > 4 else "?"))
    return gefunden


def starten(befehl, umgebung, ausgabe):
    """Startet das Programm als eigene Prozessgruppe; seine Ausgabe geht in eine Datei (eine volle
    Pipe hielte es an)."""
    if sys.platform == "win32":
        return subprocess.Popen(befehl, env=umgebung, stdout=ausgabe, stderr=subprocess.STDOUT,
                                creationflags=subprocess.CREATE_NEW_PROCESS_GROUP)
    return subprocess.Popen(befehl, env=umgebung, stdout=ausgabe, stderr=subprocess.STDOUT,
                            start_new_session=True)


def beenden(p, pids):
    if p.poll() is not None:
        return
    if sys.platform == "win32":
        subprocess.run(["taskkill", "/PID", str(p.pid), "/T", "/F"], check=False, capture_output=True)
    else:
        try:
            os.killpg(p.pid, signal.SIGKILL)
        except ProcessLookupError:
            pass
        for pid in pids:
            try:
                os.kill(pid, signal.SIGKILL)
            except (ProcessLookupError, PermissionError):
                pass
    try:
        p.wait(timeout=30)
    except subprocess.TimeoutExpired:
        pass


def laufen_lassen(befehl, wurzel, fern_port=None, nachlauf=NACHLAUF, anzeige=True):
    """Startet das Programm (`befehl`), wartet auf die geöffnete Werkstatt in `wurzel` und prüft die
    Anschlüsse. Mit `fern_port` stehen die Variablen aus `fernsteuerung` in seiner Umgebung, und an
    diesem Port und dem nächsten darf danach niemand antworten. Mit `anzeige` (das echte Programm)
    muss außerdem seine Oberfläche geladen haben: Eine Web-Engine, die gar nichts lädt, öffnete
    auch keinen Anschluss, und die Probe sagte nichts."""
    probleme = []
    umgebung = dict(os.environ)
    umgebung["PUBLISHER_LOG"] = "info"
    fern_ports = (fern_port, fern_port + 1) if fern_port else ()
    if fern_port:
        umgebung.update(fernsteuerung(fern_port))
        belegt = [port for port in fern_ports if port_offen(port)]
        if belegt:
            return [fehler(f"Port {belegt} ist schon vor dem Start belegt; so sagte die Probe nichts.")]
    # Die Sperre eines früheren Laufs bliebe liegen und täuschte eine geöffnete Werkstatt vor.
    sperre = wurzel / "werkstatt.sperre"
    try:
        sperre.unlink(missing_ok=True)
    except OSError as e:
        return [fehler(f"Die Sperre {sperre} lässt sich nicht entfernen ({e}); läuft Publisher noch?")]
    xvfb = None
    if anzeige and sys.platform.startswith("linux"):
        # Eigener X-Server ohne TCP, damit nur Publisher und seine Web-Engine Kinder dieser Probe sind.
        xvfb = subprocess.Popen(["Xvfb", ":97", "-nolisten", "tcp", "-screen", "0", "1280x800x24"],
                                stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL, start_new_session=True)
        umgebung["DISPLAY"] = ":97"
        time.sleep(2)
    # Eine eigene Datei, die sich während des Laufs lesen lässt, ohne die Schreibstelle des
    # Programms zu verschieben.
    ausgabe_ordner = Path(tempfile.mkdtemp(prefix="paketprobe-ausgabe-"))
    ausgabe_datei = ausgabe_ordner / "ausgabe.txt"
    ausgabe = open(ausgabe_datei, "wb")
    p = starten(befehl, umgebung, ausgabe)
    pids = {}
    try:
        frist = time.monotonic() + START_FRIST
        while time.monotonic() < frist and p.poll() is None and not sperre.exists():
            time.sleep(1)
        if p.poll() is not None:
            probleme.append(fehler(f"Publisher hat sich vorzeitig beendet (Code {p.returncode})."))
        elif not sperre.exists():
            probleme.append(fehler(f"Publisher hat nach {START_FRIST} Sekunden keine Werkstatt geöffnet ({sperre} fehlt)."))
        else:
            print(f"Werkstatt geöffnet: {sperre.parent}", flush=True)
            geladen = False
            if anzeige:
                beginn = time.monotonic()
                while not (geladen := oberflaeche_laeuft(ausgabe_datei)) and time.monotonic() - beginn < START_FRIST and p.poll() is None:
                    time.sleep(0.5)
                if geladen:
                    print(f"Die Oberfläche hat nach {time.monotonic() - beginn:.0f} Sekunden geladen und fragt den Kern über das eigene Protokoll.", flush=True)
                else:
                    probleme.append(fehler(f"Die Oberfläche hat nach {time.monotonic() - beginn:.0f} Sekunden nichts beim Kern angefragt; lädt die Web-Engine sie nicht?"))
            time.sleep(nachlauf)
            if p.poll() is not None:
                probleme.append(fehler(f"Publisher hat sich nach dem Start beendet (Code {p.returncode})."))
            pids = nachkommen(p.pid)
            print("Prozesse der Probe: " + ", ".join(f"{pid} {name}" for pid, name in sorted(pids.items())), flush=True)
            offen = [(pid, art, adr) for pid, art, adr in offene_anschluesse() if pid in pids]
            for pid, art, adr in offen:
                probleme.append(fehler(f"Offener Anschluss: {art} {adr} von {pid} {pids.get(pid, '')} (AGENTS.md, Regel 6)"))
                zeile = befehlszeile(pid)
                if zeile:
                    print(f"Befehlszeile von {pid}: {zeile[:1500]}", flush=True)
            if not offen:
                print("Kein offener Anschluss: weder TCP LISTEN noch gebundenes UDP.", flush=True)
            for port in fern_ports:
                if port_offen(port):
                    probleme.append(fehler(f"An 127.0.0.1:{port} antwortet jemand: Die Web-Engine folgt den Variablen zur Fernsteuerung."))
            if fern_ports and not probleme:
                print(f"Mit den Variablen zur Fernsteuerung: an {fern_ports[0]} und {fern_ports[1]} antwortet niemand.", flush=True)
    finally:
        beenden(p, pids)
        if xvfb is not None:
            beenden(xvfb, {})
        ausgabe.close()
        text = ausgabe_datei.read_bytes().decode("utf-8", "replace")
        shutil.rmtree(ausgabe_ordner, ignore_errors=True)
        if text.strip():
            print("::group::Ausgabe von Publisher\n" + text[-20000:] + "\n::endgroup::", flush=True)
    return probleme


# --- Trockenlauf ---------------------------------------------------------------------------------

ERSATZ = """
import os, re, socket, sys, time
from pathlib import Path
wurzel, art = Path(sys.argv[1]), sys.argv[2]
wurzel.mkdir(parents=True, exist_ok=True)
offen = []
if art == "folgsam":
    m = re.search(r"--remote-debugging-port=(\\d+)", os.environ.get("WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS", ""))
    if m:
        s = socket.socket()
        s.bind(("127.0.0.1", int(m.group(1))))
        s.listen()
        offen.append(s)
(wurzel / "werkstatt.sperre").write_text("")
time.sleep(600)
"""


def freier_port():
    """Ein Port, auf dem gerade niemand lauscht, mit einem freien danach."""
    for _ in range(20):
        with socket.socket() as s:
            s.bind(("127.0.0.1", 0))
            port = s.getsockname()[1]
        if port < 65535 and not port_offen(port) and not port_offen(port + 1):
            return port
    raise SystemExit(fehler("Kein freier Port für den Trockenlauf."))


def trockenlauf():
    """Prüft die Probe mit einem Ersatzprogramm: „still“ wie Publisher (die Probe besteht), „folgsam“
    wie eine Web-Engine, die der Variablen folgt (die Probe muss scheitern)."""
    ordner = Path(tempfile.mkdtemp(prefix="paketprobe-trocken-"))
    skript = ordner / "programm" / "ersatz.py"
    skript.parent.mkdir()
    skript.write_text(ERSATZ, encoding="utf-8")
    port = freier_port()
    ergebnis = {}
    try:
        for art in ("still", "folgsam"):
            print(f"--- Trockenlauf: {art} (Port {port})", flush=True)
            befehl = [sys.executable, "-I", str(skript), str(ordner / art), art]
            ergebnis[art] = laufen_lassen(befehl, ordner / art, fern_port=port, nachlauf=2, anzeige=False)
    finally:
        shutil.rmtree(ordner, ignore_errors=True)
    if ergebnis["still"] or not ergebnis["folgsam"]:
        print(f"Trockenlauf: Die Probe unterscheidet nicht (still: {ergebnis['still']}, folgsam: {ergebnis['folgsam']}).", flush=True)
        sys.exit(1)
    print("Trockenlauf: still bestanden, folgsam erkannt. Die Probe greift.", flush=True)


def main():
    a = argparse.ArgumentParser(description=__doc__.split("\n\n")[0])
    a.add_argument("paket", type=Path, nargs="?")
    a.add_argument("--starten", action="store_true", help="installieren, starten und die Anschlüsse prüfen")
    a.add_argument("--trockenlauf", action="store_true", help="die Probe selbst prüfen, ohne Paket")
    args = a.parse_args()
    if args.trockenlauf:
        return trockenlauf()
    paket = args.paket
    if paket is None:
        a.error("Es fehlt das Paket.")
    if not paket.is_file() or paket.stat().st_size == 0:
        raise SystemExit(fehler(f"{paket} fehlt oder ist leer"))
    name = paket.name.lower()
    if name.endswith("-setup.exe"):
        programm, dateien, _ = windows_installieren(paket)
    elif name.endswith(".dmg"):
        programm, dateien, _ = macos_auspacken(paket)
    elif name.endswith(".deb"):
        programm, dateien, _ = deb_installieren(paket)
    elif name.endswith(".rpm"):
        if args.starten:
            raise SystemExit(fehler("Ein .rpm prüft die Probe nur auf seinen Inhalt (ohne --starten)."))
        programm, dateien, _ = rpm_inhalt(paket)
    else:
        raise SystemExit(fehler(f"Unbekannte Paketart: {paket.name}"))
    probleme = programm_pruefen(programm, dateien)
    if name.endswith((".deb", ".rpm")):
        probleme += dokumente_pruefen(dateien) + update_pruefen(dateien)
    if args.starten and not probleme:
        probleme += laufen_lassen([str(programm)], werkstatt_wurzel())
        if not probleme:
            print("--- Zweiter Lauf mit den Variablen zur Fernsteuerung", flush=True)
            probleme += laufen_lassen([str(programm)], werkstatt_wurzel(), fern_port=FERN_PORT)
    if probleme:
        print(f"Paketprobe {paket.name}: {len(probleme)} Problem(e).", flush=True)
        sys.exit(1)
    print(f"Paketprobe {paket.name}: bestanden.", flush=True)


if __name__ == "__main__":
    main()
