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
    // The part of the texture that repeats, corner and size in UV; size 0 for none.
    @location(3) tile: vec4<f32>,
};

struct VsOut {
    @builtin(position) pos: vec4<f32>,
    @location(0) uv: vec2<f32>,
    @location(1) color: vec4<f32>,
    @location(2) @interpolate(flat) tile: vec4<f32>,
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
    o.tile = v.tile;
    return o;
}

@fragment
fn fs_main(i: VsOut) -> @location(0) vec4<f32> {
    var uv = i.uv;
    if (i.tile.z > 0.0 && i.tile.w > 0.0) {
        // Half a texel inside the tile, so filtering does not take in its neighbours.
        let half_texel = 0.5 / vec2<f32>(textureDimensions(tex));
        let p = fract((uv - i.tile.xy) / i.tile.zw) * i.tile.zw;
        uv = i.tile.xy + max(min(p, i.tile.zw - half_texel), half_texel);
    }
    // The textures have one mip level.
    let t = textureSampleLevel(tex, samp, uv, 0.0);
    if (pc.alpha_only == 1u) {
        return vec4<f32>(i.color.rgb, i.color.a * t.r);
    }
    return i.color * t;
}
