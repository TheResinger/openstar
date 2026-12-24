// A movie's picture in its window: the client's `Shaders/BinkPS` (the planes to colour), drawn where the picture goes,
// and `Shaders/UIOverlayMaskPS` (that under the window's overlay, cut out by its mask) in one pass. The client draws the
// first into a texture of the window's size, clear where the picture is not, and the second over that;
// `spec/rules/movies.md` §3.
// Vertex layout as in ui.wgsl.

struct Push {
    screen: vec2<f32>,
    // Bits: 1 there is an overlay, 2 there is a mask, 4 the planes span the whole range of a byte.
    kind: u32,
    pad: u32,
    // Where the picture goes in the window: left, top, right, bottom in the window's pixels.
    picture: vec4<f32>,
};
var<immediate> pc: Push;

@group(0) @binding(0) var overlay: texture_2d<f32>;
@group(0) @binding(1) var samp: sampler;
@group(0) @binding(2) var mask: texture_2d<f32>;

@group(1) @binding(0) var luma: texture_2d<f32>;
@group(1) @binding(1) var chroma_r: texture_2d<f32>;
@group(1) @binding(2) var chroma_b: texture_2d<f32>;

struct VsOut {
    @builtin(position) pos: vec4<f32>,
    // The place in the window, in its pixels.
    @location(0) at: vec2<f32>,
    @location(1) color: vec4<f32>,
    // The window's size.
    @location(2) @interpolate(flat) size: vec2<f32>,
};

@vertex
fn vs_main(
    @location(0) pos: vec2<f32>,
    @location(1) uv: vec2<f32>,
    @location(2) color: vec4<f32>,
    @location(3) tile: vec4<f32>,
) -> VsOut {
    var o: VsOut;
    let ndc = pos / pc.screen * 2.0 - vec2<f32>(1.0, 1.0);
    o.pos = vec4<f32>(ndc.x, -ndc.y, 0.0, 1.0);
    o.at = uv;
    o.color = color;
    o.size = tile.xy;
    return o;
}

// BinkPS.ps_4_0.sho, variant 0, with the constants FUN_140002ed0 gives it. `at` goes from 0 to 1 over the picture.
fn picture(at: vec2<f32>) -> vec3<f32> {
    // The client leaves out the last line of the luma, and the half of one of the chroma that goes with it.
    let size = vec2<f32>(textureDimensions(luma));
    let shown = vec2<f32>(size.x, size.y - 1.0);
    let in_luma = at * shown / size;
    let in_chroma = at * shown * 0.5 / vec2<f32>(textureDimensions(chroma_r));
    let y = textureSampleLevel(luma, samp, in_luma, 0.0).r;
    let r = textureSampleLevel(chroma_r, samp, in_chroma, 0.0).r;
    let b = textureSampleLevel(chroma_b, samp, in_chroma, 0.0).r;
    if ((pc.kind & 4u) != 0u) {
        return r * vec3<f32>(1.402, -0.71414, 0.0) + b * vec3<f32>(0.0, -0.34414, 1.772)
            + vec3<f32>(-0.703749, 0.53121507, -0.8894745) + y;
    }
    return r * vec3<f32>(1.5957947, -0.8134766, 0.0) + b * vec3<f32>(0.0, -0.39144897, 2.0178223)
        + vec3<f32>(-0.8740694, 0.53178233, -1.0859107) + y * 1.1641235;
}

@fragment
fn fs_main(i: VsOut) -> @location(0) vec4<f32> {
    // What the client has in the window's texture.
    var movie = vec4<f32>(0.0);
    if (all(i.at >= pc.picture.xy) && all(i.at < pc.picture.zw)) {
        let rgb = picture((i.at - pc.picture.xy) / (pc.picture.zw - pc.picture.xy));
        movie = vec4<f32>(clamp(rgb, vec3<f32>(0.0), vec3<f32>(1.0)), 1.0);
    }
    // UIOverlayMaskPS.ps_4_0.sho.
    var alpha = clamp(dot(movie.rgb, vec3<f32>(0.2126, 0.7152, 0.0722)) * 4.0, 0.0, 1.0);
    if (movie.a >= 1.0) {
        alpha = movie.a;
    }
    let over = i.at / i.size;
    if ((pc.kind & 2u) != 0u) {
        alpha *= textureSampleLevel(mask, samp, over, 0.0).a;
    }
    var rgb = movie.rgb;
    if ((pc.kind & 1u) != 0u) {
        let o = textureSampleLevel(overlay, samp, over, 0.0);
        rgb = mix(rgb, o.rgb, o.a);
    }
    let c = vec4<f32>(rgb, alpha) * i.color;
    return vec4<f32>(c.rgb * c.a, c.a);
}
