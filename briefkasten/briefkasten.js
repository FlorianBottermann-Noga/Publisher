/*
 * Kontaktformular der Website: löst die Rechenaufgabe, schickt an den Briefkasten und zeigt das
 * Ergebnis. Gehört zum Briefkasten (briefkasten.php, docs/SICHERHEIT.md › 7) und wird als
 * Theme-Datei mit Prüfsumme im Namen ausgeliefert. Kein fremder Dienst, kein Cookie.
 *
 * Erwartet vom Renderer (src/website/kontaktformular/formular.rs):
 *
 *   p.kontaktformular-ohne-skript        sichtbar, solange kein Skript läuft (Adresse aus dem Impressum)
 *   div.kontaktformular-status[hidden]   Meldungen (aria-live)
 *   form.kontaktformular-form[hidden]    mit data-briefkasten (Adresse), data-schwierigkeit,
 *                                        data-seite, data-sprache, data-baustein und data-texte
 *                                        (JSON mit den Meldungen in der Sprache der Seite)
 *
 * Die Rechenaufgabe: `aufgabe` = `<unixzeit>:<32 hex>`, gesucht ist eine Zahl `loesung`, sodass
 * SHA-256(`aufgabe:loesung`) mit `schwierigkeit` Null-Bits beginnt. Eigenes SHA-256, weil
 * Web Crypto nur unter HTTPS und nur asynchron rechnet; die Nachricht passt immer in einen Block.
 */
'use strict';

const Briefkasten = (() => {
    const K = new Uint32Array([
        0x428a2f98, 0x71374491, 0xb5c0fbcf, 0xe9b5dba5, 0x3956c25b, 0x59f111f1, 0x923f82a4, 0xab1c5ed5,
        0xd807aa98, 0x12835b01, 0x243185be, 0x550c7dc3, 0x72be5d74, 0x80deb1fe, 0x9bdc06a7, 0xc19bf174,
        0xe49b69c1, 0xefbe4786, 0x0fc19dc6, 0x240ca1cc, 0x2de92c6f, 0x4a7484aa, 0x5cb0a9dc, 0x76f988da,
        0x983e5152, 0xa831c66d, 0xb00327c8, 0xbf597fc7, 0xc6e00bf3, 0xd5a79147, 0x06ca6351, 0x14292967,
        0x27b70a85, 0x2e1b2138, 0x4d2c6dfc, 0x53380d13, 0x650a7354, 0x766a0abb, 0x81c2c92e, 0x92722c85,
        0xa2bfe8a1, 0xa81a664b, 0xc24b8b70, 0xc76c51a3, 0xd192e819, 0xd6990624, 0xf40e3585, 0x106aa070,
        0x19a4c116, 0x1e376c08, 0x2748774c, 0x34b0bcb5, 0x391c0cb3, 0x4ed8aa4a, 0x5b9cca4f, 0x682e6ff3,
        0x748f82ee, 0x78a5636f, 0x84c87814, 0x8cc70208, 0x90befffa, 0xa4506ceb, 0xbef9a3f7, 0xc67178f2,
    ]);
    const H = [0x6a09e667, 0xbb67ae85, 0x3c6ef372, 0xa54ff53a, 0x510e527f, 0x9b05688c, 0x1f83d9ab, 0x5be0cd19];
    const W = new Uint32Array(64);
    const block = new Uint8Array(64);
    const aus = new Uint32Array(8);
    // Höchstens 55 Bytes passen mit Abschluss und Länge in einen Block.
    const NACHRICHT_MAX = 55;

    /** SHA-256 einer Nachricht von höchstens 55 Bytes; Ergebnis in `aus`. */
    function einBlock(bytes, laenge) {
        block.fill(0);
        block.set(bytes.subarray(0, laenge));
        block[laenge] = 0x80;
        const bits = laenge * 8;
        block[62] = bits >>> 8;
        block[63] = bits & 0xff;
        for (let i = 0; i < 16; i++) {
            W[i] = (block[4 * i] << 24) | (block[4 * i + 1] << 16) | (block[4 * i + 2] << 8) | block[4 * i + 3];
        }
        for (let i = 16; i < 64; i++) {
            const x = W[i - 15];
            const y = W[i - 2];
            const s0 = ((x >>> 7) | (x << 25)) ^ ((x >>> 18) | (x << 14)) ^ (x >>> 3);
            const s1 = ((y >>> 17) | (y << 15)) ^ ((y >>> 19) | (y << 13)) ^ (y >>> 10);
            W[i] = (W[i - 16] + s0 + W[i - 7] + s1) | 0;
        }
        let a = H[0], b = H[1], c = H[2], d = H[3], e = H[4], f = H[5], g = H[6], h = H[7];
        for (let i = 0; i < 64; i++) {
            const S1 = ((e >>> 6) | (e << 26)) ^ ((e >>> 11) | (e << 21)) ^ ((e >>> 25) | (e << 7));
            const ch = (e & f) ^ (~e & g);
            const t1 = (h + S1 + ch + K[i] + W[i]) | 0;
            const S0 = ((a >>> 2) | (a << 30)) ^ ((a >>> 13) | (a << 19)) ^ ((a >>> 22) | (a << 10));
            const maj = (a & b) ^ (a & c) ^ (b & c);
            const t2 = (S0 + maj) | 0;
            h = g; g = f; f = e; e = (d + t1) | 0; d = c; c = b; b = a; a = (t1 + t2) | 0;
        }
        aus[0] = H[0] + a; aus[1] = H[1] + b; aus[2] = H[2] + c; aus[3] = H[3] + d;
        aus[4] = H[4] + e; aus[5] = H[5] + f; aus[6] = H[6] + g; aus[7] = H[7] + h;
        return aus;
    }

    function nullBits(h) {
        let n = 0;
        for (let i = 0; i < 8; i++) {
            const z = Math.clz32(h[i]);
            n += z;
            if (z < 32) break;
        }
        return n;
    }

    /** SHA-256 als Hex (für Tests). */
    function pruefsumme(text) {
        const bytes = new TextEncoder().encode(text);
        if (bytes.length > NACHRICHT_MAX) throw new RangeError('zu lang für einen Block');
        return Array.from(einBlock(bytes, bytes.length), (w) => w.toString(16).padStart(8, '0')).join('');
    }

    function neueAufgabe(zeit) {
        const zufall = new Uint8Array(16);
        crypto.getRandomValues(zufall);
        return `${Math.floor(zeit)}:${Array.from(zufall, (b) => b.toString(16).padStart(2, '0')).join('')}`;
    }

    /**
     * Sucht die Lösung in Stücken, damit die Seite bedienbar bleibt. `abbruch()` beendet die
     * Suche (neue Aufgabe), dann wird mit `null` aufgelöst.
     */
    function loesen(aufgabe, schwierigkeit, abbruch = () => false) {
        const vorn = new TextEncoder().encode(`${aufgabe}:`);
        const bytes = new Uint8Array(64);
        bytes.set(vorn);
        const ziffern = new Uint8Array(16);
        let n = 0;
        return new Promise((fertig) => {
            const stueck = () => {
                if (abbruch()) return fertig(null);
                for (let i = 0; i < 8192; i++, n++) {
                    let z = n, k = 0;
                    do { ziffern[k++] = 48 + (z % 10); z = Math.floor(z / 10); } while (z > 0);
                    const laenge = vorn.length + k;
                    if (laenge > NACHRICHT_MAX) return fertig(null);
                    for (let j = 0; j < k; j++) bytes[vorn.length + j] = ziffern[k - 1 - j];
                    if (nullBits(einBlock(bytes, laenge)) >= schwierigkeit) return fertig(String(n));
                }
                setTimeout(stueck, 0);
            };
            stueck();
        });
    }

    return { pruefsumme, neueAufgabe, loesen, nullBits };
})();

function kontaktformularVorbereiten(form) {
    const rahmen = form.closest('.kontaktformular') || form.parentElement;
    const status = rahmen.querySelector('.kontaktformular-status');
    const ohneSkript = rahmen.querySelector('.kontaktformular-ohne-skript');
    const knopf = form.querySelector('button[type="submit"]');
    let texte = {};
    try { texte = JSON.parse(form.dataset.texte || '{}'); } catch { texte = {}; }
    const text = (schluessel, n) => (texte[schluessel] || texte.unbekannt || '').replace('{n}', n == null ? '' : String(n));
    const schwierigkeit = Math.min(32, Math.max(8, parseInt(form.dataset.schwierigkeit, 10) || 18));
    const ziel = form.dataset.briefkasten || '/briefkasten.php';

    let versatz = 0;
    let laufend = null;
    let generation = 0;

    function aufgabeStarten() {
        const meine = ++generation;
        const zeit = Date.now() / 1000 + versatz;
        const aufgabe = Briefkasten.neueAufgabe(zeit);
        const versprechen = Briefkasten.loesen(aufgabe, schwierigkeit, () => meine !== generation)
            .then((loesung) => (loesung === null ? null : { aufgabe, loesung, zeit }));
        laufend = versprechen;
        return versprechen;
    }

    async function aufgabeBereit() {
        let a = laufend ? await laufend : null;
        // Eine Aufgabe gilt beim Briefkasten 30 Minuten; nach 25 lieber neu rechnen.
        if (!a || Date.now() / 1000 + versatz - a.zeit > 1500) a = await aufgabeStarten();
        return a;
    }

    function feldFehlerLeeren() {
        form.querySelectorAll('.kontaktformular-feldfehler').forEach((p) => p.remove());
        form.querySelectorAll('[aria-invalid]').forEach((el) => {
            el.removeAttribute('aria-invalid');
            const ids = (el.getAttribute('aria-describedby') || '').split(' ').filter((x) => x && !x.endsWith('-fehler'));
            if (ids.length) el.setAttribute('aria-describedby', ids.join(' '));
            else el.removeAttribute('aria-describedby');
        });
    }

    function statusZeigen(art, titel, punkte = []) {
        status.replaceChildren();
        status.classList.remove('kontaktformular-erfolg', 'kontaktformular-fehlermeldung', 'kontaktformular-info');
        status.classList.add(`kontaktformular-${art}`);
        status.setAttribute('role', art === 'fehlermeldung' ? 'alert' : 'status');
        const p = document.createElement('p');
        p.className = 'kontaktformular-status-titel';
        titel.split('\n').forEach((zeile, i) => {
            if (i > 0) p.append(document.createElement('br'));
            p.append(zeile);
        });
        status.append(p);
        if (punkte.length) {
            const ul = document.createElement('ul');
            ul.className = 'kontaktformular-fehlerliste';
            for (const [id, inhalt] of punkte) {
                const li = document.createElement('li');
                const a = document.createElement('a');
                a.href = `#${id}`;
                a.textContent = inhalt;
                li.append(a);
                ul.append(li);
            }
            status.append(ul);
        }
        status.hidden = false;
        if (art !== 'info') status.focus();
    }

    function feldFehlerZeigen(felder) {
        const meldungen = {
            zeilenumbruch: 'zeilenumbruch',
            zeichen: 'zeichen',
            zu_lang: 'zu_lang',
        };
        const punkte = [];
        for (const [name, code] of Object.entries(felder)) {
            const el = form.elements.namedItem(name);
            if (!el || !el.id) continue;
            let schluessel = meldungen[code];
            if (code === 'fehlt') schluessel = `${name}_fehlt`;
            if (code === 'format') schluessel = 'email_format';
            const meldung = text(schluessel || 'unbekannt', el.maxLength > 0 ? el.maxLength : null);
            const p = document.createElement('p');
            p.className = 'kontaktformular-feldfehler';
            p.id = `${el.id}-fehler`;
            p.textContent = meldung;
            const label = form.querySelector(`label[for="${CSS.escape(el.id)}"]`);
            if (name === 'einwilligung') el.before(p);
            else if (label) label.after(p);
            else el.before(p);
            el.setAttribute('aria-invalid', 'true');
            const ids = (el.getAttribute('aria-describedby') || '').split(' ').filter(Boolean);
            ids.push(p.id);
            el.setAttribute('aria-describedby', ids.join(' '));
            const beschriftung = name === 'einwilligung' || !label ? '' : `${label.firstChild ? label.firstChild.textContent.trim() : ''}: `;
            punkte.push([el.id, `${beschriftung}${meldung}`]);
        }
        statusZeigen('fehlermeldung', text('fehler_titel'), punkte);
    }

    function erfolgZeigen() {
        form.hidden = true;
        statusZeigen('erfolg', text('erfolg'));
        const p = document.createElement('p');
        p.className = 'kontaktformular-weiter';
        const a = document.createElement('a');
        a.href = `#${rahmen.id || ''}`;
        a.textContent = text('weiter');
        a.addEventListener('click', (e) => {
            e.preventDefault();
            p.remove();
            form.reset();
            status.hidden = true;
            form.hidden = false;
            const erstes = form.querySelector('input:not([type="hidden"]):not([tabindex="-1"]), textarea');
            if (erstes) erstes.focus();
            aufgabeStarten();
        });
        p.append(a);
        status.after(p);
    }

    async function senden(versuch) {
        const bereit = laufend ? null : text('vorbereiten');
        if (bereit) statusZeigen('info', bereit);
        const a = await aufgabeBereit();
        const daten = new URLSearchParams();
        for (const [n, w] of new FormData(form)) daten.append(n, String(w));
        daten.set('seite', form.dataset.seite || location.pathname);
        daten.set('sprache', form.dataset.sprache || document.documentElement.lang || 'de');
        daten.set('baustein', form.dataset.baustein || '');
        daten.set('aufgabe', a.aufgabe);
        daten.set('loesung', a.loesung);
        laufend = null;
        statusZeigen('info', text('senden'));
        let antwort, inhalt = null;
        try {
            antwort = await fetch(ziel, { method: 'POST', body: daten, credentials: 'omit', cache: 'no-store', redirect: 'error' });
            inhalt = await antwort.json().catch(() => null);
        } catch {
            aufgabeStarten();
            return statusZeigen('fehlermeldung', text('netz'));
        }
        const grund = inhalt && inhalt.grund;
        if (antwort.ok && inhalt && inhalt.ergebnis === 'angenommen') return erfolgZeigen();
        if ((grund === 'aufgabe_alt' || grund === 'aufgabe_benutzt') && versuch === 0) {
            if (grund === 'aufgabe_alt' && Number.isFinite(inhalt.jetzt)) versatz = inhalt.jetzt - Date.now() / 1000;
            aufgabeStarten();
            return senden(1);
        }
        aufgabeStarten();
        if (antwort.status === 422 && inhalt && inhalt.felder) return feldFehlerZeigen(inhalt.felder);
        if (antwort.status === 429) return statusZeigen('fehlermeldung', text('bremse'));
        return statusZeigen('fehlermeldung', text('nicht_moeglich'));
    }

    let sendetGerade = false;
    form.addEventListener('submit', async (e) => {
        e.preventDefault();
        if (sendetGerade) return;
        feldFehlerLeeren();
        if (!form.checkValidity()) {
            form.reportValidity();
            return;
        }
        sendetGerade = true;
        if (knopf) knopf.disabled = true;
        try {
            await senden(0);
        } finally {
            sendetGerade = false;
            if (knopf) knopf.disabled = false;
        }
    });

    // Gerechnet wird, sobald jemand ins Formular geht: Bis zum Absenden ist die Aufgabe gelöst.
    const anfangen = () => { if (!laufend) aufgabeStarten(); };
    form.addEventListener('focusin', anfangen, { once: true });
    form.addEventListener('input', anfangen, { once: true });

    if (ohneSkript) ohneSkript.hidden = true;
    form.hidden = false;
}

if (typeof document !== 'undefined') {
    document.querySelectorAll('form.kontaktformular-form[data-briefkasten]').forEach(kontaktformularVorbereiten);
}
