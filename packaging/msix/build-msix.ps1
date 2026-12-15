# Baut das MSIX-Paket für den Microsoft Store aus der fertigen Desktop-App.
# Aufruf (nach `tauri build`): pwsh packaging/msix/build-msix.ps1 -Version 0.1.7.0
# Das Paket ist unsigniert; der Store signiert es beim Veröffentlichen selbst.
param(
  [Parameter(Mandatory = $true)][string]$Version,
  [string]$IdentityName = $env:MSIX_IDENTITY_NAME,
  [string]$Publisher = $env:MSIX_PUBLISHER,
  [string]$PublisherName = $env:MSIX_PUBLISHER_NAME,
  [string]$Exe = "target/release/screen-citizen.exe",
  [string]$Out = "target/release/msix"
)
$ErrorActionPreference = "Stop"
# Ohne Store-Konto: Platzhalter, damit der Build trotzdem prüft, ob alles passt.
if (-not $IdentityName) { $IdentityName = "ScreenCitizen.Platzhalter" }
if (-not $Publisher) { $Publisher = "CN=Platzhalter" }
if (-not $PublisherName) { $PublisherName = "Screen Citizen" }

$here = Split-Path -Parent $MyInvocation.MyCommand.Path
$stage = Join-Path $Out "stage"
Remove-Item -Recurse -Force $Out -ErrorAction SilentlyContinue
New-Item -ItemType Directory -Force $stage | Out-Null
Copy-Item $Exe (Join-Path $stage "screen-citizen.exe")
Copy-Item -Recurse (Join-Path $here "Assets") (Join-Path $stage "Assets")
$manifest = Get-Content -Raw (Join-Path $here "AppxManifest.template.xml")
$manifest = $manifest.Replace("{IDENTITY_NAME}", $IdentityName).Replace("{PUBLISHER}", [Security.SecurityElement]::Escape($Publisher)).Replace("{PUBLISHER_NAME}", [Security.SecurityElement]::Escape($PublisherName)).Replace("{VERSION}", $Version)
Set-Content -Encoding UTF8 (Join-Path $stage "AppxManifest.xml") $manifest

$makeappx = Get-ChildItem "C:\Program Files (x86)\Windows Kits\10\bin\*\x64\makeappx.exe" | Sort-Object FullName -Descending | Select-Object -First 1
if (-not $makeappx) { throw "makeappx.exe (Windows SDK) nicht gefunden" }
$file = Join-Path $Out "ScreenCitizen_$Version`_x64.msix"
& $makeappx.FullName pack /d $stage /p $file /o
if ($LASTEXITCODE -ne 0) { throw "makeappx fehlgeschlagen" }
Write-Host "MSIX: $file"
