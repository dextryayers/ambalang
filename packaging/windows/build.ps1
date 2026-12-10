# Gawe installer Windows kanggo ambalang: .exe (Inno Setup) lan .msi (WiX).
#
# Panggunaan (saka root repositori, ing PowerShell):
#   powershell -ExecutionPolicy Bypass -File packaging/windows/build.ps1
#   powershell -ExecutionPolicy Bypass -File packaging/windows/build.ps1 -Arch x86_64
#
# Prasyarat:
#   - Rust toolchain (cargo)
#   - Inno Setup (iscc.exe) kanggo .exe   -> choco install innosetup
#   - WiX Toolset v3 (candle.exe, light.exe) kanggo .msi -> choco install wixtoolset

param(
    [string]$Arch = "x86_64",
    [string]$Configuration = "release"
)

$ErrorActionPreference = "Stop"
$Root = Resolve-Path (Join-Path $PSScriptRoot "..\..")
$VersionLine = Select-String -Path (Join-Path $Root "Cargo.toml") -Pattern '^version\s*=\s*"([^"]+)"' | Select-Object -First 1
if (-not $VersionLine) { throw "Versi ora ditemokake ing Cargo.toml" }
$Version = $VersionLine.Matches[0].Groups[1].Value
$Dist = Join-Path $Root "dist"
New-Item -ItemType Directory -Force -Path $Dist | Out-Null

# Petakan arsitektur CLI menyang target triple Rust.
$Targets = @{
    "x86_64" = "x86_64-pc-windows-msvc"
    "i686"   = "i686-pc-windows-msvc"
    "aarch64" = "aarch64-pc-windows-msvc"
}
if (-not $Targets.ContainsKey($Arch)) {
    throw "Arsitektur ora dingerteni: $Arch (nggunakake x86_64, i686, utawa aarch64)"
}
$Triple = $Targets[$Arch]

Push-Location $Root
try {
    rustup target add $Triple | Out-Null
    cargo build --$Configuration --target $Triple
    $Binary = Join-Path $Root "target\$Triple\$Configuration\ambalang.exe"
    if (-not (Test-Path $Binary)) { throw "Binary ora ditemokake: $Binary" }

    $IsccPath = $null
    $Iscc = Get-Command iscc.exe -ErrorAction SilentlyContinue
    if ($Iscc) { $IsccPath = $Iscc.Source }
    if (-not $IsccPath) {
        $Candidate = "C:\Program Files (x86)\Inno Setup 6\ISCC.exe"
        if (Test-Path $Candidate) { $IsccPath = $Candidate }
    }
    if (-not $IsccPath) {
        throw "Inno Setup (ISCC.exe) dibutuhake kanggo nggawe installer .exe; pasang kanthi 'choco install innosetup' utawa setel PATH"
    }
    $ExeName = "ambalang-$Version-windows-$Arch-setup.exe"
    & $IsccPath `
        "/DAppVersion=$Version" `
        "/DBinaryPath=$Binary" `
        "/DOutputDir=$Dist" `
        "/DArchSuffix=$Arch" `
        (Join-Path $PSScriptRoot "ambalang.iss")
    $ExePath = Join-Path $Dist $ExeName
    if (-not (Test-Path $ExePath)) { throw "Installer .exe ora dihasilake: $ExePath" }

    $Candle = Get-Command candle.exe -ErrorAction SilentlyContinue
    $Light = Get-Command light.exe -ErrorAction SilentlyContinue
    if (-not ($Candle -and $Light)) {
        throw "WiX Toolset v3 (candle.exe/light.exe) dibutuhake kanggo nggawe installer .msi; pasang kanthi 'choco install wixtoolset' utawa setel PATH"
    }
    $Platform = switch ($Arch) {
        "i686" { "x86" }
        "aarch64" { "arm64" }
        default { "x64" }
    }
    $Win64 = if ($Platform -eq "x86") { "no" } else { "yes" }
    $ProgramFilesFolder = if ($Platform -eq "x86") { "ProgramFilesFolder" } else { "ProgramFiles64Folder" }
    $ComponentGuid = switch ($Arch) {
        "i686" { "D5F0B3E4-67A9-4C2D-8E8F-3B4C5D6E7F82" }
        "aarch64" { "E601C4F5-78BA-4D3E-9F90-4C5D6E7F8093" }
        default { "C4E9A2D3-56F8-4B1C-9D7E-2A3B4C5D6E71" }
    }
    $Obj = Join-Path $Dist "ambalang.wixobj"
    $MsiPath = Join-Path $Dist "ambalang-$Version-windows-$Arch.msi"
    & $Candle.Source -nologo -arch $Platform "-dAppVersion=$Version" "-dBinaryPath=$Binary" "-dPlatform=$Platform" "-dWin64=$Win64" "-dProgramFilesFolder=$ProgramFilesFolder" "-dComponentGuid=$ComponentGuid" -out $Obj (Join-Path $PSScriptRoot "ambalang.wxs")
    & $Light.Source -nologo -o $MsiPath $Obj
    if (-not (Test-Path $MsiPath)) { throw "Installer .msi ora dihasilake: $MsiPath" }

    Copy-Item $Binary (Join-Path $Dist "ambalang-$Version-windows-$Arch.exe") -Force
    Write-Host "Rampung: installer .exe lan .msi ana ing $Dist"
} finally {
    Pop-Location
}
