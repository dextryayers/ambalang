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

[Code]
const
  SystemEnvironmentKey = 'SYSTEM\CurrentControlSet\Control\Session Manager\Environment';
  PathValueName = 'Path';

function NormalizePathEntry(Entry: string): string;
var
  EntryLength: Integer;
begin
  Result := Entry;
  EntryLength := Length(Result);
  if EntryLength > 3 then
  begin
    if (Result[EntryLength] = '\') or (Result[EntryLength] = '/') then
    begin
      Delete(Result, EntryLength, 1);
    end;
  end;
end;

function RemovePathEntry(PathList, EntryToRemove: string): string;
var
  Rest, Token, NormalizedEntry: string;
  SemicolonPos: Integer;
  OutputHasEntries, Done: Boolean;
begin
  Result := '';
  Rest := PathList;
  OutputHasEntries := False;
  Done := False;
  NormalizedEntry := NormalizePathEntry(EntryToRemove);

  while not Done do
  begin
    SemicolonPos := Pos(';', Rest);
    if SemicolonPos = 0 then
    begin
      Token := Rest;
      Rest := '';
      Done := True;
    end
    else
    begin
      Token := Copy(Rest, 1, SemicolonPos - 1);
      Rest := Copy(Rest, SemicolonPos + 1, MaxInt);
    end;

    if CompareText(NormalizePathEntry(Token), NormalizedEntry) <> 0 then
    begin
      if OutputHasEntries then
      begin
        Result := Result + ';';
      end;
      Result := Result + Token;
      OutputHasEntries := True;
    end;
  end;
end;

procedure UpdateSystemPath;
var
  EntryToAdd, PathList, FilteredList, NewPath: string;
begin
  EntryToAdd := ExpandConstant('{app}');
  if not RegQueryStringValue(HKLM, SystemEnvironmentKey, PathValueName, PathList) then
  begin
    PathList := '';
  end;

  ; Normalisasi: busak kabeh salinan, banjur tambahake sepisan.
  FilteredList := RemovePathEntry(PathList, EntryToAdd);
  if FilteredList = '' then
  begin
    NewPath := EntryToAdd;
  end
  else
  begin
    NewPath := FilteredList + ';' + EntryToAdd;
  end;
  RegWriteExpandStringValue(HKLM, SystemEnvironmentKey, PathValueName, NewPath);
end;

procedure RemoveSystemPath;
var
  EntryToRemove, PathList, FilteredList: string;
begin
  EntryToRemove := ExpandConstant('{app}');
  if not RegQueryStringValue(HKLM, SystemEnvironmentKey, PathValueName, PathList) then
  begin
    exit;
  end;

  FilteredList := RemovePathEntry(PathList, EntryToRemove);
  if FilteredList <> PathList then
  begin
    RegWriteExpandStringValue(HKLM, SystemEnvironmentKey, PathValueName, FilteredList);
  end;
end;

procedure CurStepChanged(CurStep: TSetupStep);
begin
  if (CurStep = ssPostInstall) and WizardIsTaskSelected('addtopath') then
  begin
    UpdateSystemPath;
  end;
end;

procedure CurUninstallStepChanged(CurUninstallStep: TUninstallStep);
begin
  if CurUninstallStep = usUninstall then
  begin
    RemoveSystemPath;
  end;
end;
