; Script de Inno Setup para generar KuroMusic-Setup.exe en Windows.
; Se puede compilar con:
;   ISCC.exe "fuente\scripts\windows-installer.iss"
; o ejecutando crear-instalador.bat desde la raiz de KuroMusic-Windows.

#define MyAppName "KuroMusic"
#define MyAppVersion "1.0.0"
#define MyAppPublisher "KuroMusic"
#define MyAppExeName "KuroMusic.exe"
#define MyLoginExeName "kuromusic-login.exe"

[Setup]
AppId={{8D6B4F7A-9C3E-4E2A-9B8A-4D5F6A7C8E12}
AppName={#MyAppName}
AppVersion={#MyAppVersion}
AppPublisher={#MyAppPublisher}
DefaultDirName={autopf}\{#MyAppName}
DefaultGroupName={#MyAppName}
AllowNoIcons=yes
PrivilegesRequired=lowest
PrivilegesRequiredOverridesAllowed=dialog
LicenseFile=..\LICENSE
InfoBeforeFile=windows-installer-info.txt
OutputDir=..\..
OutputBaseFilename=KuroMusic-Setup
SetupIconFile=..\native\assets\app-icons\icon.ico
UninstallDisplayIcon={app}\{#MyAppExeName}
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

[Files]
Source: "..\..\KuroMusic.exe"; DestDir: "{app}"; Flags: ignoreversion
Source: "..\..\kuromusic-login.exe"; DestDir: "{app}"; Flags: ignoreversion
Source: "..\LICENSE"; DestDir: "{app}"; Flags: ignoreversion

[Icons]
Name: "{group}\{#MyAppName}"; Filename: "{app}\{#MyAppExeName}"
Name: "{group}\{cm:UninstallProgram,{#MyAppName}}"; Filename: "{uninstallexe}"
Name: "{autodesktop}\{#MyAppName}"; Filename: "{app}\{#MyAppExeName}"; Tasks: desktopicon

[Run]
Filename: "{app}\{#MyAppExeName}"; Description: "{cm:LaunchProgram,{#StringChange(MyAppName, '&', '&&')}}"; Flags: nowait postinstall skipifsilent
