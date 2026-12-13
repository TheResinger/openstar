// Window-system (openstar-ui) quads: screen-pixel positions, one texture per
// draw, straight-alpha colour. Glyph-atlas draws sample an R8 coverage
// texture (`alpha_only`), everything else an RGBA8 texture.
// Vertex layout must match `UiVertex` in ui_render.rs.

struct Push {
    screen: vec2<f32>,
    alpha_only: u32,
    pad: u32,
};
var<immediate> pc: Push;

@group(0) @binding(0) var tex: texture_2d<f32>;
@group(0) @binding(1) var samp: sampler;

struct VsIn {
    @location(0) pos: vec2<f32>,
    @location(1) uv: vec2<f32>,
    @location(2) color: vec4<f32>,
};

struct VsOut {
    @builtin(position) pos: vec4<f32>,
    @location(0) uv: vec2<f32>,
    @location(1) color: vec4<f32>,
};

@vertex
fn vs_main(v: VsIn) -> VsOut {
    var o: VsOut;
    // WGSL clip space is y-up (naga's SPIR-V writer flips y for Vulkan), so
    // the top-left pixel (0, 0) maps to (-1, +1).
    let ndc = v.pos / pc.screen * 2.0 - vec2<f32>(1.0, 1.0);
    o.pos = vec4<f32>(ndc.x, -ndc.y, 0.0, 1.0);
    o.uv = v.uv;
    o.color = v.color;
    return o;
}

@fragment
fn fs_main(i: VsOut) -> @location(0) vec4<f32> {
    let t = textureSample(tex, samp, i.uv);
    if (pc.alpha_only == 1u) {
        return vec4<f32>(i.color.rgb, i.color.a * t.r);
    }
    return i.color * t;
}
