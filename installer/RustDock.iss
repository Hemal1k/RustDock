; Rust Dock installer (Inno Setup 6), built by release.ps1:
;   ISCC /DAppVersion=2.0.0 /DAppExe=<RustDock.exe> [/DAppExeArm=<RustDock.exe for ARM64>] /DOutputDir=<folder>
; A new version installs over the one before (an update) with the same AppId, folders, registry values and switches.

#ifndef AppVersion
  #define AppVersion "0.0.0"
#endif
#ifndef AppExe
  #define AppExe "..\build\release\RustDock.exe"
#endif
#ifndef AppExeArm
  #define AppExeArm ""
#endif
#ifndef OutputDir
  #define OutputDir "..\build\dist"
#endif
#ifndef OutputName
  #define OutputName "RustDock-Setup"
#endif

[Setup]
AppId=RustDock
AppName=Rust Dock
AppVersion={#AppVersion}
AppVerName=Rust Dock {#AppVersion}
AppPublisher=Hemalik
AppPublisherURL=https://github.com/Hemal1k/RustDock
AppSupportURL=https://github.com/Hemal1k/RustDock/issues
AppUpdatesURL=https://github.com/Hemal1k/RustDock/releases
DefaultDirName={code:DefaultDir}
UsePreviousAppDir=no
DisableDirPage=yes
DisableProgramGroupPage=yes
DefaultGroupName=Rust Dock
PrivilegesRequired=lowest
PrivilegesRequiredOverridesAllowed=commandline
UsePreviousPrivileges=no
ArchitecturesAllowed=x64compatible or arm64
ArchitecturesInstallIn64BitMode=x64compatible or arm64
MinVersion=10.0.19041
OutputDir={#OutputDir}
OutputBaseFilename={#OutputName}
SetupIconFile=..\assets\RustDock.ico
UninstallDisplayIcon={app}\RustDock.exe
UninstallDisplayName=Rust Dock
Compression=lzma2/max
SolidCompression=yes
WizardStyle=modern dynamic windows11
WizardSizePercent=120
CloseApplications=force
RestartApplications=no
LicenseFile=..\LICENSE
ShowLanguageDialog=auto

[Languages]
Name: "en"; MessagesFile: "compiler:Default.isl"
Name: "cs"; MessagesFile: "compiler:Languages\Czech.isl"

[CustomMessages]
en.LaunchAfter=Start Rust Dock
en.Updates=Updates:
en.UpdateCheck=Look for new versions automatically
en.UpdateInstall=Install them automatically (the dock restarts)
cs.LaunchAfter=Spustit Rust Dock
cs.Updates=Aktualizace:
cs.UpdateCheck=Automaticky hledat nové verze
cs.UpdateInstall=Automaticky je instalovat (dok se restartuje)
en.Startup=Start:
en.StartAtSignIn=Start Rust Dock when I sign in to Windows
cs.Startup=Spouštění:
cs.StartAtSignIn=Spustit Rust Dock při přihlášení do Windows

[Files]
#if AppExeArm != ""
Source: "{#AppExe}"; DestDir: "{app}"; Flags: ignoreversion; Check: not IsArm64
Source: "{#AppExeArm}"; DestDir: "{app}"; DestName: "RustDock.exe"; Flags: ignoreversion; Check: IsArm64
#else
Source: "{#AppExe}"; DestDir: "{app}"; Flags: ignoreversion
#endif
Source: "..\assets\ThirdPartyNotices.txt"; DestDir: "{app}\Assets"; Flags: ignoreversion

[Tasks]
Name: "desktopicon"; Description: "{cm:CreateDesktopIcon}"; GroupDescription: "{cm:AdditionalIcons}"; Flags: unchecked
; ticked for a new installation; over an earlier one it shows how it is now (AutostartPage)
Name: "autostart"; Description: "{cm:StartAtSignIn}"; GroupDescription: "{cm:Startup}"
Name: "updates"; Description: "{cm:UpdateCheck}"; GroupDescription: "{cm:Updates}"
Name: "updatesinstall"; Description: "{cm:UpdateInstall}"; GroupDescription: "{cm:Updates}"; Flags: unchecked

[Icons]
Name: "{autoprograms}\Rust Dock"; Filename: "{app}\RustDock.exe"; AppUserModelID: "RustDock"
Name: "{autodesktop}\Rust Dock"; Filename: "{app}\RustDock.exe"; Tasks: desktopicon

[Run]
Filename: "{app}\RustDock.exe"; Parameters: "--repair"; Flags: runasoriginaluser waituntilterminated runhidden; Check: WasInstalled
; the start at sign-in as ticked (the Run value of the user - as the switch in the settings), for the
; user who started the installer; a quiet installation (an update) leaves it as it is
Filename: "{app}\RustDock.exe"; Parameters: "--autostart on"; Flags: runasoriginaluser runhidden waituntilterminated; Tasks: autostart; Check: not WizardSilent
Filename: "{app}\RustDock.exe"; Parameters: "--autostart off"; Flags: runasoriginaluser runhidden waituntilterminated; Tasks: not autostart; Check: not WizardSilent
Filename: "{app}\RustDock.exe"; Description: "{cm:LaunchAfter}"; Flags: nowait postinstall skipifsilent runasoriginaluser
Filename: "{app}\RustDock.exe"; Parameters: "--after-update"; Flags: nowait runasoriginaluser; Check: DockWasRunning

[UninstallRun]
Filename: "{app}\RustDock.exe"; Parameters: "--uninstall"; Flags: waituntilterminated; RunOnceId: "RustDockUninstall"
Filename: "{sys}\schtasks.exe"; Parameters: "/Delete /TN ""Rust Dock ({username})"" /F"; Flags: runhidden; RunOnceId: "RustDockTask"

[UninstallDelete]
Type: files; Name: "{userstartup}\RustDock.lnk"

[Registry]
Root: HKCU; Subkey: "Software\Microsoft\Windows\CurrentVersion\Run"; ValueType: none; ValueName: "Rust Dock"; Flags: uninsdeletevalue dontcreatekey
Root: HKCU; Subkey: "Software\Microsoft\Windows\CurrentVersion\Explorer\StartupApproved\Run"; ValueType: none; ValueName: "Rust Dock"; Flags: uninsdeletevalue dontcreatekey
Root: HKCU; Subkey: "Software\Classes\Local Settings\Software\Microsoft\Windows\Shell\MuiCache"; ValueType: none; ValueName: "{app}\RustDock.exe.FriendlyAppName"; Flags: uninsdeletevalue dontcreatekey
Root: HKCU; Subkey: "Software\Classes\Local Settings\Software\Microsoft\Windows\Shell\MuiCache"; ValueType: none; ValueName: "{app}\RustDock.exe.ApplicationCompany"; Flags: uninsdeletevalue dontcreatekey
Root: HKCU; Subkey: "Software\Classes\Applications\RustDock.exe"; Flags: uninsdeletekey dontcreatekey
Root: HKCU; Subkey: "Software\Classes\*\shell\RustDock.PinToStart"; Flags: uninsdeletekey dontcreatekey
Root: HKCU; Subkey: "Software\Classes\Directory\shell\RustDock.PinToStart"; Flags: uninsdeletekey dontcreatekey
Root: HKCU; Subkey: "Software\Microsoft\Windows\CurrentVersion\Shell Extensions\Blocked"; ValueType: none; ValueName: "{{470C0EBD-5D73-4d58-9CED-E91E22E23282}"; Flags: uninsdeletevalue dontcreatekey
Root: HKCU; Subkey: "Software\RustDock"; ValueType: none; ValueName: "SetupCheckUpdates"; Flags: uninsdeletevalue dontcreatekey
Root: HKCU; Subkey: "Software\RustDock"; ValueType: none; ValueName: "SetupInstallUpdates"; Flags: uninsdeletevalue dontcreatekey
Root: HKCU; Subkey: "Software\RustDock"; ValueType: none; ValueName: "PrevStartupDelay"; Flags: uninsdeletevalue dontcreatekey
Root: HKCU; Subkey: "Software\RustDock"; Flags: uninsdeletekeyifempty dontcreatekey

; one window for the whole setup and uninstall (OneWindow.iss)
#define SettingsDir "{localappdata}\RustDock"
#include "OneWindow.iss"

[Code]
var
  WasRunning: Boolean;
  Upgrade: Boolean;
  AutostartShown: Boolean;

function WasInstalled: Boolean;
begin
  Result := Upgrade;
end;

{ installed before: known at the very start (a quiet update does not always come to PrepareToInstall, and then
  --repair would not run) }
<event('InitializeSetup')>
function FindEarlierInstall: Boolean;
begin
  Upgrade := RegKeyExists(HKLM, 'Software\Microsoft\Windows\CurrentVersion\Uninstall\RustDock_is1')
    or RegKeyExists(HKCU, 'Software\Microsoft\Windows\CurrentVersion\Uninstall\RustDock_is1');
  Result := True;
end;

function DockWasRunning: Boolean;
begin
  Result := WizardSilent and (WasRunning or (Pos('/UPDATE', Uppercase(GetCmdTail)) > 0));
end;

{ the start at sign-in is on now: its Run value (since 3.0.1; 2.2.0-3.0.0: a shortcut in the folder Startup) is
  there and not switched off in Task Manager (the first byte odd) }
function StartupOn(Approved, Name: String): Boolean;
var
  Mark: AnsiString;
begin
  Result := True;
  if RegQueryBinaryValue(HKCU, 'Software\Microsoft\Windows\CurrentVersion\Explorer\StartupApproved\' + Approved, Name, Mark)
    and (Length(Mark) > 0) then
    Result := (Ord(Mark[1]) and 1) = 0;
end;

function AutostartIsOn: Boolean;
begin
  if RegValueExists(HKCU, 'Software\Microsoft\Windows\CurrentVersion\Run', 'Rust Dock') then
    Result := StartupOn('Run', 'Rust Dock')
  else if FileExists(ExpandConstant('{userstartup}\RustDock.lnk')) then
    Result := StartupOn('StartupFolder', 'RustDock.lnk')
  else
    Result := False;
end;

{ over an earlier installation the box shows the start at sign-in as it is now (a new one: ticked) }
<event('CurPageChanged')>
procedure AutostartPage(CurPageID: Integer);
begin
  if (CurPageID <> wpSelectTasks) or AutostartShown then Exit;
  AutostartShown := True;
  if (RegKeyExists(HKLM, 'Software\Microsoft\Windows\CurrentVersion\Uninstall\RustDock_is1')
    or RegKeyExists(HKCU, 'Software\Microsoft\Windows\CurrentVersion\Uninstall\RustDock_is1'))
    and not AutostartIsOn then
    WizardSelectTasks('!autostart');
end;

function DefaultDir(Param: String): String;
begin
  if IsAdminInstallMode then
    Result := ExpandConstant('{commonpf}\RustDock')
  else
    Result := ExpandConstant('{localappdata}\RustDock');
end;

{ the choice of the updates for the dock to take at its next start (autostart::take_setup_choice) }
procedure SaveUpdateChoice;
var
  Check, Install: Cardinal;
begin
  if WizardSilent and Upgrade then Exit;
  Check := 0; Install := 0;
  if WizardIsTaskSelected('updates') then Check := 1;
  if WizardIsTaskSelected('updates') and WizardIsTaskSelected('updatesinstall') then Install := 1;
  RegWriteDWordValue(HKCU, 'Software\RustDock', 'SetupCheckUpdates', Check);
  RegWriteDWordValue(HKCU, 'Software\RustDock', 'SetupInstallUpdates', Install);
end;

procedure CurStepChanged(CurStep: TSetupStep);
begin
  if CurStep = ssInstall then SaveUpdateChoice;
end;

{ the running dock ends before its files are replaced (it gives the taskbar of Windows back) }
function PrepareToInstall(var NeedsRestart: Boolean): String;
var
  Code: Integer;
begin
  Result := '';
  WasRunning := CheckForMutexes('RustDock_SingleInstance');
  if FileExists(ExpandConstant('{app}\RustDock.exe')) then
  begin
    Exec(ExpandConstant('{app}\RustDock.exe'), '--exit', '', SW_HIDE, ewWaitUntilTerminated, Code);
    Sleep(1500);
  end;
end;

{ the settings (%LocalAppData%\RustDock\Config) are deleted or kept, as the user chooses; a quiet uninstall keeps them }
procedure CurUninstallStepChanged(CurUninstallStep: TUninstallStep);
var
  Dir: String;
begin
  if CurUninstallStep <> usPostUninstall then Exit;
  Dir := ExpandConstant('{localappdata}\RustDock');
  if not DirExists(Dir) then Exit;
  // the check box on the first page of the uninstall window (a quiet uninstall keeps them)
  if DeleteWanted then
  begin
    DelTree(Dir, True, True, True);
  end;
end;
