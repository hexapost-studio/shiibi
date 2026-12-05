; Installateur Windows de shiibi (Inno Setup 6).
;
;   iscc /DVERSION=0.1.0 /DSRC=dist\windows packaging\windows.iss
;
; Installation pour l'utilisateur seul (pas de droits administrateur), dans
; %LOCALAPPDATA%\Programs\shiibi, avec un raccourci dans le menu Démarrer.
; Le lancement au démarrage se règle ensuite dans le menu de l'icône (case à cocher).

#ifndef VERSION
  #define VERSION "0.1.0"
#endif
#ifndef SRC
  #define SRC "..\dist\windows"
#endif

[Setup]
AppId={{6F1D3C2A-5B7E-4C1A-9E3D-5A1B2C3D4E5F}
AppName=shiibi
AppVersion={#VERSION}
AppPublisher=hexapost studio
AppPublisherURL=https://github.com/hexapost-studio/shiibi
DefaultDirName={localappdata}\Programs\shiibi
DefaultGroupName=shiibi
DisableProgramGroupPage=yes
DisableDirPage=yes
PrivilegesRequired=lowest
OutputDir=..\dist
OutputBaseFilename=shiibi-windows-setup
SetupIconFile=shiibi.ico
UninstallDisplayIcon={app}\shiibi.exe
Compression=lzma2/max
SolidCompression=yes
WizardStyle=modern
ArchitecturesAllowed=x64compatible
ArchitecturesInstallIn64BitMode=x64compatible
CloseApplications=yes

[Languages]
Name: "fr"; MessagesFile: "compiler:Languages\French.isl"
Name: "en"; MessagesFile: "compiler:Default.isl"

[Tasks]
Name: "autostart"; Description: "Lancer shiibi au démarrage de Windows"; Flags: checkedonce

[Files]
Source: "{#SRC}\shiibi.exe"; DestDir: "{app}"; Flags: ignoreversion
Source: "{#SRC}\skins\*"; DestDir: "{app}\skins"; Flags: ignoreversion recursesubdirs createallsubdirs
Source: "{#SRC}\LICENSE-*"; DestDir: "{app}"; Flags: ignoreversion

[Icons]
Name: "{group}\shiibi"; Filename: "{app}\shiibi.exe"
Name: "{group}\Désinstaller shiibi"; Filename: "{uninstallexe}"

[Registry]
; même clé que la case « Lancer au démarrage de Windows » du menu de l'icône
Root: HKCU; Subkey: "Software\Microsoft\Windows\CurrentVersion\Run"; ValueType: string; ValueName: "shiibi"; ValueData: """{app}\shiibi.exe"""; Tasks: autostart; Flags: uninsdeletevalue
Root: HKCU; Subkey: "Software\Microsoft\Windows\CurrentVersion\Run"; ValueName: "shiibi"; Flags: uninsdeletevalue dontcreatekey

[Run]
Filename: "{app}\shiibi.exe"; Description: "Lancer shiibi maintenant"; Flags: nowait postinstall skipifsilent

[UninstallRun]
Filename: "taskkill"; Parameters: "/IM shiibi.exe /F"; Flags: runhidden; RunOnceId: "StopShiibi"
