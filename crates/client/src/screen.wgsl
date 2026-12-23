// A texture over the whole frame (see `scene/screen_pass.rs`): the client's `SimplePS`, variant 1, whose vertex
// colour is white at the effect's opacity (`FUN_1403ead20`, `spec/rules/full-screen-effects.md` §4).

struct Push {
    opacity: f32,
};

var<immediate> pc: Push;
@group(0) @binding(0) var picture: texture_2d<f32>;
@group(0) @binding(1) var samp: sampler;

struct VsOut {
    @builtin(position) position: vec4<f32>,
    @location(0) uv: vec2<f32>,
};

@vertex
fn vs_screen(@builtin(vertex_index) v: u32) -> VsOut {
    let uv = vec2<f32>(f32((v << 1u) & 2u), f32(v & 2u));
    return VsOut(vec4<f32>(uv.x * 2.0 - 1.0, 1.0 - uv.y * 2.0, 0.0, 1.0), uv);
}

@fragment
fn fs_screen(in: VsOut) -> @location(0) vec4<f32> {
    let c = textureSample(picture, samp, in.uv);
    return vec4<f32>(c.rgb, c.a * pc.opacity);
}
