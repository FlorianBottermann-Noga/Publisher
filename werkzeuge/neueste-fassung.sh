#!/usr/bin/env bash
# Publisher (neueste Fassung) für Linux: holt den neuesten Stand eines Zweigs, baut die Werkstatt und
# startet sie. Gegenstück zu neueste-fassung.ps1 (Windows).
#
# Für die Entwicklung; wer Publisher nur nutzen will, nimmt installieren.sh. Nichts wird veröffentlicht: Quelle, Bau und Protokoll
# bleiben in ~/.local/share/publisher-test/.
#
#   Einmal einrichten:  bash neueste-fassung.sh --einrichten [--zweig <name>]
#   Starten:            bash neueste-fassung.sh [--zweig <name>]
#
# --einrichten installiert fehlende Werkzeuge (Pakete der Distribution mit sudo, Rust für den
# angemeldeten Benutzer), meldet bei Bedarf bei GitHub an (im Browser, mit dem Programm gh), holt das
# Repository und legt „Publisher (neueste Fassung)“ ins Programmmenü und auf den Desktop. Unterstützt
# sind die Systeme, für die es auch Pakete gibt: Ubuntu ab 22.04, Debian ab 12, Linux Mint und
# verwandte (apt) sowie Fedora und verwandte (dnf).
#
# Danach genügt ein Doppelklick: neuester Stand von GitHub, Bau (beim ersten Mal einige Minuten,
# danach meist unter einer Minute), Start. Publisher läuft unabhängig vom Fenster weiter; sein
# Protokoll steht in ~/.local/share/publisher-test/protokoll.txt.
#
# Der Entwicklungsbau hat einen eigenen Datenordner (~/.local/share/publisher-entwicklung/) und
# berührt die Daten eines installierten Publisher (~/.local/share/publisher/) nicht. Änderungen im
# Ordner quelle/ verwirft jeder Start.
# shellcheck disable=SC1111 # „…“ in Texten ist gewollt.
set -uo pipefail

REPOSITORY="https://github.com/FlorianBottermann-Noga/Publisher.git"
RUSTUP="https://static.rust-lang.org/rustup/rustup-init.sh"
DATEN="${XDG_DATA_HOME:-$HOME/.local/share}"
ORDNER="$DATEN/publisher-test"
QUELLE="$ORDNER/quelle"
PROGRAMM="$QUELLE/target/debug/publisher"
PROTOKOLL="$ORDNER/protokoll.txt"
NAME="Publisher (neueste Fassung)"
DATEI="publisher-neueste-fassung.desktop"
ZWEIG="main"
EINRICHTEN=""

# Zeigt den letzten Satz und hält das Fenster offen, wenn eines da ist.
ende() {
  local code=${2:-1} farbe=31
  [ "$code" = 0 ] && farbe=32
  if [ -t 1 ]; then printf '\n\033[%sm%s\033[0m\n' "$farbe" "$1"; else printf '\n%s\n' "$1"; fi
  [ -t 0 ] && read -r -p "Enter schließt dieses Fenster: " _
  exit "$code"
}

vorhanden() { command -v "$1" >/dev/null 2>&1; }

als_root() { if [ "$(id -u)" = 0 ]; then "$@"; else sudo "$@"; fi; }

# Installiert, was von den genannten Paketen fehlt (Namen je nach Paketverwaltung).
pakete() {
  local p fehlend=()
  if vorhanden apt-get; then
    for p in "$@"; do
      [ "$(dpkg-query -W -f '${db:Status-Status}' "$p" 2>/dev/null)" = installed ] || fehlend+=("$p")
    done
    [ ${#fehlend[@]} = 0 ] && return 0
    echo "Installiere: ${fehlend[*]}"
    als_root apt-get update -q && als_root apt-get install -y -q "${fehlend[@]}"
  else
    for p in "$@"; do rpm -q --quiet "$p" || fehlend+=("$p"); done
    [ ${#fehlend[@]} = 0 ] && return 0
    echo "Installiere: ${fehlend[*]}"
    als_root dnf install -y "${fehlend[@]}"
  fi
}

werkzeuge() {
  if vorhanden apt-get; then
    # Ubuntu führt manche Pakete in „universe“; auf dem Desktop ist die Quelle an.
    pakete git curl ca-certificates build-essential pkg-config xdg-user-dirs libglib2.0-bin \
      libwebkit2gtk-4.1-dev libayatana-appindicator3-dev libxdo-dev libssl-dev librsvg2-dev
  elif vorhanden dnf; then
    pakete git curl ca-certificates gcc gcc-c++ make pkgconf-pkg-config xdg-user-dirs glib2 \
      webkit2gtk4.1-devel libayatana-appindicator-gtk3-devel libxdo-devel openssl-devel librsvg2-devel
  else
    ende "Diese Einrichtung kennt nur apt (Ubuntu, Debian, Linux Mint) und dnf (Fedora)."
  fi || ende "Die Werkzeuge ließen sich nicht installieren (siehe oben)."
}

# Publisher legt Schlüssel in den Schlüsselbund des Systems (Secret Service). GNOME, Cinnamon und
# KDE bringen einen mit; fehlt er, kommt der von GNOME dazu.
schluesselbund() {
  vorhanden busctl || return 0
  local dienste
  dienste=$(busctl --user list --no-legend 2>/dev/null) || return 0
  grep -q '^org\.freedesktop\.secrets ' <<<"$dienste" && return 0
  pakete gnome-keyring || ende "Der Schlüsselbund (gnome-keyring) ließ sich nicht installieren."
  echo "Der Schlüsselbund ist neu: Melde dich einmal ab und wieder an, bevor du Publisher einrichtest."
}

# Die kleinste Fassung von Rust steht im Repository; die der Distribution ist oft älter.
rust_reicht() {
  local braucht hat
  vorhanden cargo || return 1
  braucht=$(sed -n 's/^rust-version = "\(.*\)"/\1/p' "$QUELLE/Cargo.toml" | head -n 1)
  hat=$(cd / && cargo --version 2>/dev/null | cut -d ' ' -f 2)
  [ -n "$hat" ] && [ "$(printf '%s\n%s\n' "$braucht" "$hat" | sort -V | head -n 1)" = "$braucht" ]
}

rust() {
  rust_reicht && return 0
  if vorhanden rustup; then
    echo "Aktualisiere Rust …"
    rustup toolchain install stable --profile minimal && rustup default stable
  else
    echo "Installiere Rust …"
    local skript
    skript=$(mktemp) || return 1
    # Fortschritt und Fehler kommen über stderr; auf stdout stehen nur Hinweise für Entwickler.
    curl --proto '=https' --tlsv1.2 -sSf -o "$skript" "$RUSTUP" &&
      sh "$skript" -y --profile minimal --default-toolchain stable --no-modify-path >/dev/null
    rm -f "$skript"
    hash -r
  fi
  rust_reicht || ende "Rust ließ sich nicht installieren (siehe oben)."
}

erreichbar() {
  GIT_TERMINAL_PROMPT=0 git ls-remote --exit-code "$REPOSITORY" "refs/heads/$ZWEIG" >/dev/null 2>&1
}

# Ist das Repository nicht öffentlich erreichbar, meldet gh im Browser an und gibt den Zugang an Git weiter.
anmelden() {
  local angaben=(--hostname github.com --web)
  erreichbar && return 0
  vorhanden gh || pakete gh ||
    ende "Das Programm gh für die Anmeldung bei GitHub ließ sich nicht installieren."
  # Ältere Fassungen (Ubuntu 22.04) kennen die Angabe nicht und fragen nach dem Protokoll: HTTPS.
  [[ $(gh auth login --help 2>/dev/null) == *--git-protocol* ]] && angaben+=(--git-protocol https)
  gh auth status --hostname github.com >/dev/null 2>&1 || gh auth login "${angaben[@]}" ||
    ende "Die Anmeldung bei GitHub hat nicht geklappt."
  gh auth setup-git --hostname github.com
  erreichbar || ende "Der Zweig $ZWEIG ist nicht erreichbar. Hat dein GitHub-Konto Zugang zum Repository?"
}

holen() {
  if [ ! -d "$QUELLE/.git" ]; then
    mkdir -p "$ORDNER"
    git clone --branch "$ZWEIG" "$REPOSITORY" "$QUELLE" ||
      ende "Das Repository ließ sich nicht holen. Bist du bei GitHub angemeldet?"
  fi
  cd "$QUELLE" || ende "Der Ordner $QUELLE fehlt."
  git fetch --quiet origin "$ZWEIG" ||
    ende "Der neueste Stand ließ sich nicht holen (Netz oder Anmeldung bei GitHub)."
  { git checkout --quiet --force -B "$ZWEIG" FETCH_HEAD && git reset --quiet --hard FETCH_HEAD; } ||
    ende "Der Stand ließ sich nicht auschecken."
}

# Ein Eintrag im Programmmenü und derselbe auf dem Desktop.
verknuepfen() {
  local desktop menue="$DATEN/applications"
  mkdir -p "$menue"
  cat >"$menue/$DATEI" <<EOF
[Desktop Entry]
Type=Application
Version=1.0
Name=$NAME
Comment=Neuesten Stand von $ZWEIG holen, bauen und starten
Exec=bash "$QUELLE/werkzeuge/neueste-fassung.sh" --zweig $ZWEIG
Path=$QUELLE
Icon=$QUELLE/werkstatt/icons/icon.png
Terminal=true
StartupNotify=false
Categories=Office;
EOF
  chmod +x "$menue/$DATEI"
  desktop=$(xdg-user-dir DESKTOP 2>/dev/null)
  if [ -z "$desktop" ] || [ "$desktop" = "$HOME" ] || [ ! -d "$desktop" ]; then
    ende "Fertig. „$NAME“ steht im Programmmenü." 0
  fi
  cp "$menue/$DATEI" "$desktop/$DATEI" && chmod +x "$desktop/$DATEI"
  # GNOME startet eine Verknüpfung auf dem Desktop nur, wenn sie als vertraut gilt.
  gio set "$desktop/$DATEI" metadata::trusted true 2>/dev/null
  ende "Fertig. „$NAME“ steht im Programmmenü und auf dem Desktop." 0
}

laeuft() {
  local p
  for p in $(pgrep -u "$(id -u)" -x publisher); do
    # Nach einem neuen Bau heißt das Ziel „… (deleted)“.
    case "$(readlink "/proc/$p/exe")" in "$PROGRAMM"*) return 0 ;; esac
  done
  return 1
}

starten() {
  laeuft && ende "$NAME läuft noch. Schließe ihn und starte erneut."
  holen
  echo "Stand: $(git log -1 --format='%h %s (%cd)' --date=format:'%d.%m.%Y %H:%M')"
  rust_reicht ||
    ende "Rust fehlt oder ist zu alt. Einmal neu einrichten: bash $QUELLE/werkzeuge/neueste-fassung.sh --einrichten"
  echo "Baue die Werkstatt …"
  cargo build --locked -p publisher-werkstatt || ende "Der Bau ist gescheitert (siehe oben)."
  # Eigene Sitzung: Publisher bleibt offen, wenn dieses Fenster zugeht.
  setsid "$PROGRAMM" >"$PROTOKOLL" 2>&1 </dev/null &
  local kind=$!
  for _ in 1 2 3 4 5 6; do
    sleep 0.5
    kill -0 "$kind" 2>/dev/null && continue
    tail -n 30 "$PROTOKOLL"
    ende "Publisher hat sich gleich wieder beendet (Protokoll: $PROTOKOLL)."
  done
  echo "Publisher läuft. Dieses Fenster kannst du schließen."
}

# Als Ganzes gelesen, bevor etwas läuft: holen() ersetzt auch diese Datei.
haupt() {
  while [ $# -gt 0 ]; do
    case "$1" in
      --einrichten) EINRICHTEN=1 ;;
      --zweig) ZWEIG=${2:?--zweig braucht einen Namen}; shift ;;
      *) ende "Unbekannte Angabe: $1" ;;
    esac
    shift
  done
  [ -n "${SUDO_USER:-}" ] && [ "$(id -u)" = 0 ] &&
    ende "Bitte ohne sudo starten. Nach dem Passwort fragt die Einrichtung selbst."
  case ":$PATH:" in *":$HOME/.cargo/bin:"*) ;; *) PATH="$HOME/.cargo/bin:$PATH" ;; esac
  if [ -n "$EINRICHTEN" ]; then
    werkzeuge
    anmelden
    holen
    rust
    schluesselbund
    verknuepfen
  else
    starten
  fi
}

haupt "$@"
exit
