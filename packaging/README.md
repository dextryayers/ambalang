# Paket lan Installer

Kabeh installer ambalang. Versi ora ditulis maneh ing saben skrip: kabeh
skrip shell njupuk versi saka `Cargo.toml` liwat `packaging/version.sh`:

```sh
packaging/version.sh   # conto: 0.1.27
```

Saben format dibangun saka binary `target/<triple>/release/ambalang` sing padha.

| OS | Format | Piranti | Skrip |
| --- | --- | --- | --- |
| Linux | `.deb` | `dpkg-deb` | `linux/build-deb.sh [amd64\|arm64\|i386\|armhf] [binary]` |
| Linux | `.rpm` | `rpmbuild` | `linux/build-rpm.sh [binary] [arsitektur-rpm]` |
| Linux | `.tar.gz` | `tar` | `linux/build-tarball.sh [oss] [arsitektur] [binary]` |
| Linux (Arch) | `pacman` | `makepkg` | `linux/PKGBUILD` |
| Linux (Alpine) | `apk` | `abuild` | `linux/APKBUILD` |
| Linux (semua) | `.AppImage` | `appimagetool` | `linux/build-appimage.sh [arsitektur] [binary]` |
| Windows | `.exe` | NSIS (`makensis`) | `windows/build-nsis.sh [arsitektur] [binary]` |
| Windows | `.exe` | Inno Setup (`iscc`) | `windows/build.ps1 -Arch <arsitektur>` |
| Windows | `.msi` | wixl (msitools) | `windows/build-wixl.sh [arsitektur] [binary]` |
| Windows | `.msi` | WiX (`candle`/`light`) | `windows/build.ps1 -Arch <arsitektur>` |
| macOS | `.dmg` | `hdiutil` utawa `genisoimage`/HFS+ | `macos/build-dmg.sh [arsitektur] [binary]` |
| macOS | `.pkg` | `pkgbuild` | `macos/build-pkg.sh [arsitektur] [binary]` |
| macOS | Homebrew | `brew` | `macos/ambalang.rb` |

Asil kabeh skrip dilebokake ing `dist/`. Kanggo mbangun kabeh paket saka
binary sing wis ana (format sing ora didhukung bakal dilewati kanthi pesen):

```sh
packaging/build-all.sh
```

## Artefak 0.1.27

Dibangun lan diverifikasi ing mesin Linux iki:

```text
dist/ambalang-0.1.27-linux-x86_64.tar.gz
dist/ambalang-0.1.27-linux-i686.tar.gz
dist/ambalang-0.1.27-linux-aarch64.tar.gz
dist/ambalang-0.1.27-linux-x86_64.AppImage
dist/ambalang_0.1.27-1_amd64.deb
dist/ambalang_0.1.27-1_i386.deb
dist/ambalang_0.1.27-1_arm64.deb
dist/ambalang-0.1.27-1.x86_64.rpm
dist/ambalang-0.1.27-1.i686.rpm
dist/ambalang-0.1.27-1.aarch64.rpm
dist/ambalang-0.1.27-windows-x86_64-setup.exe   (NSIS)
dist/ambalang-0.1.27-windows-i686-setup.exe     (NSIS)
dist/ambalang-0.1.27-windows-x86_64.msi         (wixl)
dist/ambalang-0.1.27-windows-i686.msi           (wixl)
dist/ambalang-0.1.27-macos-arm64.dmg
dist/ambalang-0.1.27-macos-x86_64.dmg
```

`.pkg` macOS tetep kudu dibangun ing macOS amarga `pkgbuild` lan Apple SDK
mung ana ing kana. `.dmg` bisa dibangun saka Linux; ndeleng bagean ing ngisor.

## Dhukungan Platform

| OS | Arsitektur | Cara |
| --- | --- | --- |
| Linux | x86_64, aarch64, i686, armv7 | `.deb`, `.rpm`, `.tar.gz`, AppImage |
| Windows | x86_64, i686, aarch64 | `.exe`, `.msi` |
| macOS | arm64, x86_64 | `.dmg`, `.pkg` |

macOS ora duwe build 32-bit amarga Apple wis mbusak dhukungan kasebut.
Windows arm64 mlaku native; binary x86_64 isih bisa mlaku liwat emulasi ing
mesin arm64.

## Cross-build saka Linux

Tambahi target Rust sing dibutuhake:

```sh
rustup target add \
    x86_64-unknown-linux-gnu i686-unknown-linux-gnu aarch64-unknown-linux-gnu \
    x86_64-pc-windows-gnu i686-pc-windows-gnu \
    x86_64-apple-darwin aarch64-apple-darwin
```

- **Linux aarch64/i686:** butuh `gcc-aarch64-linux-gnu` utawa `gcc-multilib`.
  Setel linker: `CARGO_TARGET_AARCH64_UNKNOWN_LINUX_GNU_LINKER=aarch64-linux-gnu-gcc`.
- **Windows:** butuh MinGW-w64 (`x86_64-w64-mingw32-gcc`, `i686-w64-mingw32-gcc`),
  `nsis` kanggo `.exe`, lan `msitools` kanggo `.msi`.
- **macOS:** butuh linker silang. Salah sawijining cara yaiku Zig:
  `zig cc -target aarch64-macos`. Conto wrapper:

  ```sh
  #!/bin/sh
  exec zig cc -target aarch64-macos "$@"
  ```

  banjur `CARGO_TARGET_AARCH64_APPLE_DARWIN_LINKER=/path/wrapper cargo build
  --release --target aarch64-apple-darwin`. Zig uga nyedhiyakake libSystem
  supaya ora perlu Apple SDK. Test portabilitas nganggo `AMBALANG_ZIG=/path/zig`.

Binary sing diasilake saka cross-build isih kudu diuji ing OS asline; ing kene
mung kompilasi lan format file sing diverifikasi.

## macOS `.dmg` saka Linux

`macos/build-dmg.sh` milih cara paling apik sing kasedhiya:

1. **macOS:** `hdiutil create -format UDZO` (paling standar).
2. **Linux minangka root:** `mkfs.hfsplus` + `mount -o loop`, banjur trailer
   UDIF ditambahake dening `macos/udif.py`.
3. **Linux tanpa root:** ISO9660/HFS hybrid saka `genisoimage`/`mkisofs`, banjur
   trailer UDIF sing padha.

`udif.py` nulis data fork, XML plist kanthi blok `blkx`, lan trailer `koly`
lengkap karo checksum CRC32. Asile bisa diverifikasi tanpa macOS:

```sh
packaging/macos/udif.py --verify dist/ambalang-0.1.27-macos-arm64.dmg
dmg2img dist/ambalang-0.1.27-macos-arm64.dmg /tmp/ambalang.img
sudo mount -o loop /tmp/ambalang.img /mnt
```

## Windows: lokasi instalasi lan temp

- Installer NSIS lan Inno Setup duwe kaca direktori: pilih drive liyane saka
  `C:` yen perlu. MSI nampa lokasi liwat properti umum:

  ```bat
  msiexec /i ambalang-0.1.27-windows-x86_64.msi INSTALLFOLDER="D:\Ambalang"
  ```

- Kabeh installer nyimpen entri `PATH` kanggo kabeh pangguna (HKLM / system),
  dudu mung pangguna sing lagi mlebu.
- Compiler nggunakake direktori temp sistem, sing ing Windows asring `C:`.
  Setel `AMBALANG_TMPDIR=D:\tmp\ambalang` yen `C:` kebak utawa ora bisa
  ditulisi. `ambalang doctor` nuduhake lokasi temp lan status bisa ditulisi.
- `ambalang run`/`build` butuh compiler C ing Windows: MinGW-w64 (`gcc`) utawa
  `clang`. Yen gagal, `ambalang doctor` nuduhake compiler sing digoleki; pasang
  MinGW-w64 utawa setel `CC`.

## Catatan

- Installer ora ditandatangani. Distribusi umum ing Windows/macOS butuh code
  signing lan notarization kanthi sertifikat sing diduweni penerbit.
- Ing Windows, `ambalang run`/`build` mbutuhake compiler C: MinGW-w64
  (`gcc` kanthi winpthreads) utawa `clang`. Setel `CC` yen perlu.
- Ing macOS, `run`/`build` mbutuhake Xcode Command Line Tools (`clang`).
- Jembatan Python (`rodok`, `py_*`) mbutuhake shared library CPython sing
  ditemokake otomatis (`.so` ing Linux, `.dylib` ing macOS, `.dll` ing Windows)
  utawa `AMBALANG_PYTHON_LIB` sing disetel eksplisit.
- `build-appimage.sh` mbutuhake `appimagetool` ing `PATH`.
- `PKGBUILD` lan `APKBUILD` isih nganggo `SKIP` checksum; ganti kanthi asil
  `updpkgsums`/`abuild checksum` nalika tarball sumber dirilis. Formula
  Homebrew isih `sha256 :no_check` kanggo sumber pra-rilis; isi checksum
  sumber `v0.1.27.tar.gz` sing bener sadurunge distribusi resmi. Installer
  Windows lan macOS **ora** ditandatangani/notarized kanthi sertifikat pribadi;
  validasi checksum installer ditambahake dening penerbit sing nduweni sertifikat.
