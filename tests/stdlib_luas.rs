use std::process::Command;
use std::sync::atomic::{AtomicUsize, Ordering};

static NEXT: AtomicUsize = AtomicUsize::new(0);

fn run(source: &str) -> (bool, String, String) {
    let n = NEXT.fetch_add(1, Ordering::Relaxed);
    let dir = std::env::temp_dir().join(format!("ambalang-std-{}-{}", std::process::id(), n));
    std::fs::create_dir_all(&dir).expect("mkdir");
    let path = dir.join("program.amb");
    std::fs::write(&path, source).expect("tulis sumber");
    let out = Command::new(env!("CARGO_BIN_EXE_ambalang"))
        .arg("run")
        .arg(&path)
        .output()
        .expect("jalankan ambalang");
    let _ = std::fs::remove_dir_all(&dir);
    (
        out.status.success(),
        String::from_utf8_lossy(&out.stdout).to_string(),
        String::from_utf8_lossy(&out.stderr).to_string(),
    )
}

fn assert_run(source: &str) -> String {
    let (ok, stdout, stderr) = run(source);
    assert!(ok, "program gagal:\n{stderr}");
    stdout
}

#[test]
fn collections_math_and_combinatorics() {
    let out = assert_run(
        r#"gawe "std/collections/deque.amb" minangka dq;
gawe "std/collections/bst.amb" minangka bst;
gawe "std/collections/bloom.amb" minangka bl;
gawe "std/math/bigint.amb" minangka bi;
gawe "std/math/kombinatorik.amb" minangka kb;

muwani d = anyar dq.Deque();
d.dorong_mburi(1);
d.dorong_mburi(2);
d.dorong_ngarep(0);
omong("deque=" + gabung(d.dadi_larik(), ","));
omong("deque_jupuk=" + d.jupuk_ngarep() + "," + d.jupuk_mburi() + " sisa=" + gabung(d.dadi_larik(), ","));

muwani b = anyar bst.BST();
coli n ing [5, 3, 8, 1, 4, 9, 2] { b.lebokake(n); }
omong("bst=" + gabung(b.urut(), ","));
omong("bst_meta=" + b.dawa() + ":" + b.dhuwur() + ":" + (b.ngemot(4) as teks) + ":" + (b.ngemot(7) as teks));

muwani f = anyar bl.Bloom(256, 3);
f.tambah("apel");
f.tambah("jeruk");
omong("bloom=" + (f.isi("apel") as teks) + "," + (f.isi("jeruk") as teks) + "," + (f.isi("anggur") as teks));

muwani a = bi.saka_teks("12345678901234567890");
muwani c = bi.saka_teks("98765432109876543210");
omong("bigint_tambah=" + bi.menyang_teks(bi.tambah(a, c)));
omong("bigint_kali=" + bi.menyang_teks(bi.kali(bi.saka_teks("999999999"), bi.saka_teks("999999999"))));
omong("bigint_bandhing=" + bi.bandhingake(a, c));
omong("kombinatorik=" + kb.binomial(5, 2) + ":" + kb.permutasi(5, 2) + ":" + dawa(kb.kombinasi_larik([1, 2, 3, 4], 2)) + ":" + dawa(kb.permutasi_larik([1, 2, 3])));
"#,
    );
    for want in [
        "deque=0,1,2",
        "deque_jupuk=0,2 sisa=1",
        "bst=1,2,3,4,5,8,9",
        "bst_meta=7:4:iyo:ora",
        "bloom=iyo,iyo,ora",
        "bigint_tambah=111111111011111111100",
        "bigint_kali=999999998000000001",
        "bigint_bandhing=-1",
        "kombinatorik=10:20:6:6",
    ] {
        assert!(out.contains(want), "ora ketemu '{want}' ing:\n{out}");
    }
}

#[test]
fn encoding_data_and_html() {
    let out = assert_run(
        r#"gawe "std/encoding/base58.amb" minangka b58;
gawe "std/data/ini.amb" minangka ini;
gawe "std/net/html.amb" minangka html;
gawe "std/net/http.amb" minangka http;

muwani bytes = [0, 0, 1, 2, 3, 255];
muwani enc = b58.encode(bytes);
omong("base58=" + enc);
omong("base58_balik=" + gabung(b58.decode(enc), ","));

muwani cfg = ini.parse("[umum]\njeneng = Amba\n\n[db]\nport = 5432\n");
omong("ini=" + cfg["umum"]["jeneng"] + ":" + ini.jupuk(cfg, "db", "port") + ":" + (ini.jupuk(cfg, "db", "user", "gawan") as teks));

muwani kaca = "<html><head><title>Halo &amp; Dunia</title><style>x{}</style></head><body><a href='https://a.test/x'>A</a><a href=\"https://b.test/y\">B</a><p>teks <b>ketok</b></p></body></html>";
omong("html=" + html.judul(kaca) + "|" + dawa(html.pranala(kaca)) + "|" + html.teks_ketok(kaca));
omong("html_pranala=" + gabung(html.pranala(kaca), " "));
omong("kutip=" + http.kutip_shell("a'b c"));
"#,
    );
    for want in [
        "base58=112VfYr",
        "base58_balik=0,0,1,2,3,255",
        "ini=Amba:5432:gawan",
        "html=Halo & Dunia|2|Halo & DuniaABteks ketok",
        "html_pranala=https://a.test/x https://b.test/y",
    ] {
        assert!(out.contains(want), "ora ketemu '{want}' ing:\n{out}");
    }
    assert!(out.contains("kutip='a'\\''b c'"), "kutipan shell salah:\n{out}");
}

#[test]
fn algorithms_backtracking_and_bits() {
    let out = assert_run(
        r#"gawe "std/algo/dijkstra.amb" minangka dj;
gawe "std/algo/backtracking.amb" minangka bt;
gawe "std/algo/bit.amb" minangka bit;

muwani g = {a: {b: 2, c: 5}, b: {c: 1, d: 4}, c: {d: 1}};
muwani j = dj.jarak(g, "a");
omong("dijkstra=" + j["a"] + "," + j["b"] + "," + j["c"] + "," + j["d"]);
omong("ratu=" + bt.jumlah_ratu(4) + "," + bt.jumlah_ratu(6));
omong("bit=" + bit.cacah_bit(123) + "," + bit.pasang(0, 3) + "," + (bit.gagas(8, 3) as teks) + "," + bit.daya_loro_ndhuwur(9) + "," + (bit.iku_daya_loro(16) as teks));
"#,
    );
    for want in ["dijkstra=0,2,3,4", "ratu=2,4", "bit=6,8,iyo,16,iyo"] {
        assert!(out.contains(want), "ora ketemu '{want}' ing:\n{out}");
    }
}

#[test]
fn io_buffer_tempfile_and_terminal() {
    let out = assert_run(
        r#"gawe "std/io/buffer.amb" minangka buf;
gawe "std/io/tempfile.amb" minangka tmp;
gawe "std/system/terminal.amb" minangka term;

muwani b = anyar buf.Buffer();
b.tambah("ha").tambah("lo").tambah(3);
omong("buffer=" + b.teks() + ":" + b.dawa());
b.kosongake();
omong("buffer_kosong=" + b.dawa());

muwani f = tmp.tulis_sauntara("isi sauntara", "tes");
omong("temp=" + (ana_berkas(f) as teks) + ":" + waca_berkas(f));
omong("temp_resik=" + (tmp.resik(f) as teks) + ":" + (ana_berkas(f) as teks));

omong("warna=" + (term.abang("ABANG") == "\x1b[31mABANG\x1b[0m" as teks));
"#,
    );
    for want in [
        "buffer=halo3:5",
        "buffer_kosong=0",
        "temp=iyo:isi sauntara",
        "temp_resik=iyo:ora",
        "warna=iyo",
    ] {
        assert!(out.contains(want), "ora ketemu '{want}' ing:\n{out}");
    }
}

#[test]
fn semicolons_are_optional() {
    let out = assert_run(
        r#"gawe pinggih(n: angka): angka {
    muwani asil = n * 2
    balek asil
}
muwani x = pinggih(21)
nek x > 40 {
    omong("gedhe " + x)
} nekora {
    omong("cilik")
}
muwani xs = [3, 1, 2]
urut(xs)
coli v ing xs {
    omong(v)
}
"#,
    );
    assert!(out.contains("gedhe 42"), "{out}");
    assert!(out.contains("1\n2\n3"), "{out}");
}

#[test]
fn ordered_map_and_bench_helpers() {
    let out = assert_run(
        r#"gawe "std/collections/ordered_map.amb" minangka om;
gawe "std/testing/bench.amb" minangka bn;
muwani m = anyar om.OrderedMap();
m.setel("b", 2).setel("a", 1).setel("c", 3);
m.setel("b", 20);
omong("kunci=" + gabung(m.kabeh_kunci(), ","));
omong("nilai=" + gabung(m.kabeh_nilai(), ","));
omong("jupuk=" + m.jupuk("b") + " ana=" + (m.ana("z") as teks));
omong("buang=" + (m.buang("a") as teks) + " dawa=" + m.dawa());
muwani w = bn.saiki();
omong("bench=" + ((bn.durasi(w) >= 0) as teks));
"#,
    );
    for want in [
        "kunci=a,b,c",
        "nilai=1,20,3",
        "jupuk=20 ana=ora",
        "buang=iyo dawa=2",
        "bench=iyo",
    ] {
        assert!(out.contains(want), "ora ketemu '{want}' ing:\n{out}");
    }
}

#[test]
fn matrix_ext_and_platform() {
    let out = assert_run(
        r#"gawe "std/math/matrix_ext.amb" minangka mx;
gawe "std/system/platform.amb" minangka pf;
muwani m = [[1, 2], [3, 4]];
omong("det=" + mx.determinan(m) + " jejak=" + mx.jejak(m));
muwani inv = mx.invers(m);
omong("inv=" + inv[0][0] + "," + inv[0][1] + "," + inv[1][0] + "," + inv[1][1]);
omong("os=" + pf.os() + " sep=" + pf.separator() + " path=" + pf.path("a", "b"));
"#,
    );
    for want in ["det=-2.0 jejak=5", "inv=-2.0,1.0,1.5,-0.5", "os=linux sep=/ path=a/b"] {
        assert!(out.contains(want), "ora ketemu '{want}' ing:\n{out}");
    }
}

#[test]
fn async_allocations_are_thread_safe() {
    let out = assert_run(
        r#"barengan gawe kerja(n: angka): angka {
    muwani xs = [];
    coli i ing 0..200 {
        dorong(xs, "${n}:${i}");
    }
    muwani acak = acak_rentang(0, 10);
    balek n * 2 + (acak - acak);
}
muwani daftar = [];
coli i ing 0..20 {
    dorong(daftar, kerja(i));
}
muwani total = 0;
coli p ing daftar {
    total += enteni p;
}
omong("total=" + total);
"#,
    );
    assert!(out.contains("total=380"), "{out}");
}

#[test]
fn utf8_xml_and_yaml_libraries() {
    let out = assert_run(
        r#"gawe "std/encoding/utf8.amb" minangka u8;
gawe "std/data/xml.amb" minangka xml;
gawe "std/data/yaml_lite.amb" minangka yaml;

muwani s = "aé漢😀";
omong("utf8=" + u8.cacah_karakter(s) + ":" + gabung(u8.kode_titik(s), ",") + ":" + u8.potong(s, 2) + ":" + (u8.saka_kode_titik(u8.kode_titik(s)) == s as teks));

muwani doc = xml.parse("<toko><item id=\"1\">Apel</item><item id='2'><![CDATA[Jeruk <seger>]]></item></toko>");
muwani items = xml.jupuk_anak(doc, "item");
omong("xml=" + doc.jeneng + ":" + dawa(items) + ":" + xml.teks_kabeh(items[0]) + ":" + items[1].atribut["id"] + ":" + xml.teks_kabeh(items[1]));

muwani data = yaml.parse("jeneng: Amba\nkutha:\n  - Semarang\n  - Solo\nalamat:\n  dalan: Pandanaran\n");
omong("yaml=" + data["jeneng"] + ":" + gabung(data["kutha"], ",") + ":" + data["alamat"]["dalan"]);
"#,
    );
    for want in [
        "utf8=4:97,233,28450,128512:aé:iyo",
        "xml=toko:2:Apel:2:Jeruk <seger>",
        "yaml=Amba:Semarang,Solo:Pandanaran",
    ] {
        assert!(out.contains(want), "ora ketemu '{want}' ing:\n{out}");
    }
}

#[test]
fn sha256_and_hmac_match_known_vectors() {
    let out = assert_run(
        r#"gawe "std/crypto/sha256.amb" minangka sha;
omong("kosong=" + sha.sha256(""));
omong("abc=" + sha.sha256("abc"));
omong("rubah=" + sha.sha256("The quick brown fox jumps over the lazy dog"));
omong("hmac=" + sha.hmac("key", "The quick brown fox jumps over the lazy dog"));
"#,
    );
    for want in [
        "kosong=e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855",
        "abc=ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad",
        "rubah=d7a8fbb307d7809469ca9abcb0082e4f8d5651e46d3cdb762d02d0bf37c9e592",
        "hmac=f7bc83f430538424b13298e6aa6fb143ef4d59a14946175997479dbc2d1a3cd8",
    ] {
        assert!(out.contains(want), "ora ketemu '{want}' ing:\n{out}");
    }
}

#[test]
fn higher_order_array_helpers() {
    let out = assert_run(
        r#"gawe "std/collections/array.amb" minangka a;
omong(gabung(a.peta([1, 2, 3], gawe (x: angka): angka { balek x * 2; }), ","));
omong(gabung(a.saring([1, 2, 3, 4], gawe (x: angka): logika { balek x % 2 == 0; }), ","));
omong(a.lipat([1, 2, 3, 4], 0, gawe (acc: angka, x: angka): angka { balek acc + x; }));
"#,
    );
    assert_eq!(out, "2,4,6\n2,4\n10\n");
}
