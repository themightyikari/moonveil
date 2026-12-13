#Requires -Version 5.1
# Package an already-built x64 release. An explicit allowlist keeps the
# proprietary local runtime, build tree, logs, status files and profiles out.
[CmdletBinding()]
param(
    [Parameter(Mandatory = $true)][ValidatePattern('^\d{1,4}\.\d{1,4}\.\d{1,6}(-[a-zA-Z0-9.-]{1,30})?$')][string]$Version,
    [Parameter(Mandatory = $true)][string]$BinaryPath,
    [Parameter(Mandatory = $true)][string]$OutputDirectory
)
$ErrorActionPreference = 'Stop'
Set-StrictMode -Version Latest
$root = Split-Path -Parent (Split-Path -Parent $PSScriptRoot)
$binary = (Get-Item -LiteralPath $BinaryPath).FullName
$bytes = [IO.File]::ReadAllBytes($binary)
if ($bytes.Length -lt 512 -or [BitConverter]::ToUInt16($bytes, 0) -ne 0x5a4d) {
    throw 'Expected a Windows PE executable.'
}
$pe = [BitConverter]::ToInt32($bytes, 60)
if ($pe -lt 64 -or $pe -gt $bytes.Length-26 -or [BitConverter]::ToUInt32($bytes, $pe) -ne 0x4550 -or
    [BitConverter]::ToUInt16($bytes, $pe+4) -ne 0x8664 -or [BitConverter]::ToUInt16($bytes, $pe+24) -ne 0x20b -or
    ([BitConverter]::ToUInt16($bytes, $pe+22) -band 0x2000) -ne 0) {
    throw 'Expected the x64 Moonveil application. DLLs are excluded.'
}
$ascii = [Text.Encoding]::UTF8.GetString($bytes)
if (-not $ascii.Contains('Moonveil')) { throw 'The executable is missing the Moonveil application marker.' }
foreach ($prefix in @($env:USERPROFILE, $root)) {
    if (!$prefix) { continue }
    foreach ($pattern in @($prefix, $prefix.Replace('\','/'), $prefix.Replace('\','\\'))) {
        if ($ascii.IndexOf($pattern, [StringComparison]::OrdinalIgnoreCase) -ge 0 -or
            [Text.Encoding]::Unicode.GetString($bytes).IndexOf($pattern,[StringComparison]::OrdinalIgnoreCase) -ge 0 -or
            [Text.Encoding]::Unicode.GetString($bytes,1,$bytes.Length-1).IndexOf($pattern,[StringComparison]::OrdinalIgnoreCase) -ge 0) {
            throw 'The build still contains a local profile or project path. Rebuild with tools\release.ps1.'
        }
    }
}
$output = $ExecutionContext.SessionState.Path.GetUnresolvedProviderPathFromPSPath($OutputDirectory)
[void][IO.Directory]::CreateDirectory($output)
$name = "Moonveil-$Version-Windows-x64.zip"
$zip = Join-Path $output $name
if ((Test-Path -LiteralPath $zip) -or (Test-Path -LiteralPath "$zip.sha256")) {
    throw 'A release with this name already exists. Choose a new version or an empty output directory.'
}
$files = [ordered]@{}
foreach ($item in @('Setup.ps1', 'Install.cmd', 'Rollback.cmd', 'README.md')) {
    $files[$item] = Join-Path $PSScriptRoot $item
}
foreach ($item in @('LICENSE', 'LICENSE-streamline.txt', 'THIRD-PARTY.md', 'MOONVEIL.md')) {
    $file = Join-Path $root $item
    if ($item -ne 'MOONVEIL.md' -or (Test-Path -LiteralPath $file -PathType Leaf)) {
        $files[$item] = $file
    }
}
$files['Country-data.md'] = Join-Path $root 'assets\README.md'
$manifest = [ordered]@{
    schema = 1
    product = 'Moonveil'
    version = $Version
    architecture = 'x64'
    length = $bytes.LongLength
    sha256 = (Get-FileHash -InputStream ([IO.MemoryStream]::new($bytes)) -Algorithm SHA256).Hash
} | ConvertTo-Json
Add-Type -AssemblyName System.IO.Compression
Add-Type -AssemblyName System.IO.Compression.FileSystem
$part = Join-Path $output ('.moonveil-' + [Guid]::NewGuid().ToString('N') + '.partial')
function Write-ArchiveBytes([IO.Compression.ZipArchive]$Archive, [string]$EntryName, [byte[]]$Content) {
    $entry = $Archive.CreateEntry($EntryName, [IO.Compression.CompressionLevel]::Optimal)
    $stream = $entry.Open()
    try { $stream.Write($Content, 0, $Content.Length) } finally { $stream.Dispose() }
}
try {
    $archive = [IO.Compression.ZipFile]::Open($part, [IO.Compression.ZipArchiveMode]::Create)
    try {
        Write-ArchiveBytes $archive 'Moonveil.exe' $bytes
        Write-ArchiveBytes $archive 'manifest.json' ([Text.Encoding]::UTF8.GetBytes($manifest))
        foreach ($item in $files.Keys) {
            $content = [IO.File]::ReadAllBytes($files[$item])
            if ($item.EndsWith('.cmd')) {
                $text = [Text.Encoding]::ASCII.GetString($content) -replace '\r?\n', [Environment]::NewLine
                $content = [Text.Encoding]::ASCII.GetBytes($text)
            }
            Write-ArchiveBytes $archive $item $content
        }
    } finally { $archive.Dispose() }
    [IO.File]::Move($part, $zip)
} finally {
    if ([IO.File]::Exists($part)) { [IO.File]::Delete($part) }
}
$digest = (Get-FileHash -LiteralPath $zip -Algorithm SHA256).Hash
[IO.File]::WriteAllText("$zip.sha256", "$digest  $name" + [Environment]::NewLine, [Text.Encoding]::ASCII)
[pscustomobject]@{Version = $Version; Archive = $zip; SHA256 = $digest; Bytes = (Get-Item -LiteralPath $zip).Length}
