# Public Windows installer

For end users, see [Install on Windows](../../START.md). This guide covers the 1.0.5 x64 build. The older private package scripts in this directory target a separate installation.

## Build inputs

Use Windows x64, Python 3.10+, the .NET Framework 4.x compiler, Inno Setup 7.1.1, Rust MSVC, C++ Build Tools and the DirectX Shader Compiler. Download [Streamline 2.14.16](https://github.com/NVIDIA-RTX/Streamline/releases/tag/v2.14.16) for x64 from NVIDIA after reviewing the applicable license. The build uses two license texts from the archive. The graphics binaries stay outside the installer.

From the project root in PowerShell, adjust the archive and Inno Setup paths for your build machine.

```powershell
$sdk = "C:\Build\streamline-sdk-v2.14.16.zip"
$iscc = "C:\Build\Inno Setup 7\ISCC.exe"
$stage = (New-Item -Type Directory -Force target\installer).FullName
$env:CARGO_ENCODED_RUSTFLAGS = @("--remap-path-prefix=$env:USERPROFILE=home", "--remap-path-prefix=$((Get-Location).Path)=.") -join [char]0x1f
cargo build --locked --release --bin pc-aquarium
cargo test --locked --release --bin pc-aquarium -- --include-ignored --test-threads=1
python tools/release/prepare.py target/release/pc-aquarium.exe $sdk $stage
& $iscc "/DStage=$stage" "/O$stage" tools/release/Moonveil.iss
Get-FileHash "$stage\Moonveil-Setup-x64.exe"
```

Check each command succeeds before continuing. Publish the installer with the corresponding source and checksums. The Cargo dependency versions are pinned in Cargo.lock.

## Runtime review

The optional helper offers the RTX SDK and Streamline license texts before any transfer. It has no silent acceptance switch. After explicit agreement, it downloads the pinned x64 archive from NVIDIA’s GitHub release. Extraction checks the entire file against SHA-256 `32041e51db0cab709a271b72a352281b690c2abbd669a827809401a5dd23956b` through the same open file handle. The helper extracts the four selected DLLs and three notices into a staging directory before renaming it. Moonveil checks each DLL digest before loading the interposer. The standard renderer needs no downloads.

When updating Streamline, check the C ABI, archive and per-file hashes, notices, consent text, extraction list, runtime folder and uninstaller together. Keep the historical plug-in route separate from the public shortcuts. Test missing, corrupted and verified runtimes. Exercise both wallpaper renderers, the optional consent screen, upgrades and uninstall with a fresh test profile.
