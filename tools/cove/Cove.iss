; Build with ISCC /DStage=<release directory> /DOutDir=<output directory> Cove.iss
; Keep Cove independent of Studio, the portable builds and their login settings.
#define Project "https://github.com/themightyikari/moonveil"
#define Version "1.1.2"
#define RunKey "Software\Microsoft\Windows\CurrentVersion\Run"
#define RunName "Moonveil Cove"
#define WallpaperArgs "--wallpaper --live"
#if FileExists(Stage + "\Moonveil.ico")
  #define CoveIcon "{app}\Moonveil.ico"
#else
  #define CoveIcon "{app}\Moonveil Cove.exe"
#endif

[Setup]
AppId={{5E7D9C68-8AEB-4ACA-93F8-968C378B2584}
AppName=Moonveil Cove
AppVersion={#Version}
AppPublisher=themightyikari
AppPublisherURL={#Project}
AppSupportURL={#Project}/issues
AppUpdatesURL={#Project}/releases
VersionInfoVersion={#Version}.0
VersionInfoDescription=Moonveil Cove for Windows x64
VersionInfoCompany=themightyikari
DefaultDirName={localappdata}\Programs\Moonveil Cove
DefaultGroupName=Moonveil Cove
DisableProgramGroupPage=yes
DisableWelcomePage=no
UsePreviousTasks=yes
WizardStyle=modern dynamic
#if FileExists(Stage + "\Moonveil.ico")
SetupIconFile={#Stage}\Moonveil.ico
#endif
UninstallDisplayIcon={#CoveIcon}
ArchitecturesAllowed=x64os
ArchitecturesInstallIn64BitMode=x64os
MinVersion=10.0.17763
PrivilegesRequired=lowest
Compression=lzma2
SolidCompression=yes
OutputDir={#OutDir}
OutputBaseFilename=Moonveil-Cove-Setup-x64
RestartApplications=no
CloseApplications=no

[Messages]
WelcomeLabel1=Welcome to Moonveil Cove
WelcomeLabel2=Explore seven connected reefs, from the pearl garden to a whale fall in the Abyss. Your running programs become fish. For a simulated school, choose Moonveil Cove Demo in the Start menu.%n%nSetup installs Cove for your account. Studio can stay installed. If you are updating Cove, exit it from the tray first.
FinishedLabel=Moonveil Cove is ready. A progress bar shows how the reefs are loading.%n%nTo use the desktop mode, quit other wallpaper apps and choose Moonveil Cove Wallpaper in the Start menu. Select Swim to explore, then press Esc to keep the view.

[Tasks]
Name: "desktop"; Description: "Add Moonveil Cove Wallpaper to my desktop"; GroupDescription: "Shortcuts"; Flags: unchecked; Check: CanCreateDesktopLink
Name: "startup"; Description: "Start the live wallpaper when I sign in"; GroupDescription: "Windows sign-in"; Flags: unchecked; Check: CanSetStartup

[Files]
Source: "{#Stage}\Moonveil Cove.exe"; DestDir: "{app}"; Flags: ignoreversion
Source: "{#Stage}\compiler\dxcompiler.dll"; DestDir: "{app}\compiler"; Flags: ignoreversion
Source: "{#Stage}\compiler\dxil.dll"; DestDir: "{app}\compiler"; Flags: ignoreversion
Source: "{#Stage}\compiler\LICENSE-LLVM.txt"; DestDir: "{app}\compiler"; Flags: ignoreversion
Source: "{#Stage}\compiler\LICENSE-MS.txt"; DestDir: "{app}\compiler"; Flags: ignoreversion
Source: "{#Stage}\Moonveil-Cove-DLSS-Setup.exe"; DestDir: "{app}"; Flags: ignoreversion
Source: "{#Stage}\Dependencies.txt"; DestDir: "{app}"; Flags: ignoreversion
Source: "{#Stage}\Read me.txt"; DestDir: "{app}"; Flags: ignoreversion
Source: "{#Stage}\LICENSE.txt"; DestDir: "{app}"; Flags: ignoreversion
Source: "{#Stage}\LICENSE-streamline.txt"; DestDir: "{app}"; Flags: ignoreversion
Source: "{#Stage}\THIRD-PARTY.md"; DestDir: "{app}"; Flags: ignoreversion
#if FileExists(Stage + "\Moonveil.ico")
Source: "{#Stage}\Moonveil.ico"; DestDir: "{app}"; Flags: ignoreversion
#endif

[Icons]
Name: "{group}\Moonveil Cove"; Filename: "{app}\Moonveil Cove.exe"; WorkingDir: "{app}"; IconFilename: "{#CoveIcon}"; Comment: "Explore the reefs in a window with live PC activity"
Name: "{group}\Moonveil Cove Wallpaper"; Filename: "{app}\Moonveil Cove.exe"; Parameters: "{#WallpaperArgs}"; WorkingDir: "{app}"; IconFilename: "{#CoveIcon}"; Comment: "Show the aquarium behind the desktop icons"
Name: "{group}\Swim in Moonveil Cove"; Filename: "{app}\Moonveil Cove.exe"; Parameters: "--wallpaper --swim"; WorkingDir: "{app}"; IconFilename: "{#CoveIcon}"; Comment: "Take the camera and swim through the wallpaper"
Name: "{group}\Moonveil Cove Demo"; Filename: "{app}\Moonveil Cove.exe"; Parameters: "--demo"; WorkingDir: "{app}"; IconFilename: "{#CoveIcon}"; Comment: "Use simulated activity in a window"
Name: "{group}\Moonveil Cove Native Wallpaper"; Filename: "{app}\Moonveil Cove.exe"; Parameters: "--native {#WallpaperArgs}"; WorkingDir: "{app}"; IconFilename: "{#CoveIcon}"; Comment: "Exit the current wallpaper first to switch to the raster fallback"
Name: "{group}\Moonveil Cove DLSS Setup"; Filename: "{app}\Moonveil-Cove-DLSS-Setup.exe"; WorkingDir: "{app}"; Comment: "Review separate terms and download optional DLSS Super Resolution"
Name: "{group}\Moonveil Cove Guide"; Filename: "{app}\Read me.txt"; WorkingDir: "{app}"
Name: "{userdesktop}\Moonveil Cove Wallpaper"; Filename: "{app}\Moonveil Cove.exe"; Parameters: "{#WallpaperArgs}"; WorkingDir: "{app}"; IconFilename: "{#CoveIcon}"; Tasks: desktop; Check: CanCreateDesktopLink; Flags: uninsneveruninstall

[Registry]
Root: HKCU; Subkey: "{#RunKey}"; ValueType: string; ValueName: "{#RunName}"; ValueData: """{app}\Moonveil Cove.exe"" {#WallpaperArgs}"; Tasks: startup; Check: CanSetStartup

[Run]
Filename: "{app}\Moonveil-Cove-DLSS-Setup.exe"; WorkingDir: "{app}"; Description: "Download optional DLSS Super Resolution (276 MB, separate terms)"; Flags: postinstall unchecked waituntilterminated skipifsilent; Check: OfferDownload
Filename: "{app}\Moonveil Cove.exe"; WorkingDir: "{app}"; Description: "Open Moonveil Cove in a window with live PC activity"; Flags: postinstall nowait skipifsilent

[Code]
const
  ArchiveHash = '32041E51DB0CAB709A271B72A352281B690C2ABBD669A827809401A5DD23956B';
  DownloadFolder = '{app}\dlss-2.14.16';
  AttributeDirectory = $10;
  AttributeReparsePoint = $400;

function CoveAttributes(Path: String): LongWord;
  external 'GetFileAttributesW@kernel32.dll stdcall';

function PlainDirectory(Path: String): Boolean;
begin
  Result := (CoveAttributes(Path) and (AttributeDirectory or AttributeReparsePoint)) = AttributeDirectory;
end;

function PlainFile(Path: String): Boolean;
begin
  Result := (CoveAttributes(Path) and (AttributeDirectory or AttributeReparsePoint)) = 0;
end;

// The helper writes the archive hash only after verifying the complete download.
// Never recurse into an existing runtime or follow a directory link on removal.
function OwnsDownload(Dir: String): Boolean;
var
  Marker: AnsiString;
  Path: String;
begin
  Result := False;
  if not PlainDirectory(ExpandConstant('{app}')) then Exit;
  if not PlainDirectory(Dir) then Exit;
  Path := Dir + '\.moonveil-cove';
  if not PlainFile(Path) then Exit;
  if LoadStringFromFile(Path, Marker) then
    Result := CompareText(Trim(String(Marker)), ArchiveHash) = 0;
end;

procedure RemoveDownloadFile(Dir, Name: String);
var
  Path: String;
begin
  if not OwnsDownload(Dir) then Exit;
  Path := Dir + '\' + Name;
  if PlainFile(Path) then DeleteFile(Path);
end;

procedure RemoveOwnedDownload;
var
  Dir: String;
begin
  Dir := ExpandConstant(DownloadFolder);
  if not OwnsDownload(Dir) then Exit;
  RemoveDownloadFile(Dir, 'sl.interposer.dll');
  RemoveDownloadFile(Dir, 'sl.common.dll');
  RemoveDownloadFile(Dir, 'sl.dlss.dll');
  RemoveDownloadFile(Dir, 'nvngx_dlss.dll');
  RemoveDownloadFile(Dir, 'nvngx_dlss.license.txt');
  RemoveDownloadFile(Dir, 'license.txt');
  RemoveDownloadFile(Dir, '3rd-party-licenses.md');
  RemoveDownloadFile(Dir, '.moonveil-cove');
  if PlainDirectory(Dir) then RemoveDir(Dir);
end;

function OfferDownload: Boolean;
begin
  Result := not DirExists(ExpandConstant(DownloadFolder));
end;

function OwnsStartup: Boolean;
var
  Cmd: String;
begin
  Result := RegQueryStringValue(HKCU, '{#RunKey}', '{#RunName}', Cmd) and
    (CompareText(Cmd, ExpandConstant('"{app}\Moonveil Cove.exe" {#WallpaperArgs}')) = 0);
end;

function CanSetStartup: Boolean;
begin
  Result := not RegValueExists(HKCU, '{#RunKey}', 'PC Aquarium Studio') and
    not RegValueExists(HKCU, '{#RunKey}', 'Moonveil Studio') and
    (not RegValueExists(HKCU, '{#RunKey}', '{#RunName}') or OwnsStartup);
end;

function DesktopFile: String;
begin
  Result := ExpandConstant('{userdesktop}\Moonveil Cove Wallpaper.lnk');
end;

function OwnsDesktopLink: Boolean;
var
  Shell, Link: Variant;
begin
  Result := False;
  if not FileExists(DesktopFile) then Exit;
  try
    Shell := CreateOleObject('WScript.Shell');
    Link := Shell.CreateShortcut(DesktopFile);
    Result := (CompareText(Link.TargetPath, ExpandConstant('{app}\Moonveil Cove.exe')) = 0) and
      (Link.Arguments = '{#WallpaperArgs}');
  except
    Log('Could not verify the desktop shortcut. Leaving it in place.');
  end;
end;

function CanCreateDesktopLink: Boolean;
begin
  Result := not FileExists(DesktopFile) or OwnsDesktopLink;
end;

// Preserve shortcuts and startup commands redirected after setup.
procedure CurStepChanged(Step: TSetupStep);
begin
  if Step = ssPostInstall then begin
    if not WizardIsTaskSelected('startup') and OwnsStartup then
      RegDeleteValue(HKCU, '{#RunKey}', '{#RunName}');
    if not WizardIsTaskSelected('desktop') and OwnsDesktopLink then
      DeleteFile(DesktopFile);
  end;
end;

procedure CurUninstallStepChanged(Step: TUninstallStep);
begin
  if Step = usUninstall then begin
    RemoveOwnedDownload;
    if OwnsStartup then RegDeleteValue(HKCU, '{#RunKey}', '{#RunName}');
    if OwnsDesktopLink then DeleteFile(DesktopFile);
  end;
end;
