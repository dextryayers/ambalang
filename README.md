# Ambalang

Bahasa pemrograman Javanesque dengan parser dan grammar sendiri, type checker
statis, pemeriksaan pinjaman, dan backend C serta WGSL.

## Panggunaan

```sh
cargo build
./target/debug/ambalang run examples/01_halo.amb
./target/debug/ambalang build examples/01_halo.amb -o halo
./target/debug/ambalang check examples/02_dasar.amb
./target/debug/ambalang emit-c examples/02_dasar.amb
./target/debug/ambalang emit-wgsl examples/12_wgsl.amb
./target/debug/ambalang emit-wgsl examples/12_wgsl.amb --fungsi tambah
```

`run` dan `build` memakai backend C. `emit-wgsl` menghasilkan WGSL untuk subset
numerik murni: fungsi dengan parameter dan nilai balik `angka`/`desimal`,
kontrol alur dasar, dan panggilan antarfungsi tersebut. Setiap fungsi terpilih
menjadi satu entry point `@compute`; fitur di luar subset ditolak dengan
diagnosis, bukan diterjemahkan diam-diam.

Runtime C tinggal di `runtime/include/ambalang` (tipe dan header) dan
`runtime/src` (modul implementasi). `build.rs` menyusun amalgamasi saat build,
jadi `emit-c` tetap menghasilkan satu berkas C mandiri. Contoh WGSL hasil
compiler ada di `examples/12_wgsl.wgsl`; shader mandiri ada di
`shaders/compute` dan `shaders/graphics`.

## Prinsip bahasa

- **Keyword minimal.** Hanya kata yang dibutuhkan grammar yang reserved.
  Builtin seperti `omong`, `dawa`, dan `dorong`, serta nama tipe seperti
  `angka` dan `teks`, tetap boleh dipakai sebagai nama variabel. Simbol
  pengguna selalu menang atas builtin.
- **Sintaks tanpa ambiguitas.** Else-if memakai `lekora` dan else memakai
  `nekora`; tanda `-` selalu operator pengurangan.
- **Static typing dengan inferensi.** `muwani umur = 20` diketahui compiler
  sebagai `angka`. Anotasi opsional, tetapi jika ada maka diperiksa. Parameter
  tanpa anotasi bersifat gradual (`Unknown`).
- **Keamanan memori bergaya pinjaman.** `pinjam x` adalah pinjaman bersama,
  `pinjam muwani x` pinjaman eksklusif. Selama pinjaman hidup, pemilik tidak
  boleh ditulis; pinjaman muwani juga memblokir pembacaan langsung. Pointer
  mentah (`alamat`, `alokasi`, `bebas`) hanya boleh di dalam blok `baku`.
- **Grammar milik sendiri.** Lexer dan parser Ambalang tidak memakai parser C.
  Backend C hanyalah salah satu target kode, bukan sumber sintaks.

## Verifikasi

```sh
cargo test
for f in examples/*.amb; do ./target/debug/ambalang run "$f"; done
```
