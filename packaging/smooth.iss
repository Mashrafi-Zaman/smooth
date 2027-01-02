; FORK: Inno Setup installer script for Smooth (kept isolated in packaging/ for clean upstream rebases).
#ifndef AppVersion
  #define AppVersion "0.5.0"
#endif

[Setup]
AppId={{8F6E6E8B-4C7A-4F8B-9F7B-7B5A5D3B0E11}
AppName=Smooth
AppVersion={#AppVersion}
AppVerName=Smooth {#AppVersion}
AppPublisher=Smooth contributors
AppPublisherURL=https://github.com/fursonek/smooth
DefaultDirName={autopf}\Smooth
DisableProgramGroupPage=yes
; FORK: Prompt at startup to install for Current User or All Users.
PrivilegesRequired=lowest
PrivilegesRequiredOverridesAllowed=dialog
ArchitecturesAllowed=x64compatible
ArchitecturesInstallIn64BitMode=x64compatible
OutputDir=dist
OutputBaseFilename=smooth-setup
SetupIconFile=..\crates\shell\res\smooth.ico
UninstallDisplayIcon={app}\smooth.exe
UninstallDisplayName=Smooth
Compression=lzma2/max
SolidCompression=yes
WizardStyle=modern
CloseApplications=no
RestartApplications=no

[Languages]
Name: "english"; MessagesFile: "compiler:Default.isl"

[Tasks]
Name: "autostart"; Description: "Start Smooth automatically when Windows starts"; GroupDescription: "Startup:"

[Files]
Source: "..\target\release\smooth.exe"; DestDir: "{app}"; Flags: ignoreversion

[Icons]
Name: "{autoprograms}\Smooth"; Filename: "{app}\smooth.exe"; Comment: "A shell for Windows 11"

[Registry]
; Matches crates/shell/src/install.rs for per-user installs (all-users installs register an elevated logon task).
Root: HKCU; Subkey: "Software\Microsoft\Windows\CurrentVersion\Run"; ValueType: string; ValueName: "Smooth"; ValueData: """{app}\smooth.exe"""; Tasks: autostart; Check: not IsAdminInstallMode; Flags: uninsdeletevalue
; Clear Task Manager's disabled flag when enabling autostart from the installer.
Root: HKCU; Subkey: "Software\Microsoft\Windows\CurrentVersion\Explorer\StartupApproved\Run"; ValueType: none; ValueName: "Smooth"; Tasks: autostart; Check: not IsAdminInstallMode; Flags: deletevalue

[Run]
; FORK: When installing for All Users (elevated), register the HighestAvailable logon task immediately (no UAC prompt on reboot).
Filename: "{app}\smooth.exe"; Parameters: "--register-admin-task"; Flags: runhidden waituntilterminated; Tasks: autostart; Check: IsAdminInstallMode
; Keep elevated token when launching from an All Users install so the first launch doesn't prompt UAC again.
Filename: "{app}\smooth.exe"; Description: "Launch Smooth"; Flags: nowait postinstall skipifsilent runascurrentuser; Check: IsAdminInstallMode
Filename: "{app}\smooth.exe"; Description: "Launch Smooth"; Flags: nowait postinstall skipifsilent; Check: not IsAdminInstallMode

[Code]
procedure StopRunningSmooth(RestoreTaskbar: Boolean);
var
  ExePath: string;
  ResultCode: Integer;
begin
  ExePath := ExpandConstant('{app}\smooth.exe');
  if FileExists(ExePath) then
  begin
    Exec(ExePath, '--quit', '', SW_HIDE, ewWaitUntilTerminated, ResultCode);
    if RestoreTaskbar then
    begin
      Exec(ExePath, '--remove-admin-task', '', SW_HIDE, ewWaitUntilTerminated, ResultCode);
      Exec(ExePath, '--restore', '', SW_HIDE, ewWaitUntilTerminated, ResultCode);
    end;
  end;
end;

function PrepareToInstall(var NeedsRestart: Boolean): String;
begin
  StopRunningSmooth(False);
  Result := '';
end;

function InitializeUninstall(): Boolean;
begin
  StopRunningSmooth(True);
  Result := True;
end;
