# Panduan Lengkap Sintaks Ambalang

| Item | Nilai |
| --- | --- |
| Versi bahasa | 0.1.27 |
| Versi dokumen | 1.0 |
| Status | Dokumen lengkap kanggo 0.1.27 |
| Cakupan | **121 cabang sintaks**, 74 built-in, 10 tipe bawaan, pola, modul, memori, async, Python bridge, WGSL, tooling, lan perbandingan basa |
| Sumber kebenaran | `src/lexer.rs`, `src/parser.rs`, `src/ast.rs`, `src/types.rs`, `src/borrow.rs`, `src/lang.rs`, `sintaks/**/*.toml` |
| Penonton | Pemula sing arep sinau, kontributor compiler, lan pangguna sing butuh referensi cepet |
| Lisensi | MIT (padha karo repositori) |

Dokumen iki disusun saka sumber sing dipakai compiler. Katalog sintaks nduweni **121 entri** sing unik.

> **Penting babagan status.** `implemented` tegese compiler ndhukung. `proposed`, `duplikat`, lan `rejected` minangka metadata usulan desain; conto ing baris kasebut **ora njamin** bisa dikompilasi. Saben jeneng tetep unik, lan alias duplikat nuduhake `kanonik`.

## Daftar Isi

- [1. Cara maca panduan](#1-cara-maca-panduan)
  - [Cakupan lan non-cakupan](#cakupan-lan-non-cakupan)
- [2. Konvensi sumber](#2-konvensi-sumber)
  - [2.1 Literal](#21-literal)
  - [2.2 Escape ing teks](#22-escape-ing-teks)
  - [2.3 Prioritas operator](#23-prioritas-operator)
  - [2.4 Bentuk statement](#24-bentuk-statement)
  - [2.5 Jeneng tipe bawaan](#25-jeneng-tipe-bawaan)
  - [2.6 Kelompok keyword](#26-kelompok-keyword)
- [3. Level Awal](#3-level-awal)
  - [Tabel syntax level Awal](#tabel-syntax-level-awal)
- [4. Level Mid](#4-level-mid)
  - [Tabel syntax level Mid](#tabel-syntax-level-mid)
- [5. Level Mid High](#5-level-mid-high)
  - [Tabel syntax level Mid High](#tabel-syntax-level-mid-high)
- [6. Level High](#6-level-high)
  - [Tabel syntax level High](#tabel-syntax-level-high)
- [7. Level XHigh](#7-level-xhigh)
  - [Tabel syntax level XHigh](#tabel-syntax-level-xhigh)
- [8. Level Extreme](#8-level-extreme)
  - [Tabel syntax level Extreme](#tabel-syntax-level-extreme)
- [9. Indeks alfabetis kabeh syntax](#9-indeks-alfabetis-kabeh-syntax)
- [10. Ringkasan per cabang](#10-ringkasan-per-cabang)
  - [Katalog per cabang](#katalog-per-cabang)
  - [10.1 Cabang `data`](#101-cabang-data)
  - [10.2 Cabang `fungsi`](#102-cabang-fungsi)
  - [10.3 Cabang `kelas`](#103-cabang-kelas)
  - [10.4 Cabang `kesalahan`](#104-cabang-kesalahan)
  - [10.5 Cabang `kontrol`](#105-cabang-kontrol)
  - [10.6 Cabang `memori`](#106-cabang-memori)
  - [10.7 Cabang `modul`](#107-cabang-modul)
  - [10.8 Cabang `operator`](#108-cabang-operator)
  - [10.9 Cabang `variabel`](#109-cabang-variabel)
- [11. Referensi topik mendalam](#11-referensi-topik-mendalam)
  - [11.1 Variabel lan scope](#111-variabel-lan-scope)
  - [11.2 Fungsi, parameter, lan pemanggilan](#112-fungsi-parameter-lan-pemanggilan)
  - [11.3 Kelas, enum, lan tipe](#113-kelas-enum-lan-tipe)
  - [11.4 Kontrol lan pola](#114-kontrol-lan-pola)
  - [11.5 Error handling](#115-error-handling)
  - [11.6 Modul lan paket](#116-modul-lan-paket)
  - [11.7 Teks, larik, objek, lan potongan](#117-teks-larik-objek-lan-potongan)
  - [11.8 Async lan eksekusi](#118-async-lan-eksekusi)
  - [11.9 Memori, borrow, lan pointer](#119-memori-borrow-lan-pointer)
  - [11.10 Python bridge](#1110-python-bridge)
  - [11.11 WGSL](#1111-wgsl)
  - [11.12 Tooling](#1112-tooling)
  - [11.13 `kecirit`, `cangkeman`, lan `celeng`](#1113-kecirit-cangkeman-lan-celeng)
- [12. Built-in functions](#12-built-in-functions)
  - [Inti lan I/O](#inti-lan-io)
  - [Teks](#teks)
  - [Numerik](#numerik)
  - [Koleksi](#koleksi)
  - [Berkas, lingkungan, proses](#berkas-lingkungan-proses)
  - [Waktu lan acak](#waktu-lan-acak)
  - [Jembatan Python](#jembatan-python)
- [13. Ambalang versus basa liya](#13-ambalang-versus-basa-liya)
  - [13.1 Ringkasan model](#131-ringkasan-model)
  - [13.2 Python versus Ambalang](#132-python-versus-ambalang)
  - [13.3 C versus Ambalang](#133-c-versus-ambalang)
  - [13.4 C++ versus Ambalang](#134-c-versus-ambalang)
  - [13.5 Go versus Ambalang](#135-go-versus-ambalang)
  - [13.6 Ruby versus Ambalang](#136-ruby-versus-ambalang)
  - [13.7 Lua versus Ambalang](#137-lua-versus-ambalang)
  - [13.8 JavaScript versus Ambalang](#138-javascript-versus-ambalang)
  - [13.9 Tabel kecepatan sing jujur](#139-tabel-kecepatan-sing-jujur)
  - [13.10 Kekuatan lan kekurangan Ambalang](#1310-kekuatan-lan-kekurangan-ambalang)
- [14. Kesalahan umum lan kebiasaan sing becik](#14-kesalahan-umum-lan-kebiasaan-sing-becik)
- [15. Ringkasan cepet](#15-ringkasan-cepet)
- [16. Glosarium](#16-glosarium)
- [17. Penutup](#17-penutup)

## 1. Cara maca panduan

Level ora tegese fitur kasebut anyar; level nuduhake kapan fitur biasane perlu dikuasai.

| Level | Fokus | Prasyarat |
| --- | --- | --- |
| **Awal** | Literal, variabel, operator, blok, `nek`, `muter`, koleksi dasar. | Bisa mbukak editor lan nulis `.amb`. |
| **Mid** | Fungsi, `balek`, `coli`, `nganti`, cast, `ing`, pipe, destrukturisasi. | Awal. |
| **Mid High** | `cocok`, label, lambda, parameter default/variadic/named, `nganggo`, `gas`, `wis`, ternary. | Mid. |
| **High** | Kelas, enum, alias tipe, async/await, error handling, modul, paket. | Mid High. |
| **XHigh** | Borrow, pointer, blok `baku`, referensi, alokasi mentah, Python bridge. | High; pahami pemilik nilai. |
| **Extreme** | Usulan eksperimental, alias, dan ide sing ditolak. | Kabeh ndhuwur; ngerti bedane katalog lan implementasi. |

Status ing tabel:

| Status | Arti |
| --- | --- |
| `implemented` | Ana ing compiler lan bisa dipakai. |
| `proposed` | Usulan; durung ana implementasi. |
| `alias / duplikat` | Jeneng liya kanggo fitur sing wis ana; deleng `kanonik`. |
| `rejected` | Ditampik kanthi sengaja, biasane amarga safety utawa desain. |

### Cakupan lan non-cakupan

Sing dicakup: kabeh cabang katalog, aturan leksikal, wujud statement, prioritas operator, jeneng tipe, kelompok keyword, 74 built-in, level pembelajaran, indeks alfabetis, peta cabang, topik semantik, tooling, lan perbandingan basa.

Sing ora dicakup kanthi rinci: implementasi internal codegen C, ABI runtime, format biner installer, proses release Marketplace, lan angka benchmark pembanding. Kanggo bab kasebut deleng `README.md`, `CONTRIBUTING.md`, lan `packaging/README.md`.

## 2. Konvensi sumber

- Berkas sumber: `.amb`. Header deklarasi: `.sirah`.
- Encoding UTF-8; komentar, teks, lan jeneng modul bisa ngemot Unicode.
- Identifier: huruf ASCII, angka, lan `_`; kudu diwiwiti huruf utawa `_`.
- Keyword ora bisa dadi jeneng variabel/fungsi/kelas.
- Built-in function lan jeneng tipe **bisa** dibayangi dening deklarasi pangguna.
- Titik koma `;` opsional ing akeh posisi, nanging tetep disaranake kanggo mbedakake statement.
- Blok nganggo `{ ... }`; urutan statement ing blok diwaca saka ndhuwur menyang ngisor.
- Ekspresi `nek cond { a } nekora { b }` minangka ternary; statement `nek` ora mbutuhake `nekora`.
- Komentar: `//`, `#`, lan `/* ... */`.

```amb
// komentar baris
# komentar gaya shell
/* komentar
   blok */
muwani umur = 20; // titik koma opsional
```

### 2.1 Literal

| Literal | Tulisan | Conto |
| --- | --- | --- |
| Integer | digit, `_` pemisah | `42`, `1_000_000` |
| Heksadesimal | `0x` / `0X` | `0xFF`, `0x2A` |
| Biner | `0b` / `0B` | `0b1010` |
| Desimal | titik + digit, opsional eksponen | `3.14`, `1e9`, `2.5e-3` |
| Teks | `"..."` utawa `'...'` | `"Halo"`, `'Halo'` |
| Bener / salah | `iyo` / `ora` | `muwani aktif = iyo;` |
| Kosong | `kosong` | `muwani data = kosong;` |
| Larik | `[...]` | `[1, 2, 3]` |
| Objek | `{kunci: nilai}` | `{jeneng: "Ani", umur: 20}` |

### 2.2 Escape ing teks

| Escape | Arti |
| --- | --- |
| `\n` | newline |
| `\r` | carriage return |
| `\t` | tab |
| `\b` | backspace |
| `\f` | form feed |
| `\0` | NUL |
| `\\` | backslash |
| `\'` | kutip tunggal |
| `\"` | kutip ganda |
| `\$` | dolar literal, supaya `${...}` ora diinterpolasi |
| `\xNN` | byte hex loro |
| `\u{...}` | kode Unicode, maksimal 6 digit hex |

Interpolasi: `"Halo ${jeneng}"`. Isi `${...}` minangka ekspresi lengkap; kurung bersarang dietung. Interpolasi uga ana ing teks kutip tunggal.

### 2.3 Prioritas operator

Saka paling kenceng menyang paling longgar:

| Prioritas | Operator |
| ---: | --- |
| 1 | postfix: `()` call, `[]` index/slice, `.` member |
| 2 | prefix unary: `-`, `+`, `!`, `~`, `pinjam`, `alamat`, `referensi`, `opo`, `enteni`, `janji` |
| 3 | `**` (power, chain menyang unary) |
| 4 | `*`, `/`, `%` |
| 5 | `+`, `-` |
| 6 | `<<`, `>>` |
| 7 | `<`, `<=`, `>`, `>=`, `ing` |
| 8 | `==`, `!=` |
| 9 | `&` |
| 10 | `^` |
| 11 | `\|` |
| 12 | `&&` |
| 13 | `\|\|` |
| 14 | `..`, `..=` |
| 15 | `\|>` |
| 16 | `=`, `+=`, `-=`, `*=`, `/=`, `%=` (right-associative) |

Yen ragu, gunakake kurung.

### 2.4 Bentuk statement

Statement sing dikenal parser:

- deklarasi variabel, ekspresi, assignment, blok, `nek`, `muter`, `coli`, `nganti`, `mandek`, `skip`, `balek`, `coba`, `ambyar`, `mumet`, `cocok`, `gas`, `wis`, `baku`, label.
- deklarasi item: `paket`, `impor`, `gawe` fungsi, `golongan`, `pilihan`, `tipe`, `ekspor`.

### 2.5 Jeneng tipe bawaan

| Tipe | Arti |
| --- | --- |
| `angka` | Integer |
| `desimal` | Angka pecahan |
| `teks` | Teks / string |
| `logika` | Bener utawa salah |
| `larik` | Larik / array |
| `objek` | Objek / map |
| `kosong` | Null / unit |
| `janji` | Promise |
| `penunjuk` | Pointer mentah |
| `pinjaman` | Borrow / referensi |

Jeneng tipe iku kontekstual: bisa dipakai minangka jeneng variabel yen ora ana ing posisi tipe. Jeneng kelas, enum, lan alias uga dadi tipe.

### 2.6 Kelompok keyword

| Kelompok | Keyword |
| --- | --- |
| Deklarasi lan modul | `muwani`, `saklek`, `gawe`, `golongan`, `tipe`, `pilihan`, `impor`, `rodok`, `ekspor`, `paket`, `minangka`, `as`, `barengan` |
| Kelas | `warisan`, `umum`, `pribadi`, `terlindungi`, `anyar`, `iki`, `turunan` |
| Kontrol | `nek`, `lekora`, `nekora`, `muter`, `coli`, `ing`, `nganti`, `mandek`, `skip`, `balek`, `cocok`, `nalika`, `nganggo`, `gas`, `wis` |
| Kesalahan | `coba`, `tangkep`, `akhir`, `ambyar`, `mumet` |
| Ekspresi lan nilai | `iyo`, `ora`, `kosong`, `opo`, `enteni`, `janji` |
| Memori | `alamat`, `referensi`, `pinjam`, `baku` |

`barengan` mung katon minangka `barengan gawe`. Built-in function lan jeneng tipe ora reserved; deklarasi pangguna menang.

## 3. Level Awal

Tujuan: nulis program cilik, ngerti nilai, mutasi, kondisi, lan puteran.

- `muwani` kanggo variabel sing bisa diganti; `saklek` kanggo sing ora.
- `:=` minangka deklarasi mutable singkat.
- `=` assignment; `==` perbandingan.
- `omong(...)` nyetak menyang stdout.
- Blok nduweni scope dhewe.
- `nek` kanggo percabangan; `muter` kanggo while.

```amb
muwani umur = 20;
saklek jeneng = "Ambalang";
omong("Halo ${jeneng}, umur ${umur}");

umur += 1;
nek umur >= 21 {
    omong("diwasa");
} nekora {
    omong("enom");
}

muter umur < 23 {
    umur += 1;
}

muwani warna = ["abang", "ijo"];
omong(warna[0]);
omong({ jeneng: jeneng, umur: umur }.umur);
```

### Tabel syntax level Awal

| Syntax | Cabang | Jenis | Status | Peran | Penulisan / contoh |
| --- | --- | --- | --- | --- | --- |
| `${...}` | `data` | konstruk | implemented | interpolasi teks | `"Halo, ${jeneng}"` |
| `..` | `data` | operator | implemented | range eksklusif lan inklusif (..=) | `0..=5` |
| `[...]` | `data` | konstruk | implemented | literal larik | `muwani xs = [1, 2, 3]` |
| `o.k` | `data` | konstruk | implemented | akses anggota | `o.jeneng` |
| `xs[i]` | `data` | konstruk | implemented | akses indeks | `xs[0]` |
| `{k: v}` | `data` | konstruk | implemented | literal objek | `muwani o = {a: 1}` |
| `mandek` | `kontrol` | keyword | implemented | break | `mandek` |
| `muter` | `kontrol` | keyword | implemented | loop while | `muter i < 5 { i += 1 }` |
| `nek` | `kontrol` | keyword | implemented | percabangan if | `nek x > 0 { omong(x) }` |
| `skip` | `kontrol` | keyword | implemented | continue | `skip` |
| `%` | `operator` | operator | implemented | sisa bagi | `7 % 2` |
| `&& \|\| !` | `operator` | operator | implemented | operator logika | `aktif && siap` |
| `*` | `operator` | operator | implemented | kali | `3 * 4` |
| `**` | `operator` | operator | implemented | perpangkatan | `2 ** 8` |
| `+` | `operator` | operator | implemented | tambah angka / gabung teks / gabung larik | `1 + 2` |
| `-` | `operator` | operator | implemented | kurang | `5 - 2` |
| `/` | `operator` | operator | implemented | bagi (integer memotong) | `7 / 2` |
| `== != < <= > >=` | `operator` | operator | implemented | perbandingan | `x >= 10` |
| `+=` | `variabel` | operator | implemented | assignment gabungan (+= -= *= /= %=) | `x += 1` |
| `:` | `variabel` | konstruk | implemented | anotasi tipe | `muwani n: angka = 1` |
| `:=` | `variabel` | operator | implemented | deklarasi singkat | `y := 2` |
| `=` | `variabel` | operator | implemented | assignment | `x = 2` |
| `iyo` | `variabel` | keyword | implemented | literal bener | `muwani aktif = iyo` |
| `kosong` | `variabel` | keyword | implemented | nilai null/unit | `muwani data = kosong` |
| `muwani` | `variabel` | keyword | implemented | variabel mutable | `muwani x = 1` |
| `ora` | `variabel` | keyword | implemented | literal salah | `muwani batal = ora` |
| `saklek` | `variabel` | keyword | implemented | variabel immutable | `saklek pi = 3.14` |

## 4. Level Mid

Tujuan: fungsi, puteran koleksi, casting, potongan, pipe, lan destrukturisasi.

- `gawe` nggawe fungsi; `balek` mbalekake nilai.
- `coli x ing xs` ngiterasi koleksi; `coli k, v ing objek` ngiterasi kunci/nilai.
- `nganti` minangka do-until: awak mlaku dhisik, banjur kondisi dipriksa.
- `minangka` minangka cast sing dicenthang (runtime check); `as` minangka cast uwal/konversi.
- `ing` mriksa keanggotaan.
- `|>` nglebokake nilai minangka argumen pisanan.

```amb
gawe jumlah(xs: larik): angka {
    muwani total = 0;
    coli x ing xs {
        total += x;
    }
    balek total;
}

gawe label(n: angka): teks {
    balek nek n % 2 == 0 { "genap" } nekora { "ganjil" };
}

omong(jumlah([1, 2, 3, 4]));
omong(label(7));
```

### Tabel syntax level Mid

| Syntax | Cabang | Jenis | Status | Peran | Penulisan / contoh |
| --- | --- | --- | --- | --- | --- |
| `xs[a..b]` | `data` | konstruk | implemented | potongan larik/teks | `xs[1..3]` |
| `balek` | `kontrol` | keyword | implemented | return | `balek nilai` |
| `coli` | `kontrol` | keyword | implemented | for-each | `coli x ing xs { omong(x) }` |
| `lekora` | `kontrol` | keyword | implemented | else if | `lekora x == 0 { omong(0) }` |
| `nekora` | `kontrol` | keyword | implemented | else / default match | `nekora { omong(1) }` |
| `nganti` | `kontrol` | keyword | implemented | loop do-until | `nganti i >= 3 { i += 1 }` |
| `& \| ^ << >> ~` | `operator` | operator | implemented | operator bit | `n & 0xFF` |
| `as` | `operator` | keyword | implemented | cast eksplisit | `"42" as angka` |
| `celeng` | `operator` | builtin | implemented | paksa nilai ora kosong utawa fallback | `muwani jeneng = celeng(data.jeneng, "?");` |
| `ing` | `operator` | keyword | implemented | uji keanggotaan | `2 ing xs` |
| `opo` | `operator` | keyword | implemented | jenis nilai | `opo 42` |
| `\|>` | `operator` | operator | implemented | pipe menyang panggilan | `x \|> trim` |
| `muwani [a, b]` | `variabel` | konstruk | implemented | destrukturisasi larik | `muwani [a, b] = [1, 2]` |
| `muwani {k: v}` | `variabel` | konstruk | implemented | destrukturisasi objek | `muwani {jeneng: j} = user` |

## 5. Level Mid High

Tujuan: nulis API cilik, pola, lambda, lan argumen fleksibel.

- `cocok` minangka match; saben kasus diwiwiti `nalika`.
- `nalika` mung ana ing njero `cocok`; dudu loop.
- `nekora` ing `cocok` minangka default.
- `label:` menehi jeneng puteran; `mandek ing label` metu saka puteran kasebut.
- `...xs` variadic, `= nilai` default, `nama: nilai` argumen jeneng.
- `nganggo` mbukak scope lan manggil `mlebu()`/`metu()`.
- `gas` kanggo eksekusi fire-and-forget; `wis` kanggo metu program.
- Ternary ekspresi: `nek cond { a } nekora { b }`.

```amb
gawe salam(jeneng: teks = "dunia", ...sisa: teks): teks {
    balek "Halo " + jeneng;
}

omong(salam());
omong(salam("Ambalang"));

muwani kode = 2;
cocok kode {
    nalika 1 { omong("siji"); }
    nalika 2, 3 { omong("loro utawa telu"); }
    nekora { omong("liya"); }
}

luar: muter iyo {
    mandek ing luar;
}
```

### Tabel syntax level Mid High

| Syntax | Cabang | Jenis | Status | Peran | Penulisan / contoh |
| --- | --- | --- | --- | --- | --- |
| `...xs` | `fungsi` | konstruk | implemented | parameter variadic | `gawe f(...xs: angka)` |
| `= nilai` | `fungsi` | konstruk | implemented | parameter default | `gawe f(a: angka = 10)` |
| `gawe` | `fungsi` | keyword | implemented | deklarasi fungsi | `gawe f(a: angka): angka { balek a }` |
| `gawe (...) { ... }` | `fungsi` | konstruk | implemented | fungsi anonim | `muwani f = gawe (x) { balek x }` |
| `nama: nilai` | `fungsi` | konstruk | implemented | argumen bernama | `f(a: 1)` |
| `cocok` | `kontrol` | keyword | implemented | match | `cocok x { nalika 1 { omong(1) } }` |
| `gas` | `kontrol` | keyword | implemented | fire-and-forget | `gas kerja(21)` |
| `kecirit` | `kontrol` | keyword | implemented | jadwalake statement ing pungkasan scope | `kecirit tutup(berkas);` |
| `label:` | `kontrol` | konstruk | implemented | label loop | `luar: coli i ing 0..3 { mandek ing luar }` |
| `nalika` | `kontrol` | keyword | implemented | case match | `nalika 1 { omong(1) }` |
| `nek ... { } nekora { }` | `kontrol` | konstruk | implemented | ternary ekspresi | `nek x > 0 { 1 } nekora { 2 }` |
| `nganggo` | `kontrol` | keyword | implemented | with / scope guard (mlebu-metu) | `nganggo r = buka() { omong(r) }` |
| `wis` | `kontrol` | keyword | implemented | exit program | `wis 1` |

## 6. Level High

Tujuan: desain kelas, enum, error handling, modul, lan async.

- Kelas: `golongan`, field kanthi akses, metode, konstruktor `gawe anyar`, warisan `warisan`, `iki`, `turunan`.
- Enum: `pilihan`, varian diakses `Enum.Varian`.
- Alias: `tipe Id = angka;`.
- Error: `coba { } tangkep e { } akhir { }`, `ambyar(expr);`, `mumet(expr);`.
- Async: `barengan gawe`, `enteni`, `janji(expr)`.
- Modul: `paket`, `impor`/`gawe "path" minangka alias`, `ekspor`.

```amb
golongan Kewan {
    umum muwani jeneng: teks = "?";
    umum gawe anyar(j: teks) { iki.jeneng = j; }
    umum gawe suara(): teks { balek iki.jeneng; }
}

golongan Kucing warisan Kewan {
    umum gawe anyar(j: teks) { turunan(j); }
    umum gawe suara(): teks { balek turunan.suara() + " ngeong"; }
}

pilihan Warna { Abang, Ijo }
tipe Id = angka;

gawe aman(x: angka): angka {
    coba {
        nek x < 0 { ambyar("negatif"); }
        balek x;
    } tangkep e {
        omong("error: ${e}");
        balek 0;
    } akhir {
        omong("rampung");
    }
}

muwani k = anyar Kucing("Tom");
omong(k.suara());
omong(Warna.Ijo);
omong(aman(-1));
```

### Tabel syntax level High

| Syntax | Cabang | Jenis | Status | Peran | Penulisan / contoh |
| --- | --- | --- | --- | --- | --- |
| `barengan gawe` | `fungsi` | konstruk | implemented | fungsi async | `barengan gawe kerja() { balek 1 }` |
| `enteni` | `fungsi` | keyword | implemented | await promise | `enteni p` |
| `janji` | `fungsi` | keyword | implemented | bungkus promise | `janji(5)` |
| `anyar` | `kelas` | keyword | implemented | instansiasi | `anyar Kucing("Tom")` |
| `gawe anyar` | `kelas` | konstruk | implemented | konstruktor | `umum gawe anyar(n: teks) { iki.jeneng = n }` |
| `golongan` | `kelas` | keyword | implemented | deklarasi kelas | `golongan Kewan { }` |
| `iki` | `kelas` | keyword | implemented | objek saiki (this) | `iki.jeneng` |
| `pilihan` | `kelas` | keyword | implemented | deklarasi enum | `pilihan Warna { Abang, Ijo }` |
| `pribadi` | `kelas` | keyword | implemented | akses privat | `pribadi muwani kunci = 1` |
| `terlindungi` | `kelas` | keyword | implemented | akses terlindungi | `terlindungi gawe bantu() { }` |
| `tipe` | `kelas` | keyword | implemented | alias tipe | `tipe Id = angka;` |
| `turunan` | `kelas` | keyword | implemented | parent / super | `turunan(jeneng)` |
| `umum` | `kelas` | keyword | implemented | akses publik | `umum muwani jeneng = ""` |
| `warisan` | `kelas` | keyword | implemented | inheritance | `golongan Kucing warisan Kewan { }` |
| `akhir` | `kesalahan` | keyword | implemented | finally | `akhir { omong(1) }` |
| `ambyar` | `kesalahan` | keyword | implemented | lempar error | `ambyar("rusak")` |
| `coba` | `kesalahan` | keyword | implemented | blok try | `coba { }` |
| `mumet` | `kesalahan` | keyword | implemented | error fatal | `mumet("mandheg")` |
| `tangkep` | `kesalahan` | keyword | implemented | catch | `tangkep e { omong(e) }` |
| `cangkeman` | `kontrol` | konstruk | implemented | cabang paralel banjur gabung | `cangkeman { kerja(); }` |
| `ekspor` | `modul` | keyword | implemented | ekspor simbol | `ekspor gawe f() { }` |
| `gawe "path"` | `modul` | konstruk | implemented | impor modul | `gawe "std/json.amb" minangka j` |
| `impor` | `modul` | keyword | implemented | ejaan impor lama | `impor "std/json.amb" minangka j` |
| `minangka` | `modul` | keyword | implemented | alias impor | `gawe "x.amb" minangka x` |
| `paket` | `modul` | keyword | implemented | deklarasi paket | `paket math` |

## 7. Level XHigh

Tujuan: ngerti pemilik nilai, borrow, pointer, lan integrasi native.

Aturan borrow sing penting:

- `pinjam x` ngasilake borrow immutable; `pinjam muwani x` borrow mutable.
- `referensi p` mbukak borrow; `alamat x` njupuk alamat.
- Borrow ora bisa metu saka fungsi, disimpen ing larik/objek/field, utawa disalin menyang binding sing ora ana hubungane.
- Re-borrow sing ora aman ditolak borrow checker.
- Borrow sauntara rampung ing pungkasan statement; borrow sing disimpen ing local reference urip nganti scope rampung.
- `baku { ... }` minangka blok pointer mentah: `alokasi`, `bebas`, `tulis`.
- `rodok` impor modul Python; butuh shared library CPython.

```amb
muwani x = 10;
{
    muwani p = pinjam x;
    omong(referensi p);
}
{
    muwani q = pinjam muwani x;
    tulis(q, 20);
    omong(referensi q);
}
omong(x);

baku {
    muwani mentah = alokasi(8);
    omong(opo mentah);
    bebas(mentah);
}
```

### Tabel syntax level XHigh

| Syntax | Cabang | Jenis | Status | Peran | Penulisan / contoh |
| --- | --- | --- | --- | --- | --- |
| `alamat` | `memori` | keyword | implemented | alamat mentah | `alamat x` |
| `alokasi` | `memori` | builtin | implemented | alokasi mentah | `alokasi(16)` |
| `baku` | `memori` | keyword | implemented | blok pointer mentah | `baku { }` |
| `bebas` | `memori` | builtin | implemented | bebas memori | `bebas(p)` |
| `pinjam` | `memori` | keyword | implemented | pinjaman biasa | `pinjam x` |
| `pinjam muwani` | `memori` | konstruk | implemented | pinjaman mutable | `pinjam muwani x` |
| `referensi` | `memori` | keyword | implemented | dereferensi | `referensi p` |
| `tulis` | `memori` | builtin | implemented | tulis liwat pointer | `tulis(p, 20)` |
| `rodok` | `modul` | keyword | implemented | impor modul Python | `rodok json minangka j` |

## 8. Level Extreme

Level iki ngemot **kamus eksperimental**: usulan, alias, lan ide sing ditolak. Entri ing kene isih didokumentasikan supaya desain ora ilang, nanging ora kabeh ana implementasine.

Aturan:

- Aja nganggep jeneng `proposed` minangka keyword sing wis ana.
- Alias `duplikat` nuduhake `kanonik`; gunakake bentuk kanonik yen arep nulis kode sing bisa dikompilasi.
- `rejected` ora dikarepake diimplementasi tanpa keputusan desain anyar.
- Ekstensi VS Code sengaja ora menehi completion kanggo entri non-implemented.

```amb
// Conto kemampuan tingkat dhuwur sing valid (dudu syntax eksperimental):
golongan Sumber {
    umum muwani jeneng: teks = "";
    umum gawe anyar(j: teks) { iki.jeneng = j; }
    umum gawe mlebu() { omong("buka ${iki.jeneng}"); }
    umum gawe metu() { omong("tutup ${iki.jeneng}"); }
}

barengan gawe kerja(n: angka): angka {
    sabar(10);
    balek n * 2;
}

nganggo s = anyar Sumber("conto") {
    omong("nganggo ${s.jeneng}");
}

muwani xs = [1, 2, 3, 4, 5];
omong(gabung([x * x coli x ing xs nek x % 2 == 1], ","));

muwani pinggih = gawe (x: angka): angka { balek x * 2; };
omong(pinggih(21));

muwani p = kerja(21);
omong("asil: ${enteni p}");
```

### Tabel syntax level Extreme

| Syntax | Cabang | Jenis | Status | Peran | Penulisan / contoh |
| --- | --- | --- | --- | --- | --- |
| `mblegedes` | `data` | builtin | alias / duplikat | hapus elemen koleksi | `mblegedes(data, 0)` |
| `memek` | `data` | konstruk | alias / duplikat | literal larik | `memek["Rust", "C", "WGSL"]` |
| `ndower` | `data` | builtin | alias / duplikat | gabung koleksi | `ndower(data, ["Ambalang"])` |
| `plonga-plongo` | `data` | keyword | alias / duplikat | cek kosong | `plonga-plongo(x)` |
| `bengek` | `fungsi` | builtin | proposed | warning/log | `bengek("ati-ati")` |
| `cengengesan` | `fungsi` | keyword | alias / duplikat | debug log | `cengengesan("x")` |
| `gibah` | `fungsi` | keyword | alias / duplikat | activity log | `gibah("x")` |
| `kemproh` | `fungsi` | keyword | alias / duplikat | trim teks | `kemproh(s)` |
| `kicep` | `fungsi` | konstruk | rejected | jeda output | `kicep()` |
| `mager` | `fungsi` | konstruk | proposed | evaluasi lazy | `mager(100 * 200)` |
| `mbadut` | `fungsi` | builtin | proposed | dummy object | `mbadut(User)` |
| `ndang` | `fungsi` | keyword | alias / duplikat | eksekusi langsung | `ndang tugas()` |
| `ngawi` | `fungsi` | keyword | alias / duplikat | konversi teks | `ngawi(angka)` |
| `ngibul` | `fungsi` | builtin | proposed | mock data | `ngibul(User)` |
| `nguwawur` | `fungsi` | keyword | alias / duplikat | acak rentang | `nguwawur(1, 100)` |
| `semlohay` | `fungsi` | builtin | proposed | formatter output | `semlohay(data)` |
| `asu` | `kesalahan` | keyword | alias / duplikat | penanganan error | `asu { } tangkep (e) { omong(e) }` |
| `cok` | `kesalahan` | keyword | alias / duplikat | assertion | `cok(x > 0)` |
| `ndableg` | `kesalahan` | konstruk | rejected | suppress error | `ndableg { }` |
| `ngamuk` | `kesalahan` | keyword | alias / duplikat | fatal panic | `ngamuk("x")` |
| `colmek` | `kontrol` | keyword | alias / duplikat | foreach | `colmek (item in bahasa) { omong(item) }` |
| `kanggo` | `kontrol` | keyword | alias / duplikat | iterator loop | `kanggo x ing xs { }` |
| `pecicilan` | `kontrol` | keyword | alias / duplikat | eksekusi paralel | `pecicilan { }` |
| `jembot` | `memori` | konstruk | rejected | pemicu GC | `jembot()` |
| `ndasmu` | `memori` | builtin | alias / duplikat | introspeksi runtime | `ndasmu(x)` |
| `jomok` | `operator` | builtin | alias / duplikat | cek kesamaan | `jomok(a, b)` |
| `ndlosor` | `operator` | konstruk | proposed | default fallback | `x ndlosor y` |
| `ngaceng` | `operator` | builtin | alias / duplikat | perpangkatan | `ngaceng(2, 3)` |
| `sange` | `operator` | builtin | alias / duplikat | evaluasi langsung | `sange(100 * 200)` |
| `bedes` | `variabel` | konstruk | alias / duplikat | destrukturisasi | `bedes (a, b) = data` |
| `kerek` | `variabel` | keyword | alias / duplikat | increment | `kerek x` |
| `kontol` | `variabel` | konstruk | alias / duplikat | paksa ganti nilai variabel | `kontol umur = 21` |
| `mleyot` | `variabel` | builtin | proposed | nullify nilai | `mleyot(x)` |

## 9. Indeks alfabetis kabeh syntax

Tabel iki minangka daftar lengkap. Saben jeneng mung muncul sepisan.

| Syntax | Level | Cabang | Status | Peran |
| --- | --- | --- | --- | --- |
| `${...}` | Awal | `data` | implemented | interpolasi teks |
| `%` | Awal | `operator` | implemented | sisa bagi |
| `& \| ^ << >> ~` | Mid | `operator` | implemented | operator bit |
| `&& \|\| !` | Awal | `operator` | implemented | operator logika |
| `*` | Awal | `operator` | implemented | kali |
| `**` | Awal | `operator` | implemented | perpangkatan |
| `+` | Awal | `operator` | implemented | tambah angka / gabung teks / gabung larik |
| `+=` | Awal | `variabel` | implemented | assignment gabungan (+= -= *= /= %=) |
| `-` | Awal | `operator` | implemented | kurang |
| `..` | Awal | `data` | implemented | range eksklusif lan inklusif (..=) |
| `...xs` | Mid High | `fungsi` | implemented | parameter variadic |
| `/` | Awal | `operator` | implemented | bagi (integer memotong) |
| `:` | Awal | `variabel` | implemented | anotasi tipe |
| `:=` | Awal | `variabel` | implemented | deklarasi singkat |
| `=` | Awal | `variabel` | implemented | assignment |
| `= nilai` | Mid High | `fungsi` | implemented | parameter default |
| `== != < <= > >=` | Awal | `operator` | implemented | perbandingan |
| `[...]` | Awal | `data` | implemented | literal larik |
| `akhir` | High | `kesalahan` | implemented | finally |
| `alamat` | XHigh | `memori` | implemented | alamat mentah |
| `alokasi` | XHigh | `memori` | implemented | alokasi mentah |
| `ambyar` | High | `kesalahan` | implemented | lempar error |
| `anyar` | High | `kelas` | implemented | instansiasi |
| `as` | Mid | `operator` | implemented | cast eksplisit |
| `asu` | Extreme | `kesalahan` | alias / duplikat | penanganan error |
| `baku` | XHigh | `memori` | implemented | blok pointer mentah |
| `balek` | Mid | `kontrol` | implemented | return |
| `barengan gawe` | High | `fungsi` | implemented | fungsi async |
| `bebas` | XHigh | `memori` | implemented | bebas memori |
| `bedes` | Extreme | `variabel` | alias / duplikat | destrukturisasi |
| `bengek` | Extreme | `fungsi` | proposed | warning/log |
| `cangkeman` | High | `kontrol` | implemented | cabang paralel banjur gabung |
| `celeng` | Mid | `operator` | implemented | paksa nilai ora kosong utawa fallback |
| `cengengesan` | Extreme | `fungsi` | alias / duplikat | debug log |
| `coba` | High | `kesalahan` | implemented | blok try |
| `cocok` | Mid High | `kontrol` | implemented | match |
| `cok` | Extreme | `kesalahan` | alias / duplikat | assertion |
| `coli` | Mid | `kontrol` | implemented | for-each |
| `colmek` | Extreme | `kontrol` | alias / duplikat | foreach |
| `ekspor` | High | `modul` | implemented | ekspor simbol |
| `enteni` | High | `fungsi` | implemented | await promise |
| `gas` | Mid High | `kontrol` | implemented | fire-and-forget |
| `gawe` | Mid High | `fungsi` | implemented | deklarasi fungsi |
| `gawe "path"` | High | `modul` | implemented | impor modul |
| `gawe (...) { ... }` | Mid High | `fungsi` | implemented | fungsi anonim |
| `gawe anyar` | High | `kelas` | implemented | konstruktor |
| `gibah` | Extreme | `fungsi` | alias / duplikat | activity log |
| `golongan` | High | `kelas` | implemented | deklarasi kelas |
| `iki` | High | `kelas` | implemented | objek saiki (this) |
| `impor` | High | `modul` | implemented | ejaan impor lama |
| `ing` | Mid | `operator` | implemented | uji keanggotaan |
| `iyo` | Awal | `variabel` | implemented | literal bener |
| `janji` | High | `fungsi` | implemented | bungkus promise |
| `jembot` | Extreme | `memori` | rejected | pemicu GC |
| `jomok` | Extreme | `operator` | alias / duplikat | cek kesamaan |
| `kanggo` | Extreme | `kontrol` | alias / duplikat | iterator loop |
| `kecirit` | Mid High | `kontrol` | implemented | jadwalake statement ing pungkasan scope |
| `kemproh` | Extreme | `fungsi` | alias / duplikat | trim teks |
| `kerek` | Extreme | `variabel` | alias / duplikat | increment |
| `kicep` | Extreme | `fungsi` | rejected | jeda output |
| `kontol` | Extreme | `variabel` | alias / duplikat | paksa ganti nilai variabel |
| `kosong` | Awal | `variabel` | implemented | nilai null/unit |
| `label:` | Mid High | `kontrol` | implemented | label loop |
| `lekora` | Mid | `kontrol` | implemented | else if |
| `mager` | Extreme | `fungsi` | proposed | evaluasi lazy |
| `mandek` | Awal | `kontrol` | implemented | break |
| `mbadut` | Extreme | `fungsi` | proposed | dummy object |
| `mblegedes` | Extreme | `data` | alias / duplikat | hapus elemen koleksi |
| `memek` | Extreme | `data` | alias / duplikat | literal larik |
| `minangka` | High | `modul` | implemented | alias impor |
| `mleyot` | Extreme | `variabel` | proposed | nullify nilai |
| `mumet` | High | `kesalahan` | implemented | error fatal |
| `muter` | Awal | `kontrol` | implemented | loop while |
| `muwani` | Awal | `variabel` | implemented | variabel mutable |
| `muwani [a, b]` | Mid | `variabel` | implemented | destrukturisasi larik |
| `muwani {k: v}` | Mid | `variabel` | implemented | destrukturisasi objek |
| `nalika` | Mid High | `kontrol` | implemented | case match |
| `nama: nilai` | Mid High | `fungsi` | implemented | argumen bernama |
| `ndableg` | Extreme | `kesalahan` | rejected | suppress error |
| `ndang` | Extreme | `fungsi` | alias / duplikat | eksekusi langsung |
| `ndasmu` | Extreme | `memori` | alias / duplikat | introspeksi runtime |
| `ndlosor` | Extreme | `operator` | proposed | default fallback |
| `ndower` | Extreme | `data` | alias / duplikat | gabung koleksi |
| `nek` | Awal | `kontrol` | implemented | percabangan if |
| `nek ... { } nekora { }` | Mid High | `kontrol` | implemented | ternary ekspresi |
| `nekora` | Mid | `kontrol` | implemented | else / default match |
| `ngaceng` | Extreme | `operator` | alias / duplikat | perpangkatan |
| `ngamuk` | Extreme | `kesalahan` | alias / duplikat | fatal panic |
| `nganggo` | Mid High | `kontrol` | implemented | with / scope guard (mlebu-metu) |
| `nganti` | Mid | `kontrol` | implemented | loop do-until |
| `ngawi` | Extreme | `fungsi` | alias / duplikat | konversi teks |
| `ngibul` | Extreme | `fungsi` | proposed | mock data |
| `nguwawur` | Extreme | `fungsi` | alias / duplikat | acak rentang |
| `o.k` | Awal | `data` | implemented | akses anggota |
| `opo` | Mid | `operator` | implemented | jenis nilai |
| `ora` | Awal | `variabel` | implemented | literal salah |
| `paket` | High | `modul` | implemented | deklarasi paket |
| `pecicilan` | Extreme | `kontrol` | alias / duplikat | eksekusi paralel |
| `pilihan` | High | `kelas` | implemented | deklarasi enum |
| `pinjam` | XHigh | `memori` | implemented | pinjaman biasa |
| `pinjam muwani` | XHigh | `memori` | implemented | pinjaman mutable |
| `plonga-plongo` | Extreme | `data` | alias / duplikat | cek kosong |
| `pribadi` | High | `kelas` | implemented | akses privat |
| `referensi` | XHigh | `memori` | implemented | dereferensi |
| `rodok` | XHigh | `modul` | implemented | impor modul Python |
| `saklek` | Awal | `variabel` | implemented | variabel immutable |
| `sange` | Extreme | `operator` | alias / duplikat | evaluasi langsung |
| `semlohay` | Extreme | `fungsi` | proposed | formatter output |
| `skip` | Awal | `kontrol` | implemented | continue |
| `tangkep` | High | `kesalahan` | implemented | catch |
| `terlindungi` | High | `kelas` | implemented | akses terlindungi |
| `tipe` | High | `kelas` | implemented | alias tipe |
| `tulis` | XHigh | `memori` | implemented | tulis liwat pointer |
| `turunan` | High | `kelas` | implemented | parent / super |
| `umum` | High | `kelas` | implemented | akses publik |
| `warisan` | High | `kelas` | implemented | inheritance |
| `wis` | Mid High | `kontrol` | implemented | exit program |
| `xs[a..b]` | Mid | `data` | implemented | potongan larik/teks |
| `xs[i]` | Awal | `data` | implemented | akses indeks |
| `{k: v}` | Awal | `data` | implemented | literal objek |
| `\|>` | Mid | `operator` | implemented | pipe menyang panggilan |

## 10. Ringkasan per cabang

| Cabang | Total | implemented | proposed | duplikat | rejected |
| --- | ---: | ---: | ---: | ---: | ---: |
| `data` | 11 | 7 | 0 | 4 | 0 |
| `fungsi` | 20 | 8 | 5 | 6 | 1 |
| `kelas` | 11 | 11 | 0 | 0 | 0 |
| `kesalahan` | 9 | 5 | 0 | 3 | 1 |
| `kontrol` | 21 | 18 | 0 | 3 | 0 |
| `memori` | 10 | 8 | 0 | 1 | 1 |
| `modul` | 6 | 6 | 0 | 0 | 0 |
| `operator` | 18 | 14 | 1 | 3 | 0 |
| `variabel` | 15 | 11 | 1 | 3 | 0 |

### Katalog per cabang

Saben cabang ditampilake maneh miturut domain, ngurutake level banjur jeneng. Iki minangka tampilan lengkap kapindho sawise indeks alfabetis.

### 10.1 Cabang `data`

| Syntax | Level | Status | Peran | Penulisan / contoh |
| --- | --- | --- | --- | --- |
| `${...}` | Awal | implemented | interpolasi teks | `"Halo, ${jeneng}"` |
| `..` | Awal | implemented | range eksklusif lan inklusif (..=) | `0..=5` |
| `[...]` | Awal | implemented | literal larik | `muwani xs = [1, 2, 3]` |
| `o.k` | Awal | implemented | akses anggota | `o.jeneng` |
| `xs[i]` | Awal | implemented | akses indeks | `xs[0]` |
| `{k: v}` | Awal | implemented | literal objek | `muwani o = {a: 1}` |
| `xs[a..b]` | Mid | implemented | potongan larik/teks | `xs[1..3]` |
| `mblegedes` | Extreme | alias / duplikat | hapus elemen koleksi | `mblegedes(data, 0)` |
| `memek` | Extreme | alias / duplikat | literal larik | `memek["Rust", "C", "WGSL"]` |
| `ndower` | Extreme | alias / duplikat | gabung koleksi | `ndower(data, ["Ambalang"])` |
| `plonga-plongo` | Extreme | alias / duplikat | cek kosong | `plonga-plongo(x)` |

### 10.2 Cabang `fungsi`

| Syntax | Level | Status | Peran | Penulisan / contoh |
| --- | --- | --- | --- | --- |
| `...xs` | Mid High | implemented | parameter variadic | `gawe f(...xs: angka)` |
| `= nilai` | Mid High | implemented | parameter default | `gawe f(a: angka = 10)` |
| `gawe` | Mid High | implemented | deklarasi fungsi | `gawe f(a: angka): angka { balek a }` |
| `gawe (...) { ... }` | Mid High | implemented | fungsi anonim | `muwani f = gawe (x) { balek x }` |
| `nama: nilai` | Mid High | implemented | argumen bernama | `f(a: 1)` |
| `barengan gawe` | High | implemented | fungsi async | `barengan gawe kerja() { balek 1 }` |
| `enteni` | High | implemented | await promise | `enteni p` |
| `janji` | High | implemented | bungkus promise | `janji(5)` |
| `bengek` | Extreme | proposed | warning/log | `bengek("ati-ati")` |
| `cengengesan` | Extreme | alias / duplikat | debug log | `cengengesan("x")` |
| `gibah` | Extreme | alias / duplikat | activity log | `gibah("x")` |
| `kemproh` | Extreme | alias / duplikat | trim teks | `kemproh(s)` |
| `kicep` | Extreme | rejected | jeda output | `kicep()` |
| `mager` | Extreme | proposed | evaluasi lazy | `mager(100 * 200)` |
| `mbadut` | Extreme | proposed | dummy object | `mbadut(User)` |
| `ndang` | Extreme | alias / duplikat | eksekusi langsung | `ndang tugas()` |
| `ngawi` | Extreme | alias / duplikat | konversi teks | `ngawi(angka)` |
| `ngibul` | Extreme | proposed | mock data | `ngibul(User)` |
| `nguwawur` | Extreme | alias / duplikat | acak rentang | `nguwawur(1, 100)` |
| `semlohay` | Extreme | proposed | formatter output | `semlohay(data)` |

### 10.3 Cabang `kelas`

| Syntax | Level | Status | Peran | Penulisan / contoh |
| --- | --- | --- | --- | --- |
| `anyar` | High | implemented | instansiasi | `anyar Kucing("Tom")` |
| `gawe anyar` | High | implemented | konstruktor | `umum gawe anyar(n: teks) { iki.jeneng = n }` |
| `golongan` | High | implemented | deklarasi kelas | `golongan Kewan { }` |
| `iki` | High | implemented | objek saiki (this) | `iki.jeneng` |
| `pilihan` | High | implemented | deklarasi enum | `pilihan Warna { Abang, Ijo }` |
| `pribadi` | High | implemented | akses privat | `pribadi muwani kunci = 1` |
| `terlindungi` | High | implemented | akses terlindungi | `terlindungi gawe bantu() { }` |
| `tipe` | High | implemented | alias tipe | `tipe Id = angka;` |
| `turunan` | High | implemented | parent / super | `turunan(jeneng)` |
| `umum` | High | implemented | akses publik | `umum muwani jeneng = ""` |
| `warisan` | High | implemented | inheritance | `golongan Kucing warisan Kewan { }` |

### 10.4 Cabang `kesalahan`

| Syntax | Level | Status | Peran | Penulisan / contoh |
| --- | --- | --- | --- | --- |
| `akhir` | High | implemented | finally | `akhir { omong(1) }` |
| `ambyar` | High | implemented | lempar error | `ambyar("rusak")` |
| `coba` | High | implemented | blok try | `coba { }` |
| `mumet` | High | implemented | error fatal | `mumet("mandheg")` |
| `tangkep` | High | implemented | catch | `tangkep e { omong(e) }` |
| `asu` | Extreme | alias / duplikat | penanganan error | `asu { } tangkep (e) { omong(e) }` |
| `cok` | Extreme | alias / duplikat | assertion | `cok(x > 0)` |
| `ndableg` | Extreme | rejected | suppress error | `ndableg { }` |
| `ngamuk` | Extreme | alias / duplikat | fatal panic | `ngamuk("x")` |

### 10.5 Cabang `kontrol`

| Syntax | Level | Status | Peran | Penulisan / contoh |
| --- | --- | --- | --- | --- |
| `mandek` | Awal | implemented | break | `mandek` |
| `muter` | Awal | implemented | loop while | `muter i < 5 { i += 1 }` |
| `nek` | Awal | implemented | percabangan if | `nek x > 0 { omong(x) }` |
| `skip` | Awal | implemented | continue | `skip` |
| `balek` | Mid | implemented | return | `balek nilai` |
| `coli` | Mid | implemented | for-each | `coli x ing xs { omong(x) }` |
| `lekora` | Mid | implemented | else if | `lekora x == 0 { omong(0) }` |
| `nekora` | Mid | implemented | else / default match | `nekora { omong(1) }` |
| `nganti` | Mid | implemented | loop do-until | `nganti i >= 3 { i += 1 }` |
| `cocok` | Mid High | implemented | match | `cocok x { nalika 1 { omong(1) } }` |
| `gas` | Mid High | implemented | fire-and-forget | `gas kerja(21)` |
| `kecirit` | Mid High | implemented | jadwalake statement ing pungkasan scope | `kecirit tutup(berkas);` |
| `label:` | Mid High | implemented | label loop | `luar: coli i ing 0..3 { mandek ing luar }` |
| `nalika` | Mid High | implemented | case match | `nalika 1 { omong(1) }` |
| `nek ... { } nekora { }` | Mid High | implemented | ternary ekspresi | `nek x > 0 { 1 } nekora { 2 }` |
| `nganggo` | Mid High | implemented | with / scope guard (mlebu-metu) | `nganggo r = buka() { omong(r) }` |
| `wis` | Mid High | implemented | exit program | `wis 1` |
| `cangkeman` | High | implemented | cabang paralel banjur gabung | `cangkeman { kerja(); }` |
| `colmek` | Extreme | alias / duplikat | foreach | `colmek (item in bahasa) { omong(item) }` |
| `kanggo` | Extreme | alias / duplikat | iterator loop | `kanggo x ing xs { }` |
| `pecicilan` | Extreme | alias / duplikat | eksekusi paralel | `pecicilan { }` |

### 10.6 Cabang `memori`

| Syntax | Level | Status | Peran | Penulisan / contoh |
| --- | --- | --- | --- | --- |
| `alamat` | XHigh | implemented | alamat mentah | `alamat x` |
| `alokasi` | XHigh | implemented | alokasi mentah | `alokasi(16)` |
| `baku` | XHigh | implemented | blok pointer mentah | `baku { }` |
| `bebas` | XHigh | implemented | bebas memori | `bebas(p)` |
| `pinjam` | XHigh | implemented | pinjaman biasa | `pinjam x` |
| `pinjam muwani` | XHigh | implemented | pinjaman mutable | `pinjam muwani x` |
| `referensi` | XHigh | implemented | dereferensi | `referensi p` |
| `tulis` | XHigh | implemented | tulis liwat pointer | `tulis(p, 20)` |
| `jembot` | Extreme | rejected | pemicu GC | `jembot()` |
| `ndasmu` | Extreme | alias / duplikat | introspeksi runtime | `ndasmu(x)` |

### 10.7 Cabang `modul`

| Syntax | Level | Status | Peran | Penulisan / contoh |
| --- | --- | --- | --- | --- |
| `ekspor` | High | implemented | ekspor simbol | `ekspor gawe f() { }` |
| `gawe "path"` | High | implemented | impor modul | `gawe "std/json.amb" minangka j` |
| `impor` | High | implemented | ejaan impor lama | `impor "std/json.amb" minangka j` |
| `minangka` | High | implemented | alias impor | `gawe "x.amb" minangka x` |
| `paket` | High | implemented | deklarasi paket | `paket math` |
| `rodok` | XHigh | implemented | impor modul Python | `rodok json minangka j` |

### 10.8 Cabang `operator`

| Syntax | Level | Status | Peran | Penulisan / contoh |
| --- | --- | --- | --- | --- |
| `%` | Awal | implemented | sisa bagi | `7 % 2` |
| `&& \|\| !` | Awal | implemented | operator logika | `aktif && siap` |
| `*` | Awal | implemented | kali | `3 * 4` |
| `**` | Awal | implemented | perpangkatan | `2 ** 8` |
| `+` | Awal | implemented | tambah angka / gabung teks / gabung larik | `1 + 2` |
| `-` | Awal | implemented | kurang | `5 - 2` |
| `/` | Awal | implemented | bagi (integer memotong) | `7 / 2` |
| `== != < <= > >=` | Awal | implemented | perbandingan | `x >= 10` |
| `& \| ^ << >> ~` | Mid | implemented | operator bit | `n & 0xFF` |
| `as` | Mid | implemented | cast eksplisit | `"42" as angka` |
| `celeng` | Mid | implemented | paksa nilai ora kosong utawa fallback | `muwani jeneng = celeng(data.jeneng, "?");` |
| `ing` | Mid | implemented | uji keanggotaan | `2 ing xs` |
| `opo` | Mid | implemented | jenis nilai | `opo 42` |
| `\|>` | Mid | implemented | pipe menyang panggilan | `x \|> trim` |
| `jomok` | Extreme | alias / duplikat | cek kesamaan | `jomok(a, b)` |
| `ndlosor` | Extreme | proposed | default fallback | `x ndlosor y` |
| `ngaceng` | Extreme | alias / duplikat | perpangkatan | `ngaceng(2, 3)` |
| `sange` | Extreme | alias / duplikat | evaluasi langsung | `sange(100 * 200)` |

### 10.9 Cabang `variabel`

| Syntax | Level | Status | Peran | Penulisan / contoh |
| --- | --- | --- | --- | --- |
| `+=` | Awal | implemented | assignment gabungan (+= -= *= /= %=) | `x += 1` |
| `:` | Awal | implemented | anotasi tipe | `muwani n: angka = 1` |
| `:=` | Awal | implemented | deklarasi singkat | `y := 2` |
| `=` | Awal | implemented | assignment | `x = 2` |
| `iyo` | Awal | implemented | literal bener | `muwani aktif = iyo` |
| `kosong` | Awal | implemented | nilai null/unit | `muwani data = kosong` |
| `muwani` | Awal | implemented | variabel mutable | `muwani x = 1` |
| `ora` | Awal | implemented | literal salah | `muwani batal = ora` |
| `saklek` | Awal | implemented | variabel immutable | `saklek pi = 3.14` |
| `muwani [a, b]` | Mid | implemented | destrukturisasi larik | `muwani [a, b] = [1, 2]` |
| `muwani {k: v}` | Mid | implemented | destrukturisasi objek | `muwani {jeneng: j} = user` |
| `bedes` | Extreme | alias / duplikat | destrukturisasi | `bedes (a, b) = data` |
| `kerek` | Extreme | alias / duplikat | increment | `kerek x` |
| `kontol` | Extreme | alias / duplikat | paksa ganti nilai variabel | `kontol umur = 21` |
| `mleyot` | Extreme | proposed | nullify nilai | `mleyot(x)` |


## 11. Referensi topik mendalam

### 11.1 Variabel lan scope

```amb
muwani a = 1;      // mutable
saklek b = 2;      // immutable
c := 3;            // mutable, deklarasi singkat
a = 4;             // assignment
a += 1;            // compound assignment
```

`muwani [x, y] = [1, 2];` lan `muwani {jeneng: j} = user;` minangka destrukturisasi. Blok `{ ... }` nggawe scope anyar; variabel ing scope njero bisa mbayangi variabel njaba.

### 11.2 Fungsi, parameter, lan pemanggilan

```amb
gawe f(a: angka, b: angka = 2, ...sisa: teks): angka {
    balek a + b;
}
omong(f(1));
omong(f(1, 3));
omong(f(a: 1, b: 4));
```

- Parameter tanpa anotasi tipe entuk inferensi `Unknown` sing bertahap.
- Variadic kudu dadi parameter pungkasan.
- Parameter default kudu sawise parameter non-default.
- Argumen jeneng kasedhiya kanggo fungsi/metode, nanging ora kanggo `anyar` lan `turunan`.
- Lambda: `gawe (x: angka): angka { balek x * 2; }`.

### 11.3 Kelas, enum, lan tipe

```amb
golongan Titik {
    umum muwani x: angka = 0;
    pribadi muwani y: angka = 0;
    umum gawe anyar(x: angka, y: angka) { iki.x = x; iki.y = y; }
}
pilihan Arah { Lor, Kidul }
tipe Koordinat = angka;
```

`iki` minangka instance saiki; `turunan` minangka induk. Akses field bisa `umum`, `pribadi`, utawa `terlindungi`. Jeneng tipe bisa kelas, enum, alias, utawa tipe bawaan.

### 11.4 Kontrol lan pola

- `nek cond { }`, `lekora cond { }`, `nekora { }`.
- `muter cond { }` = while.
- `nganti cond { }` = do-until.
- `coli x ing koleksi { }`, `coli k, v ing objek { }`.
- `mandek`, `skip`, `mandek ing label`, `skip ing label`.
- `cocok nilai { nalika pola { } nalika pola1, pola2 nek guard { } nekora { } }`.
- Pola: literal, `_` wildcard, jeneng binding, `Enum.Varian`, `[...]`, `{kunci: pola}`, `{kunci}`.

```amb
muwani angka = 2;
cocok angka {
    nalika 0 { omong("nol"); }
    nalika 1, 2 nek angka > 1 { omong("cilik"); }
    nekora { omong("liya"); }
}

muwani pasangan = [2, 1];
cocok pasangan {
    nalika [a, b] nek a > b { omong("turun"); }
    nekora { omong("liya"); }
}

muwani data = {jeneng: "Ani"};
cocok data {
    nalika {jeneng: j} { omong(j); }
    nekora { omong("tanpa jeneng"); }
}
```

### 11.5 Error handling

```amb
coba {
    ambyar("gagal");
} tangkep e {
    omong("ketangkep: ${e}");
} akhir {
    omong("pungkasan");
}
```

`ambyar` minangka error sing bisa ditangkep; `mumet` minangka fatal panic. `tangkep` bisa tanpa binding: `tangkep { ... }`.

### 11.6 Modul lan paket

```amb
paket app;

impor "std/json.amb" minangka json;

ekspor gawe api(): angka { balek 7; }

omong(json.stringify({a: api(), b: [2, 3]}));
```

Impor relatif marang berkas sumber. Yen ekstensi ora ditulis, `.sirah` dipilih yen ana, banjur `.amb`. Impor std bisa nganggo path virtual `std/...`.

Package manager path:

```toml
[proyek]
jeneng = "app"
versi = "0.1.0"

[dependensi.lib]
path = "../lib"
versi = "^0.1.0"
```

```sh
ambalang paket init
ambalang paket tambah lib ../lib
ambalang paket pasang
ambalang paket dhaptar
ambalang paket wit
```

`ambalang.lock` nyathet graph sing wis diresolusi.

### 11.7 Teks, larik, objek, lan potongan

```amb
muwani jeneng = "Ani";
muwani s = "Halo ${jeneng}";
muwani xs = [1, 2, 3];
muwani o = {a: 1, b: 2};
omong(s[0..3]);
omong(xs[1]);
omong(o.a);
```

Range `a..b` eksklusif, `a..=b` inklusif. Indeks saka 0. Komprehensi larik:

```amb
muwani kuadrat = [x * x coli x ing [1, 2, 3] nek x > 1];
muwani objek = {k: v * v coli k, v ing {a: 1, b: 2}};
```

### 11.8 Async lan eksekusi

```amb
barengan gawe tugas(n: angka): angka {
    sabar(10);
    balek n * 2;
}
muwani p = tugas(21);
omong(enteni p);
omong(enteni janji(5));
gas tugas(1);
```

`barengan gawe` nggawe fungsi async; `enteni` nunggu promise; `janji(x)` mbungkus nilai; `gas` ngeksekusi tanpa nunggu asil.

### 11.9 Memori, borrow, lan pointer

```amb
muwani nilai = 10;
{
    muwani r = pinjam nilai;       // immutable
    omong(referensi r);
}
{
    muwani r = pinjam muwani nilai; // mutable
    tulis(r, 20);
}
baku {
    muwani p = alokasi(16);
    tulis(p, 1);
    bebas(p);
}
```

`penunjuk` minangka tipe pointer mentah; `pinjaman` minangka tipe borrow. Blok `baku` minangka area sing bisa nggunakake operasi memori mentah. Aja nyimpen pointer mentah ing struktur sing urip luwih suwe saka alokasine.

### 11.10 Python bridge

```amb
coba {
    rodok math minangka mt;
    omong(mt.sqrt(81));

    muwani pm = py_impor("math");
    omong(pm.sqrt(81));
    py_lepas(pm);
} tangkep e {
    omong("jembatan Python ora kasedhiya: ${e}");
}
```

Jembatan Python butuh shared library CPython (`.so`, `.dylib`, `.dll`) utawa `AMBALANG_PYTHON_LIB`. Handle Python sing urip suwe kudu `py_lepas`.

### 11.11 WGSL

`emit-wgsl` mung ndhukung subset numerik: fungsi tingkat ndhuwur kanthi parameter/balik `angka`/`desimal`, kontrol alur dasar, global numerik `saklek`, `nganti`, lan fungsi matematika sing didhukung. Saben fungsi dadi `@compute @workgroup_size(1)` karo buffer input/output. Fitur sing ora didhukung ditolak kanthi diagnosis, dudu diterjemahake diam-diam.

```sh
ambalang emit-wgsl examples/12_wgsl.amb --fungsi tambah
```

### 11.12 Tooling

| Piranti | Gunane |
| --- | --- |
| `ambalang fmt` | Format berkas, direktori, utawa stdin. |
| `ambalang paket` | Dependensi path lan lockfile. |
| `ambalang sintaks` | Katalog sintaks saka cabang TOML. |
| `ambalang doctor` | Priksa toolchain, compiler C, Python, cache, lan executable. |
| `code --install-extension ...` | Pasang ekstensi VSIX. |
| Debugger DAP | Breakpoint, step, continue, variables, evaluate saka VS Code. |

### 11.13 `kecirit`, `cangkeman`, lan `celeng`

```amb
gawe conto(berkas: teks) {
    kecirit omong("rampung ${berkas}");
    muwani data: teks = "isi";
    omong(celeng(data));
    coba {
        celeng(kosong);
    } tangkep e {
        omong("kosong: ${e}");
    }
    cangkeman {
        { omong("cabang siji"); }
        { omong("cabang loro"); }
    }
}
conto("x");
```

- `kecirit expr;` ndaftarake ekspresi supaya dieksekusi nalika scope metu. Urutane LIFO (pungkasan didaftar, pisanan mlaku). Mlaku ing dalan normal, `balek`, `mandek`, `skip`, lan error sing di-unwind. Variabel dijupuk kanthi nilai nalika `kecirit` didaftarake, dudu nalika eksekusi pungkasan.
- `cangkeman { ... }` ngeksekusi saben statement tingkat ndhuwur ing thread kapisah, banjur nunggu kabeh rampung. Asil saben cabang diklumpukake dadi larik; bisa dipakai minangka statement utawa ekspresi. Kesalahan pisanan dibalekake sawise kabeh thread digabung. Variabel lokal njaba dijupuk kanthi nilai; variabel global modul tetep bareng, mula aja ngowahi data bareng saka cabang tanpa sinkronisasi.
- `celeng(x)` mbalekake `x` yen dudu `kosong`; yen `kosong`, ngasilake error sing bisa ditangkep. `celeng(x, fallback)` mbalekake `fallback` tinimbang error. `0`, `""`, `ora`, lan nilai liyane ora dianggep kosong.

## 12. Built-in functions

Built-in dudu keyword; deklarasi pangguna menang. Tabel ing ngisor iki kabeh jeneng bawaan.

### Inti lan I/O

| Built-in | Peran |
| --- | --- |
| `alokasi` | Alokasi byte mentah (ing baku). |
| `bebas` | Mbebasake memori mentah. |
| `buang` | Njupuk lan mbusak elemen pungkasan. |
| `dawa` | Dawa teks, larik, objek, utawa instance. |
| `dorong` | Tambah nilai menyang mburi larik. |
| `kunci` | Kunci-kunci objek. |
| `omong` | Cetak nilai menyang stdout kanthi newline. |
| `raimu` | Cetak nilai menyang stderr. |
| `sabar` | Ngenteni sawetara milidetik. |
| `takon` | Maca siji baris input. |
| `tulis` | Nulis liwat borrow/pointer. |

### Teks

| Built-in | Peran |
| --- | --- |
| `angka_dari` | Parse angka bulat. |
| `byte_dari` | Teks siji byte. |
| `cilik` | Dadi huruf cilik. |
| `desimal_dari` | Parse desimal. |
| `gabung` | Gabung larik dadi teks. |
| `ganti` | Ganti kabeh kemunculan. |
| `gedhe` | Dadi huruf gedhe. |
| `golek` | Indeks byte, utawa -1. |
| `karakter_dari` | Teks saka kode Unicode. |
| `kode_karakter` | Kode karakter pisanan. |
| `pecah` | Pecah teks dadi larik. |
| `pungkasan` | Cek akhiran. |
| `trim` | Mbusak spasi pinggir. |
| `wiwiti` | Cek awalan. |

### Numerik

| Built-in | Peran |
| --- | --- |
| `akar` | Akar kuadrat. |
| `atan2` | Arc tangent loro argumen. |
| `bulat` | Bulat paling cedhak. |
| `cos` | Cosinus. |
| `exp` | Eksponensial. |
| `langit` | Ceil. |
| `lantai` | Floor. |
| `log` | Logaritma. |
| `maks` | Nilai paling gedhe. |
| `min` | Nilai paling cilik. |
| `mutlak` | Nilai absolut. |
| `sin` | Sinus. |
| `tan` | Tangen. |

### Koleksi

| Built-in | Peran |
| --- | --- |
| `ana_kunci` | Cek kunci ana. |
| `balik` | Walik urutan. |
| `buang_kunci` | Mbusak kunci. |
| `indeks` | Golek posisi. |
| `jupuk` | Njupuk nilai. |
| `urut` | Urutake koleksi. |

### Berkas, lingkungan, proses

| Built-in | Peran |
| --- | --- |
| `ana_berkas` | Cek berkas. |
| `argumen` | Argumen program. |
| `busak_berkas` | Busak berkas. |
| `direktori_kerja` | Direktori kerja. |
| `env` | Variabel lingkungan. |
| `ganti_direktori` | Ganti direktori. |
| `jalankan` | Jalankan proses. |
| `jalankan_output` | Jalankan lan jupuk output. |
| `set_env` | Setel lingkungan. |
| `tulis_berkas` | Nulis berkas. |
| `waca_berkas` | Maca berkas. |

### Waktu lan acak

| Built-in | Peran |
| --- | --- |
| `acak` | Angka acak. |
| `acak_rentang` | Angka acak ing rentang. |
| `wektu` | Waktu saiki. |
| `wektu_mili` | Waktu milidetik. |

### Jembatan Python

| Built-in | Peran |
| --- | --- |
| `py_ambil` | Njupuk atribut. |
| `py_ana` | Cek atribut. |
| `py_dir` | Daftar atribut. |
| `py_eksekusi` | Eksekusi kode. |
| `py_eval` | Evaluasi. |
| `py_impor` | Impor modul Python. |
| `py_jenis` | Jinis nilai. |
| `py_lepas` | Lepas handle. |
| `py_nilai` | Nilai Python. |
| `py_panggil` | Panggil callable. |
| `py_panggil_kw` | Panggil kanthi argumen jeneng. |
| `py_repr` | Representasi. |
| `py_set` | Setel atribut. |
| `py_teks` | Konversi menyang teks. |
| `py_ukur` | Ukuran. |


## 13. Ambalang versus basa liya

Perbandingan iki babagan desain basa, ekosistem, lan ekspektasi kecepatan. Ambalang isih **0.1.27 lan tahap awal**; dudu produk produksi. Angka benchmark lintas basa ora dikarang ing dokumen iki.

### 13.1 Ringkasan model

| Basa | Model eksekusi | Memori | Tipe | Kematangan |
| --- | --- | --- | --- | --- |
| Ambalang | AOT menyang C, banjur compiler C native | Heap urip sajrone proses; borrow checker kanggo referensi normal; `baku` kanggo pointer mentah | Statis kanthi inferensi lokal | Awal / eksperimen |
| Python | Interpreter bytecode | GC (reference counting + cycle collector) | Dinamis | Sangat matang |
| C | Kompilasi native | Manual (malloc/free) | Statis, lemah | Sangat matang |
| C++ | Kompilasi native | Manual, RAII, smart pointer | Statis, kompleks | Sangat matang |
| Go | Kompilasi native | GC | Statis | Matang |
| Ruby | Interpreter / VM | GC | Dinamis | Matang |
| Lua | Interpreter cilik (LuaJIT opsional) | GC | Dinamis | Matang, embeddable |
| JavaScript | JIT (V8 lan liya-liyane) | GC | Dinamis | Sangat matang |

### 13.2 Python versus Ambalang

**Ambalang luwih apik kanggo:** validasi statis sadurunge mlaku, binary native, borrow-checked reference, anotasi tipe opsional, backend WGSL, lan kontrol eksplisit babagan memori mentah.

**Python luwih apik kanggo:** ekosistem data/ML/web/otomasi, pustaka, tooling, pengalaman runtime, async, debugging, lan portabilitas praktis. PyPI lan komunitas Python ora bisa dibandhingake karo Ambalang sing isih cilik.

**Kecepatan:** kanggo loop numerik murni, Ambalang sing dikompilasi native bisa luwih cepet tinimbang Python murni. Nanging Python kanthi NumPy/ekstensi C asring luwih cepet kanggo beban data. Kanggo skrip cendhak, wektu kompilasi Ambalang bisa nggawe Python luwih cepet end-to-end. Iki penilaian arsitektur, dudu pangukuran.

### 13.3 C versus Ambalang

**Ambalang luwih apik kanggo:** keamanan referensi sing luwih dhuwur, koleksi/teks/kelas/pola sing luwih gampang, error handling, lan backend WGSL. Ambalang ora mbutuhake `free` manual kanggo mayoritas nilai normal.

**C luwih apik kanggo:** kontrol memori lan ABI, embedded/sistem operasi, portabilitas toolchain, ukuran lan prediktabilitas, performa maksimal, lan akses langsung menyang kabeh pustaka C.

**Kecepatan:** C umume menang lan luwih prediktabel. Ambalang ngasilake C, nanging runtime `AmbaValue`, pengecekan dinamis, lan manajemen heap bisa nambah overhead. Kanggo ekspresi aritmetika sing prasaja, compiler C isih bisa ngoptimalake; kanggo program gedhe, C tetap luwih cepet.

### 13.4 C++ versus Ambalang

**Ambalang luwih apik kanggo:** ukuran basa sing cilik, kompilasi konsep sing luwih gampang, safety referensi, lan sinau basa. Ora ana template metaprogramming sing rumit.

**C++ luwih apik kanggo:** performa, zero-cost abstraction, generik/template, RAII, ekosistem pustaka, kontrol ABI, lan aplikasi produksi gedhe. C++ uga duwe alat lan debugger sing luwih matang.

**Kecepatan:** C++ umume luwih cepet kanggo kode sing dioptimalke, sanajan Ambalang bisa cukup cepet kanggo tugas cilik. Ora ana bukti benchmark yen Ambalang ngalahake C++.

### 13.5 Go versus Ambalang

**Ambalang luwih apik kanggo:** borrow checking, ora ana GC kanggo nilai normal, model heap sing prasaja, lan eksperimen backend GPU. Sintaks Ambalang luwih cilik lan luwih ekspresif kanggo pola.

**Go luwih apik kanggo:** kompilasi cepet, goroutine, concurrency produksi, stdlib, tooling, format resmi, testing, cross-compilation sing gampang, lan ekosistem server. Go luwih matang kanggo layanan.

**Kecepatan:** Go umume luwih cepet kanggo beban concurrent lan layanan nyata. Kanggo loop numerik prasaja, asil bisa beda-beda lan durung diukur. Ambalang durung duwe scheduler async sing setara goroutine.

### 13.6 Ruby versus Ambalang

**Ambalang luwih apik kanggo:** pengecekan statis, binary native, lan prediksi performa kanggo komputasi. Ruby luwih ekspresif kanggo metaprogramming lan DSL.

**Ruby luwih apik kanggo:** ekosistem web (Rails), permata (gems), metaprogramming, komunitas, lan prototipe cepet.

**Kecepatan:** Ambalang bisa luwih cepet kanggo komputasi abot amarga native; Ruby asring luwih cepet kanggo pangembangan lan I/O-bound kanthi ekosistem sing siap.

### 13.7 Lua versus Ambalang

**Ambalang luwih apik kanggo:** statis, native binary, struktur kelas/pola, lan GPU WGSL. Lua luwih apik kanggo embedding ing aplikasi, konfigurasi, game scripting, ukuran cilik, lan startup cepet.

**Kecepatan:** LuaJIT bisa banget cepet; Lua standar cilik lan cepet diwiwiti. Ambalang bisa luwih cepet kanggo komputasi native abot, nanging ora dirancang kanggo embedding.

### 13.8 JavaScript versus Ambalang

**Ambalang luwih apik kanggo:** tipe statis, kompilasi AOT, kontrol memori sing luwih jelas, lan backend WGSL. Ora ana event loop sing ndhelikake urutan eksekusi.

**JavaScript luwih apik kanggo:** web, ekosistem npm, async/event loop, JIT sing canggih, tooling, lan komunitas. V8 asring ngeksekusi JavaScript dinamis kanthi cepet banget.

**Kecepatan:** V8 asring ngalahake implementasi basa dinamis liyane kanggo beban dinamis. Ambalang bisa luwih cepet kanggo kode numerik statis tartamtu, nanging durung ana pangukuran pembanding.

### 13.9 Tabel kecepatan sing jujur

| Basa | Relatif marang Ambalang | Keyakinan | Alasan |
| --- | --- | --- | --- |
| Python | Campuran: Ambalang bisa luwih cepet ing loop murni; Python+ekstensi C asring luwih cepet | Sedang | Interpreter vs native, nanging ekosistem C Python gedhe |
| C | C umume luwih cepet lan luwih prediktabel | Tinggi | Native langsung, tanpa runtime nilai dinamis |
| C++ | C++ umume luwih cepet kanggo kode optimized | Tinggi | Optimizer lan abstraksi zero-cost |
| Go | Go luwih cepet kanggo concurrency/layanan; loop prasaja durung diukur | Sedang | Goroutine, GC, lan tooling produksi |
| Ruby | Ambalang bisa luwih cepet kanggo komputasi; Ruby luwih cepet kanggo pangembangan | Sedang | Interpreter Ruby vs native Ambalang |
| Lua | Lua luwih cepet diwiwiti lan luwih cilik; Ambalang bisa luwih cepet kanggo komputasi abot | Sedang | Embedding vs native |
| JavaScript | V8 asring luwih cepet kanggo beban dinamis; durung diukur | Sedang | JIT V8 sing matang |

**Ora ana angka benchmark lintas basa sing dijalankan kanggo dokumen iki.** Tabel ndhuwur minangka penilaian arsitektur, dudu asil pangukuran.

### 13.10 Kekuatan lan kekurangan Ambalang

**Kekuatan:** sintaks khas Jawa, grammar cilik, inferensi tipe lokal, borrow checker, backend C mandiri, backend WGSL, tooling inti (formatter, paket path, DAP dhasar, ekstensi VS Code), lan katalog sintaks deklaratif.

**Kekurangan:** ekosistem cilik, durung produksi, ora ana registry paket publik, LSP lengkap, generik, GC, move semantics, utawa GPU runtime; heap urip sajrone proses; installer durung ditandatangani; lan akeh fitur eksperimental mung katalog.

**Yen butuh produksi saiki:** pilih Python/JS/Go/C/C++ miturut domain. **Yen butuh eksperimen basa, GPU numerik cilik, utawa compiler sing bisa diwaca:** Ambalang cocog.

## 14. Kesalahan umum lan kebiasaan sing becik

- `=` assignment, `==` perbandingan.
- `saklek` ora bisa diowahi; gunakake `muwani` utawa `:=`.
- `nalika` dudu loop; gunakake `muter` utawa `nganti`.
- `coli` minangka foreach, dudu C-style for.
- `nganti` minangka do-until, dudu while.
- `tangkep e`, dudu `tangkep (e)` ing sintaks inti.
- Yen ana sawetara parameter opsional, wenehi default kanthi urutan sing bener.
- Borrow mutable ora bisa urip bebarengan karo borrow mutable liya ing nilai sing padha.
- Blok `baku` mbutuhake disiplin: `bebas` saben `alokasi` sing ora dilacak maneh.
- Aja nganggep entri katalog `proposed` minangka fitur compiler.
- Versi extension lan compiler dijaga padha karo `Cargo.toml`.

## 15. Ringkasan cepet

```amb
paket app;

golongan Titik {
    umum muwani x: angka = 0;
    umum gawe anyar(x: angka) { iki.x = x; }
}

gawe tambah(a: angka, b: angka = 1): angka {
    balek a + b;
}

pilihan Arah { Lor, Kidul }
tipe Id = angka;

muwani t = anyar Titik(3);
muwani xs = [1, 2, 3];
muwani total = 0;
coli x ing xs {
    total += x;
}
nek total > 3 {
    omong("akeh: ${total}");
} nekora {
    omong("sithik");
}
```

## 16. Glosarium

| Istilah | Arti |
| --- | --- |
| `AmbaValue` | Representasi nilai runtime C sing dipakai compiler asil. |
| Alias | Jeneng liya kanggo sintaks utawa tipe; asring `duplikat`. |
| Borrow | Referensi sementara menyang nilai; diwatesi borrow checker. |
| Cabang | Folder/entri TOML ing `sintaks/` sing nyathet sawijining fitur. |
| DAP | Debug Adapter Protocol; protokol antarane editor lan debugger. |
| Kanonik | Bentuk utama sing dirujuk dening alias. |
| LSP | Language Server Protocol; standar layanan basa antarane editor lan server. |
| SemVer | Skema versi `major.minor.patch`. |
| Span | Posisi baris/kolom ing sumber kanggo diagnostik. |
| VSIX | Paket instalasi ekstensi VS Code. |
| WGSL | WebGPU Shading Language; backend GPU numerik Ambalang. |

## 17. Penutup

Ambalang minangka basa eksperimen sing nyoba nggabungake kosakata Jawa, grammar cilik, pengecekan statis, borrow checking, backend C, lan WGSL. Dokumen iki nyathet kabeh cabang sintaks sing ana ing katalog 0.1.27: sing wis diimplementasi, sing isih usulan, alias, lan ide sing ditolak.

Yen ana bedane antarane dokumen iki lan compiler, **compiler lan test minangka sumber kebenaran**. Kontribusi kudu nganyari `sintaks/**/*.toml`, `grammars/ambalang/syntax-data.json`, lan dokumen iki bebarengan; test katalog lan test ekstensi bakal nyekel data sing basi. Priksa `CONTRIBUTING.md` kanggo alur kerja, `SECURITY.md` kanggo pelaporan keamanan, lan `packaging/README.md` kanggo installer.

Matur nuwun sampun nggunakake lan njaga Ambalang.

**Ambalang - Different Syntax. Different Perspective. One Language.**
