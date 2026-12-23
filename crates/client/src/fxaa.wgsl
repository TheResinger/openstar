// The client's edge smoothing (`FxaaPS.sho`, `FUN_14025a590`) and the plain copy it stretches a smaller frame with
// (`SimplePS` #1), over the graded frame: spec/rules/post-process.md §5. The six presets are six variants of one
// shader there; here they are its constants (post.rs `FXAA_PRESETS`). `vs_main` is post.wgsl's.

struct Smooth {
    // One texel of the frame, as a share of it.
    texel: vec2<f32>,
    pad: vec2<f32>,
    // Least contrast as a share of the brightest, least contrast, most blur, 1 to blur over nine texels (five without).
    edge: vec4<f32>,
    // The search along the edge: its first step and the others, in texels, and how many there are.
    search: vec4<f32>,
    rest: vec4<f32>,
};
var<immediate> pc: Smooth;

@group(0) @binding(0) var frame: texture_2d<f32>;
@group(0) @binding(5) var samp: sampler;

struct FsIn {
    @builtin(position) pos: vec4<f32>,
    @location(0) uv: vec2<f32>,
};

fn at(uv: vec2<f32>) -> vec3<f32> {
    return textureSampleLevel(frame, samp, uv, 0.0).rgb;
}

// The brightness the shader compares, of red and green alone.
fn luma(c: vec3<f32>) -> f32 {
    return c.g * 1.963211 + c.r;
}

@fragment
fn fs_copy(i: FsIn) -> @location(0) vec4<f32> {
    return textureSampleLevel(frame, samp, i.uv, 0.0);
}

@fragment
fn fs_fxaa(i: FsIn) -> @location(0) vec4<f32> {
    let t = pc.texel;
    let here = textureSampleLevel(frame, samp, i.uv, 0.0);
    let up = at(i.uv - vec2<f32>(0.0, t.y));
    let left = at(i.uv - vec2<f32>(t.x, 0.0));
    let right = at(i.uv + vec2<f32>(t.x, 0.0));
    let down = at(i.uv + vec2<f32>(0.0, t.y));
    let m = luma(here.rgb);
    let u = luma(up);
    let l = luma(left);
    let r = luma(right);
    let d = luma(down);
    let brightest = max(max(max(u, l), max(r, d)), m);
    let range = brightest - min(min(min(u, l), min(r, d)), m);
    if range < max(brightest * pc.edge.x, pc.edge.y) {
        return here;
    }

    // How far the texel stands out from its four neighbours, to be blurred by.
    let out = max(abs((u + l + r + d) * 0.25 - m) / range - 0.25, 0.0);
    let blur = min(out * 1.333333, pc.edge.z);

    let up_left = at(i.uv - t);
    let up_right = at(i.uv + vec2<f32>(t.x, -t.y));
    let down_left = at(i.uv + vec2<f32>(-t.x, t.y));
    let down_right = at(i.uv + t);
    var mean = up + left + here.rgb + right + down;
    if pc.edge.w > 0.0 {
        mean = (mean + up_left + up_right + down_left + down_right) * 0.111111;
    } else {
        mean = mean * 0.2;
    }

    // Whether the edge runs across or down.
    let ul = luma(up_left);
    let ur = luma(up_right);
    let dl = luma(down_left);
    let dr = luma(down_right);
    let vertical = abs(ul * 0.25 - u * 0.5 + ur * 0.25) + abs(l * 0.5 - m + r * 0.5)
        + abs(dl * 0.25 - d * 0.5 + dr * 0.25);
    let horizontal = abs(ul * 0.25 - l * 0.5 + dl * 0.25) + abs(u * 0.5 - m + d * 0.5)
        + abs(ur * 0.25 - r * 0.5 + dr * 0.25);
    let across = horizontal >= vertical;

    // The side of the texel with the larger step, and the brightness between the two there.
    let a = select(l, u, across);
    let b = select(r, d, across);
    let first = abs(a - m) >= abs(b - m);
    let between = select(b + m, a + m, first) * 0.5;
    let enough = select(abs(b - m), abs(a - m), first) * 0.25;
    var side = select(t.x, t.y, across);
    if first {
        side = -side;
    }

    // Both ways along the edge until the brightness leaves that of the edge.
    let base = i.uv + select(vec2<f32>(side * 0.5, 0.0), vec2<f32>(0.0, side * 0.5), across);
    let along = select(vec2<f32>(0.0, t.y), vec2<f32>(t.x, 0.0), across);
    var back = base - along * pc.search.x;
    var forth = base + along * pc.search.x;
    var back_luma = between;
    var forth_luma = between;
    var back_done = false;
    var forth_done = false;
    for (var n = 0; n < i32(pc.search.z); n++) {
        if !back_done {
            back_luma = luma(at(back));
        }
        if !forth_done {
            forth_luma = luma(at(forth));
        }
        back_done = back_done || abs(back_luma - between) >= enough;
        forth_done = forth_done || abs(forth_luma - between) >= enough;
        if back_done && forth_done {
            break;
        }
        if !back_done {
            back -= along * pc.search.y;
        }
        if !forth_done {
            forth += along * pc.search.y;
        }
    }

    // The nearer end says how far over the edge to read, if the texel is on the side the edge turns from there.
    let to_back = select(i.uv.y - back.y, i.uv.x - back.x, across);
    let to_forth = select(forth.y - i.uv.y, forth.x - i.uv.x, across);
    let end = select(forth_luma, back_luma, to_back < to_forth);
    if (m - between < 0.0) == (end - between < 0.0) {
        side = 0.0;
    }
    let shift = (0.5 - min(to_back, to_forth) / (to_back + to_forth)) * side;
    let edge = at(i.uv + select(vec2<f32>(shift, 0.0), vec2<f32>(0.0, shift), across));
    return vec4<f32>((mean - edge) * blur + edge, here.a);
}
