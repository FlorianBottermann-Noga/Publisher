# Publisher unter Windows installieren oder aktualisieren (Windows 10 oder 11, 64 Bit), in PowerShell:
#
#   irm https://raw.githubusercontent.com/FlorianBottermann-Noga/Publisher/main/installieren.ps1 | iex
#
# Holt das Manifest der neuesten Fassung, prüft seine Signatur mit dem Paketschlüssel von
# SlowAutomatics, lädt das Installationsprogramm, vergleicht seine Prüfsumme und startet es erst dann
# (docs/INSTALLATION.md). Passt etwas nicht, wird nichts installiert. Keine Umgebungsvariable ändert
# Quelle oder Schlüssel; geprüft von werkzeuge/installationsprobe.py.
#
# Ohne BOM, weil iex daran scheitert. Texte mit „“ stehen in einfachen Anführungszeichen: Für
# PowerShell beenden sie sonst die Zeichenkette. Kein exit: Es schlösse das Fenster.
& {
  $ErrorActionPreference = 'Stop'
  $ProgressPreference = 'SilentlyContinue'
  $Quelle = 'https://github.com/FlorianBottermann-Noga/Publisher/releases/latest/download'
  $Schluessel = 'MCowBQYDK2VwAyEAezhsAUfGLbwmVB9sqaEtwNLhIoEAsijFrC9m1G0D+gY='
  $Anleitung = 'https://github.com/FlorianBottermann-Noga/Publisher/blob/main/docs/INSTALLATION.md'
  $global:LASTEXITCODE = 1

  # Ed25519 (RFC 8032, 5.1.7) mit den Bordmitteln von .NET: Windows PowerShell kann es nicht selbst,
  # und ein fremdes Programm soll dafür nicht nötig sein. Prüft nur, signiert nie.
  function SignaturGueltig([byte[]]$Nachricht, [byte[]]$Signatur, [byte[]]$Oeffentlich) {
    if ($Signatur.Length -ne 64 -or $Oeffentlich.Length -ne 32) { return $false }
    $eins = [bigint]::One; $zwei = [bigint]2
    $p = [bigint]::Pow($zwei, 255) - 19
    $l = [bigint]::Pow($zwei, 252) + [bigint]::Parse('27742317777372353535851937790883648493')
    function Rest([bigint]$x) { $r = [bigint]::Remainder($x, $p); if ($r.Sign -lt 0) { $r + $p } else { $r } }
    function Zahl([byte[]]$b) { New-Object System.Numerics.BigInteger (, [byte[]]($b + [byte]0)) }
    $d = Rest ([bigint](-121665) * [bigint]::ModPow([bigint]121666, $p - 2, $p))
    # Punkte als (X, Y, Z, T) mit x = X/Z, y = Y/Z, x*y = T/Z.
    function Summe($a, $b) {
      $u = Rest (($a[1] - $a[0]) * ($b[1] - $b[0])); $v = Rest (($a[1] + $a[0]) * ($b[1] + $b[0]))
      $c = Rest ($zwei * $a[3] * (Rest ($b[3] * $d))); $z = Rest ($zwei * $a[2] * $b[2])
      $e = $v - $u; $f = $z - $c; $g = $z + $c; $h = $v + $u
      , @((Rest ($e * $f)), (Rest ($g * $h)), (Rest ($f * $g)), (Rest ($e * $h)))
    }
    function Punkt([byte[]]$b) {
      $k = [byte[]]$b.Clone(); $rechts = $k[31] -shr 7; $k[31] = $k[31] -band 127
      $y = Zahl $k
      if ($y -ge $p) { return $null }
      $q = Rest ((Rest ($y * $y - $eins)) * [bigint]::ModPow((Rest ($d * $y * $y + $eins)), $p - 2, $p))
      $x = [bigint]::ModPow($q, ($p + 3) / 8, $p)
      if ((Rest ($x * $x)) -ne $q) { $x = Rest ($x * [bigint]::ModPow($zwei, ($p - 1) / 4, $p)) }
      if ((Rest ($x * $x)) -ne $q) { return $null }
      if ($x.IsZero -and $rechts) { return $null }
      if ([int]($x % $zwei) -ne $rechts) { $x = $p - $x }
      , @($x, $y, $eins, (Rest ($x * $y)))
    }
    $r = Punkt ([byte[]]$Signatur[0..31]); $a = Punkt $Oeffentlich; $s = Zahl ([byte[]]$Signatur[32..63])
    if ($null -eq $r -or $null -eq $a -or $s -ge $l) { return $false }
    $sha = [Security.Cryptography.SHA512]::Create()
    $k = (Zahl $sha.ComputeHash([byte[]]($Signatur[0..31] + $Oeffentlich + $Nachricht))) % $l
    # Gültig, wenn s*B - k*A = R; beide Produkte in einem Durchgang.
    $basis = [byte[]](@(0x58) + @(0x66) * 31); $gB = Punkt $basis
    $gA = @((Rest (-$a[0])), $a[1], $a[2], (Rest (-$a[3]))); $gBA = Summe $gB $gA
    $q = @([bigint]::Zero, $eins, $eins, [bigint]::Zero)
    for ($i = 252; $i -ge 0; $i--) {
      $q = Summe $q $q
      $bs = -not (($s -shr $i).IsEven); $bk = -not (($k -shr $i).IsEven)
      if ($bs -and $bk) { $q = Summe $q $gBA } elseif ($bs) { $q = Summe $q $gB } elseif ($bk) { $q = Summe $q $gA }
    }
    ((Rest ($q[0] - $r[0] * $q[2])).IsZero) -and ((Rest ($q[1] - $r[1] * $q[2])).IsZero)
  }

  function Holen([string]$Datei) {
    try { Invoke-WebRequest -UseBasicParsing -Uri "$Quelle/$Datei" -OutFile (Join-Path $Ordner $Datei) }
    catch { throw "$Datei ließ sich nicht laden ($($_.Exception.Message)). Bist du mit dem Internet verbunden?" }
  }

  $Ordner = Join-Path ([IO.Path]::GetTempPath()) ('publisher-' + [guid]::NewGuid().ToString('N'))
  $offen = $null
  try {
    if ($env:OS -ne 'Windows_NT') { throw 'Dieser Befehl ist für Windows.' }
    if (-not [Environment]::Is64BitOperatingSystem) { throw 'Publisher braucht ein Windows mit 64 Bit.' }
    if (Get-Process -Name publisher -ErrorAction SilentlyContinue) {
      throw 'Publisher läuft noch. Beende es, auch im Infobereich neben der Uhr, und führe den Befehl noch einmal aus.'
    }
    Add-Type -AssemblyName System.Numerics
    [Net.ServicePointManager]::SecurityProtocol = [Net.ServicePointManager]::SecurityProtocol -bor [Net.SecurityProtocolType]::Tls12
    New-Item -ItemType Directory -Path $Ordner | Out-Null

    Write-Host 'Publisher ist kostenlos für nicht kommerzielle Zwecke (PolyForm Noncommercial License 1.0.0).'
    Write-Host 'Suche die neueste Fassung …'
    Holen 'werkstatt.json'; Holen 'werkstatt.json.sig'
    $manifest = [IO.File]::ReadAllBytes((Join-Path $Ordner 'werkstatt.json'))
    $signatur = [IO.File]::ReadAllBytes((Join-Path $Ordner 'werkstatt.json.sig'))
    # Die letzten 32 Bytes des Schlüssels in SPKI-Form sind der Punkt selbst.
    if (-not (SignaturGueltig $manifest $signatur ([byte[]][Convert]::FromBase64String($Schluessel)[12..43]))) {
      throw 'Die Signatur stimmt nicht. Die Dateien sind nicht von SlowAutomatics oder wurden verändert.'
    }

    # Erst jetzt zählt der Inhalt.
    $fassung = [Text.Encoding]::UTF8.GetString($manifest) | ConvertFrom-Json
    $eintrag = $fassung.dateien.'windows-x86_64'
    if (-not $eintrag -or $eintrag.datei -cnotmatch '\A[A-Za-z0-9_+-][A-Za-z0-9._+-]*\.exe\z' -or $eintrag.sha256 -cnotmatch '\A[0-9a-f]{64}\z') {
      throw 'Für Windows nennt die neueste Fassung kein Paket.'
    }
    Write-Host "Lade Publisher $($fassung.fassung) …"
    Holen $eintrag.datei
    # Bis zum Ende der Installation offen und nur zum Lesen geteilt: So tauscht zwischen Prüfen und
    # Starten niemand die Datei.
    $paket = Join-Path $Ordner $eintrag.datei
    $offen = [IO.File]::Open($paket, 'Open', 'Read', 'Read')
    $summe = [BitConverter]::ToString([Security.Cryptography.SHA256]::Create().ComputeHash($offen)).Replace('-', '').ToLowerInvariant()
    if ($summe -cne $eintrag.sha256) { throw 'Die Prüfsumme des Pakets stimmt nicht. Versuche es noch einmal.' }

    Write-Host 'Signatur und Prüfsumme stimmen. Installiere (Windows fragt nach deiner Zustimmung) …'
    try { $lauf = Start-Process -FilePath $paket -ArgumentList '/S' -Verb RunAs -Wait -PassThru }
    catch { throw "Windows hat das Installationsprogramm nicht gestartet ($($_.Exception.Message))." }
    if ($lauf.ExitCode) { throw "Das Installationsprogramm hat abgebrochen (Code $($lauf.ExitCode))." }
    # Ein 32-Bit-Fenster nennt unter ProgramFiles den falschen Ordner.
    $programme = if ($env:ProgramW6432) { $env:ProgramW6432 } else { $env:ProgramFiles }
    $programm = Join-Path $programme 'Publisher\publisher.exe'
    if (-not (Test-Path $programm) -or -not "$((Get-Item $programm).VersionInfo.ProductVersion)".StartsWith($fassung.fassung)) {
      throw 'Das Installationsprogramm hat die neue Fassung nicht abgelegt.'
    }

    Write-Host ''
    Write-Host 'Fertig. Publisher steht im Startmenü.' -ForegroundColor Green
    Write-Host 'Zum Aktualisieren führst du denselben Befehl später noch einmal aus.'
    $global:LASTEXITCODE = 0
  } catch {
    Write-Host ''
    Write-Host "Publisher wurde nicht installiert. $($_.Exception.Message)" -ForegroundColor Red
    Write-Host "Anleitung: $Anleitung"
  } finally {
    if ($offen) { $offen.Dispose() }
    if (Test-Path $Ordner) { Remove-Item -Recurse -Force $Ordner -ErrorAction SilentlyContinue }
  }
}
