// The ground telegraphs, as the client draws them (see `scene/telegraphs.rs`): `TelegraphPS` draws each volume's
// box into a mask, rebuilding the ground's position from the depth, and `TelegraphColorPS` colours the mask and
// outlines it. Comments name the two shaders' steps. The rest is ours: `fs_keep` and `fs_cut` take the units out of the
// picture that makes, where the client has them in its stencil, and `fs_lay` lays it over the frame.

struct Telegraph {
    // Box corners (-1..1) to clip space.
    clip: mat4x4<f32>,
    // View space to the shape's frame, and to the frame the wave runs in.
    shape: mat4x4<f32>,
    wave_frame: mat4x4<f32>,
    // 1 / radius²; w: 1 with a hole, else 0.
    inner: vec4<f32>,
    // 1 / radius².
    outer: vec4<f32>,
    // The box; w: the cosine of half the sector.
    half: vec4<f32>,
    // Scale x and z, offset, strength.
    wave: vec4<f32>,
    // The mask away from the wave and at its crest: one channel set.
    base: vec4<f32>,
    peak: vec4<f32>,
    // Seconds since it appeared, the edge's wobble, 1 for the reversed ramp, 1 for the active tiles.
    look: vec4<f32>,
};

struct Params {
    // tan(half fov) x and y, near, far.
    projection: vec4<f32>,
    // World up in view space.
    up: vec4<f32>,
    // Per mask channel.
    fill: vec4<f32>,
    outline: vec4<f32>,
    low: array<vec4<f32>, 4>,
    high: array<vec4<f32>, 4>,
    items: array<Telegraph>,
};

@group(0) @binding(0) var<storage, read> params: Params;
@group(0) @binding(1) var depth: texture_depth_2d;
@group(0) @binding(2) var mask: texture_2d<f32>;
@group(0) @binding(3) var repeat_sampler: sampler;
@group(0) @binding(4) var clamp_sampler: sampler;
@group(0) @binding(5) var tile0: texture_2d<f32>;
@group(0) @binding(6) var tile1: texture_2d<f32>;
@group(0) @binding(7) var active_tile0: texture_2d<f32>;
@group(0) @binding(8) var active_tile1: texture_2d<f32>;
@group(0) @binding(9) var ramp: texture_2d<f32>;
@group(0) @binding(10) var reversed_ramp: texture_2d<f32>;
@group(0) @binding(11) var gray_ramp: texture_2d<f32>;
// The telegraphs in colour, and the ground's depth where they are.
@group(0) @binding(12) var picture: texture_2d<f32>;
@group(0) @binding(13) var ground: texture_2d<f32>;

fn linear_depth(p: vec2<i32>) -> f32 {
    let size = vec2<i32>(textureDimensions(depth));
    let d = textureLoad(depth, clamp(p, vec2<i32>(0), size - 1), 0);
    let near = params.projection.z;
    let far = params.projection.w;
    return near * far / (far - d * (far - near));
}

// The view-space point (looking along -z) drawn at pixel `p`.
fn view_position(p: vec2<i32>) -> vec3<f32> {
    let size = vec2<f32>(textureDimensions(depth));
    let uv = (vec2<f32>(p) + 0.5) / size;
    let ndc = vec2<f32>(uv.x * 2.0 - 1.0, 1.0 - uv.y * 2.0);
    let z = linear_depth(p);
    return vec3<f32>(ndc * params.projection.xy * z, -z);
}

// ---- The mask ---------------------------------------------------------------

struct BoxOut {
    @builtin(position) position: vec4<f32>,
    @location(0) @interpolate(flat) item: u32,
};

@vertex
fn vs_box(@builtin(vertex_index) v: u32, @builtin(instance_index) i: u32) -> BoxOut {
    // Corner bits: x 1, y 2, z 4; counter-clockwise from outside.
    var corners = array<u32, 36>(
        1u, 3u, 7u, 1u, 7u, 5u,
        0u, 4u, 6u, 0u, 6u, 2u,
        2u, 6u, 7u, 2u, 7u, 3u,
        0u, 1u, 5u, 0u, 5u, 4u,
        4u, 5u, 7u, 4u, 7u, 6u,
        0u, 2u, 3u, 0u, 3u, 1u,
    );
    let c = corners[v];
    let p = vec3<f32>(f32(c & 1u), f32((c >> 1u) & 1u), f32((c >> 2u) & 1u)) * 2.0 - 1.0;
    var out: BoxOut;
    out.position = params.items[i].clip * vec4<f32>(p, 1.0);
    out.item = i;
    return out;
}

@fragment
fn fs_mask(in: BoxOut) -> @location(0) vec4<f32> {
    let i = in.item;
    let at = vec4<f32>(view_position(vec2<i32>(in.position.xy)), 1.0);
    let p = (params.items[i].shape * at).xyz;
    let w = (params.items[i].wave_frame * at).xyz;
    let half = params.items[i].half;
    let look = params.items[i].look;

    // Two tiles drift across each other; their colour shakes a highlighted one's edge, their alpha lights it.
    let uv0 = vec2<f32>((w.x - look.x) / 12.0, w.z / 12.0);
    let uv1 = vec2<f32>((w.x + look.x) / 16.0, w.z / 16.0);
    var tile: vec4<f32>;
    if (look.w > 0.5) {
        tile = textureSampleLevel(active_tile0, repeat_sampler, uv0, 0.0)
            * textureSampleLevel(active_tile1, repeat_sampler, uv1, 0.0);
    } else {
        tile = textureSampleLevel(tile0, repeat_sampler, uv0, 0.0) * textureSampleLevel(tile1, repeat_sampler, uv1, 0.0);
    }
    let q = p + sqrt(tile.rgb) * look.y - look.y * 0.5;

    let q2 = q * q;
    let inner = params.items[i].inner;
    let outer = params.items[i].outer;
    let facing = -q.z / max(length(q.xz), 1e-6);
    if (dot(q2, inner.xyz) < inner.w || dot(q2, outer.xyz) >= 1.0 || facing < half.w - 1e-5
        || any(abs(q) > half.xyz)) {
        discard;
    }

    let wave = params.items[i].wave;
    let u = length(w.xz * wave.xy) + wave.z;
    var r: f32;
    if (look.z > 0.5) {
        r = textureSampleLevel(reversed_ramp, clamp_sampler, vec2<f32>(u, 0.5), 0.0).x;
    } else {
        r = textureSampleLevel(ramp, clamp_sampler, vec2<f32>(u, 0.5), 0.0).x;
    }
    let crest = max(0.0, r * wave.w);
    let glow = tile.a * 0.5;
    let s = saturate(crest * crest * (1.0 - glow) + glow);
    return mix(params.items[i].base, params.items[i].peak, s);
}

// ---- The colour -------------------------------------------------------------

@vertex
fn vs_screen(@builtin(vertex_index) v: u32) -> @builtin(position) vec4<f32> {
    let p = vec2<f32>(f32((v << 1u) & 2u), f32(v & 2u));
    return vec4<f32>(p * 2.0 - 1.0, 0.0, 1.0);
}

fn mask_at(p: vec2<i32>) -> vec4<f32> {
    let size = vec2<i32>(textureDimensions(mask));
    return textureLoad(mask, clamp(p, vec2<i32>(0), size - 1), 0);
}

// The ground's normal. The client reads it from its G-buffer; here it comes from the depth, taking the neighbour
// nearer in depth on each axis so that a silhouette does not bend it.
fn normal_at(p: vec2<i32>) -> vec3<f32> {
    let c = view_position(p);
    let l = view_position(p - vec2<i32>(1, 0));
    let r = view_position(p + vec2<i32>(1, 0));
    let u = view_position(p - vec2<i32>(0, 1));
    let d = view_position(p + vec2<i32>(0, 1));
    var dx = r - c;
    if (abs(l.z - c.z) < abs(dx.z)) {
        dx = c - l;
    }
    var dy = d - c;
    if (abs(u.z - c.z) < abs(dy.z)) {
        dy = c - u;
    }
    let n = normalize(cross(dx, dy));
    return select(n, -n, dot(n, c) > 0.0);
}

// The classes' colours laid together by `amount`, shaded by row `row` of the gray ramp.
fn shade(amount: vec4<f32>, is_high: vec4<f32>, sum: f32, row: f32) -> vec4<f32> {
    var rgb = vec3<f32>(0.0);
    var clear = 1.0;
    for (var i = 0; i < 4; i++) {
        rgb += mix(params.low[i].rgb, params.high[i].rgb, is_high[i]) * amount[i];
        clear *= 1.0 - amount[i];
    }
    let v = row / f32(textureDimensions(gray_ramp).y);
    return vec4<f32>(rgb * textureSampleLevel(gray_ramp, clamp_sampler, vec2<f32>(sum, v), 0.0).rgb, 1.0 - clear);
}

@fragment
fn fs_colour(@builtin(position) position: vec4<f32>) -> @location(0) vec4<f32> {
    let p = vec2<i32>(position.xy);
    let centre = mask_at(p);
    // The outline lies inside the edge, so a pixel with no mask stays clear whatever its neighbours hold.
    if (all(centre == vec4<f32>(0.0))) {
        discard;
    }
    let z = linear_depth(p);
    let has = vec4<f32>(centre > vec4<f32>(0.0));
    var around = array<vec2<i32>, 8>(
        vec2<i32>(-1, -1), vec2<i32>(0, -1), vec2<i32>(1, -1), vec2<i32>(1, 0),
        vec2<i32>(1, 1), vec2<i32>(0, 1), vec2<i32>(-1, 1), vec2<i32>(-1, 0),
    );
    var edge = vec4<f32>(0.0);
    for (var i = 0; i < 8; i++) {
        let o = around[i];
        let there = vec4<f32>(mask_at(p + o) > vec4<f32>(0.0)) * has;
        let same_surface = f32(abs(linear_depth(p + o) - z) < 0.5);
        let weight = select(0.5, 0.25, o.x != 0 && o.y != 0);
        edge += (has - there) * same_surface * weight;
    }
    edge = min(edge, vec4<f32>(1.0));

    let n = saturate(2.0 * dot(normal_at(p), params.up.xyz));
    let level = fract(centre * 2.0);
    let is_high = vec4<f32>(centre > vec4<f32>(0.5));
    let sum = dot(level, vec4<f32>(1.0));
    let fill = shade(level * params.fill * n, is_high, sum, 0.5);
    let line = shade(edge * params.outline * n, is_high, sum, 1.5);
    return mix(fill, line, line.a);
}

// ---- The units, and the frame -----------------------------------------------

@fragment
fn fs_keep(@builtin(position) position: vec4<f32>) -> @location(0) vec4<f32> {
    let p = vec2<i32>(position.xy);
    if (all(mask_at(p) == vec4<f32>(0.0))) {
        discard;
    }
    return vec4<f32>(textureLoad(depth, p, 0), 0.0, 0.0, 0.0);
}

// Clears the telegraphs where something was drawn in front of the ground since.
@fragment
fn fs_cut(@builtin(position) position: vec4<f32>) -> @location(0) vec4<f32> {
    let p = vec2<i32>(position.xy);
    if (textureLoad(depth, p, 0) >= textureLoad(ground, p, 0).x) {
        discard;
    }
    return vec4<f32>(0.0);
}

struct ScreenOut {
    @builtin(position) position: vec4<f32>,
    @location(0) uv: vec2<f32>,
};

@vertex
fn vs_lay(@builtin(vertex_index) v: u32) -> ScreenOut {
    let p = vec2<f32>(f32((v << 1u) & 2u), f32(v & 2u));
    var out: ScreenOut;
    out.position = vec4<f32>(p * 2.0 - 1.0, 0.0, 1.0);
    out.uv = vec2<f32>(p.x, 1.0 - p.y);
    return out;
}

// Premultiplied.
@fragment
fn fs_lay(in: ScreenOut) -> @location(0) vec4<f32> {
    return textureSampleLevel(picture, clamp_sampler, in.uv, 0.0);
}
