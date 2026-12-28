#!/usr/bin/env bash
# Gibt den Abschnitt „## <fassung>“ aus NEUERUNGEN.md aus (ohne Überschrift und führende
# Leerzeilen). Publisher zeigt ihn unter Einstellungen › Betrieb › Updates; die Veröffentlichung
# übernimmt ihn ins Update-Paket und in die Releases.
#
# Aufruf:  werkzeuge/neuerungen.sh [<fassung>]      (ohne Angabe: die Fassung aus Cargo.toml)
#          werkzeuge/neuerungen.sh <fassung> <datei> (etwa erweiterungen/<name>/NEUERUNGEN.md einer App)
#
# Fehlt der Abschnitt oder ist er leer, bricht das Skript mit Exitcode 1 ab: Ein Update ohne
# Hinweise soll nicht gebaut werden. „Prüfen“ ruft es für die Fassung aus Cargo.toml auf, damit
# das schon vor dem Merge auffällt.
set -euo pipefail

wurzel=$(cd "$(dirname "$0")/.." && pwd)
fassung=${1:-$(sed -n 's/^version = "\(.*\)"/\1/p' "$wurzel/Cargo.toml" | head -n 1)}
fassung=${fassung#v}
datei=${2:-$wurzel/NEUERUNGEN.md}
if [ -z "$fassung" ]; then
  echo "Fehler: keine Fassung angegeben und keine in Cargo.toml gefunden." >&2
  exit 1
fi
[ -f "$datei" ] || { echo "Fehler: $datei fehlt." >&2; exit 1; }

text=$(awk -v f="$fassung" '/^## /{an = ($2 == f); next} an' "$datei" | sed -e '/./,$!d')
# Nur Leerzeilen zählen als leer.
if [ -z "$(printf '%s' "$text" | tr -d '[:space:]')" ]; then
  echo "Fehler: $(basename "$datei") hat keinen Abschnitt „## $fassung“ mit Inhalt." >&2
  exit 1
fi
printf '%s\n' "$text"
