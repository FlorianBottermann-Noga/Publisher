<?php
/*
 * Briefkasten von SlowAutomatics Publisher.
 *
 * Publisher erzeugt diese Datei für genau eine Website und ersetzt sie bei jedem Veröffentlichen.
 * Sie nimmt Nachrichten aus dem Kontaktformular an, verschlüsselt sie sofort für Publisher
 * (versiegelte Box mit X25519, libsodium) und legt sie außerhalb des Web-Ordners ab. Abgeholt wird
 * über SFTP. Eine Funktion, die gespeicherte Nachrichten ausgibt, auflistet oder löscht, gibt es
 * absichtlich nicht. Ablauf und Gründe: docs/SICHERHEIT.md › 7.
 *
 * Nichts hier wird eingebunden, nichts aus der Anfrage als Code ausgewertet, keine Datei
 * angenommen, kein Cookie gesetzt, keine Adresse gespeichert.
 */

declare(strict_types=1);

// <werte> Diesen Abschnitt setzt Publisher für jede Website neu ein.
const FASSUNG = '1.0.0';
const OEFFENTLICHER_SCHLUESSEL = '0000000000000000000000000000000000000000000000000000000000000000';
const PROBE_SCHLUESSEL = '0000000000000000000000000000000000000000000000000000000000000000';
const ABLAGE = '../publisher';
const HERKUENFTE = ['https://beispiel.example.org'];
const SCHWIERIGKEIT = 18;
const BETREFF_FELD = true;
const EINWILLIGUNG = false;
const BENACHRICHTIGUNG = '';
const BENACHRICHTIGUNG_BETREFF = '';
const BENACHRICHTIGUNG_TEXT = '';
// </werte>

// Grenzen, gleich für alle Websites. Die Felder entsprechen dem Kontaktformular der Renderer
// (src/website/kontaktformular.rs).
const KOERPER_MAX = 16384;
const FELDER_MAX = 32;
const NAME_MAX = 100;
const EMAIL_MAX = 254;
const BETREFF_MAX = 150;
const NACHRICHT_MAX = 5000;
const SEITE_MAX = 2000;
const AUFGABE_GUELTIG = 1800;
// Die Uhr des Besuchers geht nie genau wie die des Servers; mehr als zwei Minuten Vorlauf nicht.
const AUFGABE_VORLAUF = 120;
const AUFGABE_MERKEN = 2100;
const JE_STUNDE = 5;
const JE_TAG = 200;
const BRIEFE_MAX = 2000;
const EINGANG_MAX = 20 * 1024 * 1024;
const BENACHRICHTIGUNG_ABSTAND = 3600;
// Briefe werden auf ein Vielfaches davon aufgefüllt, damit die Größe einer Datei beim Hoster
// wenig über die Länge der Nachricht verrät.
const BLOCK = 1024;
const ABLAGE_MUSTER = '#^(\.\./)*\.?[A-Za-z0-9_-][A-Za-z0-9._-]*(/[A-Za-z0-9_-][A-Za-z0-9._-]*)*\z#';
// Leerraum nach Unicode (White_Space). PCRE kennt ohne UCP-Modus nur ASCII-Leerraum.
const LEERRAUM = '[\s\x{85}\x{A0}\x{1680}\x{2000}-\x{200A}\x{2028}\x{2029}\x{202F}\x{205F}\x{3000}]';
// Steuerzeichen außer Tabulator und Zeilenumbruch, dazu die Nichtzeichen von Unicode.
const KEIN_TEXT = '[\x{0}-\x{8}\x{B}\x{C}\x{E}-\x{1F}\x{7F}-\x{9F}\x{FDD0}-\x{FDEF}\x{FFFE}\x{FFFF}'
    . '\x{1FFFE}\x{1FFFF}\x{2FFFE}\x{2FFFF}\x{3FFFE}\x{3FFFF}\x{4FFFE}\x{4FFFF}\x{5FFFE}\x{5FFFF}'
    . '\x{6FFFE}\x{6FFFF}\x{7FFFE}\x{7FFFF}\x{8FFFE}\x{8FFFF}\x{9FFFE}\x{9FFFF}\x{AFFFE}\x{AFFFF}'
    . '\x{BFFFE}\x{BFFFF}\x{CFFFE}\x{CFFFF}\x{DFFFE}\x{DFFFF}\x{EFFFE}\x{EFFFF}\x{FFFFE}\x{FFFFF}'
    . '\x{10FFFE}\x{10FFFF}]';
// Unsichtbare Zeichen: weiche Trennung, Füllzeichen und Formatzeichen (Cf), mit denen ein Name,
// ein Betreff oder eine Adresse anders aussehen kann, als sie ist. Ausgenommen sind, was Schriften
// und Emoji brauchen: ZWJ und ZWNJ, Varianten, mongolische Varianten, Emoji-Tags. Einzeilige Felder
// verlieren sie, Seite und E-Mail-Adresse dürfen keine enthalten. Gleich `UNSICHTBAR` in
// src/schaufenster/abholen.rs, das die Werkstatt beim Abholen noch einmal prüft.
const UNSICHTBAR = '[\x{AD}\x{34F}\x{61C}\x{115F}\x{1160}\x{17B4}\x{17B5}\x{180E}\x{3164}\x{FFA0}'
    . '\x{600}-\x{605}\x{6DD}\x{70F}\x{890}-\x{891}\x{8E2}\x{200B}\x{200E}-\x{200F}\x{202A}-\x{202E}'
    . '\x{2060}-\x{206F}\x{FEFF}\x{FFF9}-\x{FFFB}\x{110BD}\x{110CD}\x{13430}-\x{1343F}'
    . '\x{1BCA0}-\x{1BCA3}\x{1D173}-\x{1D17A}\x{E0001}]';
// Einbettung, Überschreibung und Isolierung der Schreibrichtung: Sie ordnen die Anzeige um, auch
// über das Ende einer Nachricht hinaus. Eine Nachricht verliert nur sie; Richtungsmarken (LRM, RLM)
// und Verbinder bleiben, weil Texte in Arabisch, Hebräisch oder mit Emoji sie brauchen. Gleich
// `RICHTUNG` in src/schaufenster/abholen.rs.
const RICHTUNG = '[\x{202A}-\x{202E}\x{2066}-\x{2069}]';
// Hinweise auf die Tagesgrenze holt die Werkstatt beim Abholen; bleibt einer liegen, geht er nach
// so vielen Tagen.
const DECKEL_TAGE = 31;

ini_set('display_errors', '0');
ini_set('html_errors', '0');
header_remove('X-Powered-By');

function antwort(int $status, string $ergebnis, array $mehr = []): never
{
    http_response_code($status);
    header('Content-Type: application/json; charset=utf-8');
    header('Cache-Control: no-store');
    header('X-Content-Type-Options: nosniff');
    header("Content-Security-Policy: default-src 'none'; frame-ancestors 'none'");
    header('Referrer-Policy: no-referrer');
    echo json_encode(['ergebnis' => $ergebnis] + $mehr, JSON_UNESCAPED_UNICODE | JSON_UNESCAPED_SLASHES);
    exit;
}

function fehler(int $status, string $grund, array $mehr = []): never
{
    antwort($status, 'fehler', ['grund' => $grund] + $mehr);
}

function utf8(string $s): bool
{
    return preg_match('//u', $s) === 1;
}

function zeichen(string $s): int
{
    return (int)preg_match_all('/./us', $s);
}

function ohne_leerraum_aussen(string $s): string
{
    return (string)preg_replace('/^' . LEERRAUM . '+|' . LEERRAUM . '+\z/u', '', $s);
}

/**
 * Das Formular aus dem Körper, streng gelesen: höchstens FELDER_MAX Felder, nur gültiges UTF-8,
 * bei doppelten Namen gilt der erste. $_POST bleibt unbenutzt, weil PHP dort Namen umschreibt
 * („a.b“ wird „a_b“) und aus „a[]“ Listen macht.
 */
function formular_lesen(string $koerper): ?array
{
    $felder = [];
    foreach (explode('&', $koerper) as $teil) {
        if ($teil === '') {
            continue;
        }
        $paar = explode('=', $teil, 2);
        $name = urldecode($paar[0]);
        $wert = urldecode($paar[1] ?? '');
        if (!utf8($name) || !utf8($wert) || count($felder) >= FELDER_MAX) {
            return null;
        }
        if (!array_key_exists($name, $felder)) {
            $felder[$name] = $wert;
        }
    }
    return $felder;
}

/** Schema und Host einer Adresse, klein und ohne den Standardport, sonst null. */
function herkunft_von(string $adresse): ?string
{
    if (!preg_match('#^(https?)://([^/?\#]+)#i', trim($adresse), $m)) {
        return null;
    }
    $schema = strtolower($m[1]);
    $host = strtolower($m[2]);
    if (str_contains($host, '@')) {
        return null;
    }
    $standard = $schema === 'https' ? ':443' : ':80';
    if (str_ends_with($host, $standard)) {
        $host = substr($host, 0, -strlen($standard));
    }
    $host = rtrim($host, '.');
    return $host === '' ? null : "$schema://$host";
}

/** Kommt die Anfrage von der eigenen Website? `Origin`, sonst `Referer`; fehlt beides, nein. */
function herkunft_ok(): bool
{
    $quelle = (string)($_SERVER['HTTP_ORIGIN'] ?? ($_SERVER['HTTP_REFERER'] ?? ''));
    $herkunft = herkunft_von($quelle);
    if ($herkunft === null) {
        return false;
    }
    foreach (HERKUENFTE as $erlaubt) {
        if (herkunft_von($erlaubt) === $herkunft) {
            return true;
        }
    }
    return false;
}

function null_bits(string $hash): int
{
    $bits = 0;
    for ($i = 0; $i < strlen($hash); $i++) {
        $byte = ord($hash[$i]);
        if ($byte === 0) {
            $bits += 8;
            continue;
        }
        for ($b = 7; $b >= 0 && (($byte >> $b) & 1) === 0; $b--) {
            $bits++;
        }
        break;
    }
    return $bits;
}

/**
 * Die Rechenaufgabe: Der Browser wählt `aufgabe` = `<unixzeit>:<32 hex>` und sucht eine Zahl
 * `loesung`, sodass SHA-256(`aufgabe:loesung`) mit SCHWIERIGKEIT Null-Bits beginnt.
 */
function aufgabe_pruefen(string $aufgabe, string $loesung, int $jetzt): ?string
{
    if (!preg_match('/^(\d{9,11}):([0-9a-f]{32})\z/', $aufgabe, $m) || !preg_match('/^\d{1,15}\z/', $loesung)) {
        return 'aufgabe';
    }
    $zeit = (int)$m[1];
    if ($zeit < $jetzt - AUFGABE_GUELTIG || $zeit > $jetzt + AUFGABE_VORLAUF) {
        return 'aufgabe_alt';
    }
    if (null_bits(hash('sha256', "$aufgabe:$loesung", true)) < SCHWIERIGKEIT) {
        return 'aufgabe';
    }
    return null;
}

/**
 * Ein einzeiliges Feld: Zeilenumbrüche und Steuerzeichen abgelehnt, unsichtbare Zeichen entfernt
 * (erst dann, damit dabei kein doppelter Leerraum stehen bleibt), Leerraum zusammengezogen.
 */
function einzeilig(string $roh, int $max): array
{
    if (strpbrk($roh, "\r\n") !== false) {
        return [null, 'zeilenumbruch'];
    }
    if (preg_match('/\p{Cc}/u', $roh) !== 0) {
        return [null, 'zeichen'];
    }
    $sichtbar = (string)preg_replace('/' . UNSICHTBAR . '/u', '', $roh);
    $wert = trim((string)preg_replace('/' . LEERRAUM . '+/u', ' ', $sichtbar));
    if (zeichen($wert) > $max) {
        return [null, 'zu_lang'];
    }
    return [$wert, null];
}

/**
 * Eine E-Mail-Adresse wie in src/betrieb/smtp.rs (`adresse`): nur ASCII im lokalen Teil, eine
 * Domain mit Punkt (auch internationalisiert), keine IP-Adresse.
 */
function email_pruefen(string $roh): array
{
    $e = ohne_leerraum_aussen($roh);
    if ($e === '') {
        return [null, 'fehlt'];
    }
    if (strpbrk($e, "\r\n") !== false) {
        return [null, 'zeilenumbruch'];
    }
    if (zeichen($e) > EMAIL_MAX) {
        return [null, 'zu_lang'];
    }
    // Der Hangul-Füller (U+3164) ist ein Buchstabe und käme sonst in die Domain.
    if (preg_match('/\p{Cc}|' . LEERRAUM . '|' . UNSICHTBAR . '/u', $e) !== 0) {
        return [null, 'format'];
    }
    $at = strrpos($e, '@');
    if ($at === false) {
        return [null, 'format'];
    }
    $lokal = substr($e, 0, $at);
    $domain = substr($e, $at + 1);
    if ($lokal === '' || strlen($lokal) > 64 || preg_match('/^[A-Za-z0-9!#$%&\'*+\/=?^_`{|}~.-]+\z/', $lokal) !== 1
        || str_starts_with($lokal, '.') || str_ends_with($lokal, '.') || str_contains($lokal, '..')) {
        return [null, 'format'];
    }
    if (str_starts_with($domain, '[') || filter_var($domain, FILTER_VALIDATE_IP) !== false) {
        return [null, 'format'];
    }
    $teile = explode('.', $domain);
    if (count($teile) < 2) {
        return [null, 'format'];
    }
    foreach ($teile as $t) {
        if ($t === '' || strlen($t) > 63 || str_starts_with($t, '-') || str_ends_with($t, '-')) {
            return [null, 'format'];
        }
    }
    if (preg_match('/^[\p{L}\p{N}\p{M}.-]+\z/u', $domain) !== 1 || preg_match('/^\d+\z/', end($teile)) === 1) {
        return [null, 'format'];
    }
    return [$e, null];
}

/**
 * Ein längerer Text: ohne Steuer- und Nichtzeichen und ohne Steuerzeichen der Schreibrichtung,
 * Zeilenenden als „\n“, außen ohne Leerraum.
 */
function text_bereinigen(string $roh): string
{
    $s = (string)preg_replace('/' . KEIN_TEXT . '|' . RICHTUNG . '/u', '', $roh);
    return ohne_leerraum_aussen(str_replace(["\r\n", "\r"], "\n", $s));
}

function felder_pruefen(array $f): array
{
    $fehler = [];
    [$name, $e] = einzeilig($f['name'] ?? '', NAME_MAX);
    if ($e !== null) {
        $fehler['name'] = $e;
    }
    $betreff = '';
    if (BETREFF_FELD) {
        [$betreff, $e] = einzeilig($f['betreff'] ?? '', BETREFF_MAX);
        if ($e !== null) {
            $fehler['betreff'] = $e;
        }
    }
    [$email, $e] = email_pruefen($f['email'] ?? '');
    if ($e !== null) {
        $fehler['email'] = $e;
    }
    $nachricht = text_bereinigen($f['nachricht'] ?? '');
    if ($nachricht === '') {
        $fehler['nachricht'] = 'fehlt';
    } elseif (zeichen($nachricht) > NACHRICHT_MAX) {
        $fehler['nachricht'] = 'zu_lang';
    }
    $einwilligung = ($f['einwilligung'] ?? '') === 'ja';
    if (EINWILLIGUNG && !$einwilligung) {
        $fehler['einwilligung'] = 'fehlt';
    }
    $felder = [
        'name' => $name ?? '',
        'email' => $email ?? '',
        'betreff' => $betreff ?? '',
        'nachricht' => $nachricht,
        'einwilligung' => EINWILLIGUNG ? $einwilligung : null,
    ];
    return [$felder, $fehler];
}

/**
 * Wer schreibt, ist nur als Teil der Adresse bekannt: IPv4 ganz, IPv6 als /56, IPv4 in IPv6 als
 * IPv4. Ein Anschluss zu Hause bekommt meist ein /56 (256 Netze zu je /64); mit /64 könnte ein
 * einziger Anschluss die Bremse 256-mal umgehen. Dass sich Mobilfunkkunden ein /56 teilen, kostet
 * dagegen wenig: Fünf Nachrichten je Stunde reichen für ein Kontaktformular. Gespeichert wird davon
 * nur ein gekürzter HMAC mit dem Tagessalz.
 */
function absender_teil(): string
{
    $bin = @inet_pton((string)($_SERVER['REMOTE_ADDR'] ?? ''));
    if ($bin === false) {
        return 'unbekannt';
    }
    if (strlen($bin) === 16) {
        return str_starts_with($bin, str_repeat("\0", 10) . "\xff\xff") ? substr($bin, 12) : substr($bin, 0, 7);
    }
    return $bin;
}

/**
 * Der Name, unter dem die Bremse einen Absender in dieser Stunde zählt: die ersten 16 Bit des
 * HMAC. Mehr braucht die Bremse nicht (zwei Absender teilen sich selten einen Zähler, und dann
 * nur eine Stunde lang), und wer Salz und Namen vom Webspace kopiert, kann daraus keine Adresse
 * zurückrechnen: Auf jeden Namen passen 65 536 IPv4-Adressen.
 */
function absender_name(string $salz, int $jetzt): string
{
    return gmdate('YmdH', $jetzt) . '-' . substr(hash_hmac('sha256', absender_teil(), $salz), 0, 4);
}

/**
 * Steht vor dem Webspace ein Zwischenserver, der die Adresse des Besuchers in einem Kopf
 * weiterreicht (X-Forwarded-For, Forwarded, CF-Connecting-IP), PHP aber seine eigene zeigt? Dann
 * zählt die Bremse alle Besucher als einen. Nur für die Probe der Werkstatt und nur ja oder nein:
 * Keine Adresse kommt in den Brief. Steht REMOTE_ADDR selbst im Kopf, hat der Server die Adresse
 * schon übernommen (etwa mod_remoteip), und alles ist in Ordnung.
 */
function zwischenserver(): bool
{
    $koepfe = '';
    foreach (['HTTP_X_FORWARDED_FOR', 'HTTP_FORWARDED', 'HTTP_CF_CONNECTING_IP'] as $k) {
        $koepfe .= ' ' . (string)($_SERVER[$k] ?? '');
    }
    if (trim($koepfe) === '') {
        return false;
    }
    $selbst = @inet_pton((string)($_SERVER['REMOTE_ADDR'] ?? ''));
    foreach (preg_split('/[\s,;="\[\]]+/', $koepfe, -1, PREG_SPLIT_NO_EMPTY) ?: [] as $teil) {
        // „for=192.0.2.1:8080“ nennt IPv4 mit Port.
        if (preg_match('/^(\d{1,3}(?:\.\d{1,3}){3}):\d+\z/', $teil, $m) === 1) {
            $teil = $m[1];
        }
        $bin = @inet_pton($teil);
        if ($bin !== false && $bin === $selbst) {
            return false;
        }
    }
    return true;
}

/** Was die Werkstatt für eine Probe unterschreibt: Kennung und Rechenaufgabe. */
function probe_text(string $kennung, string $aufgabe): string
{
    return "publisher-briefkasten-probe\n$kennung\n$aufgabe";
}

/**
 * Was eine Probe der Werkstatt schreibt, immer gleich (`PROBE_FELDER` in probe.rs). Die Unterschrift
 * deckt nur Kennung und Aufgabe; weil der Briefkasten als Probe nichts anderes annimmt, trägt eine
 * mitgelesene Probe auch keine andere Nachricht an der Tagesgrenze vorbei.
 */
const PROBE_FELDER = [
    'name' => 'Werkstatt',
    'email' => 'probe@publisher.invalid',
    'betreff' => 'Probe',
    'nachricht' => 'Probe der Werkstatt: Diese Nachricht prüft den Briefkasten und wird gleich wieder abgeholt.',
    'einwilligung' => 'ja',
    'seite' => '/',
    'baustein' => 'probe',
];

/** Schreibt die Probe genau, was eine Probe der Werkstatt schreibt? */
function probe_inhalt_gleich(array $f): bool
{
    foreach (PROBE_FELDER as $name => $wert) {
        if (($f[$name] ?? null) !== $wert) {
            return false;
        }
    }
    return true;
}

/** Merkt sich die Aufgabe als benutzt; `false`, wenn sie es schon war. */
function aufgabe_verbrauchen(string $merker): bool
{
    $m = @fopen($merker, 'x');
    if ($m === false) {
        return false;
    }
    fclose($m);
    return true;
}

/**
 * Ist das eine Probe der Werkstatt? Sie unterschreibt Kennung und Rechenaufgabe mit einem
 * Schlüssel (Ed25519), den sie aus dem privaten Schlüssel des Briefkastens ableitet; hier steht nur
 * der öffentliche Teil. Weil der Briefkasten jede Aufgabe nur einmal annimmt, taugt eine
 * mitgelesene Unterschrift für keine zweite Probe.
 */
function probe_echt(string $kennung, string $aufgabe, string $nachweis): bool
{
    if (preg_match('/^[0-9a-f]{32}\z/', $kennung) !== 1 || preg_match('/^[0-9a-f]{128}\z/', $nachweis) !== 1
        || preg_match('/^[0-9a-f]{64}\z/', PROBE_SCHLUESSEL) !== 1 || PROBE_SCHLUESSEL === str_repeat('0', 64)) {
        return false;
    }
    try {
        return sodium_crypto_sign_verify_detached((string)hex2bin($nachweis), probe_text($kennung, $aufgabe), (string)hex2bin(PROBE_SCHLUESSEL));
    } catch (SodiumException) {
        return false;
    }
}

/** Schreibt unteilbar: erst unter vorläufigem Namen, dann umbenannt, Rechte 0600. */
function schreiben(string $pfad, string $inhalt): bool
{
    $vorlaeufig = dirname($pfad) . '/.' . bin2hex(random_bytes(8)) . '.tmp';
    if (file_put_contents($vorlaeufig, $inhalt) !== strlen($inhalt)) {
        @unlink($vorlaeufig);
        return false;
    }
    @chmod($vorlaeufig, 0600);
    if (!rename($vorlaeufig, $pfad)) {
        @unlink($vorlaeufig);
        return false;
    }
    return true;
}

function zahl_lesen(string $pfad): int
{
    $s = @file_get_contents($pfad);
    return is_string($s) && preg_match('/^\d{1,9}\z/', $s) === 1 ? (int)$s : 0;
}

/**
 * Räumt die Bremse auf: Salz und Tageszähler gelten nur heute, Absender nur in dieser Stunde,
 * benutzte Aufgaben 35 Minuten, Hinweise auf die Tagesgrenze DECKEL_TAGE. Mit dem Salz von gestern
 * verschwindet jede Zuordnung.
 */
function bremse_aufraeumen(string $bremse, int $jetzt): void
{
    $tag = gmdate('Ymd', $jetzt);
    $frist = gmdate('Ymd', $jetzt - DECKEL_TAGE * 86400);
    foreach (@scandir($bremse) ?: [] as $n) {
        if ((preg_match('/^(salz|tag)-(\d{8})\z/', $n, $m) === 1 && $m[2] !== $tag)
            || (preg_match('/^deckel-(\d{8})\z/', $n, $m) === 1 && strcmp($m[1], $frist) < 0)) {
            @unlink("$bremse/$n");
        }
    }
    $stunde = gmdate('YmdH', $jetzt) . '-';
    foreach (@scandir("$bremse/absender") ?: [] as $n) {
        if ($n[0] !== '.' && !str_starts_with($n, $stunde)) {
            @unlink("$bremse/absender/$n");
        }
    }
    foreach (@scandir("$bremse/aufgaben") ?: [] as $n) {
        $pfad = "$bremse/aufgaben/$n";
        if ($n[0] !== '.' && (int)@filemtime($pfad) < $jetzt - AUFGABE_MERKEN) {
            @unlink($pfad);
        }
    }
}

/**
 * Räumt bei jeder Anfrage auf, auch bei einer abgelehnten: Kommt lange keine Nachricht, blieben
 * Salz und Absender sonst liegen. Wartet nie; hält gerade jemand die Sperre, räumt der auf.
 */
function nebenbei_aufraeumen(string $bremse, int $jetzt): void
{
    if (!is_dir($bremse)) {
        return;
    }
    $sperre = @fopen("$bremse/sperre", 'c');
    if ($sperre === false) {
        return;
    }
    if (flock($sperre, LOCK_EX | LOCK_NB)) {
        bremse_aufraeumen($bremse, $jetzt);
        flock($sperre, LOCK_UN);
    }
    fclose($sperre);
}

/** Reste abgebrochener Schreibvorgänge, älter als eine Stunde. */
function reste_entfernen(array $ordner, int $jetzt): void
{
    foreach ($ordner as $o) {
        foreach (@scandir($o) ?: [] as $n) {
            if (str_ends_with($n, '.tmp') && (int)@filemtime("$o/$n") < $jetzt - 3600) {
                @unlink("$o/$n");
            }
        }
    }
}

/**
 * Ist im Eingang noch Platz? Es zählen nur gewöhnliche Dateien: `lstat` folgt keiner Verknüpfung,
 * damit eine Verknüpfung auf eine große Datei den Eingang nicht als voll erscheinen lässt.
 */
function eingang_voll(string $eingang): bool
{
    $anzahl = 0;
    $groesse = 0;
    foreach (@scandir($eingang) ?: [] as $n) {
        if (str_ends_with($n, '.brief')) {
            $st = @lstat("$eingang/$n");
            if ($st !== false && ($st['mode'] & 0170000) === 0100000) {
                $anzahl++;
                $groesse += $st['size'];
            }
        }
    }
    return $anzahl >= BRIEFE_MAX || $groesse >= EINGANG_MAX;
}

function benachrichtigen(string $bremse, int $jetzt): void
{
    if (BENACHRICHTIGUNG === '' || !function_exists('mail')) {
        return;
    }
    $datei = "$bremse/benachrichtigt";
    $zuletzt = @filemtime($datei);
    if ($zuletzt !== false && $zuletzt > $jetzt - BENACHRICHTIGUNG_ABSTAND) {
        return;
    }
    @touch($datei, $jetzt);
    $betreff = '=?UTF-8?B?' . base64_encode(BENACHRICHTIGUNG_BETREFF) . '?=';
    @mail(BENACHRICHTIGUNG, $betreff, BENACHRICHTIGUNG_TEXT, [
        'MIME-Version' => '1.0',
        'Content-Type' => 'text/plain; charset=utf-8',
        'Auto-Submitted' => 'auto-generated',
    ]);
}

/**
 * Der Teil, der etwas schreibt, unter einer Sperre: Bremse, Platz im Eingang, Aufgabe als benutzt
 * merken, Brief ablegen, zählen. Gibt [Status, Grund] zurück; Grund null heißt angenommen.
 */
function ablegen(string $ablage, string $aufgabe, array $brief, string $schluessel, int $jetzt): array
{
    $eingang = "$ablage/eingang";
    $bremse = "$ablage/bremse";
    foreach ([$eingang, $bremse, "$bremse/absender", "$bremse/aufgaben"] as $ordner) {
        if (!is_dir($ordner) && !@mkdir($ordner, 0700) && !is_dir($ordner)) {
            return [503, 'einrichtung'];
        }
    }
    $sperre = @fopen("$bremse/sperre", 'c');
    if ($sperre === false || !flock($sperre, LOCK_EX)) {
        return [503, 'einrichtung'];
    }
    try {
        bremse_aufraeumen($bremse, $jetzt);
        reste_entfernen([$bremse, "$bremse/absender", $eingang], $jetzt);
        $tag = gmdate('Ymd', $jetzt);
        $salz = @file_get_contents("$bremse/salz-$tag");
        if (!is_string($salz) || strlen($salz) !== 32) {
            $salz = random_bytes(32);
            if (!schreiben("$bremse/salz-$tag", $salz)) {
                return [503, 'einrichtung'];
            }
        }
        $absender = "$bremse/absender/" . absender_name($salz, $jetzt);
        $tageszaehler = "$bremse/tag-$tag";
        $je_absender = zahl_lesen($absender);
        $je_tag = zahl_lesen($tageszaehler);
        $probe = isset($brief['probe']);
        $merker = "$bremse/aufgaben/" . hash('sha256', $aufgabe);
        // Eine Probe verbraucht ihre Aufgabe schon vor den Grenzen: Weist der Briefkasten sie ab
        // (Bremse, voll), taugt ihre Unterschrift für keinen zweiten Versuch. Besucher behalten
        // ihre Aufgabe, bis die Nachricht angenommen ist.
        if ($probe && !aufgabe_verbrauchen($merker)) {
            return [409, 'aufgabe_benutzt'];
        }
        if ($je_absender >= JE_STUNDE) {
            return [429, 'bremse'];
        }
        // Die Tagesgrenze hält eine Flut auf. Weist sie jemanden ab, bleibt ein Hinweis liegen,
        // den die Werkstatt beim nächsten Abholen meldet: Das Formular soll nicht still nichts
        // mehr annehmen. Die Probe der Werkstatt prüft die Einrichtung; sie zählt hier nicht mit
        // und wird nicht aufgehalten.
        if (!$probe && $je_tag >= JE_TAG) {
            @touch("$bremse/deckel-$tag");
            return [429, 'tagesdeckel'];
        }
        if (eingang_voll($eingang)) {
            return [503, 'voll'];
        }
        if (!$probe && !aufgabe_verbrauchen($merker)) {
            return [409, 'aufgabe_benutzt'];
        }

        $klar = json_encode($brief, JSON_UNESCAPED_UNICODE | JSON_UNESCAPED_SLASHES | JSON_THROW_ON_ERROR);
        $klar .= str_repeat(' ', BLOCK - strlen($klar) % BLOCK);
        $verschluesselt = sodium_crypto_box_seal($klar, $schluessel);
        sodium_memzero($klar);
        $name = gmdate('Ymd\THis\Z', $jetzt) . '-' . bin2hex(random_bytes(8)) . '.brief';
        if (!schreiben("$eingang/$name", $verschluesselt)) {
            return [503, 'einrichtung'];
        }
        schreiben($absender, (string)($je_absender + 1));
        // Die Probe der Werkstatt holt die Werkstatt gleich selbst ab: kein Zähler, keine E-Mail.
        if (!$probe) {
            schreiben($tageszaehler, (string)($je_tag + 1));
            benachrichtigen($bremse, $jetzt);
        }
        return [200, null];
    } finally {
        flock($sperre, LOCK_UN);
        fclose($sperre);
    }
}

function annehmen(): never
{
    $schluessel = preg_match('/^[0-9a-f]{64}\z/', OEFFENTLICHER_SCHLUESSEL) === 1 ? hex2bin(OEFFENTLICHER_SCHLUESSEL) : '';
    if (!function_exists('sodium_crypto_box_seal') || strlen($schluessel) !== 32 || $schluessel === str_repeat("\0", 32)
        || preg_match(ABLAGE_MUSTER, ABLAGE) !== 1) {
        fehler(503, 'einrichtung');
    }
    umask(0077);
    $ablage = __DIR__ . '/' . ABLAGE;
    nebenbei_aufraeumen("$ablage/bremse", time());
    if (($_SERVER['REQUEST_METHOD'] ?? '') !== 'POST') {
        header('Allow: POST');
        fehler(405, 'methode');
    }
    $typ = strtolower(trim(explode(';', (string)($_SERVER['CONTENT_TYPE'] ?? ''), 2)[0]));
    if ($typ !== 'application/x-www-form-urlencoded') {
        fehler(415, 'typ');
    }
    $angegeben = (string)($_SERVER['CONTENT_LENGTH'] ?? '');
    if ($angegeben !== '' && (preg_match('/^\d{1,9}\z/', $angegeben) !== 1 || (int)$angegeben > KOERPER_MAX)) {
        fehler(413, 'groesse');
    }
    $koerper = file_get_contents('php://input', false, null, 0, KOERPER_MAX + 1);
    if (!is_string($koerper) || strlen($koerper) > KOERPER_MAX) {
        fehler(413, 'groesse');
    }
    if (!herkunft_ok()) {
        fehler(403, 'herkunft');
    }
    $f = formular_lesen($koerper);
    if ($f === null) {
        fehler(400, 'formular');
    }
    // Honigtopf: Menschen sehen das Feld nicht. Wer es füllt, bekommt dieselbe Antwort wie bei
    // Erfolg, damit ein Programm nichts daraus lernt.
    if (($f['website'] ?? '') !== '') {
        antwort(200, 'angenommen');
    }
    $jetzt = time();
    $aufgabe = $f['aufgabe'] ?? '';
    $grund = aufgabe_pruefen($aufgabe, $f['loesung'] ?? '', $jetzt);
    if ($grund === 'aufgabe_alt') {
        // Die Uhr des Besuchers geht falsch: Mit der Zeit des Servers rechnet der Browser neu.
        fehler(400, $grund, ['jetzt' => $jetzt]);
    }
    if ($grund !== null) {
        fehler(400, $grund);
    }
    $seite = $f['seite'] ?? '';
    $sprache = $f['sprache'] ?? '';
    $baustein = $f['baustein'] ?? '';
    $probe = $f['probe'] ?? '';
    $nachweis = $f['probe_nachweis'] ?? '';
    // Dieselben Regeln wie beim Abholen (abholen.rs › lesen): Was hier durchgeht, nimmt auch die
    // Werkstatt an, sonst wanderte es in die Quarantäne. `\p{Cc}` mit /u trifft auch U+0080 bis
    // U+009F.
    if (!str_starts_with($seite, '/') || preg_match('/\p{Cc}|' . UNSICHTBAR . '/u', $seite) !== 0 || zeichen($seite) > SEITE_MAX
        || preg_match('/^[a-z]{2}\z/', $sprache) !== 1
        || preg_match('/^[A-Za-z0-9_.:-]{1,100}\z/', $baustein) !== 1) {
        fehler(400, 'formular');
    }
    // Eine Probe ohne gültige Unterschrift der Werkstatt oder mit anderem Inhalt gilt nicht, bevor
    // sie etwas zählt.
    if (($probe !== '' || $nachweis !== '') && (!probe_echt($probe, $aufgabe, $nachweis) || !probe_inhalt_gleich($f))) {
        fehler(400, 'probe');
    }
    [$felder, $feldfehler] = felder_pruefen($f);
    if ($feldfehler !== []) {
        fehler(422, 'felder', ['felder' => $feldfehler]);
    }
    $brief = [
        'art' => 'publisher-brief',
        'fassung' => FASSUNG,
        'empfangen' => gmdate('Y-m-d\TH:i:s\Z', $jetzt),
        'seite' => $seite,
        'sprache' => $sprache,
        'baustein' => $baustein,
        'felder' => $felder,
    ];
    if ($probe !== '') {
        // Für die Selbstprüfung: Sieht der Briefkasten eine private Adresse oder reicht ein
        // Zwischenserver die des Besuchers nur im Kopf weiter, träfe die Bremse je Absender alle
        // Besucher zugleich. Die Adresse selbst kommt nicht in den Brief. Aufgabe und Unterschrift
        // prüft die Werkstatt beim Abholen noch einmal.
        $brief['probe'] = $probe;
        $brief['probe_aufgabe'] = $aufgabe;
        $brief['probe_nachweis'] = $nachweis;
        $brief['absender_oeffentlich'] = filter_var($_SERVER['REMOTE_ADDR'] ?? '', FILTER_VALIDATE_IP,
            FILTER_FLAG_NO_PRIV_RANGE | FILTER_FLAG_NO_RES_RANGE) !== false;
        $brief['zwischenserver'] = zwischenserver();
    }
    if (!is_dir($ablage)) {
        fehler(503, 'einrichtung');
    }
    ignore_user_abort(true);
    [$status, $grund] = ablegen($ablage, $aufgabe, $brief, $schluessel, $jetzt);
    if ($grund !== null) {
        fehler($status, $grund);
    }
    antwort(200, 'angenommen');
}

try {
    annehmen();
} catch (Throwable) {
    fehler(500, 'intern');
}
