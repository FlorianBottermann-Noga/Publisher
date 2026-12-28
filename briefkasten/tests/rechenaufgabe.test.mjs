// Prüft das eigene SHA-256 und die Rechenaufgabe aus briefkasten.js.
// Aufruf: `node briefkasten/tests/rechenaufgabe.test.mjs`
import { createHash, randomBytes } from 'node:crypto';
import { readFileSync } from 'node:fs';
import { dirname, join } from 'node:path';
import { fileURLToPath } from 'node:url';
import vm from 'node:vm';

const quelle = readFileSync(join(dirname(fileURLToPath(import.meta.url)), '..', 'briefkasten.js'), 'utf8');
const umgebung = vm.createContext({ TextEncoder, crypto: globalThis.crypto, setTimeout, Math, Uint8Array, Uint32Array, Promise, String, Array });
const Briefkasten = vm.runInContext(`${quelle}\nBriefkasten`, umgebung);

let fehler = 0;
let geprueft = 0;
function pruefe(bedingung, was) {
    geprueft++;
    if (!bedingung) {
        fehler++;
        console.error(`FEHLER: ${was}`);
    }
}

const sha = (t) => createHash('sha256').update(t, 'utf8').digest('hex');

for (const t of ['', 'abc', 'a'.repeat(55), '1764780000:00112233445566778899aabbccddeeff:12345', 'äöü:ß']) {
    pruefe(Briefkasten.pruefsumme(t) === sha(t), `SHA-256 von „${t.slice(0, 20)}…“`);
}
for (let i = 0; i < 2000; i++) {
    const t = randomBytes(1 + (i % 27)).toString('hex').slice(0, 1 + (i % 55));
    if (Briefkasten.pruefsumme(t) !== sha(t)) {
        pruefe(false, `SHA-256 zufällig: ${t}`);
        break;
    }
}
let zuLang = false;
try { Briefkasten.pruefsumme('a'.repeat(56)); } catch { zuLang = true; }
pruefe(zuLang, 'mehr als 55 Bytes werden abgelehnt');

const nullBits = (hex) => {
    let n = 0;
    for (const c of hex) {
        const v = parseInt(c, 16);
        if (v === 0) { n += 4; continue; }
        n += Math.clz32(v) - 28;
        break;
    }
    return n;
};

const aufgabe = Briefkasten.neueAufgabe(Date.now() / 1000);
pruefe(/^\d{10}:[0-9a-f]{32}$/.test(aufgabe), 'Form der Aufgabe');
for (const schwierigkeit of [8, 12, 16]) {
    const a = Briefkasten.neueAufgabe(Date.now() / 1000);
    const beginn = performance.now();
    const loesung = await Briefkasten.loesen(a, schwierigkeit);
    const dauer = performance.now() - beginn;
    pruefe(/^\d+$/.test(loesung), `Lösung bei ${schwierigkeit} Bits ist eine Zahl`);
    pruefe(nullBits(sha(`${a}:${loesung}`)) >= schwierigkeit, `Lösung bei ${schwierigkeit} Bits stimmt (${dauer.toFixed(0)} ms)`);
}
let abgebrochen = false;
pruefe((await Briefkasten.loesen(Briefkasten.neueAufgabe(Date.now() / 1000), 30, () => { const x = abgebrochen; abgebrochen = true; return x; })) === null, 'Abbruch beendet die Suche');

// Geschwindigkeit bei der Schwierigkeit der Websites (Richtwert, kein Fehler)
const a18 = Briefkasten.neueAufgabe(Date.now() / 1000);
const t0 = performance.now();
await Briefkasten.loesen(a18, 18);
console.log(`18 Bits: ${(performance.now() - t0).toFixed(0)} ms auf diesem Rechner`);

console.log(`Rechenaufgabe: ${geprueft} Prüfungen, ${fehler === 0 ? 'alle bestanden' : `${fehler} fehlgeschlagen`}`);
process.exit(fehler === 0 ? 0 : 1);
