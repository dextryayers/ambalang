// Vertex dasar: posisi 3D diproyeksikan dengan matriks MVP.
struct Camera {
    mvp: mat4x4<f32>,
};

struct VsOut {
    @builtin(position) position: vec4<f32>,
    @location(0) color: vec3<f32>,
};

@group(0) @binding(0) var<uniform> camera: Camera;

@vertex
fn vs_main(
    @location(0) pos: vec3<f32>,
    @location(1) color: vec3<f32>,
) -> VsOut {
    var out: VsOut;
    out.position = camera.mvp * vec4<f32>(pos, 1.0);
    out.color = color;
    return out;
}
