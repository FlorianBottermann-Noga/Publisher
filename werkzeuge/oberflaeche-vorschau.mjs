// Ein kleiner statischer Server für dist-vorschau/ (nur für die Vorschau mit
// der Attrappe; der echte Kern liefert die Oberfläche selbst aus).
//
//   node werkzeuge/oberflaeche-pruefen.mjs        zuerst bauen
//   node werkzeuge/oberflaeche-vorschau.mjs [--port 8321]
//
// Wie der Kern (src/oberflaeche.rs): Ordner liefern ihre index.html, und jeder
// Seitenweg der Oberfläche (/admin/einstellungen/sprache) liefert admin/index.html.
// Lauscht nur auf 127.0.0.1.
import { createServer } from "node:http";
import { readFile, stat } from "node:fs/promises";
import { join, dirname, extname, normalize, sep } from "node:path";
import { fileURLToPath } from "node:url";

const wurzel = join(dirname(fileURLToPath(import.meta.url)), "..", "dist-vorschau");
const i = process.argv.indexOf("--port");
const port = i > 0 ? Number(process.argv[i + 1]) : 8321;
const ARTEN = { ".html": "text/html; charset=utf-8", ".js": "text/javascript; charset=utf-8", ".css": "text/css; charset=utf-8", ".svg": "image/svg+xml", ".woff2": "font/woff2", ".ttf": "font/ttf", ".txt": "text/plain; charset=utf-8", ".png": "image/png", ".json": "application/json" };
/** Seitenweg der Oberfläche wie in src/oberflaeche.rs: unter /admin/, kein Abschnitt gemeinsam
 *  oder app vorn, und der letzte Abschnitt (noch kodiert) ohne bekannte Dateiendung. */
function seitenweg(roh) {
  if (!roh.startsWith("/admin/")) return false;
  const rest = roh.slice("/admin/".length);
  if (/^(gemeinsam|app)(\/|$)/.test(rest)) return false;
  return !/\.(html|css|js|mjs|json|svg|png|jpe?g|webp|ico|woff2?|ttf|txt)$/i.test(rest.split("/").pop());
}
// Wie in der Oberfläche: nur eigene Skripte (prüft nebenbei, dass nichts inline läuft).
const CSP = "default-src 'self'; script-src 'self'; style-src 'self' 'unsafe-inline'; img-src 'self' data: blob:; font-src 'self'; connect-src 'self'; frame-src 'self'; base-uri 'none'; object-src 'none'; require-trusted-types-for 'script'; trusted-types 'none'";

createServer(async (anfrage, antwort) => {
  const adresse = new URL(anfrage.url, "http://vorschau");
  let pfad;
  try { pfad = decodeURIComponent(adresse.pathname); } catch { antwort.writeHead(400); antwort.end(); return; }
  if (pfad === "/admin") { antwort.writeHead(308, { Location: "/admin/" + adresse.search }); antwort.end(); return; }
  if (seitenweg(adresse.pathname)) pfad = "/admin/index.html";
  if (pfad.endsWith("/")) pfad += "index.html";
  const datei = normalize(join(wurzel, pfad));
  if (!datei.startsWith(wurzel + sep)) { antwort.writeHead(400); antwort.end(); return; }
  try {
    if ((await stat(datei)).isDirectory()) { antwort.writeHead(308, { Location: adresse.pathname + "/" + adresse.search }); antwort.end(); return; }
    const inhalt = await readFile(datei);
    antwort.writeHead(200, { "Content-Type": ARTEN[extname(datei)] || "application/octet-stream", "Cache-Control": "no-cache", "Content-Security-Policy": CSP });
    antwort.end(inhalt);
  } catch {
    antwort.writeHead(404, { "Content-Type": "text/plain; charset=utf-8" });
    antwort.end("Nicht gefunden.");
  }
}).listen(port, "127.0.0.1", function () {
  console.log(`Vorschau: http://127.0.0.1:${this.address().port}/`);
});
