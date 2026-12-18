#ifndef GameVersion
  #error Define GameVersion using scripts/installer.ps1
#endif

[Setup]
AppId={{075D5B25-1B75-4812-A190-56301E269EB5}
AppName=John Wick
AppVersion={#GameVersion}
AppPublisher=amitcando
VersionInfoVersion={#GameVersion}.0
VersionInfoDescription=John Wick Setup
ArchitecturesAllowed=x64compatible
ArchitecturesInstallIn64BitMode=x64compatible
MinVersion=10.0
PrivilegesRequired=lowest
DefaultDirName={localappdata}\Programs\amitcando\JohnWick
DefaultGroupName=John Wick
DisableProgramGroupPage=yes
UninstallDisplayIcon={app}\JohnWick.exe
SetupIconFile=..\assets\icons\contract.ico
OutputDir=..\dist
OutputBaseFilename=JohnWick-v{#GameVersion}-Setup
Compression=lzma2
SolidCompression=yes
WizardStyle=modern
DisableWelcomePage=no
UsePreviousTasks=yes
CloseApplications=yes
RestartApplications=no

[Tasks]
Name: "desktopicon"; Description: "{cm:CreateDesktopIcon}"; GroupDescription: "{cm:AdditionalIcons}"; Flags: unchecked

[Files]
Source: "{#Payload}\JohnWick.exe"; DestDir: "{app}"; Flags: ignoreversion
Source: "{#Payload}\*.txt"; DestDir: "{app}"; Flags: ignoreversion
Source: "{#Payload}\content\*.ron"; DestDir: "{app}\content"; Flags: ignoreversion recursesubdirs
Source: "{#Payload}\assets\characters\*.txt"; DestDir: "{app}\assets\characters"; Flags: ignoreversion

[Icons]
Name: "{group}\John Wick"; Filename: "{app}\JohnWick.exe"; WorkingDir: "{app}"
Name: "{userdesktop}\John Wick"; Filename: "{app}\JohnWick.exe"; WorkingDir: "{app}"; Tasks: desktopicon

[Run]
Filename: "{app}\JohnWick.exe"; WorkingDir: "{app}"; Description: "{cm:LaunchProgram,John Wick}"; Flags: postinstall nowait skipifsilent
