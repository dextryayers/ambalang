; Inno Setup: installer ambalang (.exe) kanggo Windows.
; Didefinisikake saka packaging/windows/build.ps1:
;   /DAppVersion=<versi> /DBinaryPath=... /DOutputDir=... /DArchSuffix=x86_64

#ifndef AppVersion
#error AppVersion ora disetel; gunakake /DAppVersion=<versi>
#endif
#ifndef BinaryPath
#define BinaryPath "..\..\target\release\ambalang.exe"
#endif
#ifndef OutputDir
#define OutputDir "..\..\dist"
#endif
#ifndef ArchSuffix
#define ArchSuffix "x86_64"
#endif

[Setup]
AppId={{7B1C2B7E-5B0E-4E3F-9C1A-8F4D2A6E9C10}
AppName=Ambalang
AppVersion={#AppVersion}
AppPublisher=Ambalang Developers
DefaultDirName={autopf}\Ambalang
DefaultGroupName=Ambalang
; Kabeh pangguna, lan direktori bisa diganti (uga menyang drive liyane).
PrivilegesRequired=admin
DisableDirPage=no
UsePreviousAppDir=yes
DisableProgramGroupPage=yes
OutputDir={#OutputDir}
OutputBaseFilename=ambalang-{#AppVersion}-windows-{#ArchSuffix}-setup
Compression=lzma2
SolidCompression=yes
WizardStyle=modern
ChangesEnvironment=yes
UninstallDisplayIcon={app}\ambalang.exe

[Languages]
Name: "english"; MessagesFile: "compiler:Default.isl"

[Tasks]
Name: "addtopath"; Description: "Tambahake ambalang menyang PATH sistem"; GroupDescription: "Integrasi:"; Flags: checkedonce

[Files]
Source: "{#BinaryPath}"; DestDir: "{app}"; Flags: ignoreversion

[Icons]
Name: "{group}\Ambalang CLI"; Filename: "{app}\ambalang.exe"
Name: "{group}\Uninstall Ambalang"; Filename: "{uninstallexe}"

[Run]
Filename: "{app}\ambalang.exe"; Parameters: "help"; Description: "Tampilake pandhuan ambalang"; Flags: nowait postinstall skipifsilent

[Registry]
Root: HKA; Subkey: "Environment"; ValueType: expandsz; ValueName: "Path"; ValueData: "{olddata};{app}"; Tasks: addtopath; Check: NeedsAddPath('{app}'); Flags: preservestringtype

[UninstallDelete]
Type: filesandordirs; Name: "{app}"

[Code]
function NeedsAddPath(Param: string): boolean;
var
  OrigPath: string;
begin
  if not RegQueryStringValue(HKA, 'Environment', 'Path', OrigPath) then
  begin
    Result := True;
    exit;
  end;
  Result := Pos(';' + Param + ';', ';' + OrigPath + ';') = 0;
end;
