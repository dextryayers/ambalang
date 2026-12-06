# Paket lan Installer

Kabeh installer kanggo ambalang 0.1.26. Saben format dibangun saka binary
`target/<triple>/release/ambalang` sing padha.

| OS | Format | Piranti | Skrip |
| --- | --- | --- | --- |
| Linux | `.deb` | `dpkg-deb` | `linux/build-deb.sh [amd64\|arm64\|i386\|armhf] [binary]` |
| Linux | `.rpm` | `rpmbuild` | `linux/build-rpm.sh [binary] [arsitektur-rpm]` |
| Linux | `.tar.gz` | `tar` | `linux/build-tarball.sh [oss] [arsitektur] [binary]` |
| Linux (Arch) | `pacman` | `makepkg` | `linux/PKGBUILD` |
| Linux (Alpine) | `apk` | `abuild` | `linux/APKBUILD` |
| Linux (semua) | `.AppImage` | `appimagetool` | `linux/build-appimage.sh [arsitektur] [binary]` |
| Windows | `.exe` | Inno Setup | `windows/build.ps1 -Arch <arsitektur>` |
| Windows | `.msi` | WiX Toolset v3 | `windows/build.ps1 -Arch <arsitektur>` |
| macOS | `.dmg` | `hdiutil` | `macos/build-dmg.sh [arsitektur] [binary]` |
| macOS | `.pkg` | `pkgbuild` | `macos/build-pkg.sh [arsitektur] [binary]` |
| macOS | Homebrew | `brew` | `macos/ambalang.rb` |

Asil kabeh skrip dilebokake ing `dist/`.

## Artefak Nyata (0.1.26)

Kabangun lan diverifikasi ing mesin Linux iki:

```text
dist/ambalang_0.1.26-1_amd64.deb
dist/ambalang_0.1.26-1_arm64.deb
dist/ambalang_0.1.26-1_i386.deb
dist/ambalang-0.1.26-1.x86_64.rpm
dist/ambalang-0.1.26-1.aarch64.rpm
dist/ambalang-0.1.26-1.i686.rpm
dist/ambalang-0.1.26-linux-x86_64.tar.gz
dist/ambalang-0.1.26-linux-aarch64.tar.gz
dist/ambalang-0.1.26-linux-i686.tar.gz
dist/ambalang-0.1.26-windows-x86_64-setup.exe   (NSIS)
dist/ambalang-0.1.26-windows-i686-setup.exe     (NSIS)
dist/ambalang-0.1.26-windows-x86_64.msi         (wixl)
dist/ambalang-0.1.26-windows-i686.msi           (wixl)
```

`.dmg` lan `.pkg` ora bisa dibangun saka Linux: `hdiutil` lan `pkgbuild` mung
ana ing macOS, lan binary macOS mbutuhake Apple SDK. Skrip `macos/build-*.sh`
lan workflow rilis wis siyap kanggo mbangun ing CI macOS.

## Dhukungan Platform

| OS | Arsitektur | Cara |
| --- | --- | --- |
| Linux | x86_64, aarch64, i686, armv7 | `.deb`, `.rpm`, `.tar.gz` |
| Windows | x86_64, i686, aarch64 | `.exe`, `.msi` |
| macOS | arm64, x86_64 | `.dmg`, `.pkg` |

macOS ora duwe build 32-bit amarga Apple wis mbusak dhukungan kasebut.
Windows arm64 mlaku native; binary x86_64 isih bisa mlaku liwat emulasi ing
mesin arm64.

## Catatan

- `.deb`, `.rpm`, lan `.tar.gz` bisa dibangun saka Linux apa wae.
- `.exe`/`.msi` mbutuhake Windows (Inno Setup / WiX), `.dmg`/`.pkg` mbutuhake
  macOS (`hdiutil` / `pkgbuild`). Workflow `.github/workflows/release.yml`
  mbangun kabeh kanthi otomatis saben tag `v*`.
- Installer ora ditandatangani. Distribusi umum ing Windows/macOS butuh
  code signing lan notarization kanthi sertifikat sing diduweni penerbit.
- Ing Windows, `ambalang run`/`build` mbutuhake compiler C: MinGW-w64
  (`gcc` kanthi winpthreads) utawa `clang`. Setel `CC` yen perlu.
- Jembatan Python (`rodok`, `py_*`) mbutuhake shared library CPython.
