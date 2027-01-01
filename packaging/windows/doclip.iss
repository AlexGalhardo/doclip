; DoClip Windows Installer (Inno Setup 7.1.1+)
; Build example:
;   iscc /DAppVersion=0.20.5 /DDesktopExe=..\..\desktop\target\release\doclip-desktop.exe /DCliExe=..\..\desktop\target\release\doclip.exe /DWebExe=..\..\web\target\release\doclip-web.exe /DIconFile=..\..\dist\doclip.ico /DOutputDir=..\..\dist packaging\windows\doclip.iss

#if VER < EncodeVer(7, 1, 1)
    #error Inno Setup 7.1.1 or newer is required to build the DoClip Windows installer.
#endif

#ifndef AppVersion
    #define AppVersion "0.20.5"
#endif
#ifndef DesktopExe
    #define DesktopExe "..\..\desktop\target\release\doclip-desktop.exe"
#endif
#ifndef CliExe
    #define CliExe "..\..\desktop\target\release\doclip.exe"
#endif
#ifndef WebExe
    #define WebExe "..\..\web\target\release\doclip-web.exe"
#endif
#ifndef IconFile
    #define IconFile "..\..\dist\doclip.ico"
#endif
#ifndef OutputDir
    #define OutputDir "..\..\dist"
#endif

#define AppName "DoClip"
#define AppPublisher "Alex Galhardo"
#define AppURL "https://github.com/AlexGalhardo/doclip"
#define AppExeName "doclip-desktop.exe"

[Setup]
AppId={{7B4F9E3C-2C19-4C4B-9D8A-1F5E8C3B9D10}
AppName={#AppName}
AppVersion={#AppVersion}
AppVerName={#AppName} {#AppVersion}
AppPublisher={#AppPublisher}
AppPublisherURL={#AppURL}
AppSupportURL={#AppURL}/issues
AppUpdatesURL={#AppURL}/releases
DefaultDirName={autopf}\{#AppName}
DefaultGroupName={#AppName}
AllowNoIcons=yes
LicenseFile=..\..\LICENSE.md
PrivilegesRequired=lowest
PrivilegesRequiredOverridesAllowed=dialog
ArchitecturesAllowed=x64compatible
ArchitecturesInstallIn64BitMode=x64compatible
ChangesEnvironment=yes
OutputDir={#OutputDir}
OutputBaseFilename=doclip-setup-{#AppVersion}-windows-x64
SetupIconFile={#IconFile}
UninstallDisplayIcon={app}\{#AppExeName}
Compression=lzma2/max
SolidCompression=yes
WizardStyle=modern
DisableProgramGroupPage=yes

[Languages]
Name: "english"; MessagesFile: "compiler:Default.isl"
Name: "brazilianportuguese"; MessagesFile: "compiler:Languages\BrazilianPortuguese.isl"
Name: "spanish"; MessagesFile: "compiler:Languages\Spanish.isl"

[CustomMessages]
english.AddToPathTask=Add "doclip" command-line tool to PATH
brazilianportuguese.AddToPathTask=Adicionar a ferramenta de linha de comando "doclip" ao PATH
spanish.AddToPathTask=Agregar la herramienta de línea de comandos "doclip" al PATH

[Tasks]
Name: "desktopicon"; Description: "{cm:CreateDesktopIcon}"; GroupDescription: "{cm:AdditionalIcons}"; Flags: unchecked
Name: "addtopath"; Description: "{cm:AddToPathTask}"; GroupDescription: "{cm:AdditionalIcons}"

[Files]
Source: "{#DesktopExe}"; DestDir: "{app}"; DestName: "doclip-desktop.exe"; Flags: ignoreversion
Source: "{#CliExe}"; DestDir: "{app}"; DestName: "doclip.exe"; Flags: ignoreversion
Source: "{#WebExe}"; DestDir: "{app}"; DestName: "doclip-web.exe"; Flags: ignoreversion
Source: "..\..\LICENSE.md"; DestDir: "{app}"; Flags: ignoreversion
Source: "..\THIRD_PARTY_LICENSES.txt"; DestDir: "{app}"; Flags: ignoreversion
#ifdef EnginesDir
Source: "{#EnginesDir}\*"; DestDir: "{app}\engines"; Flags: ignoreversion recursesubdirs createallsubdirs
#endif

[Icons]
Name: "{autoprograms}\{#AppName}"; Filename: "{app}\{#AppExeName}"; Comment: "DoClip — Local Short-Video & Meme Vault"
Name: "{autoprograms}\{#AppName} Web Server"; Filename: "{app}\doclip-web.exe"; Comment: "DoClip Self-Hosted Web Server"
Name: "{autodesktop}\{#AppName}"; Filename: "{app}\{#AppExeName}"; Tasks: desktopicon

[Run]
Filename: "{app}\{#AppExeName}"; Description: "{cm:LaunchProgram,{#StringChange(AppName, '&', '&&')}}"; Flags: nowait postinstall skipifsilent

[Code]
const
  EnvKey = 'Environment';

function NormalizePathEntry(const S: string): string;
begin
  Result := Trim(S);
  while (Length(Result) > 1) and (Result[Length(Result)] = '\') do
    Delete(Result, Length(Result), 1);
end;

procedure AddAppDirToUserPath(const AppDir: string);
var
  Paths, Target, LowerPaths, LowerTarget: string;
begin
  Target := NormalizePathEntry(AppDir);
  if Target = '' then
    Exit;
  if not RegQueryStringValue(HKEY_CURRENT_USER, EnvKey, 'Path', Paths) then
    Paths := '';
  LowerPaths := ';' + Lowercase(Paths) + ';';
  LowerTarget := ';' + Lowercase(Target) + ';';
  if (Pos(LowerTarget, LowerPaths) > 0) or (Pos(';' + Lowercase(Target) + '\;', LowerPaths) > 0) then
    Exit;
  if (Paths <> '') and (Paths[Length(Paths)] <> ';') then
    Paths := Paths + ';';
  Paths := Paths + Target;
  RegWriteExpandStringValue(HKEY_CURRENT_USER, EnvKey, 'Path', Paths);
end;

procedure RemoveAppDirFromUserPath(const AppDir: string);
var
  Paths, Target, Part, OutPaths: string;
  P: Integer;
begin
  Target := Lowercase(NormalizePathEntry(AppDir));
  if Target = '' then
    Exit;
  if not RegQueryStringValue(HKEY_CURRENT_USER, EnvKey, 'Path', Paths) then
    Exit;
  OutPaths := '';
  while Paths <> '' do
  begin
    P := Pos(';', Paths);
    if P > 0 then
    begin
      Part := Copy(Paths, 1, P - 1);
      Delete(Paths, 1, P);
    end
    else
    begin
      Part := Paths;
      Paths := '';
    end;
    if (Trim(Part) <> '') and (Lowercase(NormalizePathEntry(Part)) <> Target) then
    begin
      if OutPaths <> '' then
        OutPaths := OutPaths + ';';
      OutPaths := OutPaths + Part;
    end;
  end;
  RegWriteExpandStringValue(HKEY_CURRENT_USER, EnvKey, 'Path', OutPaths);
end;

procedure CurStepChanged(CurStep: TSetupStep);
begin
  if (CurStep = ssPostInstall) and WizardIsTaskSelected('addtopath') then
    AddAppDirToUserPath(ExpandConstant('{app}'));
end;

procedure CurUninstallStepChanged(CurUninstallStep: TUninstallStep);
begin
  if CurUninstallStep = usPostUninstall then
    RemoveAppDirFromUserPath(ExpandConstant('{app}'));
end;
