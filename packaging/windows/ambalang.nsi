; NSIS: installer ambalang (.exe) kanggo Windows.
; Didefinisikake saka build-nsis.sh:
;   makensis -DVERSION=<versi> -DARCH=x86_64 -DBINARY=... -DOUTFILE=... ambalang.nsi

!include "MUI2.nsh"
!include "x64.nsh"
!include "StrFunc.nsh"

${StrLoc}
${UnStrLoc}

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
    ; Windows 32-bit ora duwe $PROGRAMFILES64. Ing 64-bit, setel view
    ; registry sadurunge maca lokasi instalasi supaya padha karo section
    ; instalasi sing nulis ing view 64-bit.
    ${If} ${RunningX64}
        SetRegView 64
        ReadRegStr $0 HKLM "Software\Ambalang" "InstallDir"
        StrCmp $0 "" done_init
        StrCpy $INSTDIR $0
        Goto done_init
    ${Else}
        StrCpy $INSTDIR "$PROGRAMFILES\Ambalang"
    ${EndIf}
    done_init:
FunctionEnd

; Hapus satu segmen PATH sing cocok, kanthi case-insensitive. Segmen liyane,
; termasuk `C:\AmbalangTools`, segmen kosong, lan `;`, ora kena disentuh.
; Butuh $0 list + $1 target; ngasilake $0 list sing disaring.
; Register $2-$7 disimpen lan dibalike.
Function RemovePathEntry
    Push $2
    Push $3
    Push $4
    Push $5
    Push $6
    Push $7
    StrCpy $2 ""                 ; posisi `;` ketemu
    StrCpy $3 0                  ; posisi sawise `;`
    StrCpy $4 ""                 ; segmen saiki
    StrCpy $5 ""                 ; output
    StrCpy $6 $0                 ; sisa string
    StrCpy $7 0                  ; output wis ngemot segmen
    StrCpy $0 ""

    scan_entry:
        ${StrLoc} $2 $6 ";" <
        StrCmp $2 "" last_entry
        StrCpy $4 $6 $2
        IntOp $3 $2 + 1
        StrCpy $6 $6 "" $3
        StrCmp $4 $1 skip_entry
        StrCmp $7 0 0 append_entry
        StrCpy $5 $4
        StrCpy $7 1
        Goto skip_entry
        append_entry:
            StrCpy $5 "$5;$4"
        Goto skip_entry
        skip_entry:
            Goto scan_entry

    last_entry:
        StrCpy $4 $6
        StrCmp $4 $1 no_last_entry
        StrCmp $7 0 0 append_last
        StrCpy $5 $4
        StrCpy $7 1
        Goto no_last_entry
        append_last:
            StrCpy $5 "$5;$4"
    no_last_entry:
        StrCpy $0 $5
        Pop $7
        Pop $6
        Pop $5
        Pop $4
        Pop $3
        Pop $2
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
    ; PATH kosong ora kena duwe `;` sing nambah direktori kosong ing awal.
    ReadRegStr $0 HKLM \
        "SYSTEM\CurrentControlSet\Control\Session Manager\Environment" "Path"
    StrCpy $1 "$INSTDIR"
    Call RemovePathEntry
    ; Normalisasi: $INSTDIR dibusak saka kabeh posisi, banjur ditambahake
    ; sepisan ing pungkasan. PATH kosong ora entuk `;` ing wiwitan.
    StrCmp $0 "" 0 append_install_path_with_semicolon
    StrCpy $0 "$INSTDIR"
    Goto write_install_path
    append_install_path_with_semicolon:
        StrCpy $0 "$0;$INSTDIR"
    write_install_path:
        WriteRegExpandStr HKLM \
            "SYSTEM\CurrentControlSet\Control\Session Manager\Environment" \
            "Path" "$0"
SectionEnd

; Bentuk fungsi uninstaller sing padha kanggo PATH. Kedhaftar jeneng dhewe;
; fungsi instalasi ora kena dipakai ing uninstaller.
Function Un.RemovePathEntry
    Push $2
    Push $3
    Push $4
    Push $5
    Push $6
    Push $7
    StrCpy $2 ""                 ; posisi `;` ketemu
    StrCpy $3 0                  ; posisi sawise `;`
    StrCpy $4 ""                 ; segmen saiki
    StrCpy $5 ""                 ; output
    StrCpy $6 $0                 ; sisa string
    StrCpy $7 0                  ; output wis ngemot segmen
    StrCpy $0 ""

    un_scan_entry:
        ${UnStrLoc} $2 $6 ";" <
        StrCmp $2 "" un_last_entry
        StrCpy $4 $6 $2
        IntOp $3 $2 + 1
        StrCpy $6 $6 "" $3
        StrCmp $4 $1 un_skip_entry
        StrCmp $7 0 0 un_append_entry
        StrCpy $5 $4
        StrCpy $7 1
        Goto un_skip_entry
        un_append_entry:
            StrCpy $5 "$5;$4"
        Goto un_skip_entry
        un_skip_entry:
            Goto un_scan_entry

    un_last_entry:
        StrCpy $4 $6
        StrCmp $4 $1 un_no_last_entry
        StrCmp $7 0 0 un_append_last
        StrCpy $5 $4
        StrCpy $7 1
        Goto un_no_last_entry
        un_append_last:
            StrCpy $5 "$5;$4"
    un_no_last_entry:
        StrCpy $0 $5
        Pop $7
        Pop $6
        Pop $5
        Pop $4
        Pop $3
        Pop $2
FunctionEnd

Section "Uninstall"
    ${If} ${RunningX64}
        SetRegView 64
    ${EndIf}
    Delete "$INSTDIR\ambalang.exe"
    Delete "$INSTDIR\uninstall.exe"
    RMDir "$INSTDIR"

    DeleteRegKey HKLM "Software\Microsoft\Windows\CurrentVersion\Uninstall\Ambalang"
    DeleteRegKey HKLM "Software\Ambalang"

    ; Busak mung $INSTDIR saka PATH, ora nyebrangi segmen PATH liyane.
    ReadRegStr $0 HKLM \
        "SYSTEM\CurrentControlSet\Control\Session Manager\Environment" "Path"
    StrCpy $1 "$INSTDIR"
    Call Un.RemovePathEntry
    WriteRegExpandStr HKLM \
        "SYSTEM\CurrentControlSet\Control\Session Manager\Environment" \
        "Path" "$0"
SectionEnd
