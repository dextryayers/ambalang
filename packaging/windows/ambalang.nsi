; NSIS: installer ambalang (.exe) kanggo Windows.
; Didefinisikake saka build-nsis.sh:
;   makensis -DVERSION=<versi> -DARCH=x86_64 -DBINARY=... -DOUTFILE=... ambalang.nsi

!include "MUI2.nsh"
!include "x64.nsh"
!include "StrFunc.nsh"

${StrStr}
${StrRep}
${UnStrRep}

!ifndef VERSION
    !error "VERSION ora disetel; gunakake -DVERSION=<versi>"
!endif
!ifndef ARCH
    !define ARCH "x86_64"
!endif
!ifndef BINARY
    !define BINARY "..\..\target\x86_64-pc-windows-gnu\release\ambalang.exe"
!endif
!ifndef OUTFILE
    !define OUTFILE "..\..\dist\ambalang-${VERSION}-windows-${ARCH}-setup.exe"
!endif

Name "Ambalang"
OutFile "${OUTFILE}"
InstallDir "$PROGRAMFILES64\Ambalang"
InstallDirRegKey HKLM "Software\Ambalang" "InstallDir"
RequestExecutionLevel admin
Unicode true
SetCompressor /SOLID lzma

!define MUI_ABORTWARNING
!define MUI_DIRECTORYPAGE_TEXT_TOP "Choose the Ambalang install location. You can select a drive other than C:."
!insertmacro MUI_PAGE_WELCOME
!insertmacro MUI_PAGE_DIRECTORY
!insertmacro MUI_PAGE_INSTFILES
!insertmacro MUI_PAGE_FINISH
!insertmacro MUI_UNPAGE_CONFIRM
!insertmacro MUI_UNPAGE_INSTFILES
!insertmacro MUI_LANGUAGE "English"

VIProductVersion "${VERSION}.0"
VIAddVersionKey "ProductName" "Ambalang"
VIAddVersionKey "FileDescription" "Compiler basa Jawa kanthi backend C lan WGSL"
VIAddVersionKey "FileVersion" "${VERSION}"
VIAddVersionKey "ProductVersion" "${VERSION}"
VIAddVersionKey "LegalCopyright" "MIT"

Function .onInit
    ; Windows 32-bit ora duwe $PROGRAMFILES64.
    ${IfNot} ${RunningX64}
        StrCpy $INSTDIR "$PROGRAMFILES\Ambalang"
    ${EndIf}
FunctionEnd

Section "Ambalang CLI" SecMain
    ${If} ${RunningX64}
        SetRegView 64
    ${EndIf}
    SetOutPath "$INSTDIR"
    File "${BINARY}"
    WriteUninstaller "$INSTDIR\uninstall.exe"

    WriteRegStr HKLM "Software\Ambalang" "InstallDir" "$INSTDIR"
    WriteRegStr HKLM "Software\Microsoft\Windows\CurrentVersion\Uninstall\Ambalang" \
        "DisplayName" "Ambalang"
    WriteRegStr HKLM "Software\Microsoft\Windows\CurrentVersion\Uninstall\Ambalang" \
        "DisplayVersion" "${VERSION}"
    WriteRegStr HKLM "Software\Microsoft\Windows\CurrentVersion\Uninstall\Ambalang" \
        "Publisher" "Ambalang Developers"
    WriteRegStr HKLM "Software\Microsoft\Windows\CurrentVersion\Uninstall\Ambalang" \
        "UninstallString" '"$INSTDIR\uninstall.exe"'
    WriteRegDWORD HKLM "Software\Microsoft\Windows\CurrentVersion\Uninstall\Ambalang" \
        "NoModify" 1
    WriteRegDWORD HKLM "Software\Microsoft\Windows\CurrentVersion\Uninstall\Ambalang" \
        "NoRepair" 1

    ; Tambahake $INSTDIR menyang PATH sistem yen durung ana.
    ReadRegStr $0 HKLM \
        "SYSTEM\CurrentControlSet\Control\Session Manager\Environment" "Path"
    ${StrStr} $1 "$0" "$INSTDIR"
    StrCmp $1 "" 0 +2
        WriteRegExpandStr HKLM \
            "SYSTEM\CurrentControlSet\Control\Session Manager\Environment" \
            "Path" "$0;$INSTDIR"
SectionEnd

Section "Uninstall"
    ${If} ${RunningX64}
        SetRegView 64
    ${EndIf}
    Delete "$INSTDIR\ambalang.exe"
    Delete "$INSTDIR\uninstall.exe"
    RMDir "$INSTDIR"

    DeleteRegKey HKLM "Software\Microsoft\Windows\CurrentVersion\Uninstall\Ambalang"
    DeleteRegKey HKLM "Software\Ambalang"

    ; Busak $INSTDIR saka PATH.
    ReadRegStr $0 HKLM \
        "SYSTEM\CurrentControlSet\Control\Session Manager\Environment" "Path"
    ${UnStrRep} $0 "$0" ";$INSTDIR" ""
    ${UnStrRep} $0 "$0" "$INSTDIR;" ""
    ${UnStrRep} $0 "$0" "$INSTDIR" ""
    WriteRegExpandStr HKLM \
        "SYSTEM\CurrentControlSet\Control\Session Manager\Environment" \
        "Path" "$0"
SectionEnd
