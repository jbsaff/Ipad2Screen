; Compilé par build_installer.py. Pour l'utilisateur seulement : aucun droit administrateur.
[Setup]
AppId=iPadScreen
AppName=Ipad2Screen
AppVersion={#Version}
AppVerName=Ipad2Screen {#Version}
AppPublisher=MaXelDev
AppPublisherURL=https://github.com/MaXelDev/Ipad2Screen
DefaultDirName={localappdata}\ipad-screen
DisableDirPage=yes
DefaultGroupName=Ipad2Screen
DisableProgramGroupPage=yes
PrivilegesRequired=lowest
ArchitecturesAllowed=x64compatible
ArchitecturesInstallIn64BitMode=x64compatible
MinVersion=10.0.17763
OutputBaseFilename=Ipad2Screen-Setup-{#Version}
SetupIconFile={#App}\icon.ico
UninstallDisplayIcon={app}\icon.ico
WizardStyle=modern
Compression=lzma2/max
SolidCompression=yes
CloseApplications=no

[Languages]
Name: "fr"; MessagesFile: "compiler:Languages\French.isl"

[Tasks]
Name: "auto"; Description: "Lancer le dashboard au démarrage de Windows"; Flags: unchecked
Name: "bureau"; Description: "Mettre Ipad2Screen Studio sur le bureau"; Flags: unchecked
Name: "claude"; Description: "Afficher l'utilisation de Claude Code (ajoute une « status line » à ses réglages)"; Flags: unchecked; Check: HasClaude

[InstallDelete]
; Fichiers de la version précédente. Les réglages sont ailleurs, dans %APPDATA%\ipad-screen.
Type: filesandordirs; Name: "{app}\dashboard"
Type: filesandordirs; Name: "{app}\app"
Type: filesandordirs; Name: "{app}\lang"
Type: filesandordirs; Name: "{app}\runtime"
; Raccourcis de l'ancien nom, jusqu'à la 1.2
Type: files; Name: "{group}\iPad Screen*.lnk"
Type: files; Name: "{userdesktop}\iPad Screen Studio.lnk"

[Files]
Source: "{#App}\*"; DestDir: "{app}"; Flags: recursesubdirs ignoreversion

[Icons]
Name: "{group}\Ipad2Screen"; Filename: "{app}\runtime\pythonw.exe"; Parameters: """{app}\ipad_screen.py"""; IconFilename: "{app}\icon.ico"
Name: "{group}\Ipad2Screen - Arrêter"; Filename: "{app}\runtime\pythonw.exe"; Parameters: """{app}\ipad_screen.py"" --stop"; IconFilename: "{app}\icon.ico"
Name: "{group}\Ipad2Screen Studio"; Filename: "{app}\ipad-studio.exe"; Comment: "Personnaliser le dashboard de l'iPad"
Name: "{userdesktop}\Ipad2Screen Studio"; Filename: "{app}\ipad-studio.exe"; Tasks: bureau
; À faire une seule fois : aussi dans le Studio, d'où leur absence du menu Démarrer
Name: "{userappdata}\ipad-screen\Outils\Installer l'app sur l'iPad"; Filename: "{app}\runtime\python.exe"; Parameters: """{app}\ipad_screen.py"" --install-app"; IconFilename: "{app}\icon.ico"
Name: "{userappdata}\ipad-screen\Outils\Relier Discord"; Filename: "{app}\runtime\python.exe"; Parameters: """{app}\ipad_screen.py"" --discord"; IconFilename: "{app}\icon.ico"

[Registry]
Root: HKCU; Subkey: "Software\Microsoft\Windows\CurrentVersion\Run"; ValueType: string; ValueName: "Ipad2Screen"; ValueData: """{app}\runtime\pythonw.exe"" ""{app}\ipad_screen.py"" --auto"; Tasks: auto; Flags: uninsdeletevalue
Root: HKCU; Subkey: "Software\Microsoft\Windows\CurrentVersion\Run"; ValueType: none; ValueName: "Ipad2Screen"; Flags: uninsdeletevalue dontcreatekey
Root: HKCU; Subkey: "Software\Microsoft\Windows\CurrentVersion\Run"; ValueType: none; ValueName: "iPad Screen"; Flags: deletevalue dontcreatekey

[Run]
Filename: "{app}\runtime\pythonw.exe"; Parameters: """{app}\ipad_screen.py"" --setup"; Flags: runhidden
Filename: "{app}\runtime\pythonw.exe"; Parameters: """{app}\ipad_screen.py"""; Description: "Lancer Ipad2Screen"; Flags: postinstall nowait skipifsilent
Filename: "{app}\runtime\python.exe"; Parameters: """{app}\ipad_screen.py"" --install-app"; Description: "Installer l'app sur l'iPad (la première fois)"; Flags: postinstall nowait skipifsilent unchecked

Filename: "{app}\runtime\pythonw.exe"; Parameters: """{app}\ipad_screen.py"" --claude"; Flags: runhidden; Tasks: claude

Filename: "{app}\ipad-studio.exe"; Description: "Ouvrir le Studio pour personnaliser l'iPad"; Flags: postinstall nowait skipifsilent unchecked

[UninstallRun]
Filename: "{app}\runtime\pythonw.exe"; Parameters: """{app}\ipad_screen.py"" --claude off"; Flags: runhidden; RunOnceId: "Claude"

[UninstallDelete]
Type: filesandordirs; Name: "{app}"

[Code]
function HasClaude: Boolean;
begin
  Result := DirExists(GetEnv('USERPROFILE') + '\.claude');
end;

function StopApp: Boolean;
var
  Code: Integer;
begin
  Result := True;
  if FileExists(ExpandConstant('{app}\ipad_screen.py')) then
    Result := Exec(ExpandConstant('{app}\runtime\pythonw.exe'), ExpandConstant('"{app}\ipad_screen.py" --stop'), '', SW_HIDE, ewWaitUntilTerminated, Code) and (Code = 0);
  Sleep(300);
end;

function PrepareToInstall(var NeedsRestart: Boolean): String;
var
  Code: Integer;
begin
  Result := '';
  Exec(ExpandConstant('{sys}\taskkill.exe'), '/im ipad-studio.exe', '', SW_HIDE, ewWaitUntilTerminated, Code);
  if not StopApp then
    Result := 'Ipad2Screen ne se ferme pas. Arrête-le depuis le menu Démarrer, puis recommence.';
end;

function InitializeUninstall: Boolean;
begin
  Result := StopApp;
  if not Result then
    SuppressibleMsgBox('Ipad2Screen ne se ferme pas. Arrête-le depuis le menu Démarrer, puis recommence.', mbError, MB_OK, IDOK);
end;
