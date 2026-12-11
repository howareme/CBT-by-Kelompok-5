#define AppName "CBT"
#define AppVersion "0.2.0"
#define AppExeName "cbt.exe"
#define PayloadDir "..\dist\CBT-SetupContent"

[Setup]
AppId={{1D61B31A-0BA8-4D14-9E2B-2608BCF7A921}
AppName={#AppName}
AppVersion={#AppVersion}
AppPublisher=CBT
DefaultDirName={autopf}\CBT
DefaultGroupName=CBT
DisableProgramGroupPage=yes
PrivilegesRequired=admin
ArchitecturesAllowed=x64compatible
ArchitecturesInstallIn64BitMode=x64
OutputDir=..\dist
OutputBaseFilename=CBT-Setup-x64
Compression=lzma2/ultra64
SolidCompression=yes
WizardStyle=modern
UninstallDisplayIcon={app}\{#AppExeName}
CloseApplications=yes
RestartApplications=no
SetupLogging=yes

[Tasks]
Name: "desktopicon"; Description: "Buat pintasan di Desktop"; GroupDescription: "Pintasan:"; Flags: unchecked
Name: "firewall"; Description: "Izinkan peserta terhubung melalui jaringan privat (TCP 8080)"; GroupDescription: "Jaringan:"; Flags: checkedonce

[Dirs]
Name: "{localappdata}\CBT\data"; Flags: uninsneveruninstall

[Files]
Source: "{#PayloadDir}\*"; DestDir: "{app}"; Excludes: "ollama\models\blobs\*"; Flags: ignoreversion recursesubdirs createallsubdirs
Source: "{#PayloadDir}\ollama\models\blobs\*"; DestDir: "{app}\ollama\models\blobs"; Flags: ignoreversion nocompression

[Icons]
Name: "{group}\CBT"; Filename: "{app}\{#AppExeName}"
Name: "{autodesktop}\CBT"; Filename: "{app}\{#AppExeName}"; Tasks: desktopicon

[Run]
Filename: "{sys}\netsh.exe"; Parameters: "advfirewall firewall add rule name=""CBT Private Network"" dir=in action=allow protocol=TCP localport=8080 profile=private program=""{app}\{#AppExeName}"" enable=yes"; Flags: runhidden waituntilterminated; Tasks: firewall
Filename: "{app}\{#AppExeName}"; Description: "Jalankan CBT"; Flags: postinstall nowait skipifsilent runasoriginaluser

[UninstallRun]
Filename: "{sys}\netsh.exe"; Parameters: "advfirewall firewall delete rule name=""CBT Private Network"""; Flags: runhidden waituntilterminated
