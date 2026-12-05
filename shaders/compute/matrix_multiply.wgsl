// Perkalian matriks: C[m x n] = A[m x k] * B[k x n]
struct Dims {
    m: u32,
    n: u32,
    k: u32,
    _pad: u32,
};

@group(0) @binding(0) var<uniform> dims: Dims;
@group(0) @binding(1) var<storage, read> a: array<f32>;
@group(0) @binding(2) var<storage, read> b: array<f32>;
@group(0) @binding(3) var<storage, read_write> c: array<f32>;

@compute @workgroup_size(8, 8)
fn main(@builtin(global_invocation_id) gid: vec3<u32>) {
    let row = gid.y;
    let col = gid.x;
    if (row >= dims.m || col >= dims.n) {
        return;
    }
    var total = 0.0;
    var t = 0u;
    while (t < dims.k) {
        total += a[row * dims.k + t] * b[t * dims.n + col];
        t += 1u;
    }
    c[row * dims.n + col] = total;
}
