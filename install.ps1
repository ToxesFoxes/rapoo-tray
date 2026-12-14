# Installs rapoo-tray to Program Files and enables autostart for the current user.
# Usage: powershell -ExecutionPolicy Bypass -File install.ps1 [-Exe path\to\rapoo-tray.exe] [-NoAutostart]
param(
    [string]$Exe = (Join-Path $PSScriptRoot 'target\release\rapoo-tray.exe'),
    [switch]$NoAutostart
)
$ErrorActionPreference = 'Stop'
$dir = Join-Path $env:ProgramFiles 'RapooTray'
$dst = Join-Path $dir 'rapoo-tray.exe'
if (-not (Test-Path $Exe)) { throw "Not found: $Exe (run 'cargo build --release' first)" }
$Exe = (Resolve-Path $Exe).Path

Get-Process rapoo-tray -ErrorAction SilentlyContinue | Stop-Process -Force
Start-Sleep -Milliseconds 500

# Copying into Program Files needs elevation; only this step is elevated.
$copy = "New-Item -ItemType Directory -Force '$dir' | Out-Null; Copy-Item -Force '$Exe' '$dst'"
$p = Start-Process powershell -Verb RunAs -Wait -PassThru -WindowStyle Hidden -ArgumentList '-NoProfile', '-Command', $copy
if ($p.ExitCode -ne 0 -or -not (Test-Path $dst)) { throw 'Copy to Program Files failed' }

$run = 'HKCU:\Software\Microsoft\Windows\CurrentVersion\Run'
if ($NoAutostart) {
    Remove-ItemProperty -Path $run -Name 'RapooTray' -ErrorAction SilentlyContinue
} else {
    Set-ItemProperty -Path $run -Name 'RapooTray' -Value "`"$dst`""
}

Start-Process $dst
Write-Host "Installed to $dst; autostart: $(-not $NoAutostart)"
