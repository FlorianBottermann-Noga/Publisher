<?php
/*
 * Prüfungen des Briefkastens (docs/SICHERHEIT.md › 14). Aufruf: `php briefkasten/tests/pruefen.php`.
 *
 * Legt in einem Wegwerf-Ordner einen Web-Ordner und daneben `publisher/` an, füllt die Vorlage
 * wie Publisher, startet `php -S` und schickt gültige und ungültige Anfragen. Braucht nur PHP
 * mit `sodium`, keine weiteren Erweiterungen.
 */

declare(strict_types=1);

const HERKUNFT = 'https://beispiel.example.org';
const TEST_SCHWIERIGKEIT = 10;

$vorlage_pfad = dirname(__DIR__) . '/briefkasten.php';
$vorlage = file_get_contents($vorlage_pfad);
$fehlschlaege = [];
$geprueft = 0;

function pruefe(bool $bedingung, string $was): void
{
    global $fehlschlaege, $geprueft;
    $geprueft++;
    if (!$bedingung) {
        $fehlschlaege[] = $was;
        fwrite(STDERR, "FEHLER: $was\n");
    }
}

/** Ersetzt den Abschnitt zwischen „// <werte>“ und „// </werte>“ wie der Erzeuger in Publisher. */
function fuellen(string $vorlage, array $werte): string
{
    $zeilen = ["// <werte> Diesen Abschnitt setzt Publisher für jede Website neu ein."];
    foreach ($werte as $name => $wert) {
        $zeilen[] = "const $name = " . php_wert($wert) . ';';
    }
    $zeilen[] = '// </werte>';
    $neu = preg_replace('#// <werte>.*?// </werte>#s', implode("\n", $zeilen), $vorlage, 1, $anzahl);
    if ($anzahl !== 1) {
        throw new RuntimeException('Abschnitt <werte> fehlt in der Vorlage');
    }
    return $neu;
}

function php_wert(mixed $wert): string
{
    return match (true) {
        is_bool($wert) => $wert ? 'true' : 'false',
        is_int($wert) => (string)$wert,
        is_array($wert) => '[' . implode(', ', array_map('php_wert', $wert)) . ']',
        default => "'" . str_replace(['\\', "'"], ['\\\\', "\\'"], (string)$wert) . "'",
    };
}

function ohne_werte(string $s): string
{
    return (string)preg_replace('#// <werte>.*?// </werte>#s', '', $s);
}

function ordner_leeren(string $ordner): void
{
    if (!is_dir($ordner)) {
        return;
    }
    foreach (new RecursiveIteratorIterator(new RecursiveDirectoryIterator($ordner, FilesystemIterator::SKIP_DOTS), RecursiveIteratorIterator::CHILD_FIRST) as $d) {
        $d->isDir() ? rmdir($d->getPathname()) : unlink($d->getPathname());
    }
}

function freier_port(): int
{
    $s = stream_socket_server('tcp://127.0.0.1:0');
    $name = stream_socket_get_name($s, false);
    fclose($s);
    return (int)substr($name, strrpos($name, ':') + 1);
}

/** Eine HTTP-Anfrage über einen eigenen Socket, damit kein curl und kein allow_url_fopen nötig ist. */
function anfrage(string $methode, string $pfad, array $kopf = [], string $koerper = ''): array
{
    global $port;
    $s = fsockopen('127.0.0.1', $port, $nr, $text, 5);
    if ($s === false) {
        throw new RuntimeException("keine Verbindung: $text");
    }
    $zeilen = ["$methode $pfad HTTP/1.1", "Host: 127.0.0.1:$port", 'Connection: close'];
    foreach ($kopf as $n => $w) {
        $zeilen[] = "$n: $w";
    }
    if ($methode !== 'GET' || $koerper !== '') {
        $zeilen[] = 'Content-Length: ' . strlen($koerper);
    }
    fwrite($s, implode("\r\n", $zeilen) . "\r\n\r\n" . $koerper);
    $antwort = stream_get_contents($s);
    fclose($s);
    [$kopfteil, $inhalt] = array_pad(explode("\r\n\r\n", $antwort, 2), 2, '');
    $kopfzeilen = explode("\r\n", $kopfteil);
    preg_match('#^HTTP/\S+ (\d{3})#', array_shift($kopfzeilen), $m);
    $koepfe = [];
    foreach ($kopfzeilen as $z) {
        [$n, $w] = array_pad(explode(':', $z, 2), 2, '');
        $koepfe[strtolower(trim($n))][] = trim($w);
    }
    return ['status' => (int)($m[1] ?? 0), 'koepfe' => $koepfe, 'json' => json_decode($inhalt, true), 'roh' => $inhalt];
}

function null_bits_test(string $hash): int
{
    $bits = 0;
    foreach (str_split($hash) as $c) {
        $b = ord($c);
        if ($b === 0) {
            $bits += 8;
            continue;
        }
        while (($b & 0x80) === 0) {
            $bits++;
            $b <<= 1;
        }
        break;
    }
    return $bits;
}

function aufgabe(?int $zeit = null): string
{
    return ($zeit ?? time()) . ':' . bin2hex(random_bytes(16));
}

function loesen(string $aufgabe, int $schwierigkeit = TEST_SCHWIERIGKEIT): string
{
    for ($n = 0; ; $n++) {
        if (null_bits_test(hash('sha256', "$aufgabe:$n", true)) >= $schwierigkeit) {
            return (string)$n;
        }
    }
}

function zu_leicht(string $aufgabe): string
{
    for ($n = 0; ; $n++) {
        if (null_bits_test(hash('sha256', "$aufgabe:$n", true)) < TEST_SCHWIERIGKEIT) {
            return (string)$n;
        }
    }
}

function felder(array $aenderungen = []): array
{
    $a = aufgabe();
    return array_merge([
        'name' => 'Alex Beispiel',
        'email' => 'alex@beispiel.example.org',
        'betreff' => 'Eine Frage',
        'nachricht' => "Hallo,\r\nKANARIENVOGEL-" . bin2hex(random_bytes(6)) . "\r\nGrüße",
        'einwilligung' => 'ja',
        'website' => '',
        'seite' => '/kontakt/',
        'sprache' => 'de',
        'baustein' => 'b-kontakt',
        'aufgabe' => $a,
        'loesung' => loesen($a),
    ], $aenderungen);
}

function senden(array $felder, array $kopf = ['Origin' => HERKUNFT], string $pfad = '/briefkasten.php'): array
{
    $kopf += ['Content-Type' => 'application/x-www-form-urlencoded'];
    return anfrage('POST', $pfad, $kopf, http_build_query($felder, '', '&', PHP_QUERY_RFC1738));
}

/** Was eine Probe der Werkstatt schreibt (wie `PROBE_FELDER` in briefkasten.php und probe.rs). */
const PROBE_INHALT = [
    'name' => 'Werkstatt',
    'email' => 'probe@publisher.invalid',
    'betreff' => 'Probe',
    'nachricht' => 'Probe der Werkstatt: Diese Nachricht prüft den Briefkasten und wird gleich wieder abgeholt.',
    'einwilligung' => 'ja',
    'seite' => '/',
    'baustein' => 'probe',
];

/** Felder einer Probe der Werkstatt: Kennung und Unterschrift über Kennung und Aufgabe. */
function probe_felder(array $aenderungen = [], ?string $geheim = null): array
{
    global $probe_paar;
    $f = felder(array_merge(PROBE_INHALT, $aenderungen));
    $kennung = $f['probe'] ?? bin2hex(random_bytes(16));
    $text = "publisher-briefkasten-probe\n$kennung\n{$f['aufgabe']}";
    $f['probe'] = $kennung;
    $f['probe_nachweis'] ??= bin2hex(sodium_crypto_sign_detached($text, $geheim ?? sodium_crypto_sign_secretkey($probe_paar)));
    return $f;
}

/**
 * Führt `$code` nach den Funktionen der gefüllten Vorlage aus (ohne `annehmen()`) und liest, was er
 * als JSON ausgibt: So lassen sich einzelne Funktionen prüfen, ohne dass der Test sie nachbaut.
 */
function in_der_vorlage(string $code): mixed
{
    global $gefuellt, $wurzel;
    $ende = strrpos($gefuellt, "\ntry {\n    annehmen();");
    $datei = "$wurzel/treiber.php";
    file_put_contents($datei, substr($gefuellt, 0, (int)$ende) . "\n" . $code . "\n");
    $befehl = escapeshellarg(PHP_BINARY);
    if (php_ini_loaded_file() !== false) {
        $befehl .= ' -c ' . escapeshellarg(php_ini_loaded_file());
    }
    $aus = [];
    exec($befehl . ' ' . escapeshellarg($datei), $aus, $status);
    unlink($datei);
    return $status === 0 ? json_decode(implode("\n", $aus), true) : null;
}

function briefe(): array
{
    global $publisher;
    return glob("$publisher/eingang/*.brief") ?: [];
}

function oeffnen(string $datei): ?array
{
    global $paar;
    $klar = sodium_crypto_box_seal_open((string)file_get_contents($datei), $paar);
    return is_string($klar) ? json_decode($klar, true) : null;
}

function zuruecksetzen(): void
{
    global $publisher;
    ordner_leeren($publisher);
}

// ---------------------------------------------------------------------------------------------
// Aufbau

$wurzel = sys_get_temp_dir() . '/briefkasten-pruefung-' . bin2hex(random_bytes(4));
$web = "$wurzel/web";
$publisher = "$wurzel/publisher";
mkdir($web, 0700, true);
mkdir($publisher, 0700, true);

$paar = sodium_crypto_box_keypair();
$probe_paar = sodium_crypto_sign_keypair();
$werte = [
    'FASSUNG' => '1.0.0',
    'OEFFENTLICHER_SCHLUESSEL' => bin2hex(sodium_crypto_box_publickey($paar)),
    'PROBE_SCHLUESSEL' => bin2hex(sodium_crypto_sign_publickey($probe_paar)),
    'ABLAGE' => '../publisher',
    'HERKUENFTE' => [HERKUNFT],
    'SCHWIERIGKEIT' => TEST_SCHWIERIGKEIT,
    'BETREFF_FELD' => true,
    'EINWILLIGUNG' => true,
    'BENACHRICHTIGUNG' => '',
    'BENACHRICHTIGUNG_BETREFF' => 'Neuer Brief',
    'BENACHRICHTIGUNG_TEXT' => "Im Briefkasten liegt ein neuer Brief.\nÖffne Publisher, um ihn abzuholen.",
];
$gefuellt = fuellen($vorlage, $werte);
file_put_contents("$web/briefkasten.php", $gefuellt);
// Die Vorlage selbst, ungefüllt: Sie darf nichts annehmen.
file_put_contents("$web/vorlage.php", $vorlage);

$port = freier_port();
$befehl = [PHP_BINARY];
if (php_ini_loaded_file() !== false) {
    array_push($befehl, '-c', php_ini_loaded_file());
}
array_push($befehl, '-S', "127.0.0.1:$port", '-t', $web);
$server = proc_open($befehl, [0 => ['pipe', 'r'], 1 => ['file', "$wurzel/server.log", 'a'], 2 => ['file', "$wurzel/server.log", 'a']], $rohre);
for ($i = 0; $i < 100; $i++) {
    $probe = @fsockopen('127.0.0.1', $port, $nr, $text, 0.2);
    if ($probe !== false) {
        fclose($probe);
        break;
    }
    usleep(100000);
}

try {
    // --- Vorlage -----------------------------------------------------------------------------
    $lint = [];
    exec(escapeshellarg(PHP_BINARY) . ' -l ' . escapeshellarg($vorlage_pfad), $lint, $code);
    pruefe($code === 0, 'php -l auf der Vorlage');
    pruefe(ohne_werte($gefuellt) === ohne_werte($vorlage), 'außerhalb von <werte> byte-gleich mit der Vorlage');
    pruefe(substr_count($vorlage, '// <werte>') === 1 && substr_count($vorlage, '// </werte>') === 1, 'genau ein Abschnitt <werte>');
    foreach (['include', 'require', 'eval(', 'exec(', 'system(', 'passthru', 'shell_exec', 'popen', 'proc_open', 'unserialize', 'readfile', 'move_uploaded_file', '$_FILES', '$_COOKIE', 'setcookie', 'session_', 'curl_', 'fsockopen'] as $verboten) {
        pruefe(stripos(ohne_werte($vorlage), $verboten) === false, "Vorlage ohne „{$verboten}“");
    }

    $r = senden(felder(), ['Origin' => HERKUNFT], '/vorlage.php');
    pruefe($r['status'] === 503 && ($r['json']['grund'] ?? '') === 'einrichtung', 'ungefüllte Vorlage nimmt nichts an');

    // --- Methode, Typ, Größe -----------------------------------------------------------------
    $r = anfrage('GET', '/briefkasten.php');
    pruefe($r['status'] === 405, 'GET ergibt 405');
    pruefe(($r['koepfe']['allow'][0] ?? '') === 'POST', 'GET nennt Allow: POST');
    pruefe(anfrage('PUT', '/briefkasten.php', ['Origin' => HERKUNFT], 'a=b')['status'] === 405, 'PUT ergibt 405');
    $r = anfrage('POST', '/briefkasten.php', ['Origin' => HERKUNFT, 'Content-Type' => 'text/plain'], 'a=b');
    pruefe($r['status'] === 415, 'text/plain ergibt 415');
    $r = anfrage('POST', '/briefkasten.php', ['Origin' => HERKUNFT, 'Content-Type' => 'multipart/form-data; boundary=x'], "--x--\r\n");
    pruefe($r['status'] === 415, 'multipart ergibt 415');
    $r = anfrage('POST', '/briefkasten.php', ['Origin' => HERKUNFT, 'Content-Type' => 'application/x-www-form-urlencoded'], 'nachricht=' . str_repeat('a', 16400));
    pruefe($r['status'] === 413, 'mehr als 16 KiB ergibt 413');

    // --- Köpfe der Antwort -------------------------------------------------------------------
    pruefe(($r['koepfe']['cache-control'][0] ?? '') === 'no-store', 'Cache-Control: no-store');
    pruefe(($r['koepfe']['x-content-type-options'][0] ?? '') === 'nosniff', 'nosniff');
    pruefe(str_starts_with($r['koepfe']['content-type'][0] ?? '', 'application/json'), 'Antwort als JSON');
    pruefe(!isset($r['koepfe']['set-cookie']), 'kein Cookie');
    pruefe(!isset($r['koepfe']['x-powered-by']), 'kein X-Powered-By');

    // --- Herkunft ----------------------------------------------------------------------------
    pruefe(senden(felder(), ['Origin' => 'https://boese.example.org'])['status'] === 403, 'fremde Herkunft ergibt 403');
    pruefe(senden(felder(), ['Origin' => 'http://beispiel.example.org'])['status'] === 403, 'http statt https ergibt 403');
    pruefe(senden(felder(), ['Origin' => 'https://beispiel.example.org.boese.example.org'])['status'] === 403, 'angehängte Domain ergibt 403');
    pruefe(senden(felder(), ['Origin' => 'null'])['status'] === 403, 'Origin null ergibt 403');
    pruefe(senden(felder(), [])['status'] === 403, 'ohne Origin und Referer 403');
    zuruecksetzen();
    pruefe(senden(felder(), ['Referer' => HERKUNFT . '/kontakt/'])['status'] === 200, 'Referer der eigenen Website genügt');
    pruefe(senden(felder(), ['Origin' => HERKUNFT . ':443'])['status'] === 200, 'Standardport wird ignoriert');
    zuruecksetzen();

    // --- Formular ----------------------------------------------------------------------------
    $r = anfrage('POST', '/briefkasten.php', ['Origin' => HERKUNFT, 'Content-Type' => 'application/x-www-form-urlencoded'], 'name=%FF');
    pruefe($r['status'] === 400 && ($r['json']['grund'] ?? '') === 'formular', 'ungültiges UTF-8 ergibt 400');
    $viele = [];
    for ($i = 0; $i < 40; $i++) {
        $viele["f$i"] = 'x';
    }
    pruefe(senden($viele)['status'] === 400, 'zu viele Felder ergeben 400');
    pruefe(senden(felder(['seite' => 'kontakt']))['status'] === 400, 'Seite ohne Schrägstrich ergibt 400');
    pruefe(senden(felder(['sprache' => 'deutsch']))['status'] === 400, 'ungültige Sprache ergibt 400');
    pruefe(senden(felder(['baustein' => '<b>']))['status'] === 400, 'ungültiger Baustein ergibt 400');

    // --- Honigtopf ---------------------------------------------------------------------------
    $r = senden(felder(['website' => 'https://spam.example.org']));
    pruefe($r['status'] === 200 && ($r['json']['ergebnis'] ?? '') === 'angenommen', 'Honigtopf antwortet wie bei Erfolg');
    pruefe(briefe() === [], 'Honigtopf legt keinen Brief ab');

    // --- Rechenaufgabe -----------------------------------------------------------------------
    pruefe(senden(felder(['aufgabe' => '', 'loesung' => '']))['status'] === 400, 'ohne Aufgabe 400');
    $a = aufgabe();
    $r = senden(felder(['aufgabe' => $a, 'loesung' => zu_leicht($a)]));
    pruefe($r['status'] === 400 && ($r['json']['grund'] ?? '') === 'aufgabe', 'falsche Lösung ergibt 400');
    $a = aufgabe(time() - 1801);
    $r = senden(felder(['aufgabe' => $a, 'loesung' => loesen($a)]));
    pruefe($r['status'] === 400 && ($r['json']['grund'] ?? '') === 'aufgabe_alt', 'Aufgabe älter als 30 Minuten ergibt 400');
    pruefe(abs(($r['json']['jetzt'] ?? 0) - time()) < 10, 'abgelaufene Aufgabe nennt die Zeit des Servers');
    $a = aufgabe(time() + 600);
    pruefe((senden(felder(['aufgabe' => $a, 'loesung' => loesen($a)]))['json']['grund'] ?? '') === 'aufgabe_alt', 'Aufgabe aus der Zukunft ergibt 400');
    $a = aufgabe();
    pruefe(senden(felder(['aufgabe' => strtoupper($a), 'loesung' => loesen(strtoupper($a))]))['status'] === 400, 'Aufgabe nur in Kleinbuchstaben');
    pruefe(briefe() === [], 'abgelehnte Aufgaben legen nichts ab');

    // --- Felder ------------------------------------------------------------------------------
    $r = senden(felder(['email' => 'keine-adresse', 'nachricht' => " \r\n ", 'name' => "Alex\nBeispiel", 'einwilligung' => '', 'betreff' => str_repeat('ä', 151)]));
    pruefe($r['status'] === 422, 'Feldfehler ergeben 422');
    $ff = $r['json']['felder'] ?? [];
    pruefe(($ff['email'] ?? '') === 'format', 'E-Mail-Form wird geprüft');
    pruefe(($ff['nachricht'] ?? '') === 'fehlt', 'leere Nachricht fehlt');
    pruefe(($ff['name'] ?? '') === 'zeilenumbruch', 'Zeilenumbruch im Namen');
    pruefe(($ff['einwilligung'] ?? '') === 'fehlt', 'Einwilligung fehlt');
    pruefe(($ff['betreff'] ?? '') === 'zu_lang', 'Betreff zu lang (Zeichen, nicht Bytes)');
    pruefe(!isset(senden(felder(['betreff' => str_repeat('ä', 150)]))['json']['felder']), '150 Umlaute sind 150 Zeichen');
    zuruecksetzen();
    foreach (['a@b', 'a@1.2.3.4', 'a@[127.0.0.1]', 'a..b@example.org', '.a@example.org', 'a b@example.org', 'a@-x.example.org', 'a@example.123', 'ä@example.org'] as $falsch) {
        pruefe((senden(felder(['email' => $falsch]))['json']['felder']['email'] ?? '') === 'format', "E-Mail „{$falsch}“ abgelehnt");
    }
    $r = senden(felder(['email' => '', 'nachricht' => str_repeat('x', 5001)]));
    pruefe(($r['json']['felder']['email'] ?? '') === 'fehlt' && ($r['json']['felder']['nachricht'] ?? '') === 'zu_lang', 'E-Mail fehlt, Nachricht zu lang');
    pruefe((senden(felder(['name' => "Alex\x07"]))['json']['felder']['name'] ?? '') === 'zeichen', 'Steuerzeichen im Namen');
    pruefe(briefe() === [], 'Feldfehler legen nichts ab');

    // --- Annehmen ----------------------------------------------------------------------------
    zuruecksetzen();
    $gesendet = felder(['email' => 'kim@bücher.example.org', 'name' => "  Kim \u{00A0}  Beispiel ", 'nachricht' => "Zeile 1\r\nZeile 2\x01\u{FFFF}"]);
    $r = senden($gesendet);
    pruefe($r['status'] === 200 && ($r['json']['ergebnis'] ?? '') === 'angenommen', 'gültige Nachricht wird angenommen');
    $liste = briefe();
    pruefe(count($liste) === 1, 'genau ein Brief im Eingang');
    $datei = $liste[0] ?? '';
    pruefe(preg_match('#/\d{8}T\d{6}Z-[0-9a-f]{16}\.brief$#', $datei) === 1, 'Name des Briefs: Zeit und Zufall');
    if (DIRECTORY_SEPARATOR === '/') {
        pruefe((fileperms($datei) & 0777) === 0600, 'Brief hat Rechte 0600');
    }
    $roh = (string)file_get_contents($datei);
    $klar = sodium_crypto_box_seal_open($roh, $paar);
    pruefe(is_string($klar), 'Brief lässt sich mit dem privaten Schlüssel öffnen');
    pruefe(is_string($klar) && strlen($klar) % 1024 === 0, 'Klartext auf 1 KiB aufgefüllt');
    $b = is_string($klar) ? json_decode($klar, true) : null;
    pruefe(($b['art'] ?? '') === 'publisher-brief' && ($b['fassung'] ?? '') === '1.0.0', 'Brief nennt Art und Fassung');
    pruefe(($b['felder']['name'] ?? '') === 'Kim Beispiel', 'Leerraum im Namen zusammengezogen');
    pruefe(($b['felder']['email'] ?? '') === 'kim@bücher.example.org', 'internationalisierte Domain angenommen');
    pruefe(($b['felder']['nachricht'] ?? '') === "Zeile 1\nZeile 2", 'Nachricht ohne Steuer- und Nichtzeichen, Zeilenende \n');
    pruefe(($b['felder']['einwilligung'] ?? null) === true, 'Einwilligung im Brief');
    pruefe(($b['seite'] ?? '') === '/kontakt/' && ($b['sprache'] ?? '') === 'de' && ($b['baustein'] ?? '') === 'b-kontakt', 'Seite, Sprache, Baustein im Brief');
    pruefe(!array_key_exists('probe', $b ?? []) && !array_key_exists('absender_oeffentlich', $b ?? []), 'ein Brief von Besuchern ist keine Probe');
    pruefe(!str_contains((string)$klar, '127.0.0.1'), 'Adresse steht nicht im Brief');
    pruefe(preg_match('/^\d{4}-\d\d-\d\dT\d\d:\d\d:\d\dZ$/', $b['empfangen'] ?? '') === 1, 'Empfangszeit in UTC');

    // Kein Klartext irgendwo unter publisher/
    $kanarienvogel = 'Zeile 2';
    $alles = '';
    foreach (new RecursiveIteratorIterator(new RecursiveDirectoryIterator($publisher, FilesystemIterator::SKIP_DOTS)) as $d) {
        $alles .= file_get_contents($d->getPathname());
    }
    pruefe(!str_contains($alles, $kanarienvogel) && !str_contains($alles, 'kim@') && !str_contains($alles, '127.0.0.1'), 'kein Klartext und keine Adresse auf der Platte');
    pruefe(glob("$publisher/eingang/.*.tmp") === [], 'keine vorläufigen Dateien übrig');

    // --- Doppelt -----------------------------------------------------------------------------
    pruefe(senden($gesendet)['status'] === 409, 'dieselbe Aufgabe ein zweites Mal ergibt 409');
    pruefe(count(briefe()) === 1, 'Wiederholung legt nichts ab');

    // --- Bremse ------------------------------------------------------------------------------
    zuruecksetzen();
    for ($i = 1; $i <= 5; $i++) {
        pruefe(senden(felder())['status'] === 200, "Nachricht $i von 5 in der Stunde");
    }
    $r = senden(felder());
    pruefe($r['status'] === 429 && ($r['json']['grund'] ?? '') === 'bremse', 'die sechste in der Stunde ergibt 429');
    pruefe(count(briefe()) === 5, 'fünf Briefe abgelegt');
    $salze = glob("$publisher/bremse/salz-*") ?: [];
    pruefe(count($salze) === 1 && strlen((string)file_get_contents($salze[0])) === 32, 'ein Tagessalz');
    $absender = glob("$publisher/bremse/absender/*") ?: [];
    pruefe(count($absender) === 1, 'ein Absender in dieser Stunde');
    foreach ($absender as $a) {
        pruefe(preg_match('/^\d{10}-[0-9a-f]{4}$/', basename($a)) === 1, 'Absender nur als gekürzter HMAC (16 Bit) gespeichert');
    }

    zuruecksetzen();
    mkdir("$publisher/bremse", 0700, true);
    $heute = gmdate('Ymd');
    file_put_contents("$publisher/bremse/tag-$heute", '200');
    $r = senden(felder());
    pruefe($r['status'] === 429 && ($r['json']['grund'] ?? '') === 'tagesdeckel', 'nach 200 Briefen am Tag 429 mit eigenem Grund');
    pruefe(is_file("$publisher/bremse/deckel-$heute"), 'die Tagesgrenze hinterlässt einen Hinweis für die Werkstatt');
    $r = senden(probe_felder());
    pruefe($r['status'] === 200, 'die Probe der Werkstatt kommt trotz Tagesgrenze an');
    pruefe(file_get_contents("$publisher/bremse/tag-$heute") === '200', 'die Probe zählt nicht zur Tagesgrenze');
    file_put_contents("$publisher/bremse/tag-20000101", '7');
    file_put_contents("$publisher/bremse/salz-20000101", str_repeat('x', 32));
    file_put_contents("$publisher/bremse/deckel-20000101", '');
    file_put_contents("$publisher/bremse/absender/2000010100-abcd", '3');
    // Schon eine abgelehnte Anfrage räumt auf (hier ein GET).
    anfrage('GET', '/briefkasten.php');
    pruefe(!file_exists("$publisher/bremse/tag-20000101") && !file_exists("$publisher/bremse/salz-20000101"), 'Salz und Zähler von gestern gelöscht, auch ohne neue Nachricht');
    pruefe(!file_exists("$publisher/bremse/absender/2000010100-abcd"), 'Absender früherer Stunden gelöscht, auch ohne neue Nachricht');
    pruefe(!file_exists("$publisher/bremse/deckel-20000101") && is_file("$publisher/bremse/deckel-$heute"), 'alte Hinweise auf die Tagesgrenze gelöscht, der von heute bleibt');

    // --- Probe -------------------------------------------------------------------------------
    zuruecksetzen();
    $gesendet = probe_felder(['probe' => str_repeat('ab', 16)]);
    pruefe(senden($gesendet)['status'] === 200, 'die Probe der Werkstatt wird angenommen');
    $b = oeffnen(briefe()[0] ?? '');
    pruefe(($b['probe'] ?? '') === str_repeat('ab', 16), 'Probe-Kennung im Brief');
    pruefe(($b['probe_aufgabe'] ?? '') === $gesendet['aufgabe'] && ($b['probe_nachweis'] ?? '') === $gesendet['probe_nachweis'], 'Aufgabe und Unterschrift der Probe im Brief');
    pruefe(($b['felder']['nachricht'] ?? '') === PROBE_INHALT['nachricht'] && ($b['baustein'] ?? '') === 'probe', 'der feste Inhalt der Probe im Brief');
    pruefe(($b['absender_oeffentlich'] ?? null) === false, 'Probe erkennt private Absenderadresse (127.0.0.1)');
    pruefe(($b['zwischenserver'] ?? null) === false, 'ohne weitergereichte Adresse kein Zwischenserver');

    // Eine Probe, die an der Bremse scheitert, hat ihre Aufgabe trotzdem verbraucht: Ihre
    // Unterschrift taugt für keinen zweiten Versuch. Eine Nachricht von Besuchern behält sie.
    zuruecksetzen();
    for ($i = 1; $i <= 5; $i++) {
        senden(felder());
    }
    $p = probe_felder();
    $v = felder();
    pruefe(senden($p)['status'] === 429 && senden($v)['status'] === 429, 'Probe und Besucher an der Bremse');
    foreach (glob("$publisher/bremse/absender/*") ?: [] as $a) {
        unlink($a);
    }
    $r = senden($p);
    pruefe($r['status'] === 409 && ($r['json']['grund'] ?? '') === 'aufgabe_benutzt', 'eine abgewiesene Probe lässt sich nicht wiederholen');
    pruefe(senden($v)['status'] === 200, 'eine abgewiesene Nachricht von Besuchern schon');

    zuruecksetzen();
    $fremd = [
        'ohne Unterschrift' => felder(['probe' => bin2hex(random_bytes(16))]),
        'mit fremdem Schlüssel' => probe_felder([], sodium_crypto_sign_secretkey(sodium_crypto_sign_keypair())),
        'Unterschrift ohne Kennung' => array_diff_key(probe_felder(), ['probe' => 1]),
        'Kennung in Großbuchstaben' => probe_felder(['probe' => strtoupper(bin2hex(random_bytes(16)))]),
        'mit anderer Nachricht' => probe_felder(['nachricht' => 'Etwas ganz anderes']),
        'mit anderem Absender' => probe_felder(['email' => 'kim@beispiel.example.org']),
        'auf einer anderen Seite' => probe_felder(['seite' => '/kontakt/', 'baustein' => 'b-kontakt']),
        'ohne Einwilligung' => array_diff_key(probe_felder(), ['einwilligung' => 1]),
    ];
    $alt = probe_felder();
    $neu = felder();
    $fremd['Unterschrift einer anderen Aufgabe'] = ['aufgabe' => $neu['aufgabe'], 'loesung' => $neu['loesung']] + $alt;
    foreach ($fremd as $was => $f) {
        $r = senden($f);
        pruefe($r['status'] === 400 && ($r['json']['grund'] ?? '') === 'probe', "fremde Probe ($was) ergibt 400");
    }
    pruefe(briefe() === [] && (glob("$publisher/bremse/absender/*") ?: []) === [], 'fremde Proben legen nichts ab und zählen nicht');
    pruefe((glob("$publisher/bremse/tag-*") ?: []) === [], 'fremde Proben zählen nicht zur Tagesgrenze');
    $r = senden(probe_felder(), ['Origin' => HERKUNFT, 'X-Forwarded-For' => '203.0.113.7']);
    pruefe($r['status'] === 200, 'Probe hinter einem Zwischenserver angenommen');
    $b = oeffnen(briefe()[0] ?? '');
    pruefe(($b['zwischenserver'] ?? null) === true, 'Probe erkennt einen Zwischenserver');
    pruefe(!str_contains(json_encode($b), '203.0.113.7'), 'die weitergereichte Adresse steht nicht im Brief');
    zuruecksetzen();
    senden(probe_felder(), ['Origin' => HERKUNFT, 'Forwarded' => 'for=127.0.0.1;proto=https']);
    pruefe((oeffnen(briefe()[0] ?? '')['zwischenserver'] ?? null) === false, 'steht die eigene Adresse im Kopf, ist alles in Ordnung');

    // --- Unsichtbare Zeichen -----------------------------------------------------------------
    zuruecksetzen();
    $r = senden(felder(['name' => "Kim\u{200B} Bei\u{00AD}spiel\u{202E}", 'betreff' => "\u{FEFF}Frage \u{1F469}\u{200D}\u{1F4BB}", 'nachricht' => "a\u{202E}b\u{2066}c\u{2069} \u{200F}d\u{200D}e"]));
    pruefe($r['status'] === 200, 'unsichtbare Zeichen verhindern keine Nachricht');
    $b = oeffnen(briefe()[0] ?? '');
    pruefe(($b['felder']['name'] ?? '') === 'Kim Beispiel', 'Name ohne unsichtbare Zeichen');
    pruefe(($b['felder']['betreff'] ?? '') === "Frage \u{1F469}\u{200D}\u{1F4BB}", 'Betreff ohne BOM, Emoji mit ZWJ bleibt');
    pruefe(($b['felder']['nachricht'] ?? '') === "abc \u{200F}d\u{200D}e", 'Nachricht ohne Steuerzeichen der Schreibrichtung, RLM und ZWJ bleiben');
    pruefe(senden(felder(['seite' => "/a\u{0085}b"]))['status'] === 400, 'Seite mit U+0085 ergibt 400');
    pruefe(senden(felder(['seite' => "/a\u{200B}b"]))['status'] === 400, 'Seite mit unsichtbarem Zeichen ergibt 400');
    pruefe(senden(felder(['seite' => "/a\u{202E}b"]))['status'] === 400, 'Seite mit Steuerzeichen der Schreibrichtung ergibt 400');
    pruefe((senden(felder(['email' => "a@b\u{3164}.example.org"]))['json']['felder']['email'] ?? '') === 'format', 'E-Mail mit Hangul-Füller abgelehnt');
    pruefe((senden(felder(['email' => "a@b\u{200B}.example.org"]))['json']['felder']['email'] ?? '') === 'format', 'E-Mail mit unsichtbarem Zeichen abgelehnt');

    // --- Einzelne Funktionen -----------------------------------------------------------------
    $t = in_der_vorlage(<<<'PHP'
        $teil = function (string $a): string { $_SERVER['REMOTE_ADDR'] = $a; return bin2hex(absender_teil()); };
        $zs = function (string $a, array $k): bool { $_SERVER = ['REMOTE_ADDR' => $a] + $k; return zwischenserver(); };
        echo json_encode([
            'v6' => [$teil('2001:db8:1:2ff::1'), $teil('2001:db8:1:200:abcd::9'), $teil('2001:db8:1:300::1')],
            'v4' => [$teil('192.0.2.1'), $teil('::ffff:192.0.2.1')],
            'zs' => [
                $zs('198.51.100.1', ['HTTP_X_FORWARDED_FOR' => '203.0.113.7, 198.51.100.1']),
                $zs('198.51.100.1', ['HTTP_FORWARDED' => 'for="[2001:db8::1]:4711", for=198.51.100.1:443']),
                $zs('198.51.100.1', ['HTTP_CF_CONNECTING_IP' => '203.0.113.7']),
                $zs('198.51.100.1', ['HTTP_X_FORWARDED_FOR' => 'unknown']),
                $zs('198.51.100.1', []),
            ],
        ]);
        PHP);
    pruefe(is_array($t), 'Funktionen der Vorlage lassen sich einzeln aufrufen');
    pruefe(($t['v6'][0] ?? 1) === ($t['v6'][1] ?? 2) && ($t['v6'][0] ?? '') !== ($t['v6'][2] ?? '') && strlen($t['v6'][0] ?? '') === 14, 'IPv6 zählt je /56');
    pruefe(($t['v4'][0] ?? 1) === ($t['v4'][1] ?? 2) && ($t['v4'][0] ?? '') === 'c0000201', 'IPv4 ganz, auch in IPv6');
    pruefe(($t['zs'] ?? []) === [false, false, true, true, false], 'Zwischenserver nur, wenn die eigene Adresse im Kopf fehlt');

    // --- Platz -------------------------------------------------------------------------------
    zuruecksetzen();
    mkdir("$publisher/eingang", 0700, true);
    for ($i = 0; $i < 2000; $i++) {
        touch("$publisher/eingang/alt-$i.brief");
    }
    $r = senden(felder());
    pruefe($r['status'] === 503 && ($r['json']['grund'] ?? '') === 'voll', 'bei 2000 Briefen 503');
    zuruecksetzen();
    mkdir("$publisher/eingang", 0700, true);
    file_put_contents("$publisher/eingang/gross.brief", str_repeat("\0", 20 * 1024 * 1024));
    pruefe(senden(felder())['status'] === 503, 'bei 20 MiB im Eingang 503');
    zuruecksetzen();
    // Eine Verknüpfung zählt nicht, auch wenn sie auf eine große Datei zeigt (lstat). Wo das
    // System keine Verknüpfungen anlegen lässt (Windows ohne Entwicklermodus), entfällt das.
    mkdir("$publisher/eingang", 0700, true);
    file_put_contents("$wurzel/gross", str_repeat("\0", 20 * 1024 * 1024));
    if (@symlink("$wurzel/gross", "$publisher/eingang/verknuepft.brief")) {
        pruefe(senden(felder())['status'] === 200, 'eine Verknüpfung im Eingang zählt nicht');
    }
    @unlink("$wurzel/gross");
    zuruecksetzen();

    // --- Ohne Ablage -------------------------------------------------------------------------
    rmdir($publisher);
    $r = senden(felder());
    pruefe($r['status'] === 503 && ($r['json']['grund'] ?? '') === 'einrichtung', 'ohne Ordner publisher/ 503');
    mkdir($publisher, 0700, true);
} finally {
    proc_terminate($server);
    proc_close($server);
    ordner_leeren($wurzel);
    @rmdir($wurzel);
}

$anzahl = count($fehlschlaege);
echo "Briefkasten: $geprueft Prüfungen, " . ($anzahl === 0 ? 'alle bestanden' : "$anzahl fehlgeschlagen") . "\n";
exit($anzahl === 0 ? 0 : 1);
