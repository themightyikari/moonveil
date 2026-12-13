#Requires -Version 5.1
[CmdletBinding()]
param(
    [ValidateSet('Install', 'Rollback', 'Verify')][string]$Action = 'Install',
    [string]$InstallDirectory
)
$ErrorActionPreference = 'Stop'
Set-StrictMode -Version Latest

# Only these fixed paths can ever be replaced. Manifests never supply paths.
$slots = [ordered]@{'Native' = 'Moonveil Native.exe'; 'RTX' = 'Moonveil RTX\Moonveil.exe'}
$product = 'Moonveil'
$versionPattern = '^\d{1,4}\.\d{1,4}\.\d{1,6}(-[a-zA-Z0-9.-]{1,30})?$'
$hashPattern = '^[A-Fa-f0-9]{64}$'
$utf8 = [Text.UTF8Encoding]::new($false)

function Assert-Plain([string]$Path) {
    if (Test-Path -LiteralPath $Path) {
        $item = Get-Item -Force -LiteralPath $Path
        if (($item.Attributes -band [IO.FileAttributes]::ReparsePoint) -ne 0) {
            throw "Refusing a linked file or folder at $Path"
        }
    }
}
function Digest([string]$Path) {
    Assert-Plain $Path
    if ([IO.Directory]::Exists($Path)) { throw "Expected a regular file at $Path" }
    if (![IO.File]::Exists($Path)) { return 'ABSENT' }
    return (Get-FileHash -LiteralPath $Path -Algorithm SHA256).Hash
}
function Confirm-Hash([string]$Path, [string]$Expected) {
    if ((Digest $Path) -ne $Expected) { throw "File verification failed for $Path" }
}
function Read-Record([string]$Path) {
    Assert-Plain $Path
    $record = [IO.File]::ReadAllText($Path) | ConvertFrom-Json
    if ($record.schema -ne 1 -or $record.product -cne $product -or $record.version -notmatch $versionPattern -or
        $record.sha256 -notmatch $hashPattern) { throw "Invalid Moonveil record in $Path" }
    return $record
}
function Assert-Closed([string]$Path) {
    if (![IO.File]::Exists($Path)) { return }
    $processName = [IO.Path]::GetFileNameWithoutExtension($Path)
    foreach ($app in @(Get-Process -Name $processName -ErrorAction SilentlyContinue)) {
        if ($app.Path -eq $Path) { throw "Quit Moonveil from its tray icon and retry. $Path is running." }
    }
    try {
        $check = [IO.File]::Open($Path,[IO.FileMode]::Open,[IO.FileAccess]::ReadWrite,[IO.FileShare]::None)
        $check.Dispose()
    } catch { throw "Quit Moonveil and check write access to $Path before retrying." }
}
function Slot-Path([string]$Slot) {
    if (!$slots.Contains($Slot)) { throw 'Unknown installation slot.' }
    if ($Slot -eq 'RTX') { Assert-Plain (Join-Path $root 'Moonveil RTX') }
    $path = Join-Path $root $slots[$Slot]
    Assert-Plain $path
    return $path
}
function Install-File([string]$Source, [string]$Destination, [string]$OldHash, [string]$NewHash) {
    # Stage beside the destination so the final rename stays on one volume.
    $stage = Join-Path ([IO.Path]::GetDirectoryName($Destination)) ('.moonveil-' + [Guid]::NewGuid().ToString('N') + '.stage')
    [IO.File]::Copy($Source, $stage, $false)
    try {
        Confirm-Hash $stage $NewHash
        Confirm-Hash $Destination $OldHash
        if ($OldHash -eq 'ABSENT') {
            [IO.File]::Move($stage, $Destination)
        } else {
            # Verified backup already exists in this transaction's folder.
            [IO.File]::Replace($stage, $Destination, [Management.Automation.Language.NullString]::Value)
        }
        Confirm-Hash $Destination $NewHash
    } finally {
        if ([IO.File]::Exists($stage)) { [IO.File]::Delete($stage) }
    }
}
function Current-Backup {
    # The most recent still-active receipt is the only rollback target.
    $candidates = Get-ChildItem -Force -LiteralPath $history -Directory | Sort-Object Name -Descending
    foreach ($folder in $candidates) {
        if ($folder.Name -notmatch '^\d{8}T\d{9}Z-[0-9a-f]{12}$') { continue }
        Assert-Plain $folder.FullName
        $receipt = Join-Path $folder.FullName 'receipt.json'
        $undone = Join-Path $folder.FullName 'rolled-back'
        Assert-Plain $undone
        if ([IO.File]::Exists($receipt) -and ![IO.File]::Exists($undone)) { return $folder.FullName }
    }
}
function Restore-Backup([string]$Folder) {
    $record = Read-Record (Join-Path $Folder 'receipt.json')
    $seen = @{}
    if (@($record.files).Count -lt 1 -or @($record.files).Count -gt 2) { throw 'Invalid rollback receipt.' }
    # Validate every copy and every current target before changing any file.
    foreach ($entry in $record.files) {
        $slot = [string]$entry.slot
        if ($seen.ContainsKey($slot) -or !$slots.Contains($slot)) { throw 'Invalid rollback slot.' }
        $seen[$slot] = $true
        $dest = Slot-Path $slot
        if ($entry.before -eq 'ABSENT') {
            if ($slot -ne 'Native') { throw 'Invalid fresh-install record.' }
        } else {
            if ($entry.before -notmatch $hashPattern) { throw 'Invalid prior digest.' }
            Confirm-Hash (Join-Path $Folder "$slot.before") $entry.before
        }
        $current = Digest $dest
        if ($current -ne $entry.before -and $current -ne $record.sha256) {
            throw "The current file changed outside this setup. Keep a copy and review it before restoring $dest"
        }
        Assert-Closed $dest
    }
    foreach ($entry in $record.files) {
        $slot = [string]$entry.slot
        $dest = Slot-Path $slot
        if ((Digest $dest) -eq $entry.before) { continue }
        if ($entry.before -eq 'ABSENT') {
            # Fresh Native installation. Preserve the binary as well.
            Confirm-Hash $dest $record.sha256
            [IO.File]::Move($dest, (Join-Path $Folder 'Native.removed'))
        } else {
            Install-File (Join-Path $Folder "$slot.before") $dest $record.sha256 $entry.before
        }
        Confirm-Hash $dest $entry.before
    }
    [IO.File]::WriteAllText((Join-Path $Folder 'rolled-back'), $record.version, $utf8)
    Write-Host "Restored the state before Moonveil $($record.version)."
}

if ($Action -ne 'Rollback') {
    $payload = Join-Path $PSScriptRoot 'Moonveil.exe'
    $manifest = Read-Record (Join-Path $PSScriptRoot 'manifest.json')
    Confirm-Hash $payload $manifest.sha256
    if ($manifest.architecture -cne 'x64' -or $manifest.length -ne (Get-Item -LiteralPath $payload).Length) {
        throw 'The package metadata does not match this application.'
    }
    if ($Action -eq 'Verify') { Write-Host "Verified Moonveil $($manifest.version) x64."; return }
    if (![Environment]::Is64BitOperatingSystem) { throw 'Moonveil needs 64-bit Windows.' }
}

$interactive = [string]::IsNullOrWhiteSpace($InstallDirectory)
if ($interactive) {
    Write-Host "Moonveil $Action"
    Write-Host 'Quit the aquarium via the tray. Paste the PC Aquarium Studio folder path.'
    if ($Action -eq 'Install') { Write-Host 'For Native only, you can also select an existing empty folder.' }
    $InstallDirectory = (Read-Host 'Folder').Trim().Trim('"')
}
if ([string]::IsNullOrWhiteSpace($InstallDirectory)) { throw 'No folder selected.' }
$folder = Get-Item -LiteralPath $InstallDirectory -Force
if (!$folder.PSIsContainer -or $folder.PSProvider.Name -ne 'FileSystem') { throw 'Select a local Studio folder.' }
if ($folder.Name -eq 'Moonveil RTX' -and [IO.File]::Exists((Join-Path $folder.FullName 'Moonveil.exe'))) {
    Assert-Plain $folder.FullName
    $folder = $folder.Parent
}
$root = $folder.FullName
if ($null -eq $folder.Parent -or $root -eq $PSScriptRoot) { throw 'Choose a dedicated folder outside the installer.' }
Assert-Plain $root
$history = Join-Path $root '.moonveil-backups'
Assert-Plain $history
if ($Action -eq 'Rollback' -and ![IO.Directory]::Exists($history)) { throw 'No backup folder was found.' }

$targets = @()
if ($Action -eq 'Install') {
    foreach ($slot in $slots.Keys) {
        $dest = Slot-Path $slot
        if ([IO.File]::Exists($dest)) { $targets += $slot }
    }
    if (!$targets.Count) {
        $others = @(Get-ChildItem -LiteralPath $root -Force | Where-Object { $_.Name -ne '.moonveil-backups' })
        if ($others.Count -ne 0) { throw 'Choose the existing Studio folder or an empty folder for Native.' }
        $targets = @('Native')
    }
    Write-Host "Moonveil $($manifest.version) will update $($targets -join ' and ') in $root"
} else { Write-Host "Restore the most recent active backup in $root" }
if ($interactive -and (Read-Host 'Type YES to continue') -cne 'YES') { Write-Host 'Cancelled.'; return }

[void][IO.Directory]::CreateDirectory($history)
$lockPath = Join-Path $history 'setup.lock'
Assert-Plain $lockPath
$lock = [IO.File]::Open($lockPath,[IO.FileMode]::OpenOrCreate,[IO.FileAccess]::ReadWrite,[IO.FileShare]::None)
try {
    $prior = Current-Backup
    if ($Action -eq 'Rollback') {
        if (!$prior) { throw 'No active Moonveil backup remains.' }
        Restore-Backup $prior
        return
    }
    if ($prior -and ![IO.File]::Exists((Join-Path $prior 'applied'))) {
        throw 'An earlier installation was interrupted. Use Rollback first.'
    }
    $files = @()
    foreach ($slot in $targets) {
        $dest = Slot-Path $slot
        $before = Digest $dest
        if ($before -eq $manifest.sha256) { continue }
        if ($before -ne 'ABSENT') {
            if (![Text.Encoding]::ASCII.GetString([IO.File]::ReadAllBytes($dest)).Contains('Moonveil')) {
                throw "Unrecognized application at $dest"
            }
            Assert-Closed $dest
        }
        $files += [ordered]@{slot = $slot; before = $before}
    }
    if (!$files.Count) { Write-Host 'This release is already installed.'; return }
    $id = [DateTime]::UtcNow.ToString('yyyyMMddTHHmmssfffZ') + '-' + [Guid]::NewGuid().ToString('N').Substring(0,12)
    $backup = Join-Path $history $id
    [void][IO.Directory]::CreateDirectory($backup)
    foreach ($entry in $files) {
        if ($entry.before -eq 'ABSENT') { continue }
        $copy = Join-Path $backup "$($entry.slot).before"
        [IO.File]::Copy((Slot-Path $entry.slot), $copy, $false)
        Confirm-Hash $copy $entry.before
    }
    $record = [ordered]@{
        schema = 1
        product = $product
        version = $manifest.version
        sha256 = $manifest.sha256
        files = $files
    } | ConvertTo-Json -Depth 5
    # Commit the recovery journal before any target is modified.
    $pending = Join-Path $backup 'receipt.tmp'
    [IO.File]::WriteAllText($pending, $record, $utf8)
    [IO.File]::Move($pending, (Join-Path $backup 'receipt.json'))
    try {
        foreach ($entry in $files) {
            Install-File $payload (Slot-Path $entry.slot) $entry.before $manifest.sha256
        }
        [IO.File]::WriteAllText((Join-Path $backup 'applied'), $manifest.version, $utf8)
    } catch {
        $failure = $_.Exception.Message
        try { Restore-Backup $backup } catch {
            throw "Setup stopped. $failure Recovery also stopped. $($_.Exception.Message) Keep $backup and retry Rollback."
        }
        throw "Installation failed and was rolled back. $failure"
    }
    Write-Host "Installed Moonveil $($manifest.version). Backup saved in $backup"
    Write-Host 'Launch the aquarium with your existing shortcut or updated executable.'
} finally { $lock.Dispose() }
