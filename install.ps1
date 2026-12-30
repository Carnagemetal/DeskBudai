# DeskBudai first-time installer for Windows.
#
# Gets this PC ready to run the bridge, then opens the companion app, where the setup wizard
# takes over (build tools for the firmware, speech, Wi-Fi, AI, flashing the bot).
#
# Run it from this folder in PowerShell:
#   powershell -ExecutionPolicy Bypass -File .\install.ps1
#
# What it installs, only if it's missing (all with winget, Windows' own package manager):
#   - Visual Studio Build Tools with the C++ tools (Rust needs its linker on Windows)
#   - Rust (rustup)
# Then it builds the bridge and starts it.

$ErrorActionPreference = "Stop"
Set-Location -LiteralPath $PSScriptRoot

function Say($text) { Write-Host ""; Write-Host "== $text" -ForegroundColor Cyan }
function Fail($text) { Write-Host ""; Write-Host "Stopped: $text" -ForegroundColor Red; exit 1 }

# pick up PATH changes from installers without opening a new window
function Update-Path {
    $machine = [Environment]::GetEnvironmentVariable("Path", "Machine")
    $user = [Environment]::GetEnvironmentVariable("Path", "User")
    $env:Path = "$machine;$user;$env:USERPROFILE\.cargo\bin"
}

function Have($cmd) { [bool](Get-Command $cmd -ErrorAction SilentlyContinue) }

function Have-CppTools {
    $vswhere = Join-Path ${env:ProgramFiles(x86)} "Microsoft Visual Studio\Installer\vswhere.exe"
    if (-not (Test-Path $vswhere)) { return $false }
    $found = & $vswhere -products * -requires Microsoft.VisualStudio.Component.VC.Tools.x86.x64 -property installationPath
    return [bool]$found
}

if (-not (Test-Path ".\Cargo.toml") -or -not (Test-Path ".\deskbot-fw")) {
    Fail "run this from the DeskBudai folder (the one with Cargo.toml and deskbot-fw)."
}

Update-Path
$needCpp = -not (Have-CppTools)
$needRust = -not (Have "cargo")

Write-Host "DeskBudai installer" -ForegroundColor Cyan
Write-Host "This will:"
if ($needCpp) { Write-Host "  - install Visual Studio Build Tools with the C++ tools (about 2 GB, may ask for permission)" }
if ($needRust) { Write-Host "  - install Rust" }
Write-Host "  - build the bridge (a few minutes the first time)"
Write-Host "  - start it and open the DeskBudai app, where the setup wizard does the rest"
$answer = Read-Host "Go ahead? (Y/N)"
if ($answer -notmatch "^[Yy]") { Write-Host "Nothing changed."; exit 0 }

if (($needCpp -or $needRust) -and -not (Have "winget")) {
    Fail "winget isn't available. Install 'App Installer' from the Microsoft Store, then run this again."
}

if ($needCpp) {
    Say "Installing Visual Studio Build Tools (C++)"
    winget install -e --id Microsoft.VisualStudio.2022.BuildTools --accept-source-agreements --accept-package-agreements `
        --override "--wait --passive --add Microsoft.VisualStudio.Workload.VCTools --includeRecommended"
    if (-not (Have-CppTools)) { Fail "the C++ build tools didn't install. Install 'Desktop development with C++' from Visual Studio Build Tools, then run this again." }
}

if ($needRust) {
    Say "Installing Rust"
    winget install -e --id Rustlang.Rustup --accept-source-agreements --accept-package-agreements
    Update-Path
    if (-not (Have "rustup")) { Fail "Rust didn't install. Get it from https://rustup.rs, then run this again." }
    rustup default stable
    if ($LASTEXITCODE -ne 0) { Fail "rustup couldn't set up the stable toolchain." }
}

Say "Building the bridge"
cargo build --release
if ($LASTEXITCODE -ne 0) { Fail "the bridge didn't build: see the messages above." }

Say "Starting DeskBudai"
& ".\target\release\deskbot-bridge.exe" open
Write-Host ""
Write-Host "Done. The DeskBudai app is opening; its setup wizard takes it from here." -ForegroundColor Green
Write-Host "The bridge keeps running in the background (icon by the clock). Use Disconnect in the app to stop it."
