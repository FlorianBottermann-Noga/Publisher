#!/bin/sh
# Publisher unter Linux installieren oder aktualisieren (64 Bit; Debian, Ubuntu, Linux Mint, Fedora):
#
#   curl -fsSL https://raw.githubusercontent.com/FlorianBottermann-Noga/Publisher/main/installieren.sh | sh
#
# Holt das Manifest der neuesten Fassung, prüft seine Signatur mit dem Paketschlüssel von
# SlowAutomatics, lädt das Paket dieses Systems, vergleicht seine Prüfsumme und übergibt es erst
# dann der Paketverwaltung (docs/INSTALLATION.md). Passt etwas nicht, wird nichts installiert.
# Keine Umgebungsvariable ändert Quelle oder Schlüssel; geprüft von werkzeuge/installationsprobe.py.
set -eu

QUELLE="https://github.com/FlorianBottermann-Noga/Publisher/releases/latest/download"
PROTOKOLL="=https"
SCHLUESSEL="MCowBQYDK2VwAyEAezhsAUfGLbwmVB9sqaEtwNLhIoEAsijFrC9m1G0D+gY="
ANLEITUNG="https://github.com/FlorianBottermann-Noga/Publisher/blob/main/docs/INSTALLATION.md"

abbruch() {
  printf '\nPublisher wurde nicht installiert. %s\nAnleitung: %s\n' "$1" "$ANLEITUNG" >&2
  exit 1
}

als_root() {
  if [ "$(id -u)" -eq 0 ]; then "$@"; else sudo "$@"; fi
}

# Hält gerade eine andere Installation die Sperre von apt? Die Meldung steht in der Sprache des Systems,
# der Pfad der Sperre darin ist überall derselbe.
apt_belegt() {
  case "$(als_root apt-get check 2>&1)" in
    */var/lib/dpkg/lock*) return 0 ;;
    *) return 1 ;;
  esac
}

# Übergibt der Paketverwaltung ein Paket, mit Namen oder als Datei. Auf einem neuen Rechner läuft oft noch
# das erste Systemupdate; dann wartet der Befehl, statt abzubrechen.
einspielen() {
  if [ "$art" = rpm ]; then
    als_root dnf install -y "$1" # dnf wartet von selbst
    return
  fi
  # Erst das Passwort, damit sudo sichtbar fragt; danach still nachsehen.
  als_root true || return 1
  if apt_belegt; then
    echo "Linux installiert gerade noch etwas anderes, oft ein Systemupdate. Publisher wartet, bis das fertig ist, höchstens 10 Minuten …"
    als_root apt-get -qq -o DPkg::Lock::Timeout=600 check 2>/dev/null || ! apt_belegt ||
      abbruch "Linux installiert noch immer etwas anderes. Warte, bis es fertig ist, oder starte den Rechner neu. Führe dann denselben Befehl noch einmal aus."
  fi
  # Frische Paketlisten für das, was Publisher vom System braucht; eine fremde Quelle, die gerade nicht
  # antwortet, hält das nicht auf.
  als_root apt-get update -q >/dev/null 2>&1 || true
  als_root apt-get -o DPkg::Lock::Timeout=600 install -y "$1"
}

laden() {
  curl -fsSL --proto "$PROTOKOLL" --proto-redir "$PROTOKOLL" --retry 2 -o "$ordner/$1" "$QUELLE/$1"
}

# Alles in einer Funktion, aufgerufen in der letzten Zeile: Bricht der Abruf des Skripts mittendrin
# ab, führt die Shell nichts davon aus.
installieren() {
  [ "$(uname -s)" = "Linux" ] || abbruch "Dieser Befehl ist für Linux."
  [ "$(uname -m)" = "x86_64" ] || abbruch "Publisher gibt es für Linux nur für 64-Bit-Rechner mit Intel oder AMD (x86_64)."
  if command -v apt-get >/dev/null 2>&1; then art=deb
  elif command -v dnf >/dev/null 2>&1; then art=rpm
  else abbruch "Dieses Linux hat weder apt noch dnf."
  fi
  command -v curl >/dev/null 2>&1 || abbruch "Es fehlt das Programm curl."
  [ "$(id -u)" -eq 0 ] || command -v sudo >/dev/null 2>&1 || abbruch "Es fehlt das Programm sudo. Starte den Befehl als root."

  echo "Publisher ist kostenlos und Open Source (GPL 3)."
  if ! command -v openssl >/dev/null 2>&1; then
    echo "OpenSSL prüft gleich die Signatur und wird dafür installiert …"
    einspielen openssl || abbruch "OpenSSL ließ sich nicht installieren; der Grund steht darüber."
  fi
  case "$(openssl version)" in
    "OpenSSL "[3-9].*) ;;
    *) abbruch "Zum Prüfen der Signatur braucht es OpenSSL 3.0 oder neuer." ;;
  esac

  ordner=$(mktemp -d)
  trap 'rm -rf "$ordner"' EXIT
  # Die Paketverwaltung liest das Paket mit einem eigenen Benutzer.
  chmod 755 "$ordner"

  echo "Suche die neueste Fassung …"
  { laden werkstatt.json && laden werkstatt.json.sig; } || abbruch "Die neueste Fassung ließ sich nicht laden. Bist du mit dem Internet verbunden?"
  printf -- '-----BEGIN PUBLIC KEY-----\n%s\n-----END PUBLIC KEY-----\n' "$SCHLUESSEL" > "$ordner/paketschluessel.pub"
  openssl pkeyutl -verify -pubin -inkey "$ordner/paketschluessel.pub" -rawin \
    -in "$ordner/werkstatt.json" -sigfile "$ordner/werkstatt.json.sig" >/dev/null 2>&1 ||
    abbruch "Die Signatur stimmt nicht. Die Dateien sind nicht von SlowAutomatics oder wurden verändert."

  # Erst jetzt zählt der Inhalt. Eintrag dieses Systems: {"datei": "…", "groesse": …, "sha256": "…"}
  eintrag=$(tr -d '\r\n' < "$ordner/werkstatt.json" | sed -n "s/.*\"linux-x86_64-$art\": *{\([^}]*\)}.*/\1/p")
  datei=$(printf '%s\n' "$eintrag" | sed -n 's/.*"datei": *"\([^"]*\)".*/\1/p')
  summe=$(printf '%s\n' "$eintrag" | sed -n 's/.*"sha256": *"\([0-9a-f]*\)".*/\1/p')
  case "$datei" in
    "" | .* | *[!A-Za-z0-9._+-]*) abbruch "Für dieses System nennt die neueste Fassung kein Paket." ;;
  esac
  [ "${#summe}" -eq 64 ] || abbruch "Für dieses System nennt die neueste Fassung kein Paket."

  echo "Lade $datei …"
  laden "$datei" || abbruch "Das Paket ließ sich nicht laden. Versuche es noch einmal."
  [ "$(sha256sum "$ordner/$datei" | cut -d ' ' -f 1)" = "$summe" ] ||
    abbruch "Die Prüfsumme des Pakets stimmt nicht. Versuche es noch einmal."

  echo "Signatur und Prüfsumme stimmen. Installiere (dafür fragt Linux nach deinem Passwort) …"
  einspielen "$ordner/$datei" || abbruch "Die Paketverwaltung hat abgebrochen; der Grund steht darüber."
  printf '\nFertig. Publisher steht im Programmmenü. Lief es schon, starte es neu.\n'
  echo "Zum Aktualisieren führst du denselben Befehl später noch einmal aus."
}

installieren
