# Moonveil Cove 1.1.2

[Windows installer](https://github.com/themightyikari/moonveil/releases/download/v1.1.2/Moonveil-Cove-Setup-x64.exe) · [Controls and first swim](../COVE.md) · [Seven-reef tour](https://themightyikari.github.io/moonveil/cove/)

This directory contains the source of the seven-reef 3D application. The project at the repository root is the older Studio edition. The two builds have independent settings and install paths. All seven reefs run without optional graphics downloads.

## Build the app

Use Windows x64, Rust with the MSVC toolchain, Visual Studio C++ Build Tools and a recent Windows SDK with DirectX Shader Compiler. The build compiles HLSL for ray tracing and embeds the manifest, version metadata and icon. The SDK paths below are examples. Run from the `cove` directory in PowerShell.

```powershell
$env:DXC = 'C:\Program Files (x86)\Windows Kits\10\bin\10.0.26100.0\x64\dxc.exe'
$env:RC = Join-Path (Split-Path -Parent $env:DXC) 'rc.exe'
$env:RUSTFLAGS = '-C target-feature=+crt-static'
cargo build --release --locked --target x86_64-pc-windows-msvc --bin pc-aquarium
Copy-Item -LiteralPath '.\target\x86_64-pc-windows-msvc\release\pc-aquarium.exe' -Destination '.\Moonveil Cove.exe'
& '.\Moonveil Cove.exe' --demo
```

The installer includes the runtime DXC libraries. A manual build without `compiler/dxcompiler.dll` and `compiler/dxil.dll` beside the executable falls back to the slower system compiler. See the [startup measurements](../COVE.md#startup).

Run without flags to see local processes in a window. Use `--wallpaper --live` for wallpaper mode, `--wallpaper --swim` to take over the wallpaper and `--native` to use the raster fallback. Quit an existing wallpaper from the tray before changing renderers.

## Build the installer

Use Python 3.10+, the .NET Framework 4.x compiler and Inno Setup 6 in addition to the app prerequisites. The installer uses static MSVC runtime linking for the application and compiles a separate, optional DLSS SR setup helper. The helper presents the applicable terms before it can download anything. The installer contains no NVIDIA runtime binaries.

Use a new PowerShell session with `DXC` and `RC` set as above. From the **parent** of this folder, pass the `terms` directory from the [corresponding source ZIP](https://github.com/themightyikari/moonveil/releases/download/v1.1.2/Moonveil-Cove-1.1.2-source.zip), or an existing official Streamline 2.14.16 SDK ZIP to extract the two pinned license texts.

```powershell
.\tools\cove\Build.ps1 -OutputDirectory .\target\cove-build -LicenseSource .\terms -Compiler 'C:\Program Files (x86)\Inno Setup 6\ISCC.exe'
```

The setup executable is in `target\cove-build\publish`. The script downloads [Microsoft.Direct3D.DXC 1.9.2602.17](https://www.nuget.org/packages/Microsoft.Direct3D.DXC/1.9.2602.17) from NuGet by default. It verifies the archive and four individual SHA-256 hashes before staging the two x64 DLLs and their notices in `compiler`.

For an offline build, cache the Cargo dependencies and add `-Offline -DxcArchive .\Microsoft.Direct3D.DXC.1.9.2602.17.nupkg` to the command above. When using `tools/cove/prepare.py` directly, the equivalent flags are `--offline --dxc-archive PATH`. Both offline modes require the local package.

## Verify the app

From the app source directory, run `cargo test --release --locked --target x86_64-pc-windows-msvc --bin pc-aquarium`. For the optional 21-minute simulation add `cove_census -- --ignored --nocapture`. The following test opens a hidden graphics surface, checks controls and exits. Simulated activity keeps real process names out of recordings.

```powershell
$check = Start-Process -FilePath '.\Moonveil Cove.exe' -ArgumentList '--verify-window','--demo' -WindowStyle Hidden -Wait -PassThru -RedirectStandardError 'smoke.log'
$check.ExitCode
Get-Content 'smoke.log'
```

Set `COURT_FILM=descent` and use `--tour-frames` to stream 4,680 raw RGBA frames at 1280 × 720 to a binary-safe consumer. The film runs for 156 seconds at 30 FPS.

This fork is based on [PC Aquarium by Ahmet Şahin and contributors](https://github.com/ahmtsahin/pc-aquarium). See [data attribution](assets/README.md), [David scan](assets/SMK-David.md), [dependencies](../THIRD-PARTY.md), [MIT notice](../LICENSE) and [GPL-3.0-or-later terms](../LICENSE-streamline.txt).
