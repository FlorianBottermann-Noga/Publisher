#!/usr/bin/env bash
# Passt der private Paketschlüssel in der Umgebungsvariable PAKET_SIGNATURSCHLUESSEL zum öffentlichen
# Schlüssel im Repository (vertrauen/paketschluessel.pub)? Leitet aus dem privaten den öffentlichen ab
# und vergleicht beide. Signiert nichts und gibt vom privaten Schlüssel nichts aus. Läuft auf GitHub in
# der Umgebung `release` (paketschluessel.yml, veroeffentlichen.yml).
set -euo pipefail

wurzel=$(cd "$(dirname "$0")/.." && pwd)
if [ -z "${PAKET_SIGNATURSCHLUESSEL:-}" ]; then
  echo "::error::Das Secret PAKET_SIGNATURSCHLUESSEL fehlt in der Umgebung „release“ (Settings › Environments › release)."
  exit 1
fi
umask 077
ordner=$(mktemp -d "${RUNNER_TEMP:-/tmp}/paketschluessel.XXXXXX")
trap 'rm -rf "$ordner"' EXIT
printf '%s\n' "$PAKET_SIGNATURSCHLUESSEL" > "$ordner/schluessel.pem"
if ! aus_secret=$(openssl pkey -in "$ordner/schluessel.pem" -passin pass: -pubout 2>/dev/null); then
  echo "::error::Das Secret PAKET_SIGNATURSCHLUESSEL ist kein lesbarer privater Schlüssel. Es braucht den ganzen Inhalt der Datei mit den Zeilen BEGIN und END."
  exit 1
fi
aus_repository=$(openssl pkey -pubin -in "$wurzel/vertrauen/paketschluessel.pub" -pubout)
if [ "$aus_secret" != "$aus_repository" ]; then
  echo "::error::Das Secret PAKET_SIGNATURSCHLUESSEL passt nicht zu vertrauen/paketschluessel.pub."
  printf 'Öffentlicher Schlüssel aus dem Secret:\n%s\nim Repository:\n%s\n' "$aus_secret" "$aus_repository"
  exit 1
fi
echo "::notice::Das Secret passt zum öffentlichen Schlüssel im Repository."
