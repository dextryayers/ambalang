//! Sumber kebenaran untuk kosakata bahasa.
//!
//! Hanya kata yang dibutuhkan oleh grammar yang berstatus keyword. Nama
//! pustaka bawaan (builtin) dan nama tipe dasar sengaja tidak dikunci agar
//! pengguna tetap bisa memakai kata seperti `omong`, `dawa`, atau `angka`
//! sebagai nama variabel. Builtin diselesaikan setelah simbol pengguna,
//! sehingga fungsi atau variabel pengguna selalu menang.

/// Kata yang memiliki peran sintaksis dan tidak boleh dipakai sebagai nama.
pub fn is_keyword(word: &str) -> bool {
    matches!(
        word,
        // deklarasi dan modul
        "muwani"
            | "saklek"
            | "gawe"
            | "golongan"
            | "tipe"
            | "pilihan"
            | "impor"
            | "rodok"
            | "ekspor"
            | "paket"
            | "minangka"
            | "as"
            | "barengan"
            // kelas
            | "warisan"
            | "umum"
            | "pribadi"
            | "terlindungi"
            | "anyar"
            | "iki"
            | "turunan"
            // kontrol
            | "nek"
            | "lekora"
            | "nekora"
            | "muter"
            | "coli"
            | "ing"
            | "nganti"
            | "mandek"
            | "skip"
            | "balek"
            | "cocok"
            | "nalika"
            | "nganggo"
            | "gas"
            | "kecirit"
            | "cangkeman"
            | "wis"
            // kesalahan
            | "coba"
            | "tangkep"
            | "akhir"
            | "ambyar"
            | "mumet"
            // ekspresi dan memori
            | "iyo"
            | "ora"
            | "kosong"
            | "opo"
            | "enteni"
            | "janji"
            | "alamat"
            | "referensi"
            | "pinjam"
            | "baku"
    )
}

/// Fungsi pustaka bawaan. Tidak reserved: pengguna boleh membuat nama sendiri
/// dan simbol pengguna menang atas builtin.
pub fn is_builtin_function(word: &str) -> bool {
    matches!(
        word,
        "omong"
            | "raimu"
            | "takon"
            | "dawa"
            | "dorong"
            | "buang"
            | "kunci"
            | "sabar"
            | "alokasi"
            | "bebas"
            | "tulis"
            | "celeng"
            // teks
            | "gedhe"
            | "cilik"
            | "trim"
            | "pecah"
            | "gabung"
            | "ganti"
            | "golek"
            | "wiwiti"
            | "pungkasan"
            | "angka_dari"
            | "desimal_dari"
            | "kode_karakter"
            | "karakter_dari"
            | "byte_dari"
            // numerik
            | "akar"
            | "mutlak"
            | "lantai"
            | "langit"
            | "bulat"
            | "min"
            | "maks"
            | "sin"
            | "cos"
            | "tan"
            | "atan2"
            | "log"
            | "exp"
            // koleksi
            | "urut"
            | "balik"
            | "indeks"
            | "ana_kunci"
            | "jupuk"
            | "buang_kunci"
            // berkas lan lingkungan
            | "waca_berkas"
            | "tulis_berkas"
            | "ana_berkas"
            | "busak_berkas"
            | "argumen"
            | "env"
            | "set_env"
            | "direktori_kerja"
            | "ganti_direktori"
            // waktu lan acak
            | "wektu"
            | "wektu_mili"
            | "acak"
            | "acak_rentang"
            // proses
            | "jalankan"
            | "jalankan_output"
            // jembatan Python
            | "py_impor"
            | "py_panggil"
            | "py_ambil"
            | "py_ana"
            | "py_jenis"
            | "py_panggil_kw"
            | "py_set"
            | "py_nilai"
            | "py_teks"
            | "py_eval"
            | "py_eksekusi"
            | "py_lepas"
            | "py_ukur"
            | "py_repr"
            | "py_dir"
    )
}

/// Nama tipe dasar. Kontekstual: hanya bermakna di posisi tipe dan tidak
/// menghalangi penggunaan sebagai nama variabel.
#[cfg(test)]
pub fn is_builtin_type_name(word: &str) -> bool {
    matches!(
        word,
        "angka"
            | "desimal"
            | "teks"
            | "logika"
            | "larik"
            | "objek"
            | "kosong"
            | "janji"
            | "penunjuk"
            | "pinjaman"
    )
}

/// Kata yang boleh memulai sebuah statement. Dipakai untuk memutus ekspresi
/// opsional setelah `balek` dan `wis`.
pub fn starts_statement(word: &str) -> bool {
    matches!(
        word,
        "muwani"
            | "saklek"
            | "nek"
            | "muter"
            | "coli"
            | "nganti"
            | "mandek"
            | "skip"
            | "balek"
            | "coba"
            | "ambyar"
            | "mumet"
            | "cocok"
            | "nganggo"
            | "gas"
            | "kecirit"
            | "cangkeman"
            | "wis"
            | "baku"
            | "gawe"
            | "golongan"
            | "tipe"
            | "pilihan"
            | "impor"
            | "rodok"
            | "paket"
            | "ekspor"
            | "barengan"
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn builtins_are_not_keywords() {
        for name in [
            "omong", "raimu", "takon", "dawa", "dorong", "buang", "kunci", "sabar",
            "alokasi", "bebas", "tulis",
        ] {
            assert!(is_builtin_function(name), "{name} kudu dadi builtin");
            assert!(!is_keyword(name), "{name} ora kena dadi keyword");
        }
    }

    #[test]
    fn type_names_are_contextual() {
        for name in ["angka", "desimal", "teks", "logika", "larik", "objek", "pinjaman"] {
            assert!(is_builtin_type_name(name), "{name} kudu dadi tipe dasar");
            assert!(!is_keyword(name), "{name} ora kena dadi keyword");
        }
    }

    #[test]
    fn syntax_words_stay_reserved() {
        for name in ["muwani", "nek", "lekora", "nekora", "pinjam", "baku", "balek"] {
            assert!(is_keyword(name), "{name} kudu dadi keyword");
        }
    }
}
