# Performa lan Memori

Dokumen iki njlentrehake model performa Ambalang kanthi jujur. Ora ana angka benchmark lintas basa sing dikarang.

## Ringkesan

Ambalang dikompilasi AOT dadi C, banjur compiler C ngoptimalake (`-O2` ing build normal). Iki menehi potensi kecepatan native, nanging runtime Ambalang isih dinamis:

- saben nilai minangka `AmbaValue` (tag + union);
- akeh operasi nggunakake helper runtime;
- pengecekan tipe dinamis ana ing wates tartamtu;
- heap urip sajrone proses;
- async/paralel nggunakake thread lan sinkronisasi runtime;
- optimizer AST anyar nindakake constant folding lan nyederhanakake cabang, nanging dudu optimizer backend lengkap.

Ambalang durung duwe IR optimizer, register allocator dhewe, utawa backend LLVM. Compiler C sing ngoptimalake output C isih dadi mesin performa utama.

## Tahap sing bisa dipengaruhi

| Tahap | Sing mengaruhi | Status |
| --- | --- | --- |
| Parsing | Ukuran AST, nesting | Dites `MAX_NEST` |
| Type/borrow check | Kompleksitas program | Linear kanggo kasus umum |
| Optimize AST | Konstanta lan cabang mati | Ana, konservatif |
| Codegen C | Ukuran lan kualitas C | Ana |
| Compiler C | Optimasi native | `-O2` / `-O0 -g` |
| Runtime | Alokasi, teks, koleksi, async | C11, amalgamasi |
| WGSL | Subset numerik GPU | Eksplisit, dudu runtime GPU |

## Optimasi sing wis ana

`src/optimize.rs` nindakake:

- constant folding aritmetika, perbandingan, unary, lan logika;
- short-circuit `iyo && x`, `ora && x`, `ora || x`, `iyo || x`;
- ternary konstan;
- identitas aman `x + 0`, `x - 0`, `x * 1`, `x / 1`;
- mbusak cabang `nek`/`muter` sing ora bisa dieksekusi.

Optimasi iki ditindakake sawise type check lan borrow check, sadurunge codegen. Ora ngganti semantik ekspresi sing nduweni efek samping.

## Memori

- Nilai heap (teks, larik, objek, instance, fungsi) ora dimanage GC; urip nganti proses rampung.
- Program sing suwe bisa nambah memori kanthi alami.
- Pointer mentah mung ing `baku`; pangguna tanggung jawab `bebas`.
- Borrow checker nyuda aliasing sing ora aman kanggo referensi normal.
- `cangkeman` ngethok lambda kanthi nilai; cabang sing ngowahi nilai bareng bisa nggawe race. Gunakake cabang independen utawa data sing ora dienggo bareng.
- `cangkeman` kanthi siji statement nganggo fast path: lambda dipanggil langsung tanpa thread, kanthi semantik capture-by-value sing padha.

## Cara ngukur sing bener

1. Bangun release:

   ```sh
   cargo build --release
   ```

2. Gunakake `bench/` kanggo program benchmark.
3. Ukur pirang-pirang perulangan, cathet OS/CPU/compiler C.
4. Bandhingake kanthi input lan output sing padha.
5. Kanggo memori: `/usr/bin/time -v` (Linux), Instrument Xcode (macOS), utawa Task Manager/VMMap (Windows).
6. Kanggo async: uji kanthi lan tanpa `cangkeman`, aja mung mikir.
7. Simpen angka mentah; aja mbandhingake basa beda mung saka siji microbenchmark.

## Ekspektasi sing jujur

- C lan C++ umume luwih cepet lan luwih prediktabel tinimbang Ambalang.
- Python murni umume luwih alon kanggo loop numerik, nanging ekosistem C/NumPy bisa luwih cepet.
- JavaScript V8 asring luwih cepet kanggo beban dinamis.
- Go luwih kuwat kanggo concurrency produksi lan layanan.
- Ambalang isih tahap awal; optimasi performa minangka wilayah riset aktif, dudu klaim marketing.

Angka tartamtu kudu teka saka pangukuran anyar, dudu saka dokumen iki.
