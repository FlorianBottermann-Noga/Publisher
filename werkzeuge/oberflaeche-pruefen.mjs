// Prüft die Oberfläche und baut die Vorschau (ohne Bundler, ohne npm-Pakete).
//
//   node werkzeuge/oberflaeche-pruefen.mjs              prüfen und dist-vorschau/ bauen
//   node werkzeuge/oberflaeche-pruefen.mjs --nur-pruefen nur prüfen
//
// Geprüft wird:
// - die Syntax jeder Skriptdatei der Oberfläche, der Attrappe und der Themes der Website
//   (themes/basis.js, entschluesseln.js, suche.js; node:vm),
// - jedes src/href in den HTML-Seiten und jedes url() in den Stilen: Es muss zu
//   einer Datei führen, und zwar über dieselbe Zuordnung von Adressen zu
//   Ordnern, die der Kern benutzt (src/oberflaeche.rs),
// - dass keine Seite Skripte inline enthält (die CSP erlaubt nur script-src 'self')
//   und nichts von fremden Servern lädt,
// - die Werte des Designsystems in Stilen und Stilblöcken der Skripte,
// - die Texte der Oberfläche: jeder Schlüssel in allen vier Sprachen, keiner ohne Verwendung und keiner,
//   den der Code nennt, ohne Text,
// - dass kein Skript der Oberfläche HTML aus Text baut (innerHTML, outerHTML, insertAdjacentHTML,
//   document.write, createContextualFragment, srcdoc, der Schlüssel `html` in P.h) und kein Wert
//   ungeschützt in einen Selektor kommt (P.auswahl oder CSS.escape),
// - dass jeder Befehl, den die Oberfläche sendet, im Befehlsvertrag des Kerns steht (die Tabellen
//   BEFEHLE der Bereiche unter src/, jeder Eintrag lesen("name") oder schreiben("name")) und in der
//   Attrappe nachgebildet ist.
//
// dist-vorschau/ spiegelt die Adressen des Kerns als Ordner und setzt an die
// Marke <!--ATTRAPPE--> die Test-Attrappe ein (tests/oberflaeche/attrappe/, in
// Namensfolge zusammengefügt). Ansehen mit: node werkzeuge/oberflaeche-vorschau.mjs
import { cpSync, mkdirSync, rmSync, readFileSync, writeFileSync, readdirSync, statSync, existsSync } from "node:fs";
import { join, dirname, relative, sep, posix } from "node:path";
import { fileURLToPath } from "node:url";
import vm from "node:vm";

const wurzel = join(dirname(fileURLToPath(import.meta.url)), "..");
const quelle = join(wurzel, "oberflaeche");
const attrappenOrdner = join(wurzel, "tests", "oberflaeche", "attrappe");
const themesOrdner = join(wurzel, "themes");
const ziel = join(wurzel, "dist-vorschau");
const nurPruefen = process.argv.includes("--nur-pruefen");

/** Adressen des Kerns → Ordner der Oberfläche (längste Vorsilbe zuerst; src/oberflaeche.rs). */
const ZUORDNUNG = [
  ["/admin/gemeinsam/", "gemeinsam"],
  ["/admin/", "backend"],
];
/** Wo eine Seite liegt (ihre Adresse), für relative Verweise. */
const SEITEN = { "backend/index.html": "/admin/" };

let fehler = 0;
function melden(text) { fehler++; console.error("✗ " + text); }

function alleDateien(ordner) {
  const aus = [];
  if (!existsSync(ordner)) return aus;
  for (const name of readdirSync(ordner)) {
    const p = join(ordner, name);
    if (statSync(p).isDirectory()) aus.push(...alleDateien(p)); else aus.push(p);
  }
  return aus;
}
/** Eine Adresse (absolut) auf eine Datei unter oberflaeche/ abbilden. */
function dateiZu(adresse) {
  const pfad = adresse.split(/[?#]/)[0];
  for (const [vorsilbe, ordner] of ZUORDNUNG) {
    if (pfad.startsWith(vorsilbe)) {
      let rest = decodeURIComponent(pfad.slice(vorsilbe.length));
      if (rest === "" || rest.endsWith("/")) rest += "index.html";
      return join(quelle, ordner, ...rest.split("/"));
    }
  }
  return null;
}

// ------------------------------------------------------------ Syntax
let skripte = 0;
for (const p of [...alleDateien(quelle), ...alleDateien(attrappenOrdner), ...alleDateien(themesOrdner)]) {
  if (!p.endsWith(".js") || p.includes(sep + "bibliotheken" + sep)) continue;
  try { new vm.Script(readFileSync(p, "utf8"), { filename: relative(wurzel, p) }); skripte++; }
  catch (e) { melden("Syntax " + relative(wurzel, p) + ": " + e.message); }
}

// ------------------------------------------------------------ Verweise der Seiten und Stile
let verweise = 0;
for (const p of alleDateien(quelle)) {
  const rel = relative(quelle, p).split(sep).join("/");
  if (p.endsWith(".html")) {
    const html = readFileSync(p, "utf8");
    const seite = SEITEN[rel];
    if (!seite) melden("Unbekannte Seite ohne Adresse: " + rel);
    if (/<script(?![^>]*\bsrc=)[^>]*>\s*\S/i.test(html)) melden("Inline-Skript in " + rel + " (die CSP erlaubt nur Skripte vom eigenen Server)");
    if (/\son[a-z]+\s*=/i.test(html)) melden("Inline-Ereignis in " + rel);
    for (const m of html.matchAll(/\s(?:src|href)="([^"]+)"/g)) {
      const v = m[1];
      if (/^(https?:)?\/\//i.test(v)) { melden("Fremde Adresse in " + rel + ": " + v); continue; }
      if (/^(#|mailto:|data:)/.test(v)) continue;
      const adresse = v.startsWith("/") ? v : posix.join(seite || "/", v);
      const d = dateiZu(adresse);
      verweise++;
      if (!d || !existsSync(d)) melden("Verweis ohne Datei in " + rel + ": " + v);
    }
  } else if (p.endsWith(".css")) {
    const css = readFileSync(p, "utf8");
    for (const m of css.matchAll(/url\(\s*["']?([^"')]+)["']?\s*\)/g)) {
      const v = m[1];
      if (/^(data:|#)/.test(v)) continue;
      if (/^(https?:)?\/\//i.test(v)) { melden("Fremde Adresse in " + rel + ": " + v); continue; }
      const d = v.startsWith("/") ? dateiZu(v) : join(dirname(p), ...v.split("?")[0].split("/"));
      verweise++;
      if (!d || !existsSync(d)) melden("url() ohne Datei in " + rel + ": " + v);
    }
  }
}
// Eine nicht definierte Variable macht die ganze Angabe ungültig (still): nur Werte des Designsystems.
const TOKENS = new Set();
for (const p of alleDateien(join(quelle, "gemeinsam", "stil"))) for (const m of readFileSync(p, "utf8").matchAll(/(--[a-zA-Z0-9-]+)\s*:/g)) TOKENS.add(m[1]);
// Ab 0.8.3 für alle Stile und die Stilblöcke der Skripte (P.stil): Ein Wert des Designsystems
// (--pub-*, --color-*, --radius-*, --font-*, --shadow-*) muss definiert sein, auch mit Rückfallwert,
// sonst gilt still der Rückfallwert statt des Designs. Laufzeitwerte (Vorschau der Themes --s-*/--d-*,
// sichtbarer Ausschnitt --pb-vv-*, Begriffsfarben --pb-label-*) setzen die Skripte selbst.
for (const p of alleDateien(quelle)) {
  if (p.endsWith(sep + "broadsheet.css")) continue;
  let t = readFileSync(p, "utf8");
  if (p.endsWith(".js")) t = [...t.matchAll(/P\.stil\(\s*["'][^"']+["']\s*,\s*([\s\S]*?)\);\s*\n/g)].map((m) => m[1]).join("\n");
  else if (!p.endsWith(".css")) continue;
  for (const m of t.matchAll(/var\((--[a-zA-Z0-9-]+)/g)) if (/^--(pub|color|radius|font|shadow)-/.test(m[1]) && !TOKENS.has(m[1])) melden("Unbekannter Wert " + m[1] + " in " + relative(wurzel, p));
}

// ------------------------------------------------------------ Texte der Oberfläche (ab 0.8.3)
// Jede Datei läuft in einer Sandbox, die P.texte(bereich, {de, en, fr, es}) mitschreibt. Geprüft wird:
// jeder Schlüssel in allen vier Sprachen, und keiner ohne Verwendung im Code (weder als ganzer
// Schlüssel noch als Blattname noch über ein dynamisches Präfix wie t("web." + x)). Umgekehrt hat jeder
// Schlüssel, der ausgeschrieben in t("…") oder t(a ? "…" : "…") steht, einen Text: Sonst zeigt die
// Oberfläche den Schlüssel selbst.
{
  const texte = {};
  const skripte = alleDateien(quelle).filter((p) => p.endsWith(".js") && !p.includes(sep + "bibliotheken" + sep) && !p.endsWith(sep + "kern.js"));
  function allesfresser() {
    const f = function () { return x; };
    const x = new Proxy(f, { get(_, k) { if (k === Symbol.toPrimitive) return () => ""; if (k === Symbol.iterator) return function* () {}; if (k === "then") return undefined; if (k === "length") return 0; return x; }, set() { return true; }, apply() { return x; }, construct() { return x; }, has() { return true; } });
    return x;
  }
  for (const datei of skripte) {
    const S = allesfresser(), rel = relative(wurzel, datei);
    const P = new Proxy({}, { get(_, k) {
      if (k === "texte") return (bereich, je) => { for (const sp of ["de", "en", "fr", "es"]) for (const k2 in je[sp] || {}) { const key = bereich + "." + k2; (texte[key] = texte[key] || { datei: rel })[sp] = true; } };
      if (k === "SPRACHEN") return ["de", "en", "fr", "es"];
      if (k === "t") return (x) => x;
      return S;
    }, set() { return true; } });
    const ctx = { P, B: S, PF: S, Verbindung: S, document: S, console: { log() {}, error() {}, warn() {} }, setTimeout() {}, setInterval() {}, requestAnimationFrame() {}, localStorage: S, sessionStorage: S, location: S, history: S, navigator: S, matchMedia: S, Intl, Object, Array, JSON, Math, Date, String, Number, RegExp, Set, Map, WeakMap, Promise, Error, encodeURIComponent, decodeURIComponent, parseInt, parseFloat, isNaN, Symbol, Proxy };
    ctx.window = new Proxy(ctx, { get(t, k) { return k in t ? t[k] : S; }, set(t, k, v) { t[k] = v; return true; } });
    try { vm.runInNewContext(readFileSync(datei, "utf8"), new Proxy(ctx, { has() { return true; }, get(t, k) { return k in t ? t[k] : S; }, set(t, k, v) { t[k] = v; return true; } }), { filename: rel, timeout: 2000 }); } catch (e) { /* nur die Texte zählen */ }
  }
  const code = skripte.map((p) => readFileSync(p, "utf8")).join("\n");
  const literale = new Set();
  for (const m of code.matchAll(/"((?:[^"\\\n]|\\.)*)"|'((?:[^'\\\n]|\\.)*)'/g)) literale.add(m[1] ?? m[2]);
  const praefixe = [...code.matchAll(/["']([a-zA-Z0-9_]+\.[a-zA-Z0-9_]*)["']\s*\+/g)].map((m) => m[1]);
  const suffixe = [...code.matchAll(/\+\s*["']([a-zA-Z0-9_]+)["']\s*[,)]/g)].map((m) => m[1]);
  let zahl = 0;
  for (const [k, v] of Object.entries(texte)) {
    zahl++;
    for (const sp of ["de", "en", "fr", "es"]) if (!v[sp]) melden(`Text ${k} fehlt auf ${sp} (${v.datei})`);
    const blatt = k.slice(k.indexOf(".") + 1);
    const benutzt = literale.has(k) || literale.has(blatt) || praefixe.some((p) => k.startsWith(p) && p.length > k.indexOf(".") + 1 || p === k.slice(0, k.indexOf(".") + 1)) ||
      suffixe.some((sx) => blatt.endsWith(sx) && literale.has(blatt.slice(0, -sx.length)));
    if (!benutzt) melden(`Text ${k} wird nirgends verwendet (${v.datei})`);
  }
  for (const p of skripte) {
    const quelltext = readFileSync(p, "utf8");
    for (const m of quelltext.matchAll(/(?<![\w$])t\(([^(){}\n]*)/g)) {
      for (const l of m[1].matchAll(/["']([a-zA-Z0-9_]+\.[a-zA-Z0-9_]+)["'](?!\s*\+)/g)) {
        if (!texte[l[1]]) melden(`Text ${l[1]} fehlt, der Code nennt ihn (${relative(wurzel, p)}:${quelltext.slice(0, m.index).split("\n").length})`);
      }
    }
  }
  if (zahl < 1000) melden("Texte der Oberfläche: nur " + zahl + " Schlüssel gefunden; die Sandbox liest die Dateien nicht mehr");
}

// ------------------------------------------------------------ Symbole (ab 1.0.0)
// Jeder Name, den der Code als Symbol nennt (icon("…"), icon: "…", ic: "…", symbol: "…", auch in
// „a ? "x" : "y"“), steht im Satz gemeinsam/symbole.js; jede Zeichnung bleibt im 24er-Raster.
// Namen aus Daten prüft der Ablauf der Oberfläche: Ein unbekannter meldet „Symbol fehlt“.
{
  const ctx = { window: {} };
  vm.runInNewContext(readFileSync(join(quelle, "gemeinsam", "symbole.js"), "utf8"), ctx, { filename: "symbole.js" });
  const satz = ctx.window.PublisherSymbole;
  if (!satz || !satz.Z) melden("gemeinsam/symbole.js: PublisherSymbole fehlt");
  else {
    const namen = new Set(Object.keys(satz.Z));
    if (namen.size < 150) melden("Symbole: nur " + namen.size + " im Satz");
    for (const [n, z] of Object.entries(satz.Z)) {
      if (!Array.isArray(z) || !z.length) { melden("Symbol " + n + " ohne Zeichnung"); continue; }
      for (const t of z) {
        const zahlen = typeof t === "string" ? [] : t.slice(1, 6).filter((x) => typeof x === "number");
        if (typeof t !== "string" && !["c", "r", "d"].includes(t[0])) melden("Symbol " + n + ": unbekannter Teil " + JSON.stringify(t));
        if (zahlen.some((x) => x < 0 || x > 24)) melden("Symbol " + n + " verlässt das Raster: " + JSON.stringify(t));
      }
    }
    const code = alleDateien(join(quelle, "backend")).concat(alleDateien(join(quelle, "gemeinsam"))).filter((p) => p.endsWith(".js") && !p.endsWith(sep + "symbole.js")).map((p) => [relative(wurzel, p), readFileSync(p, "utf8")]);
    let geprueft = 0;
    const NAME = /"([a-z][a-z0-9-]*)"/g;
    for (const [rel, t] of code) {
      for (const m of t.matchAll(/\b(?:icon|P\.icon)\(\s*([^,()]*(?:\([^()]*\)[^,()]*)*)[,)]|\b(?:icon|ic|symbol|ikon)\s*:\s*([^,{}()\]\n]*(?:\([^()]*\)[^,{}()\]\n]*)*)/g)) {
        const ausdruck = m[1] ?? m[2];
        if (/["']\s*\+|\+\s*["'(]|\[/.test(ausdruck)) continue; // zusammengesetzt oder aus einer Tafel: zur Laufzeit geprüft
        for (const n of ausdruck.matchAll(NAME)) {
          const vor = ausdruck.slice(0, n.index).trimEnd(), nach = ausdruck.slice(n.index + n[0].length).trimStart();
          if (/[=!]==?$/.test(vor) || /^[=!]==?/.test(nach)) continue; // ein Vergleich, kein Name
          geprueft++;
          if (!namen.has(n[1])) melden("Symbol \"" + n[1] + "\" fehlt im Satz (" + rel + ")");
        }
      }
    }
    if (geprueft < 300) melden("Symbole: nur " + geprueft + " Nennungen gefunden; die Suche greift nicht mehr");
  }
}

// Das Backend darf nicht in den öffentlichen Ordnern stecken.
for (const p of alleDateien(join(quelle, "gemeinsam"))) {
  if (!p.endsWith(".js") && !p.endsWith(".html")) continue;
  const t = readFileSync(p, "utf8");
  if (/\/admin\/app\//.test(t)) melden("Öffentliche Datei verweist auf Backend-Code: " + relative(wurzel, p));
}

// ------------------------------------------------------------ HTML und Selektoren (ab 1.0.0)
// Die Oberfläche baut DOM nur mit P.h und Textknoten (docs/OBERFLAECHE.md); die CSP verlangt dazu
// Trusted Types und lässt keine Richtlinie zu, also schlüge HTML aus Text zur Laufzeit ohnehin fehl.
// Ein Selektor mit eingefügtem Wert (querySelector, querySelectorAll, closest, matches mit „+“
// auf oberster Ebene des Arguments) bekommt jeden Wert, der kein fester Text ist, über P.auswahl oder
// CSS.escape: Ein Ordnername wie `x"] [data-k="weg` träfe sonst ein anderes Element. Kommentare
// zählen nicht; ein Selektor, der vorher in einer Variablen entsteht, entgeht der Prüfung.
let sicherheitsstellen = 0;
{
  /** Die Teile von `arg` zwischen „+“ auf oberster Ebene (nicht in Klammern oder Zeichenketten). */
  function summanden(arg) {
    const teile = [];
    let tiefe = 0, in_ = null, start = 0;
    for (let i = 0; i < arg.length; i++) {
      const c = arg[i];
      if (in_) { if (c === "\\") i++; else if (c === in_) in_ = null; continue; }
      if (c === '"' || c === "'" || c === "`") in_ = c;
      else if (c === "(" || c === "[" || c === "{") tiefe++;
      else if (c === ")" || c === "]" || c === "}") tiefe--;
      else if (c === "+" && tiefe === 0) { teile.push(arg.slice(start, i).trim()); start = i + 1; }
    }
    teile.push(arg.slice(start).trim());
    return teile;
  }
  /** Das Argument eines Aufrufs ab der öffnenden Klammer bei `ab` (bis zur passenden schließenden). */
  function argument(zeile, ab) {
    let tiefe = 0, in_ = null;
    for (let i = ab; i < zeile.length; i++) {
      const c = zeile[i];
      if (in_) { if (c === "\\") i++; else if (c === in_) in_ = null; continue; }
      if (c === '"' || c === "'" || c === "`") in_ = c;
      else if (c === "(") tiefe++;
      else if (c === ")" && --tiefe === 0) return zeile.slice(ab + 1, i);
    }
    return zeile.slice(ab + 1);
  }
  const FEST = /^(?:"(?:[^"\\]|\\.)*"|'(?:[^'\\]|\\.)*')$/;
  const GESCHUETZT = /^(?:P\.auswahl|auswahl|CSS\.escape)\(/;
  for (const p of alleDateien(quelle)) {
    if (!p.endsWith(".js") || p.includes(sep + "bibliotheken" + sep)) continue;
    const rel = relative(wurzel, p);
    // Blockkommentare werden Leerzeichen (die Zeilennummern bleiben), Zeilenkommentare fallen weg.
    const zeilen = readFileSync(p, "utf8").replace(/\/\*[\s\S]*?\*\//g, (m) => m.replace(/[^\n]/g, " ")).split("\n");
    zeilen.forEach((zeile, i) => {
      if (/^\s*\/\//.test(zeile)) return;
      const wo = rel + ":" + (i + 1);
      if (/\.(?:innerHTML|outerHTML)\b|\binsertAdjacentHTML\b|\bdocument\.write(?:ln)?\b|\bcreateContextualFragment\b|\bsrcdoc\b/.test(zeile)) melden("HTML aus Text in " + wo + " (nur P.h und Textknoten)");
      if (/[{,]\s*["']?html["']?\s*:/.test(zeile)) melden("Schlüssel html in " + wo + " (P.h setzt kein HTML)");
      for (const m of zeile.matchAll(/\b(?:querySelector(?:All)?|closest|matches)\(/g)) {
        sicherheitsstellen++;
        const teile = summanden(argument(zeile, m.index + m[0].length - 1));
        if (teile.length < 2) continue;
        const offen = teile.filter((t) => !FEST.test(t) && !GESCHUETZT.test(t));
        if (offen.length) melden("Selektor mit ungeschütztem Wert in " + wo + ": " + offen.join(", ") + " (P.auswahl oder CSS.escape)");
      }
    });
  }
  if (sicherheitsstellen < 50) melden("Selektoren der Oberfläche: nur " + sicherheitsstellen + " gefunden; die Prüfung greift nicht mehr");
}

// ------------------------------------------------------------ Befehle
// Jeder Befehl, den die Oberfläche sendet, steht im Befehlsvertrag des Kerns und ist in der Attrappe
// nachgebildet. Sonst antwortet der Kern mit „unbekannt“ und die Attrappe mit „Unbekannter Befehl“,
// und die Abläufe mit Attrappe prüfen diese Stelle nicht mehr.
// Der Vertrag: die Tabellen `pub const BEFEHLE: &[Vertrag] = &[…]` der Bereiche unter src/, jeder Eintrag
// lesen("name") oder schreiben("name") (src/befehle.rs).
// Gesendet: Verbindung.befehl("x", …), befehl("x", …), befehlMit("x", …), B.daten(schlüssel, "x", …),
// die Helfer setzen("x", …) und sofortSchalten(…, "x", …) der Website, dazu jede Zeichenkette, die
// genau ein Befehl des Kerns ist (so bleibt auch ein Befehl in einer Tabelle der Seite nicht ungeprüft).
// Nachgebildet: A.befehl("x", …), A.werkstattBefehl("x", …) oder x: function in einer Befehlstabelle
// der Attrappe.
// Die Befehle der Werkstatt (Tabelle BEFEHLE in src/werkstatt.rs) gehen an /api/werkstatt
// (Verbindung.werkstatt), alle anderen an /api/befehl (Verbindung.befehl); der falsche Weg ist ein Fehler.
const OHNE_ATTRAPPE = {};
let kernbefehle = 0, gesendetZahl = 0;
{
  const kern = new Map();
  for (const p of alleDateien(join(wurzel, "src")).filter((x) => x.endsWith(".rs"))) {
    const text = readFileSync(p, "utf8"), rel = relative(wurzel, p).split(sep).join("/");
    for (const tabelle of text.matchAll(/\bBEFEHLE\s*:\s*&\[\s*Vertrag\s*\]\s*=\s*&\[([\s\S]*?)\];/g)) {
      const ohneKommentare = tabelle[1].replace(/\/\/.*$/gm, "");
      for (const m of ohneKommentare.matchAll(/\b(?:lesen|schreiben)\(\s*"([a-z][a-z0-9_]*)"/g)) if (!kern.has(m[1])) kern.set(m[1], rel);
    }
  }
  kernbefehle = kern.size;
  // Fehlt der Vertrag oder greift die Suche nicht mehr, wäre die Prüfung nichts wert: Dann scheitert sie.
  if (!existsSync(join(wurzel, "src", "befehle.rs")) || kern.size < 60 || !kern.has("text_lesen") || !kern.has("website_lesen")) {
    melden("Die Befehle des Kerns ließen sich nicht lesen (src/befehle.rs und die Tabellen BEFEHLE der Bereiche; gefunden: " + kern.size + ")");
  }
  const werkstattBefehle = new Set([...kern].filter(([, d]) => d === "src/werkstatt.rs").map(([n]) => n));
  if (!werkstattBefehle.has("werkstatt_stand")) melden("Die Befehle der Werkstatt ließen sich nicht lesen (Tabelle BEFEHLE in src/werkstatt.rs)");
  const attrappe = readdirSync(attrappenOrdner).filter((d) => d.endsWith(".js")).map((d) => readFileSync(join(attrappenOrdner, d), "utf8")).join("\n");
  const nachgebildet = new Set([...attrappe.matchAll(/A\.(?:werkstattB|b)efehl\(\s*"([a-z_0-9]+)"/g), ...attrappe.matchAll(/^\s*([a-z_0-9]+)\s*:\s*function\b/gm)].map((m) => m[1]));
  const gesendet = new Map();
  const MUSTER = [/Verbindung\.(?:befehl|werkstatt)\(\s*"([a-z_0-9]+)"/g, /\bbefehl(?:Mit)?\(\s*"([a-z_0-9]+)"/g, /B\.daten\(\s*[^,()]+(?:\([^()]*\))?[^,()]*,\s*"([a-z_0-9]+)"/g,
    /(?<![.\w$])setzen\(\s*"([a-z][a-z_0-9]*)"/g, /\bsofortSchalten\((?:[^,()]+(?:\([^()]*\))?[^,()]*,){3}\s*"([a-z_0-9]+)"/g];
  for (const p of alleDateien(quelle)) {
    if (!p.endsWith(".js")) continue;
    const t = readFileSync(p, "utf8"), rel = relative(wurzel, p);
    for (const muster of MUSTER) for (const m of t.matchAll(muster)) if (!gesendet.has(m[1])) gesendet.set(m[1], rel);
    for (const m of t.matchAll(/"([a-z][a-z0-9]*(?:_[a-z0-9]+)+)"/g)) if (kern.has(m[1]) && !gesendet.has(m[1])) gesendet.set(m[1], rel);
    for (const m of t.matchAll(/Verbindung\.werkstatt\(\s*"([a-z_0-9]+)"/g)) {
      if (!werkstattBefehle.has(m[1])) melden(`${m[1]} (${rel}) geht an /api/werkstatt, ist aber kein Befehl der Werkstatt (src/werkstatt.rs)`);
    }
    for (const m of t.matchAll(/(?:\bbefehl(?:Mit)?\(|B\.daten\(\s*[^,()]+(?:\([^()]*\))?[^,()]*,)\s*"([a-z_0-9]+)"/g)) {
      if (werkstattBefehle.has(m[1])) melden(`${m[1]} (${rel}) ist ein Befehl der Werkstatt und geht über Verbindung.werkstatt an /api/werkstatt`);
    }
  }
  gesendetZahl = gesendet.size;
  if (gesendet.size < 50) melden("Befehle der Oberfläche: nur " + gesendet.size + " gefunden; die Suche nach gesendeten Befehlen greift nicht mehr");
  for (const [n, datei] of [...gesendet].sort()) {
    if (kern.size && !kern.has(n)) melden(`Befehl ${n} (${datei}) steht nicht im Befehlsvertrag des Kerns (Tabellen BEFEHLE unter src/)`);
    if (!nachgebildet.has(n) && !OHNE_ATTRAPPE[n]) melden(`Befehl ${n} (${datei}) fehlt in der Attrappe (tests/oberflaeche/attrappe/)`);
  }
  for (const n of Object.keys(OHNE_ATTRAPPE)) if (nachgebildet.has(n) || !gesendet.has(n)) melden(`OHNE_ATTRAPPE nennt ${n}, der Eintrag ist überflüssig`);
}

if (fehler) {
  console.error(`Oberfläche: ${fehler} Fehler.`);
  process.exit(1);
}
console.log(`✓ ${skripte} Skripte geprüft, ${verweise} Verweise aufgelöst, ${sicherheitsstellen} Selektoren ohne ungeschützten Wert, ${gesendetZahl} gesendete Befehle gegen ${kernbefehle} Befehle des Kerns und die Attrappe geprüft`);
if (nurPruefen) process.exit(0);

// ------------------------------------------------------------ Vorschau bauen
rmSync(ziel, { recursive: true, force: true });
const SPIEGEL = [["backend", "admin"], ["gemeinsam", "admin/gemeinsam"]];
for (const [von, nach] of SPIEGEL) {
  mkdirSync(join(ziel, nach), { recursive: true });
  cpSync(join(quelle, von), join(ziel, nach), { recursive: true });
}
// Der Ordner ist gebaut und gehört nie ins Repository.
writeFileSync(join(ziel, ".gitignore"), "*\n");
const teile = readdirSync(attrappenOrdner).filter((d) => d.endsWith(".js")).sort();
writeFileSync(join(ziel, "attrappe.js"), "/* Test-Attrappe: nur Vorschau und Tests, nie ausliefern. */\n"
  // Den Katalog der Schriften liest im Programm der Kern (src/website/schriften.rs).
  + "window.__PUBLISHER_SCHRIFTEN__ = " + readFileSync(join(quelle, "gemeinsam", "schriften", "katalog.json"), "utf8").trim() + ";\n" + teile.map((d) => `// ---- ${d}\n` + readFileSync(join(attrappenOrdner, d), "utf8")).join("\n"));
for (const nach of SPIEGEL.map((x) => x[1])) {
  const seite = join(ziel, nach, "index.html");
  if (!existsSync(seite)) continue;
  const html = readFileSync(seite, "utf8");
  if (!html.includes("<!--ATTRAPPE-->")) { melden("Marke <!--ATTRAPPE--> fehlt in " + nach + "/index.html"); continue; }
  writeFileSync(seite, html.replace("<!--ATTRAPPE-->", '<script src="/attrappe.js"></script>'));
}
// Eine Startseite anstelle der öffentlichen Website, mit den Einstiegen der Attrappe.
writeFileSync(join(ziel, "index.html"), `<!doctype html>
<html lang="de">
<head>
<meta charset="utf-8">
<meta name="viewport" content="width=device-width, initial-scale=1">
<title>Publisher · Vorschau mit Attrappe</title>
<link rel="stylesheet" href="/admin/gemeinsam/stil/broadsheet.css">
<link rel="stylesheet" href="/admin/gemeinsam/stil/thema.css">
<link rel="stylesheet" href="/admin/gemeinsam/stil/publisher.css">
<link rel="icon" href="/admin/gemeinsam/bilder/symbol.svg">
</head>
<body style="overflow:auto">
<main style="max-width:680px;margin:72px auto;padding:0 24px;display:flex;flex-direction:column;gap:18px;font-size:16px;line-height:1.6">
<h1 style="font-size:40px;margin:0">Publisher · Vorschau</h1>
<p>Diese Seite steht in der Vorschau anstelle der öffentlichen Website. Alle Daten kommen aus der Test-Attrappe (erfunden, im Browser gespeichert).</p>
<ul>
<li><a href="/admin/?neu">Publisher</a> mit zurückgesetzten Beispieldaten</li>
<li><a href="/admin/">Publisher</a> mit den zuletzt gespeicherten Beispieldaten dieses Browsers</li>
</ul>
</main>
</body>
</html>
`);
if (fehler) process.exit(1);
console.log("✓ Vorschau gebaut → dist-vorschau/ (ansehen: node werkzeuge/oberflaeche-vorschau.mjs)");
