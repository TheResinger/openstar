// The client's post chain (post.rs): bloom (Downsample1_2PS, BrightPassPS,
// GaussianBlurPS, AccPS) and the final grade (WorldPS). Each entry point
// follows the disassembled shader named in its comment. Every pass is one
// full-screen triangle.

struct Push {
    // Blur: one source texel, along the blur direction.
    step: vec2<f32>,
    pad: vec2<f32>,
    // Bright: (threshold, power, -, -). Blur: (centre weight, scale, -, -).
    // Acc: (intensity, -, -, -). Final: (saturation, contrast, brightness, exponent).
    a: vec4<f32>,
    // Blur: tap offsets in texels. Final: (tint rgb, gamma).
    b: vec4<f32>,
    // Blur: tap weights. Final: (contrast pivot rgb, -).
    c: vec4<f32>,
};
var<immediate> pc: Push;

@group(0) @binding(0) var t0: texture_2d<f32>;
@group(0) @binding(1) var t1: texture_2d<f32>;
@group(0) @binding(2) var t2: texture_2d<f32>;
@group(0) @binding(3) var t3: texture_2d<f32>;
@group(0) @binding(4) var t4: texture_2d<f32>;
@group(0) @binding(5) var samp: sampler;

struct VsOut {
    @builtin(position) pos: vec4<f32>,
    @location(0) uv: vec2<f32>,
};

@vertex
fn vs_main(@builtin(vertex_index) i: u32) -> VsOut {
    // (-1,-1), (3,-1), (-1,3): covers the target. WGSL clip space is y-up,
    // so uv (0,0), the image's first row, is at clip y = +1.
    let p = vec2<f32>(f32((i << 1u) & 2u), f32(i & 2u)) * 2.0 - 1.0;
    var o: VsOut;
    o.pos = vec4<f32>(p, 0.0, 1.0);
    o.uv = vec2<f32>(p.x + 1.0, 1.0 - p.y) * 0.5;
    return o;
}

// The RGBM-like encode shared by Downsample1_2PS #1 and BrightPassPS: the
// largest channel (at least 1, at most 4) divides the colour and its excess
// over 1 goes to alpha.
fn encode(c: vec3<f32>) -> vec4<f32> {
    let m = min(max(max(c.r, 1.0), max(c.g, c.b)), 4.0);
    return vec4<f32>(clamp(c / m, vec3<f32>(0.0), vec3<f32>(1.0)), clamp((m - 1.0) / 3.0, 0.0, 1.0));
}

// Downsample1_2PS #1: the scene at half size, encoded.
@fragment
fn fs_down_encode(i: VsOut) -> @location(0) vec4<f32> {
    return encode(textureSample(t0, samp, i.uv).rgb);
}

// Downsample1_2PS #0: colour only; alpha is written 0.
@fragment
fn fs_down(i: VsOut) -> @location(0) vec4<f32> {
    return vec4<f32>(textureSample(t0, samp, i.uv).rgb, 0.0);
}

// BrightPassPS #3 (#0..#2 are it with power 1 and/or threshold 0): decode,
// 4·(x/4)^power − threshold, encode.
@fragment
fn fs_bright(i: VsOut) -> @location(0) vec4<f32> {
    let t = textureSample(t0, samp, i.uv);
    let c = t.rgb * (t.a * 3.0 + 1.0);
    let p = pow(abs(c * 0.25), vec3<f32>(pc.a.y)) * 4.0 - pc.a.x;
    return encode(p);
}

// GaussianBlurPS: a centre tap plus three symmetric bilinear pairs along
// `step`, scaled by the draw's vertex colour (pc.a.y).
@fragment
fn fs_blur(i: VsOut) -> @location(0) vec4<f32> {
    var sum = textureSample(t0, samp, i.uv) * pc.a.x;
    for (var k = 0u; k < 3u; k++) {
        let d = pc.step * pc.b[k];
        sum += (textureSample(t0, samp, i.uv - d) + textureSample(t0, samp, i.uv + d)) * pc.c[k];
    }
    return sum * pc.a.y;
}

// AccPS: the mean of the five blurred levels × the bloom intensity.
@fragment
fn fs_acc(i: VsOut) -> @location(0) vec4<f32> {
    let s = textureSample(t0, samp, i.uv) + textureSample(t1, samp, i.uv) + textureSample(t2, samp, i.uv)
        + textureSample(t3, samp, i.uv) + textureSample(t4, samp, i.uv);
    return s * 0.2 * pc.a.x;
}

// scene^exponent + bloom, then saturation, contrast and brightness.
fn grade(scene: vec3<f32>, uv: vec2<f32>) -> vec3<f32> {
    var x = pow(abs(scene), vec3<f32>(pc.a.w)) + textureSample(t1, samp, uv).rgb;
    let luma = dot(x, vec3<f32>(0.2125, 0.7154, 0.0721));
    let grey = luma * pc.b.rgb;
    x = pc.a.x * (x - grey) + grey;
    x = pc.a.y * (x - pc.c.rgb) + pc.c.rgb;
    return x * pc.a.z;
}

// WorldPS #0: the grade and the gamma.
@fragment
fn fs_final(i: VsOut) -> @location(0) vec4<f32> {
    let scene = textureSample(t0, samp, i.uv);
    return vec4<f32>(pow(abs(grade(scene.rgb, i.uv)), vec3<f32>(pc.b.w)), scene.a);
}

// The skies' colour correction, 16 texels a side.
@group(1) @binding(0) var color_lut: texture_3d<f32>;

// WorldPS #1: the graded colour looked up in the cube, between its outer texels' centres, before the gamma.
@fragment
fn fs_final_corrected(i: VsOut) -> @location(0) vec4<f32> {
    let scene = textureSample(t0, samp, i.uv);
    let x = textureSampleLevel(color_lut, samp, grade(scene.rgb, i.uv) * 0.9375 + 0.03125, 0.0).rgb;
    return vec4<f32>(pow(abs(x), vec3<f32>(pc.b.w)), scene.a);
}
