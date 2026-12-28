#!/usr/bin/env bash
# Startet einen frischen Prüfserver in einem leeren Ordner und spielt den Kernablauf im Browser
# durch (tests/oberflaeche/kern.py): Einrichtung, Schreiben, Bibliothek und Website-Entwurf, die
# Abnahme von Phase 1 (docs/UMBAU.md 12.1), dazu Webspace und Briefkasten gegen den Test-Webspace
# des Prüfservers (`--webspace`, Abnahme von Phase 3, 12.3; braucht PHP mit sodium) und dort Abgleich,
# Quarantäne und Sicherung (Abnahme von Phase 4, 12.4). Pflichtteil der CI („Prüfen“).
#
# Aufruf:  werkzeuge/browserablauf.sh <publisher-pruefserver> [Argumente für kern.py]
# Beispiel (lokal):
#   cargo build --features pruefserver --bin publisher-pruefserver
#   werkzeuge/browserablauf.sh target/debug/publisher-pruefserver
#   werkzeuge/browserablauf.sh target/debug/publisher-pruefserver --nur bibliothek
#   werkzeuge/browserablauf.sh target/debug/publisher-pruefserver --browser webkit
#
# Die Werkstatt liegt in einem neuen temporären Ordner; kern.py bekommt ihn mit `--ordner` und
# prüft auch die Dateien (der Wiederherstellungsschlüssel steht in keiner). Schlüssel kommen nur in
# den Arbeitsspeicher des Prüfservers, nie in den Schlüsselbund des Systems. Python mit Playwright
# nennt PUBLISHER_ABLAUF_PYTHON (Vorgabe python3), einen festen Port PUBLISHER_ABLAUF_PORT. Die
# Vorschau (eigene Herkunft) lauscht auf dem Port danach; beide müssen frei sein.
# Scheitert der Ablauf, zeigt das Skript das Ende des Serverprotokolls (nur Testdaten). Exitcode
# des Ablaufs.
set -euo pipefail

programm=${1:?Pfad zum publisher-pruefserver fehlt}
shift
wurzel=$(cd "$(dirname "$0")/.." && pwd)
python=${PUBLISHER_ABLAUF_PYTHON:-python3}
# Ein freier Port mit freiem Nachbarn (Vorschau), damit mehrere Abläufe nebeneinander laufen können.
frei() {
  "$python" -c '
import socket
for _ in range(50):
    a = socket.socket(); a.bind(("127.0.0.1", 0)); p = a.getsockname()[1]
    if p >= 65535: a.close(); continue
    b = socket.socket()
    try:
        b.bind(("127.0.0.1", p + 1))
    except OSError:
        a.close(); b.close(); continue
    print(p); break
'
}
port=${PUBLISHER_ABLAUF_PORT:-$(frei)}
# WebKit rüstet mit upgrade-insecure-requests auch http://127.0.0.1 auf (Chromium nicht); dort
# kommt die Vorschau über HTTPS (src/bin/pruefserver.rs). PUBLISHER_ABLAUF_VORSCHAU_HTTPS=1 erzwingt es.
vorschau=()
vorher=""
for a in "$@"; do
  if [ "$vorher" = "--browser" ] && [ "$a" = "webkit" ]; then vorschau=(--vorschau-https); fi
  vorher=$a
done
[ "${PUBLISHER_ABLAUF_VORSCHAU_HTTPS:-}" = "1" ] && vorschau=(--vorschau-https)
tmp=$(mktemp -d)
server=""

aufraeumen() {
  if [ -n "$server" ] && kill -0 "$server" 2>/dev/null; then
    kill "$server" 2>/dev/null || true
    wait "$server" 2>/dev/null || true
  fi
  rm -rf "$tmp"
}
trap aufraeumen EXIT

mkdir "$tmp/werkstatt"
(
  cd "$wurzel"
  PUBLISHER_LOG="${PUBLISHER_LOG:-info,sqlx=warn}" exec "$programm" "$tmp/werkstatt" "$port" --webspace "$tmp/webspace" ${vorschau[@]+"${vorschau[@]}"}
) >"$tmp/server.log" 2>&1 &
server=$!

bereit() { grep -q "bereit: http://127.0.0.1:$port/" "$tmp/server.log" 2>/dev/null; }
for _ in $(seq 1 120); do
  if bereit; then break; fi
  if ! kill -0 "$server" 2>/dev/null; then
    echo "Der Prüfserver ist beim Start beendet worden:" >&2
    tail -n 80 "$tmp/server.log" >&2
    exit 1
  fi
  sleep 0.5
done
if ! bereit; then
  echo "Der Prüfserver meldet sich nicht bereit:" >&2
  tail -n 80 "$tmp/server.log" >&2
  exit 1
fi

status=0
"$python" "$wurzel/tests/oberflaeche/kern.py" "http://127.0.0.1:$port" --ordner "$tmp/werkstatt" --webspace "$tmp/webspace" "$@" || status=$?
if [ "$status" -ne 0 ]; then
  echo "---- Ende des Serverprotokolls ----" >&2
  tail -n 120 "$tmp/server.log" >&2
fi
exit "$status"
