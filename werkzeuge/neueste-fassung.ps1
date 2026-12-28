<#
.SYNOPSIS
  Publisher (neueste Fassung): holt den neuesten Stand eines Zweigs, baut die Werkstatt und startet sie.

.DESCRIPTION
  Für die Entwicklung unter Windows 11; wer Publisher nur nutzen will, nimmt installieren.ps1.
  Nichts wird veröffentlicht: Quelle und Bau
  bleiben in %LOCALAPPDATA%\Publisher-Test\ auf diesem Rechner.

  Einmal einrichten (PowerShell, kein Administrator nötig; winget fragt bei Bedarf selbst):
    powershell -NoProfile -ExecutionPolicy Bypass -File neueste-fassung.ps1 -Einrichten
  Das installiert fehlende Werkzeuge (Git, Visual Studio Build Tools mit C++, Rust), holt das
  Repository (ist es nicht öffentlich, meldet sich Git im Browser bei GitHub an) und legt die Verknüpfung
  „Publisher (neueste Fassung)“ auf den Desktop.

  Danach genügt ein Doppelklick: neuester Stand von GitHub, Bau (beim ersten Mal einige Minuten,
  danach meist unter einer Minute), Start. Das zweite Fenster zeigt das Protokoll der Werkstatt.

  Der Entwicklungsbau hat einen eigenen Datenordner (%LOCALAPPDATA%\Publisher-Entwicklung\) und
  berührt die Daten eines installierten Publisher (%LOCALAPPDATA%\Publisher\) nicht. Änderungen im
  Ordner quelle\ verwirft jeder Start.
#>
param(
  [switch]$Einrichten,
  [string]$Zweig = "main"
)
$ErrorActionPreference = "Stop"
# Deutsche Anführungszeichen „“ beendet PowerShell wie gerade: Texte mit ihnen stehen in einfachen.
$Repository = "https://github.com/FlorianBottermann-Noga/Publisher.git"
$Ordner = Join-Path $env:LOCALAPPDATA "Publisher-Test"
$Quelle = Join-Path $Ordner "quelle"
$Programm = Join-Path $Quelle "target\debug\publisher.exe"

function Ende([string]$Text, [int]$Code = 1) {
  Write-Host ""
  Write-Host $Text -ForegroundColor $(if ($Code) { "Red" } else { "Green" })
  Read-Host "Enter schließt dieses Fenster" | Out-Null
  exit $Code
}

function Vorhanden([string]$Name) { [bool](Get-Command $Name -ErrorAction SilentlyContinue) }

# Nach einer Installation kennt diese Sitzung die neuen Pfade noch nicht.
function PfadNeuLesen {
  $env:Path = [Environment]::GetEnvironmentVariable("Path", "Machine") + ";" + [Environment]::GetEnvironmentVariable("Path", "User")
  $cargo = Join-Path $env:USERPROFILE ".cargo\bin"
  if ((Test-Path $cargo) -and ($env:Path -notlike "*$cargo*")) { $env:Path += ";$cargo" }
}

function Installieren([string]$Kennung, [string[]]$Zusatz = @()) {
  Write-Host "Installiere $Kennung …"
  & winget install --id $Kennung -e --source winget --accept-package-agreements --accept-source-agreements @Zusatz
}

function Holen {
  if (-not (Test-Path (Join-Path $Quelle ".git"))) {
    New-Item -ItemType Directory -Force -Path $Ordner | Out-Null
    & git clone --branch $Zweig $Repository $Quelle
    if ($LASTEXITCODE) { Ende "Das Repository ließ sich nicht holen. Bist du bei GitHub angemeldet?" }
  }
  Set-Location $Quelle
  & git fetch --quiet origin $Zweig
  if ($LASTEXITCODE) { Ende "Der neueste Stand ließ sich nicht holen (Netz oder Anmeldung bei GitHub)." }
  & git checkout --quiet --force -B $Zweig "origin/$Zweig"
  if ($LASTEXITCODE) { Ende "Der Stand ließ sich nicht auschecken." }
  & git reset --quiet --hard "origin/$Zweig"
  if ($LASTEXITCODE) { Ende "Der Stand ließ sich nicht auschecken." }
}

if ($Einrichten) {
  if (-not (Vorhanden "winget")) { Ende 'winget fehlt. Installiere „App-Installer“ aus dem Microsoft Store und starte erneut.' }
  if (-not (Vorhanden "git")) { Installieren "Git.Git" }
  PfadNeuLesen
  if (-not (Vorhanden "cargo")) {
    # Rust unter Windows braucht den C++-Linker von Microsoft (MSVC).
    Installieren "Microsoft.VisualStudio.2022.BuildTools" @("--override", "--quiet --wait --norestart --add Microsoft.VisualStudio.Workload.VCTools --includeRecommended")
    Installieren "Rustlang.Rustup"
    PfadNeuLesen
    if (Vorhanden "rustup") { & rustup default stable }
  }
  PfadNeuLesen
  foreach ($w in "git", "cargo") { if (-not (Vorhanden $w)) { Ende "$w fehlt noch. Öffne ein neues PowerShell-Fenster und richte erneut ein." } }
  Holen
  $desktop = [Environment]::GetFolderPath("Desktop")
  $shell = New-Object -ComObject WScript.Shell
  $v = $shell.CreateShortcut((Join-Path $desktop "Publisher (neueste Fassung).lnk"))
  $v.TargetPath = Join-Path $env:SystemRoot "System32\WindowsPowerShell\v1.0\powershell.exe"
  $v.Arguments = "-NoProfile -ExecutionPolicy Bypass -File `"$(Join-Path $Quelle 'werkzeuge\neueste-fassung.ps1')`" -Zweig $Zweig"
  $v.WorkingDirectory = $Quelle
  $v.IconLocation = Join-Path $Quelle "werkstatt\icons\icon.ico"
  $v.Description = "Neuester Stand von $Zweig holen, bauen und starten"
  $v.Save()
  Ende 'Fertig. Auf dem Desktop liegt „Publisher (neueste Fassung)“.' 0
}

PfadNeuLesen
foreach ($w in "git", "cargo") { if (-not (Vorhanden $w)) { Ende "$w fehlt. Einmal einrichten: neueste-fassung.ps1 -Einrichten" } }
if (Get-Process -Name "publisher" -ErrorAction SilentlyContinue | Where-Object { $_.Path -eq $Programm }) {
  Ende "Publisher (neueste Fassung) läuft noch. Schließe ihn und starte erneut."
}
Holen
Write-Host ("Stand: " + (& git log -1 --format="%h %s (%cd)" --date=format:"%d.%m.%Y %H:%M"))
Write-Host "Baue die Werkstatt …"
& cargo build --locked -p publisher-werkstatt
if ($LASTEXITCODE) { Ende "Der Bau ist gescheitert (siehe oben)." }
Start-Process -FilePath $Programm -WorkingDirectory $Quelle
