// Window-system (openstar-ui) quads: screen-pixel positions, one texture per
// draw, straight-alpha colour, multiplied by its alpha on the way out. Glyph-atlas
// draws sample an R8 coverage texture (kind 1), a costume window's draw the texture its
// model was rendered into, whose colour is multiplied already (kind 2, or 3 with a mask),
// everything else an RGBA8 texture (kind 0). What a minimap's mask cuts out samples that too, by the pixel.
// Vertex layout must match `UiVertex` in ui_render.rs.

struct Push {
    screen: vec2<f32>,
    kind: u32,
    // Kinds 0 and 1: 1 when the alpha of `mask`, stretched over `mask_rect` (corner and size in pixels), cuts it out.
    masked: u32,
    mask_rect: vec4<f32>,
};
var<immediate> pc: Push;

@group(0) @binding(0) var tex: texture_2d<f32>;
@group(0) @binding(1) var samp: sampler;
// Kind 3 and masked draws: its alpha cuts the texture out.
@group(0) @binding(2) var mask: texture_2d<f32>;

struct VsIn {
    @location(0) pos: vec2<f32>,
    @location(1) uv: vec2<f32>,
    @location(2) color: vec4<f32>,
    // The part of the texture that repeats, corner and size in UV; size 0 for none.
    // Kind 3: the part of the mask that covers the window.
    @location(3) tile: vec4<f32>,
    // How much of the texel's colour is kept.
    @location(4) saturation: f32,
};

struct VsOut {
    @builtin(position) pos: vec4<f32>,
    @location(0) uv: vec2<f32>,
    @location(1) color: vec4<f32>,
    @location(2) @interpolate(flat) tile: vec4<f32>,
    @location(3) @interpolate(flat) saturation: f32,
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
    o.saturation = v.saturation;
    return o;
}

@fragment
fn fs_main(i: VsOut) -> @location(0) vec4<f32> {
    if (pc.kind >= 2u) {
        var a = i.color.a;
        if (pc.kind == 3u) {
            a *= textureSampleLevel(mask, samp, i.tile.xy + i.uv * i.tile.zw, 0.0).a;
        }
        return textureSampleLevel(tex, samp, i.uv, 0.0) * vec4<f32>(i.color.rgb, 1.0) * a;
    }
    var uv = i.uv;
    if (i.tile.z > 0.0 && i.tile.w > 0.0) {
        // Half a texel inside the tile, so filtering does not take in its neighbours.
        let half_texel = 0.5 / vec2<f32>(textureDimensions(tex));
        let p = fract((uv - i.tile.xy) / i.tile.zw) * i.tile.zw;
        uv = i.tile.xy + max(min(p, i.tile.zw - half_texel), half_texel);
    }
    // The textures have one mip level.
    let t = textureSampleLevel(tex, samp, uv, 0.0);
    // The client's SpritePS: the texel against its luminance, then the tint.
    let grey = vec3<f32>(dot(t.rgb, vec3<f32>(0.2125, 0.7154, 0.0721)));
    var c = i.color * vec4<f32>(mix(grey, t.rgb, i.saturation), t.a);
    if (pc.kind == 1u) {
        c = vec4<f32>(i.color.rgb, i.color.a * t.r);
    }
    if (pc.masked == 1u) {
        c.a *= textureSampleLevel(mask, samp, (i.pos.xy - pc.mask_rect.xy) / pc.mask_rect.zw, 0.0).a;
    }
    return vec4<f32>(c.rgb * c.a, c.a);
}
