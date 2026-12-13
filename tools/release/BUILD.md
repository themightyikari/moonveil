# Producing a private Moonveil release

Use an x64 MSVC Rust toolchain with Windows SDK tools and `dxc.exe` available. The setup scripts use Windows PowerShell 5.1 or PowerShell 7. Neither script downloads anything.

## Generate a clean release

From the Studio source root, build in a fresh target folder to remap compiler paths. Run the existing release helper in its own PowerShell process because the helper exits on completion.

```powershell
$target = Join-Path (Get-Location) 'target\private-release'
powershell.exe -NoProfile -File .\tools\release.ps1 -TargetDir $target
if ($LASTEXITCODE) { throw 'Release build failed' }
.\tools\release\Package.ps1 -Version '1.0.0' -BinaryPath (Join-Path $target 'release\pc-aquarium.exe') -OutputDirectory '.\target\packages'
```

Use a new version or a new destination for each packaging attempt. The script checks the PE header, x64 marker and common local path strings. It reads only the specified application file and named notices and scripts. It picks up `MOONVEIL.md` from the source root if present. Review that guide for private information before packaging. No user profile, GPU runtime, settings folder, build tree or directory wildcard enters the archive. Check the resolved ZIP and its separate digest before delivery.

## Verify the installer without changing the installation

```powershell
.\tools\release\Test-Release.ps1 -ScratchDirectory '.\target\release-tests'
```

This test creates a unique isolated fixture beneath the scratch directory. Its synthetic PE headers are inert data and are never launched. The test exercises both editions, fresh Native installation, backup integrity, interrupted updates, tamper rejection, locked files, duplicate installation and stacked rollbacks. It never touches the running aquarium, a real settings directory, the registry, shell links or startup items. Test output stays in that fixture for inspection.

Use **README.md** in this directory for the end-user setup and recovery procedure.
