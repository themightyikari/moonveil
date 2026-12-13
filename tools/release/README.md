# Moonveil for Windows x64

This local package updates Moonveil on this PC. It can also install the Native application in an empty folder. The application is unsigned. Keep the original ZIP and its SHA-256 file together for recovery.

## Install or update

1. Close Moonveil using **Quit** from its tray icon. A running copy can keep the application file locked.
2. Extract the ZIP to a separate folder. Keep that folder outside the installation folder.
3. Double-click **Install.cmd**. Paste the path to **PC Aquarium Studio** when prompted. Review the detected editions and type **YES**. For a clean Native install, choose an existing empty folder you can write to.
4. Use your existing shortcut. In a new Native folder, launch **Moonveil Native.exe**.

If you already use both editions, setup updates both `Moonveil Native.exe` and `Moonveil RTX\Moonveil.exe`. A single installed edition stays a single edition. The setup leaves the legacy `PC Aquarium Studio.exe`, desktop shortcuts, sign-in entries, local GPU libraries and saved preferences alone. It never asks for administrator access, launches the new executable, or stops your processes.

The launchers use PowerShell 7 in its standard installation directory when available, otherwise Windows PowerShell 5.1. They honor configured execution policies. If every scope is undefined, the local setup process uses RemoteSigned for that session only. This makes no persistent policy change. You can also run setup directly from a PowerShell session where local scripts are allowed. In the extracted folder, run

```powershell
.\Setup.ps1 -Action Verify
.\Setup.ps1 -Action Install -InstallDirectory 'D:\PC Aquarium Studio'
```

The command-line folder argument skips the interactive confirmation. Use `Get-FileHash -Algorithm SHA256 -LiteralPath 'path to the ZIP'` and compare it with a trusted copy of the published digest if available. The internal manifest detects a damaged application file. An adjacent hash file cannot authenticate the publisher.

## Roll back

Close Moonveil, open **Rollback.cmd** and select the same Studio folder. Alternatively, run

```powershell
.\Setup.ps1 -Action Rollback -InstallDirectory 'D:\PC Aquarium Studio'
```

Setup restores one release at a time, newest first. Before updating anything, setup verifies copies of the installed binaries and writes a recovery receipt under `.moonveil-backups` in the selected folder. A failed installation attempts to restore all changed files. After a power loss, run Rollback if a pending update is reported. An interrupted rollback can be retried. Keep the backup folder intact. Backups may include local build paths, so keep them private.

A rollback of a fresh Native install moves only that verified executable into the backup folder. If a file changed outside setup or a backup is damaged, recovery stops for review. Save your local changes separately and recover the expected file from a trusted copy before retrying. Setup never guesses which file to overwrite.

Preferences remain in `%APPDATA%\PC Aquarium Studio`. To retain a snapshot of your preferences before using an older build, close Moonveil and make a separate private copy of that folder. Older versions may omit newer options on their next save. See **MOONVEIL.md** when supplied for controls and settings.

## Local components

- The aquarium source carries the upstream MIT notice in **LICENSE**.
- The fork's `src/streamline.rs` identifies its adapted bindings as GPL-3.0-or-later. **LICENSE-streamline.txt** includes that license. The local Studio checkout holds the source, shader inputs and Cargo lockfile.
- **THIRD-PARTY.md** lists dependency notices and DB-IP attribution. **Country-data.md** describes the embedded country table and its CC BY 4.0 terms.
- The application reuses the computer's prepared RTX runtime if available. This archive omits NVIDIA Streamline and DLSS binaries, including `nvngx_dlssnr.dll`, all local `streamline`, `dlss` and `mfg` folders, `MFGUnlocker.dll`, driver files, runtime configuration, status files, profiles and logs. The Native installation needs none of these optional GPU components.
- This is a private local build. No rights to redistribute the separately installed runtime are implied. Before publishing any build outside this machine, review licensing, source delivery, dependency notices, runtime permissions and code signing for that release.
