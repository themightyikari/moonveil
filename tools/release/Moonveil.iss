#define Project "https://github.com/themightyikari/moonveil"
#define Version "1.0.5"

[Setup]
AppId={{4B6DD4FF-8333-4DE5-82B7-14C3197EAF89}
AppName=Moonveil
AppVersion={#Version}
AppPublisher=themightyikari
AppPublisherURL={#Project}
AppSupportURL={#Project}/issues
AppUpdatesURL={#Project}/releases
VersionInfoVersion={#Version}.0
VersionInfoDescription=Moonveil aquarium for Windows x64
DefaultDirName={localappdata}\Programs\Moonveil
DefaultGroupName=Moonveil
DisableProgramGroupPage=yes
DisableWelcomePage=no
WizardStyle=modern dynamic
SetupIconFile={#Stage}\Moonveil.ico
UninstallDisplayIcon={app}\Moonveil.ico
ArchitecturesAllowed=x64os
ArchitecturesInstallIn64BitMode=x64os
MinVersion=10.0.17763
PrivilegesRequired=lowest
Compression=lzma2
SolidCompression=yes
OutputBaseFilename=Moonveil-Setup-x64
RestartApplications=no
CloseApplications=no
UsePreviousTasks=yes

[Messages]
WelcomeLabel1=Welcome to Moonveil
WelcomeLabel2=Turn your desktop into a living aquarium. Each running program becomes a fish.%n%nChoose the standard wallpaper or DirectX 12 with optional ray tracing. Both work offline. DLSS Super Resolution has a separate download and license.%n%nIf Moonveil is running, quit it from the tray before continuing.

[Tasks]
Name: "dx12"; Description: "Use DirectX 12 for shortcuts and launch (DXR on supported GPUs)"; GroupDescription: "Graphics"; Flags: unchecked
Name: "desktop"; Description: "Create a Moonveil Studio desktop shortcut"; GroupDescription: "Shortcuts"
Name: "startup"; Description: "Start the wallpaper when I sign in"; GroupDescription: "Shortcuts"; Flags: unchecked

[Files]
Source: "{#Stage}\Moonveil.exe"; DestDir: "{app}"; Flags: ignoreversion
Source: "{#Stage}\Moonveil-DLSS-Setup.exe"; DestDir: "{app}"; Flags: ignoreversion
Source: "{#Stage}\Moonveil.ico"; DestDir: "{app}"; Flags: ignoreversion
Source: "{#Stage}\Dependencies.txt"; DestDir: "{app}\Notices"; Flags: ignoreversion
Source: "..\..\LICENSE"; DestDir: "{app}\Notices"; DestName: "PC Aquarium MIT.txt"; Flags: ignoreversion
Source: "..\..\LICENSE-streamline.txt"; DestDir: "{app}\Notices"; DestName: "GPL-3.0.txt"; Flags: ignoreversion
Source: "..\..\CREDITS.md"; DestDir: "{app}\Notices"; DestName: "Credits.txt"; Flags: ignoreversion
Source: "..\..\THIRD-PARTY.md"; DestDir: "{app}\Notices"; DestName: "Third party.txt"; Flags: ignoreversion
Source: "..\..\assets\README.md"; DestDir: "{app}\Notices"; DestName: "Country data.txt"; Flags: ignoreversion
Source: "Quickstart.txt"; DestDir: "{app}"; Flags: ignoreversion

[Icons]
Name: "{group}\Moonveil Native"; Filename: "{app}\Moonveil.exe"; Parameters: "--native --wallpaper --controls"; WorkingDir: "{app}"; IconFilename: "{app}\Moonveil.ico"
Name: "{group}\Moonveil DX12"; Filename: "{app}\Moonveil.exe"; Parameters: "--dx12 --wallpaper --controls"; WorkingDir: "{app}"; IconFilename: "{app}\Moonveil.ico"
Name: "{group}\Moonveil DLSS Setup"; Filename: "{app}\Moonveil-DLSS-Setup.exe"; WorkingDir: "{app}"
Name: "{group}\Moonveil Quickstart"; Filename: "{app}\Quickstart.txt"
Name: "{userdesktop}\Moonveil Studio"; Filename: "{app}\Moonveil.exe"; Parameters: "{code:Renderer} --wallpaper --controls"; WorkingDir: "{app}"; IconFilename: "{app}\Moonveil.ico"; Tasks: desktop

[Registry]
Root: HKCU; Subkey: "Software\Microsoft\Windows\CurrentVersion\Run"; ValueType: string; ValueName: "Moonveil Studio"; ValueData: """{app}\Moonveil.exe"" {code:Renderer} --wallpaper"; Tasks: startup

[InstallDelete]
Type: files; Name: "{userdesktop}\Moonveil Studio.lnk"; Check: RemoveDesktop

[Run]
Filename: "{app}\Moonveil-DLSS-Setup.exe"; WorkingDir: "{app}"; Description: "Review optional DLSS terms and download (276 MB)"; Flags: postinstall unchecked skipifsilent waituntilterminated; Check: OfferDownload
Filename: "{app}\Moonveil.exe"; WorkingDir: "{app}"; Parameters: "{code:Renderer} --wallpaper --controls"; Description: "Launch Moonveil in wallpaper mode"; Flags: postinstall nowait skipifsilent

[UninstallDelete]
Type: files; Name: "{app}\dlss-2.14.16\sl.interposer.dll"
Type: files; Name: "{app}\dlss-2.14.16\sl.common.dll"
Type: files; Name: "{app}\dlss-2.14.16\sl.dlss.dll"
Type: files; Name: "{app}\dlss-2.14.16\nvngx_dlss.dll"
Type: files; Name: "{app}\dlss-2.14.16\nvngx_dlss.license.txt"
Type: files; Name: "{app}\dlss-2.14.16\license.txt"
Type: files; Name: "{app}\dlss-2.14.16\3rd-party-licenses.md"
Type: dirifempty; Name: "{app}\dlss-2.14.16"

[Code]
function Renderer(Param: String): String;
begin
  if WizardIsTaskSelected('dx12') then Result := '--dx12' else Result := '--native';
end;

function OfferDownload: Boolean;
begin
  Result := WizardIsTaskSelected('dx12') and not DirExists(ExpandConstant('{app}\dlss-2.14.16'));
end;

procedure ClearOwnedStartup;
var
  Cmd, Key: String;
begin
  Key := 'Software\Microsoft\Windows\CurrentVersion\Run';
  if RegQueryStringValue(HKCU, Key, 'Moonveil Studio', Cmd) and
     (Pos(ExpandConstant('"{app}\Moonveil.exe" '), Cmd) = 1) then
    RegDeleteValue(HKCU, Key, 'Moonveil Studio');
end;

procedure CurStepChanged(Step: TSetupStep);
begin
  if (Step = ssPostInstall) and (not WizardIsTaskSelected('startup')) then
    ClearOwnedStartup;
end;

procedure CurUninstallStepChanged(Step: TUninstallStep);
begin
  if Step = usUninstall then ClearOwnedStartup;
end;

function RemoveDesktop: Boolean;
begin
  Result := (WizardForm.PrevAppDir <> '') and not WizardIsTaskSelected('desktop');
end;
