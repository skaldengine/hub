#ifndef Version
  #error Pass the version: ISCC /DVersion=0.1.0 hub.iss
#endif
#ifndef Root
  #define Root "..\.."
#endif

[Setup]
AppId={{6B0E5C9B-3F5B-4C52-9C0B-2A7D3F1E8D41}
AppName=Skald Hub
AppVersion={#Version}
AppVerName=Skald Hub {#Version}
AppPublisher=Skald
AppPublisherURL=https://github.com/skaldengine/hub
AppSupportURL=https://github.com/skaldengine/hub/issues
VersionInfoVersion={#Version}
DefaultDirName={autopf}\Skald Hub
PrivilegesRequired=lowest
ArchitecturesAllowed=x64compatible
ArchitecturesInstallIn64BitMode=x64compatible
MinVersion=10.0
DisableProgramGroupPage=yes
DisableReadyPage=yes
UsePreviousTasks=yes
ChangesEnvironment=yes
CloseApplications=yes
RestartApplications=no
SetupIconFile={#Root}\assets\icon.ico
UninstallDisplayIcon={app}\skald-hub-app.exe
UninstallDisplayName=Skald Hub
WizardStyle=modern
Compression=lzma2/max
SolidCompression=yes
OutputDir={#Root}\out
OutputBaseFilename=skald-hub-{#Version}-windows-x86_64-setup

[Languages]
Name: "en"; MessagesFile: "compiler:Default.isl"
Name: "de"; MessagesFile: "compiler:Languages\German.isl"

[CustomMessages]
en.InPath=Make the command skald-hub available in every terminal
de.InPath=Den Befehl skald-hub in jedem Terminal verfügbar machen
en.Commands=For the command line and coding agents:
de.Commands=Für die Kommandozeile und KI-Agenten:
en.Start=Open the Skald Hub
de.Start=Skald Hub öffnen
en.AlsoVersions=Remove the installed versions of Skald and its downloads as well?%n%nYour projects and their backups stay in any case.
de.AlsoVersions=Auch die installierten Versionen von Skald und die Downloads entfernen?%n%nDeine Projekte und ihre Sicherungen bleiben auf jeden Fall erhalten.

[Tasks]
Name: "desktop"; Description: "{cm:CreateDesktopIcon}"; GroupDescription: "{cm:AdditionalIcons}"; Flags: unchecked
Name: "path"; Description: "{cm:InPath}"; GroupDescription: "{cm:Commands}"

[Files]
Source: "{#Root}\target\release\skald-hub-app.exe"; DestDir: "{app}"; Flags: ignoreversion
Source: "{#Root}\target\release\skald-hub.exe"; DestDir: "{app}"; Flags: ignoreversion
Source: "{#Root}\LICENSE"; DestDir: "{app}"; DestName: "LICENSE.txt"; Flags: ignoreversion
Source: "{#Root}\NOTICE"; DestDir: "{app}"; DestName: "NOTICE.txt"; Flags: ignoreversion

[Icons]
Name: "{autoprograms}\Skald Hub"; Filename: "{app}\skald-hub-app.exe"
Name: "{autodesktop}\Skald Hub"; Filename: "{app}\skald-hub-app.exe"; Tasks: desktop

[Run]
Filename: "{app}\skald-hub-app.exe"; Description: "{cm:Start}"; Flags: nowait postinstall skipifsilent
Filename: "{app}\skald-hub-app.exe"; Flags: nowait; Check: StartsAgain

[Code]
const
  Environment = 'Environment';

function StartsAgain: Boolean;
var
  I: Integer;
begin
  Result := False;
  for I := 1 to ParamCount do
    if CompareText(ParamStr(I), '/STARTHUB') = 0 then
      Result := True;
end;

function PathWithout(Old, Folder: String): String;
var
  Part: String;
  At: Integer;
begin
  Result := '';
  while Old <> '' do
  begin
    At := Pos(';', Old);
    if At = 0 then
      At := Length(Old) + 1;
    Part := Copy(Old, 1, At - 1);
    Delete(Old, 1, At);
    if (Part <> '') and (CompareText(RemoveBackslash(Part), Folder) <> 0) then
    begin
      if Result <> '' then
        Result := Result + ';';
      Result := Result + Part;
    end;
  end;
end;

procedure SetPath(Wanted: Boolean);
var
  Old, New, Folder: String;
begin
  Folder := RemoveBackslash(ExpandConstant('{app}'));
  if not RegQueryStringValue(HKCU, Environment, 'Path', Old) then
    Old := '';
  if (not Wanted) and (Pos(Lowercase(Folder), Lowercase(Old)) = 0) then
    Exit;
  New := PathWithout(Old, Folder);
  if Wanted then
  begin
    if New <> '' then
      New := New + ';';
    New := New + Folder;
  end;
  if New <> Old then
    RegWriteExpandStringValue(HKCU, Environment, 'Path', New);
end;

procedure CurStepChanged(CurStep: TSetupStep);
begin
  if CurStep = ssPostInstall then
    SetPath(WizardIsTaskSelected('path'));
end;

procedure CurUninstallStepChanged(CurUninstallStep: TUninstallStep);
var
  Home: String;
begin
  if CurUninstallStep = usUninstall then
    SetPath(False);
  if CurUninstallStep <> usPostUninstall then
    Exit;
  Home := ExpandConstant('{localappdata}\Skald Hub');
  if UninstallSilent or not DirExists(Home + '\versions') then
    Exit;
  if MsgBox(CustomMessage('AlsoVersions'), mbConfirmation, MB_YESNO or MB_DEFBUTTON2) = IDYES then
  begin
    DelTree(Home + '\versions', True, True, True);
    DelTree(Home + '\downloads', True, True, True);
    DelTree(Home + '\cache', True, True, True);
    DelTree(Home + '\locks', True, True, True);
  end;
end;
