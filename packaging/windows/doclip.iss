; DoClip Windows Installer (Inno Setup 6)
; Build example:
;   iscc /DAppVersion=0.7.0 /DDesktopExe=..\..\desktop\target\release\doclip-desktop.exe /DWebExe=..\..\web\target\release\doclip-web.exe /DIconFile=..\..\dist\doclip.ico /DOutputDir=..\..\dist packaging\windows\doclip.iss

#ifndef AppVersion
    #define AppVersion "0.7.0"
#endif
#ifndef DesktopExe
    #define DesktopExe "..\..\desktop\target\release\doclip-desktop.exe"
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
; Inno Setup 6.7.0-6.7.3 leaks RedirectionGuard (ProcessRedirectionTrustPolicy)
; to postinstall child processes, breaking Scoop/WinGet junctions (OS error 448)
; when DoClip launches yt-dlp or ffmpeg right after installation. Fixed in 6.7.4.
#if VER >= EncodeVer(6, 7, 0) && VER < EncodeVer(6, 7, 4)
RedirectionGuard=no
#endif
ArchitecturesAllowed=x64compatible
ArchitecturesInstallIn64BitMode=x64compatible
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

[Tasks]
Name: "desktopicon"; Description: "{cm:CreateDesktopIcon}"; GroupDescription: "{cm:AdditionalIcons}"; Flags: unchecked

[Files]
Source: "{#DesktopExe}"; DestDir: "{app}"; DestName: "doclip-desktop.exe"; Flags: ignoreversion
Source: "{#WebExe}"; DestDir: "{app}"; DestName: "doclip-web.exe"; Flags: ignoreversion
Source: "..\..\LICENSE.md"; DestDir: "{app}"; Flags: ignoreversion

[Icons]
Name: "{autoprograms}\{#AppName}"; Filename: "{app}\{#AppExeName}"; Comment: "DoClip — Local Short-Video & Meme Vault"
Name: "{autoprograms}\{#AppName} Web Server"; Filename: "{app}\doclip-web.exe"; Comment: "DoClip Self-Hosted Web Server"
Name: "{autodesktop}\{#AppName}"; Filename: "{app}\{#AppExeName}"; Tasks: desktopicon

[Run]
Filename: "{app}\{#AppExeName}"; Description: "{cm:LaunchProgram,{#StringChange(AppName, '&', '&&')}}"; Flags: nowait postinstall skipifsilent
