// Digenerasikake dening ambalang emit-wgsl.
// Saben fungsi dadi entry point @compute; input n nilai per invocation.

@group(0) @binding(0) var<storage, read> ambalang_in_tambah: array<i32>;
@group(0) @binding(1) var<storage, read_write> ambalang_out_tambah: array<i32>;
@group(0) @binding(2) var<storage, read> ambalang_in_hipotenusa: array<f32>;
@group(0) @binding(3) var<storage, read_write> ambalang_out_hipotenusa: array<f32>;
@group(0) @binding(4) var<storage, read> ambalang_in_jumlah_kuadrat_maks: array<i32>;
@group(0) @binding(5) var<storage, read_write> ambalang_out_jumlah_kuadrat_maks: array<i32>;

fn ambalang_tambah(v_a: i32, v_b: i32) -> i32 {
    return (v_a + v_b);
}

fn ambalang_hipotenusa(v_a: f32, v_b: f32) -> f32 {
    return pow(((v_a * v_a) + (v_b * v_b)), 0.5);
}

fn ambalang_jumlah_kuadrat_maks(v_x: i32, v_batas: i32) -> i32 {
    var v_hasil: i32 = 0;
    var v_i: i32 = 0;
    while ((v_i < v_batas)) {
        v_hasil = (v_hasil + (v_x * v_x));
        v_i = (v_i + 1);
    }
    return v_hasil;
}

@compute @workgroup_size(1)
fn ambalang_tambah_main(@builtin(global_invocation_id) gid: vec3<u32>) {
    let index = gid.x;
    let base = index * 2u;
    ambalang_out_tambah[index] = ambalang_tambah(ambalang_in_tambah[base + 0u], ambalang_in_tambah[base + 1u]);
}

@compute @workgroup_size(1)
fn ambalang_hipotenusa_main(@builtin(global_invocation_id) gid: vec3<u32>) {
    let index = gid.x;
    let base = index * 2u;
    ambalang_out_hipotenusa[index] = ambalang_hipotenusa(ambalang_in_hipotenusa[base + 0u], ambalang_in_hipotenusa[base + 1u]);
}

@compute @workgroup_size(1)
fn ambalang_jumlah_kuadrat_maks_main(@builtin(global_invocation_id) gid: vec3<u32>) {
    let index = gid.x;
    let base = index * 2u;
    ambalang_out_jumlah_kuadrat_maks[index] = ambalang_jumlah_kuadrat_maks(ambalang_in_jumlah_kuadrat_maks[base + 0u], ambalang_in_jumlah_kuadrat_maks[base + 1u]);
}

