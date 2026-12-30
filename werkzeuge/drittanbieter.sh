#!/usr/bin/env bash
# Gibt DRITTANBIETER.md aus: alle Rust-Abhängigkeiten der Werkstatt (Kern und Programmfenster) mit
# Lizenz und den Systemen, auf denen sie mitkommen (aus `cargo metadata`), den mitgebauten
# Quellcode, die mitgelieferten Schriften und Symbole, die Web-Engines der Systeme (genutzt, nie
# mitgeliefert) und eine Übersicht, welche Lizenz jeweils gilt.
#
#   werkzeuge/drittanbieter.sh > DRITTANBIETER.md
#
# --manifest-path <Cargo.toml> nimmt einen anderen Workspace (für Tests des Skripts).
set -euo pipefail

WURZEL=$(cd "$(dirname "$0")/.." && pwd)
command -v cargo >/dev/null 2>&1 || { echo "cargo fehlt." >&2; exit 1; }
command -v python3 >/dev/null 2>&1 || { echo "python3 fehlt." >&2; exit 1; }

MANIFEST="$WURZEL/Cargo.toml"
while [ $# -gt 0 ]; do
	case "$1" in
		--manifest-path) MANIFEST=$(cd "$(dirname "$2")" && pwd)/$(basename "$2"); shift 2 ;;
		*) echo "Unbekannte Option: $1" >&2; exit 2 ;;
	esac
done
[ -f "$MANIFEST" ] || { echo "$MANIFEST fehlt." >&2; exit 1; }

# Die Systeme, für die es die Werkstatt gibt (dieselben wie in deny.toml).
SYSTEME=(x86_64-pc-windows-msvc aarch64-apple-darwin x86_64-apple-darwin x86_64-unknown-linux-gnu aarch64-unknown-linux-gnu)

ORDNER=$(mktemp -d)
trap 'rm -rf "$ORDNER"' EXIT
cd "$WURZEL"
for s in "${SYSTEME[@]}"; do
	cargo metadata --format-version 1 --locked --filter-platform "$s" --manifest-path "$MANIFEST" >"$ORDNER/$s.json"
done

python3 -I - "$ORDNER" "${SYSTEME[@]}" <<'PY'
import json, os, sys

ordner, systeme = sys.argv[1], sys.argv[2:]
# Immer UTF-8, auch wo das System eine andere Vorgabe hat (Windows).
sys.stdout.reconfigure(encoding="utf-8", newline="\n")
# Kurze Namen der Systeme für die Tabelle.
KURZ = {
    "x86_64-pc-windows-msvc": "Windows",
    "aarch64-apple-darwin": "macOS",
    "x86_64-apple-darwin": "macOS",
    "x86_64-unknown-linux-gnu": "Linux",
    "aarch64-unknown-linux-gnu": "Linux",
}
REIHE = ["Windows", "macOS", "Linux"]

pakete = {}
auf = {}
for s in systeme:
    with open(os.path.join(ordner, s + ".json"), encoding="utf-8") as f:
        daten = json.load(f)
    alle = {p["id"]: p for p in daten["packages"]}
    knoten = {n["id"]: n for n in daten["resolve"]["nodes"]}
    # Nur was im fertigen Programm landet: normale Abhängigkeiten aller Mitglieder des
    # Workspaces (keine dev- oder build-only). Eigene Pakete (ohne Quelle) sind keine
    # Drittanbieter; ihre Abhängigkeiten zählen über die Suche trotzdem mit.
    gesehen, stapel = set(), list(daten["workspace_members"])
    while stapel:
        i = stapel.pop()
        for d in knoten[i]["deps"]:
            arten = {k.get("kind") for k in d.get("dep_kinds", [])}
            if None in arten and d["pkg"] not in gesehen:
                gesehen.add(d["pkg"])
                stapel.append(d["pkg"])
    for i in gesehen:
        p = alle[i]
        if p.get("source") is None:
            continue
        schluessel = (p["name"], p["version"])
        pakete[schluessel] = (p.get("license") or "siehe Paket", p.get("repository") or "")
        auf.setdefault(schluessel, set()).add(KURZ[s])

zeilen = sorted((n, v, l, r, auf[(n, v)]) for (n, v), (l, r) in pakete.items())


def systeme_text(menge):
    if len(menge) == len(REIHE):
        return "alle"
    return ", ".join(x for x in REIHE if x in menge)


print("# Drittanbieter")
print()
print("SlowAutomatics Publisher verwendet die folgenden Bestandteile Dritter. Alle stehen unter")
print("freizügigen Lizenzen (AGENTS.md Regel 9). Ihre Lizenztexte mit den Urhebervermerken liegen jedem")
print("Paket als `LIZENZTEXTE.txt` bei (werkzeuge/lizenztexte.py). Wo ein Paket mehrere Lizenzen zur Wahl")
print("stellt („A OR B“), gilt eine freizügige davon.")
print()
print("Erzeugt mit `werkzeuge/drittanbieter.sh` aus Cargo.lock; die CI prüft, dass diese Datei dazu passt.")
print()
print("## Web-Engine des Systems")
print()
print("Die Werkstatt zeigt ihre Oberfläche mit der Web-Engine, die das System mitbringt. Sie wird")
print("genutzt, aber nie mitgeliefert; unter Linux gibt es deshalb kein AppImage.")
print()
print("| System | Web-Engine | Lizenz | Herkunft |")
print("|---|---|---|---|")
for z in [
    ("Windows", "Microsoft Edge WebView2 (Teil von Windows 10 und 11)", "Lizenz von Microsoft (Teil des Systems)", "https://developer.microsoft.com/microsoft-edge/webview2/"),
    ("macOS", "WKWebView (WebKit, Teil von macOS)", "Lizenz von Apple (Teil des Systems)", "https://developer.apple.com/documentation/webkit/wkwebview"),
    ("Linux", "WebKitGTK 4.1 mit GTK 3 (Pakete der Distribution)", "LGPL-2.1-or-later und BSD-2-Clause (WebKitGTK), LGPL-2.1-or-later (GTK); dynamisch gebunden, nicht mitgeliefert", "https://webkitgtk.org"),
]:
    print("| %s | %s | %s | %s |" % z)
print()

# Quellcode, den ein Rust-Paket mitbringt und in das Programm übersetzt: Seine Lizenz steht nicht in
# den Angaben des Pakets (cargo deny sieht sie nicht), deshalb hier ausdrücklich.
sqlite = sorted((n, v) for n, v, _, _, _ in zeilen if n == "libsqlite3-sys")
if sqlite:
    print("## Mitgebauter Quellcode")
    print()
    print("| Bestandteil | Lizenz | Herkunft |")
    print("|---|---|---|")
    for n, v in sqlite:
        print("| SQLite (Amalgamation aus %s %s, über sqlx mit `sqlite`) | Public Domain (AGENTS.md Regel 9: allein für SQLite zugelassen) | https://sqlite.org/copyright.html |" % (n, v))
    print()

print("## Schriften und Symbole")
print()
print("Der Lizenztext liegt jeweils im genannten Ordner. Die Symbole der Oberfläche zeichnet Publisher selbst (oberflaeche/gemeinsam/symbole.js, nach SlowAutomatics Alias, gleicher Rechteinhaber).")
print()
print("| Bestandteil | Ort im Repository | Lizenz | Herkunft |")
print("|---|---|---|---|")
for z in [
    ("Source Serif 4", "oberflaeche/gemeinsam/schriften/", "OFL-1.1 (nur Schrift)", "https://github.com/adobe-fonts/source-serif"),
    ("Source Serif 4, statische Schnitte (Seitenansicht, Druck und PDF; eingebettet in Word-Dokumente)", "oberflaeche/gemeinsam/schriften/dokument/", "OFL-1.1 (nur Schrift)", "https://github.com/adobe-fonts/source-serif"),
    ("Phosphor Icons 2.1 (Umrisse der Netzwerke in der Website, src/website/sozial.rs)", "oberflaeche/gemeinsam/phosphor/", "MIT", "https://github.com/phosphor-icons/core"),
]:
    print("| %s | %s | %s | %s |" % z)
print()
# Die wählbaren Schriften der Website stehen im Katalog (werkzeuge/schriften-holen.py).
with open("oberflaeche/gemeinsam/schriften/katalog.json", encoding="utf-8") as f:
    katalog = json.load(f)
print("Wählbar für die Website (Website › Aussehen › Farben und Schrift), alle unter OFL-1.1. Dateien und")
print("Lizenztexte (`LIZENZ-<kennung>.txt`) liegen in oberflaeche/gemeinsam/schriften/, unverändert aus den")
print("Paketen von Fontsource (https://fontsource.org), das sie von Google Fonts übernimmt. Weder Publisher")
print("noch eine Website lädt sie von dort.")
print()
print("| Schrift | Urhebervermerk | Paket |")
print("|---|---|---|")
for s in katalog:
    print("| %s | %s | %s |" % (s["name"], s["lizenz"].replace("|", "/"), s["quelle"]))
print()

# Welche Lizenz gilt: bei „A OR B“ die erste freizügige nach VORZUG, bei „A AND B“ beide.
VORZUG = ["MIT", "Apache-2.0", "BSD-3-Clause", "BSD-2-Clause", "ISC", "Zlib", "0BSD", "Unicode-3.0", "BSL-1.0", "CDLA-Permissive-2.0", "MPL-2.0", "Unlicense", "CC0-1.0"]


def geltend(ausdruck):
    a = ausdruck.replace("/", " OR ").replace("(", " ( ").replace(")", " ) ").split()

    def oder(teile):
        frei = [x for x in VORZUG if x in teile]
        return [frei[0]] if frei else [" OR ".join(teile)]

    # Höchstens eine Klammerebene, wie in den Ausdrücken von crates.io üblich.
    gruppen, akt, tiefe = [], [], 0
    for w in a:
        if w == "(":
            tiefe += 1
        elif w == ")":
            tiefe -= 1
        elif w == "AND" and tiefe == 0:
            gruppen.append(akt)
            akt = []
        else:
            akt.append(w)
    gruppen.append(akt)
    aus = []
    for g in gruppen:
        teile = [x for x in " ".join(g).replace(" WITH ", "+WITH+").split(" OR ") if x]
        aus += oder([x.replace("+WITH+", " WITH ") for x in teile])
    return aus


uebersicht = {}
for n, v, l, r, _ in zeilen:
    for x in geltend(l):
        uebersicht.setdefault(x, []).append(n)
print("## Lizenzen im Überblick")
print()
print("Welche Lizenz für ein Rust-Paket gilt: Stellt es mehrere zur Wahl („A OR B“), die erste")
print("freizügige aus MIT, Apache-2.0, BSD, ISC, Zlib; verlangt es mehrere („A AND B“), alle. MPL-2.0")
print("gilt dateiweise für unveränderte Dateien (AGENTS.md Regel 9). Dazu kommen die Lizenzen der")
print("Bestandteile oben: Public Domain (SQLite) und OFL-1.1 (nur die Schriften).")
print()
print("| Lizenz | Rust-Pakete | darunter |")
print("|---|---|---|")
for lizenz, namen in sorted(uebersicht.items(), key=lambda x: (-len(set(x[1])), x[0])):
    namen = sorted(set(namen))
    print("| %s | %d | %s |" % (lizenz, len(namen), ", ".join(namen) if len(namen) <= 12 else "(viele)"))
angeboten = {}
for n, v, l, r, _ in zeilen:
    for x in l.replace("/", " OR ").replace("(", " ").replace(")", " ").replace(" AND ", " OR ").split(" OR "):
        x = x.strip()
        if x and x not in uebersicht:
            angeboten.setdefault(x, set()).add(n)
if angeboten:
    print()
    print("Nur zur Wahl angeboten und deshalb nicht geltend: " + "; ".join("%s (%s)" % (x, ", ".join(sorted(n))) for x, n in sorted(angeboten.items())) + ".")
print()
print("## Rust-Bibliotheken der Werkstatt (%d)" % len(zeilen))
print()
print("„Systeme“ nennt, wo ein Paket mitkommt: alle, oder nur unter Windows, macOS oder Linux.")
print()
print("| Paket | Fassung | Lizenz | Systeme | Quelle |")
print("|---|---|---|---|---|")
for n, v, l, r, s in zeilen:
    print("| %s | %s | %s | %s | %s |" % (n, v, l.replace("|", "/"), systeme_text(s), r))
PY
