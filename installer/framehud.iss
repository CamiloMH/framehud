; Inno Setup script for FrameHUD — Windows installer.
;
; Builds a classic setup wizard (.exe) that installs the FrameHUD overlay,
; creates Start Menu (and optional desktop) shortcuts, optionally registers
; autostart with Windows, and provides an uninstaller.
;
; Build locally:
;   1. Install Inno Setup 6 (https://jrsoftware.org/isdl.php)
;   2. Build the release binary first:  cargo build --release --manifest-path app/Cargo.toml
;   3. Compile:  "C:\Program Files (x86)\Inno Setup 6\ISCC.exe" installer\framehud.iss
;   Output: installer\framehud-setup-windows.exe
;
; CI passes the version from the git tag with /DAppVersion=x.y.z

#define AppName "FrameHUD"
#ifndef AppVersion
  #define AppVersion "0.1.0"
#endif
#define AppPublisher "FrameHUD"
#define AppURL "https://github.com/CamiloMH/framehud"
#define AppExeName "framehud.exe"

[Setup]
; AppId uniquely identifies the app for upgrades/uninstall — keep it STABLE across releases.
AppId={{B7E4F3A2-1C6D-4E8B-9A2F-5D3C8E1A7B40}
AppName={#AppName}
AppVersion={#AppVersion}
AppPublisher={#AppPublisher}
AppPublisherURL={#AppURL}
AppSupportURL={#AppURL}
AppUpdatesURL={#AppURL}
DefaultDirName={autopf}\{#AppName}
DefaultGroupName={#AppName}
DisableProgramGroupPage=yes
; Per-user install by default → no UAC prompt. {autopf} resolves to a per-user
; Programs folder when running without admin rights.
PrivilegesRequired=lowest
PrivilegesRequiredOverridesAllowed=dialog
OutputDir=.
OutputBaseFilename=framehud-setup-windows
Compression=lzma2
SolidCompression=yes
WizardStyle=modern
ArchitecturesAllowed=x64compatible
ArchitecturesInstallIn64BitMode=x64compatible

[Languages]
Name: "spanish"; MessagesFile: "compiler:Languages\Spanish.isl"
Name: "english"; MessagesFile: "compiler:Default.isl"

[Tasks]
Name: "desktopicon"; Description: "{cm:CreateDesktopIcon}"; GroupDescription: "{cm:AdditionalIcons}"; Flags: unchecked
Name: "startup"; Description: "Iniciar FrameHUD al arrancar Windows"; GroupDescription: "Opciones adicionales:"; Flags: unchecked

[Files]
Source: "..\app\target\release\framehud.exe"; DestDir: "{app}"; Flags: ignoreversion
Source: "..\README.md"; DestDir: "{app}"; Flags: ignoreversion isreadme

[Icons]
Name: "{group}\FrameHUD"; Filename: "{app}\{#AppExeName}"
Name: "{group}\{cm:UninstallProgram,FrameHUD}"; Filename: "{uninstallexe}"
Name: "{autodesktop}\FrameHUD"; Filename: "{app}\{#AppExeName}"; Tasks: desktopicon

[Registry]
; Autostart with Windows (per-user Run key) when the "startup" task is selected.
Root: HKCU; Subkey: "Software\Microsoft\Windows\CurrentVersion\Run"; ValueType: string; ValueName: "FrameHUD"; ValueData: """{app}\{#AppExeName}"""; Flags: uninsdeletevalue; Tasks: startup

[Run]
Filename: "{app}\{#AppExeName}"; Description: "{cm:LaunchProgram,FrameHUD}"; Flags: nowait postinstall skipifsilent
