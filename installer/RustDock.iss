; The installer of Rust Dock from GitHub (Inno Setup 6), built by release.ps1:
;   ISCC /DAppVersion=1.1.0 /DAppExe=<RustDock.exe> [/DAppExeArm=<RustDock.exe for ARM64>] /DOutputDir=<folder>
; A new version installs over the one before (an update) with the same AppId, folders, registry values and switches.
; The edition of the Microsoft Store is a package of its own (store\): both may be installed, only one runs at a time.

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
MinVersion=10.0.22000
OutputDir={#OutputDir}
OutputBaseFilename={#OutputName}
SetupIconFile=..\assets\RustDock.ico
UninstallDisplayIcon={app}\RustDock.exe
UninstallDisplayName=Rust Dock
Compression=lzma2/max
SolidCompression=yes
WizardStyle=modern dynamic windows11
WizardSizePercent=120
DisableWelcomePage=no
DisableReadyPage=yes
; drawn by art.py
WizardImageFile=side.png
WizardImageFileDynamicDark=side-dark.png
WizardSmallImageFile=..\assets\RustDock.png
WizardSmallImageFileDynamicDark=..\assets\RustDock.png
VersionInfoVersion={#AppVersion}
VersionInfoCompany=Hemalik
VersionInfoDescription=Rust Dock Setup
VersionInfoCopyright=Hemalik
CloseApplications=force
RestartApplications=no
ShowLanguageDialog=auto

[Languages]
Name: "en"; MessagesFile: "compiler:Default.isl"
Name: "cs"; MessagesFile: "compiler:Languages\Czech.isl"

[Messages]
en.WelcomeLabel1=Welcome to Rust Dock
en.WelcomeLabel2=A dock, Start menu, control center and calendar in place of the Windows taskbar.%n%nSetup installs version {#AppVersion}. Your taskbar comes back whenever you quit Rust Dock.%n%nRust Dock is free and open source (MIT license).
en.WizardSelectTasks=Options
en.SelectTasksDesc=You can change them later in the settings of Rust Dock.
en.SelectTasksLabel2=What should Setup do?
en.FinishedHeadingLabel=Rust Dock is ready
en.FinishedLabelNoIcons=Rust Dock is installed. You can find it in the Start menu.
en.FinishedLabel=Rust Dock is installed. You can find it in the Start menu.
en.ClickFinish=
cs.WelcomeLabel1=Vítá vás Rust Dock
cs.WelcomeLabel2=Dok, nabídka Start, ovládací centrum a kalendář místo hlavního panelu Windows.%n%nNainstaluje se verze {#AppVersion}. Hlavní panel se vrátí, kdykoli Rust Dock ukončíte.%n%nRust Dock je zdarma a s otevřeným kódem (licence MIT).
cs.WizardSelectTasks=Možnosti
cs.SelectTasksDesc=Později je můžete změnit v nastavení Rust Docku.
cs.SelectTasksLabel2=Co má instalace udělat?
cs.FinishedHeadingLabel=Rust Dock je připravený
cs.FinishedLabelNoIcons=Rust Dock je nainstalovaný. Najdete ho v nabídce Start.
cs.FinishedLabel=Rust Dock je nainstalovaný. Najdete ho v nabídce Start.
cs.ClickFinish=

[CustomMessages]
en.StoreTitle=Rust Dock from the Microsoft Store
en.StoreDesc=It is installed on this computer too.
en.StoreText=Only one Rust Dock runs at a time, so keep just one of them.%n%nThis edition also switches Night light and the light and dark mode of Windows, and it updates itself from GitHub.%n%nTo keep your settings: open the settings of the Store edition, choose Export in the menu at the bottom left, then Import in this one. After that, uninstall the Store edition in the settings of Windows.
cs.StoreTitle=Rust Dock z Microsoft Storu
cs.StoreDesc=V tomto počítači je nainstalovaný také.
cs.StoreText=Najednou běží jen jeden Rust Dock, nechte si proto jen jeden z nich.%n%nTato verze navíc přepíná noční osvětlení a světlý a tmavý režim Windows a aktualizuje se sama z GitHubu.%n%nAbyste nepřišli o nastavení, v nastavení verze z obchodu vyberte vlevo dole Exportovat a v této verzi pak Importovat. Verzi z obchodu potom odinstalujte v nastavení Windows.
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
; beside the exe: Settings > About > Licenses opens it there
Source: "..\assets\ThirdPartyNotices.txt"; DestDir: "{app}"; Flags: ignoreversion
Source: "..\LICENSE"; DestDir: "{app}"; DestName: "LICENSE.txt"; Flags: ignoreversion

[InstallDelete]
; where the versions before had it
Type: files; Name: "{app}\Assets\ThirdPartyNotices.txt"
Type: dirifempty; Name: "{app}\Assets"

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
Root: HKCU; Subkey: "Software\RustDock"; ValueType: none; ValueName: "SetupCheckUpdates"; Flags: uninsdeletevalue dontcreatekey
Root: HKCU; Subkey: "Software\RustDock"; ValueType: none; ValueName: "SetupInstallUpdates"; Flags: uninsdeletevalue dontcreatekey
Root: HKCU; Subkey: "Software\RustDock"; Flags: uninsdeletekeyifempty dontcreatekey

; one window for the whole setup and uninstall (OneWindow.iss)
#define SettingsDir "{localappdata}\RustDock"
; the edition of the Store keeps its settings in the same folder
#define SettingsOwn "not DirExists(ExpandConstant('{localappdata}\Packages\Hemalik.RustDock_wxh6dje7d7y2w'))"
#include "OneWindow.iss"

[Code]
var
  WasRunning: Boolean;
  Upgrade: Boolean;
  AutostartShown: Boolean;

{ the package of the Microsoft Store is installed for this user }
function StoreEdition: Boolean;
begin
  Result := DirExists(ExpandConstant('{localappdata}\Packages\Hemalik.RustDock_wxh6dje7d7y2w'));
end;

{ a word about the two editions, only where it matters }
<event('InitializeWizard')>
procedure StorePage;
begin
  if StoreEdition then
    CreateOutputMsgPage(wpWelcome, CustomMessage('StoreTitle'), CustomMessage('StoreDesc'), CustomMessage('StoreText'));
end;

{ "Start Rust Dock" on the last page while another one runs (from the Store, or portable): that one ends first }
<event('NextButtonClick')>
function EndOtherDock(CurPageID: Integer): Boolean;
var
  Code, I: Integer;
begin
  Result := True;
  if (CurPageID <> wpFinished) or not CheckForMutexes('RustDock_SingleInstance') then Exit;
  if (WizardForm.RunList.Items.Count = 0) or not WizardForm.RunList.Checked[0] then Exit;
  Exec(ExpandConstant('{app}\RustDock.exe'), '--exit', '', SW_HIDE, ewWaitUntilTerminated, Code);
  for I := 1 to 50 do
  begin
    if not CheckForMutexes('RustDock_SingleInstance') then Break;
    Sleep(100);
  end;
end;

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

{ over an earlier installation the box shows the start at sign-in as it is now; a new one: ticked, but not beside the
  edition of the Store, which starts at sign-in by itself }
<event('CurPageChanged')>
procedure AutostartPage(CurPageID: Integer);
begin
  if CurPageID <> wpSelectTasks then Exit;
  { the last page before the installation }
  WizardForm.NextButton.Caption := SetupMessage(msgButtonInstall);
  if AutostartShown then Exit;
  AutostartShown := True;
  if (Upgrade or StoreEdition) and not AutostartIsOn then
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
