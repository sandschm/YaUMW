; The installer of YaUMW, built by package.ps1 with Inno Setup 6.
; It installs for the current user only and so needs no administrator rights.

[Setup]
; Never change the ID, otherwise updates end up beside the old version.
AppId={{6D0E5C1B-8F0B-4C0E-9B53-6A6E1C7D2F48}
AppName=YaUMW
AppVersion={#Version}
AppVerName=YaUMW {#Version}
AppPublisher=Sandro Schmidt
AppPublisherURL=https://github.com/sandschm/YaUMW
AppSupportURL=https://github.com/sandschm/YaUMW/issues
AppCopyright=Copyright 2026 Sandro Schmidt
VersionInfoVersion={#Version}
PrivilegesRequired=lowest
DefaultDirName={autopf}\YaUMW
DisableProgramGroupPage=yes
ArchitecturesAllowed=x64compatible
ArchitecturesInstallIn64BitMode=x64compatible
MinVersion=10.0.17763
UninstallDisplayIcon={app}\YaUMW.exe
SetupIconFile=icon.ico
; Follows Windows and only asks if it speaks another language.
ShowLanguageDialog=auto
WizardStyle=modern dynamic
Compression=lzma2/max
SolidCompression=yes
OutputDir={#Output}
OutputBaseFilename=YaUMW-{#Version}-x64-Setup

[Languages]
Name: "en"; MessagesFile: "compiler:Default.isl"
Name: "de"; MessagesFile: "compiler:Languages\German.isl"

[Tasks]
Name: "desktopicon"; Description: "{cm:CreateDesktopIcon}"; Flags: unchecked

[Files]
Source: "{#Source}\*"; DestDir: "{app}"; Flags: ignoreversion

[Icons]
Name: "{autoprograms}\YaUMW"; Filename: "{app}\YaUMW.exe"
Name: "{autodesktop}\YaUMW"; Filename: "{app}\YaUMW.exe"; Tasks: desktopicon

[Run]
Filename: "{app}\YaUMW.exe"; Description: "{cm:LaunchProgram,YaUMW}"; Flags: nowait postinstall skipifsilent
