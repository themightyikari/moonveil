#Requires -Version 5.1
# Run in a fresh PowerShell session. No installer or licensed runtime is launched.
[CmdletBinding()]
param(
    [Parameter(Mandatory=$true)][string]$OutputDirectory,
    [Parameter(Mandatory=$true)][string]$LicenseSource,
    [Parameter(Mandatory=$true)][string]$Compiler,
    [string]$DxcArchive,
    [switch]$Offline
)
$ErrorActionPreference = 'Stop'
$root = Split-Path -Parent (Split-Path -Parent $PSScriptRoot)
$dir = $ExecutionContext.SessionState.Path.GetUnresolvedProviderPathFromPSPath($OutputDirectory)
$sdk = (Resolve-Path -LiteralPath $LicenseSource).Path
$iscc = (Resolve-Path -LiteralPath $Compiler).Path
$prepareArgs = @()
if ($DxcArchive) {
    $prepareArgs += @('--dxc-archive', (Resolve-Path -LiteralPath $DxcArchive).Path)
}
if ($Offline) {
    if (!$DxcArchive) { throw 'Pass -DxcArchive with Microsoft.Direct3D.DXC 1.9.2602.17.nupkg for an offline build.' }
    $prepareArgs += '--offline'
}
$stage = Join-Path $dir 'stage'
$out = Join-Path $dir 'publish'
if (Test-Path -LiteralPath (Join-Path $out 'Moonveil-Cove-Setup-x64.exe')) {
    throw 'Choose a fresh output directory.'
}
$null = New-Item -ItemType Directory -Force -Path $stage, $out
$env:CARGO_PROFILE_RELEASE_LTO = 'false'
$env:CARGO_PROFILE_RELEASE_CODEGEN_UNITS = '16'
$env:CARGO_PROFILE_RELEASE_OPT_LEVEL = '2'
$env:CARGO_PROFILE_RELEASE_STRIP = 'none'
$env:CARGO_TARGET_DIR = Join-Path $dir 'target'
Push-Location -LiteralPath (Join-Path $root 'cove')
try {
    $env:CARGO_ENCODED_RUSTFLAGS = @('-C','target-feature=+crt-static',
        "--remap-path-prefix=$env:USERPROFILE=home",
        "--remap-path-prefix=$($env:CARGO_TARGET_DIR)=target",
        "--remap-path-prefix=$pwd=.") -join [char]31
    $flags = @('--release','--locked','--bin','pc-aquarium','--target','x86_64-pc-windows-msvc')
    if ($Offline) { $flags += '--offline' }
    cargo build @flags
    if ($LASTEXITCODE) { throw 'Cargo build failed' }
    $exe = Join-Path $env:CARGO_TARGET_DIR 'x86_64-pc-windows-msvc\release\pc-aquarium.exe'
    python (Join-Path $PSScriptRoot 'prepare.py') $exe $sdk $stage @prepareArgs
    if ($LASTEXITCODE) { throw 'Cove staging failed' }
    & $iscc "/DStage=$stage" "/DOutDir=$out" (Join-Path $PSScriptRoot 'Cove.iss')
    if ($LASTEXITCODE) { throw 'Installer compilation failed' }
    Get-FileHash -Algorithm SHA256 -LiteralPath (Join-Path $out 'Moonveil-Cove-Setup-x64.exe')
} finally {
    Pop-Location
}
