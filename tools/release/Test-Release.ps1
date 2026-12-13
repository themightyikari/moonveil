#Requires -Version 5.1
# All targets and payloads are inert fixtures in a new, private test folder.
[CmdletBinding()]
param([Parameter(Mandatory = $true)][string]$ScratchDirectory)
$ErrorActionPreference = 'Stop'
Set-StrictMode -Version Latest
$base = $ExecutionContext.SessionState.Path.GetUnresolvedProviderPathFromPSPath($ScratchDirectory)
$fixture = Join-Path $base ('fixture-' + [Guid]::NewGuid().ToString('N'))
[void][IO.Directory]::CreateDirectory($fixture)
Write-Host "Fixture directory $fixture"
$pack = Join-Path $PSScriptRoot 'Package.ps1'
Add-Type -AssemblyName System.IO.Compression.FileSystem

function Make-PE([string]$Path, [string]$Tag) {
    [byte[]]$bytes = New-Object byte[] 2048
    $bytes[0] = 0x4d
    $bytes[1] = 0x5a
    $bytes[60] = 128
    $bytes[128] = 0x50
    $bytes[129] = 0x45
    $bytes[132] = 0x64
    $bytes[133] = 0x86
    $bytes[152] = 0x0b
    $bytes[153] = 2
    [Text.Encoding]::ASCII.GetBytes("Moonveil fixture $Tag").CopyTo($bytes, 512)
    [IO.File]::WriteAllBytes($Path, $bytes)
}
function Check([bool]$Pass, [string]$Message) {
    if (!$Pass) { throw "Fixture assertion failed. $Message" }
}
function Expect-Failure([scriptblock]$Block, [string]$Pattern) {
    try { & $Block } catch {
        if ($_.Exception.Message -notmatch $Pattern) { throw }
        return
    }
    throw "Expected failure matching $Pattern"
}
function File-Digest([string]$Path) {
    return (Get-FileHash -LiteralPath $Path -Algorithm SHA256).Hash
}
function Release([string]$Version) {
    $file = Join-Path $fixture "fixture-$Version.exe"
    Make-PE $file $Version
    $result = & $pack -Version $Version -BinaryPath $file -OutputDirectory $fixture
    Check ((File-Digest $result.Archive) -eq $result.SHA256) 'ZIP digest mismatch'
    Check ([IO.File]::ReadAllText("$($result.Archive).sha256").StartsWith($result.SHA256)) 'Missing sidecar'
    $dest = Join-Path $fixture "extracted $Version"
    [IO.Compression.ZipFile]::ExtractToDirectory($result.Archive, $dest)
    $list = @(Get-ChildItem -LiteralPath $dest -File -Recurse)
    Check (@($list | Where-Object Extension -eq '.exe').Count -eq 1) 'Unexpected executable'
    Check (@($list | Where-Object Extension -in '.dll','.log','.ini').Count -eq 0) 'Runtime file in package'
    foreach ($name in @('Install.cmd','Rollback.cmd','Setup.ps1','README.md','LICENSE','LICENSE-streamline.txt','THIRD-PARTY.md','Country-data.md')) {
        Check ([IO.File]::Exists((Join-Path $dest $name))) "Missing $name"
    }
    return (Join-Path $dest 'Setup.ps1')
}
$one = Release '1.0.0'
$two = Release '1.0.1'
$h1 = File-Digest (Join-Path $fixture 'fixture-1.0.0.exe')
$h2 = File-Digest (Join-Path $fixture 'fixture-1.0.1.exe')
$bad = Join-Path $fixture 'private.exe'
Make-PE $bad $env:USERPROFILE
Expect-Failure { & $pack -Version '1.1.0' -BinaryPath $bad -OutputDirectory $fixture } 'profile or project path'
$studio = Join-Path $fixture 'Studio with spaces'
$runtime = Join-Path $studio 'Moonveil RTX'
[void][IO.Directory]::CreateDirectory($runtime)
$native = Join-Path $studio 'Moonveil Native.exe'
$rtx = Join-Path $runtime 'Moonveil.exe'
$keep = Join-Path $runtime 'nvngx_dlssnr.dll'
$pref = Join-Path $studio 'settings.txt'
$legacy = Join-Path $studio 'PC Aquarium Studio.exe'
Make-PE $native 'prior-native'
Make-PE $rtx 'prior-rtx'
Make-PE $legacy 'legacy'
[IO.File]::WriteAllText($keep, 'fixture-only GPU sentinel')
[IO.File]::WriteAllText($pref, 'fixture-only preference')
$hn = File-Digest $native
$hr = File-Digest $rtx
$unchanged = @{}
foreach ($path in @($legacy,$pref,$keep)) { $unchanged[$path] = File-Digest $path }
$store = Join-Path $studio '.moonveil-backups'

& $one -Action Verify
$hold = [IO.File]::Open($rtx,[IO.FileMode]::Open,[IO.FileAccess]::Read,[IO.FileShare]::Read)
try { Expect-Failure { & $one -Action Install -InstallDirectory $studio } 'check write access' } finally { $hold.Dispose() }
Check (((File-Digest $native) -eq $hn) -and ((File-Digest $rtx) -eq $hr)) 'Locked slot changed'
& $one -Action Install -InstallDirectory $studio
Check (((File-Digest $native) -eq $h1) -and ((File-Digest $rtx) -eq $h1)) 'First update'
& $one -Action Install -InstallDirectory $studio
Check (@(Get-ChildItem -LiteralPath $store -Directory -Force).Count -eq 1) 'Duplicate created backup'
& $two -Action Install -InstallDirectory $runtime
Check (((File-Digest $native) -eq $h2) -and ((File-Digest $rtx) -eq $h2)) 'Second update'
$last = (Get-ChildItem -LiteralPath $store -Directory -Force | Sort-Object Name -Descending | Select-Object -First 1).FullName
$before = Join-Path $last 'RTX.before'
Make-PE $before 'corrupt'
Expect-Failure { & $two -Action Rollback -InstallDirectory $studio } 'verification failed'
Check (((File-Digest $native) -eq $h2) -and ((File-Digest $rtx) -eq $h2)) 'Damaged backup caused partial rollback'
Make-PE $before '1.0.0'
Make-PE $rtx 'unexpected-local-edit'
Expect-Failure { & $two -Action Rollback -InstallDirectory $studio } 'changed outside'
Check ((File-Digest $native) -eq $h2) 'Local edit caused partial rollback'
Make-PE $rtx '1.0.1'
& $two -Action Rollback -InstallDirectory $studio
Check (((File-Digest $native) -eq $h1) -and ((File-Digest $rtx) -eq $h1)) 'First stacked rollback'
& $one -Action Rollback -InstallDirectory $studio
Check (((File-Digest $native) -eq $hn) -and ((File-Digest $rtx) -eq $hr)) 'Distinct prior binaries lost'
Expect-Failure { & $one -Action Rollback -InstallDirectory $studio } 'No active'

# Simulate loss of power between replacements, with only the Native copy
# carrying the new version. No installed file outside the fixture is used.
& $one -Action Install -InstallDirectory $studio
$partial = (Get-ChildItem -LiteralPath $store -Directory -Force | Sort-Object Name -Descending | Select-Object -First 1).FullName
Check ($partial.StartsWith($fixture + '\',[StringComparison]::OrdinalIgnoreCase)) 'Unexpected backup folder'
[IO.File]::Move((Join-Path $partial 'applied'),(Join-Path $partial 'simulated-power-loss'))
Make-PE $rtx 'prior-rtx'
Expect-Failure { & $two -Action Install -InstallDirectory $studio } 'interrupted'
& $one -Action Rollback -InstallDirectory $studio
Check (((File-Digest $native) -eq $hn) -and ((File-Digest $rtx) -eq $hr)) 'Interrupted recovery'
foreach ($path in $unchanged.Keys) { Check ((File-Digest $path) -eq $unchanged[$path]) 'User or runtime file changed' }

$fresh = Join-Path $fixture 'New native'
[void][IO.Directory]::CreateDirectory($fresh)
& $one -Action Install -InstallDirectory $fresh
$new = Join-Path $fresh 'Moonveil Native.exe'
Check ((File-Digest $new) -eq $h1) 'Fresh install'
& $two -Action Install -InstallDirectory $fresh
& $two -Action Rollback -InstallDirectory $fresh
Check ((File-Digest $new) -eq $h1) 'Native-only rollback'
& $one -Action Rollback -InstallDirectory $fresh
Check (![IO.File]::Exists($new)) 'Native-only clean removal'

$only = Join-Path $fixture 'RTX only'
[void][IO.Directory]::CreateDirectory((Join-Path $only 'Moonveil RTX'))
$exe = Join-Path $only 'Moonveil RTX\Moonveil.exe'
Make-PE $exe 'prior-rtx'
& $one -Action Install -InstallDirectory $only
Check (((File-Digest $exe) -eq $h1) -and ![IO.File]::Exists((Join-Path $only 'Moonveil Native.exe'))) 'RTX-only install'
& $one -Action Rollback -InstallDirectory $only
Check ((File-Digest $exe) -eq $hr) 'RTX-only rollback'
Expect-Failure { & $one -Action Install -InstallDirectory $fixture } 'empty folder'
Make-PE (Join-Path (Split-Path $one -Parent) 'Moonveil.exe') 'tampered'
Expect-Failure { & $one -Action Install -InstallDirectory $studio } 'verification failed'
Check (((File-Digest $native) -eq $hn) -and ((File-Digest $rtx) -eq $hr)) 'Tampered payload was accepted'
Write-Host 'PASS. Archive checks, Native and RTX installation, recovery and rollback passed inside the isolated fixture.'
