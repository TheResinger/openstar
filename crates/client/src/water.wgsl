// The water's surface (`scene/water_pass.rs`, `spec/rules/water.md`), after `LandWaterVS` / `LandWaterPS`, and what it
// needs of the client's water passes around them: the way through the water to what lies behind (`FogPS`), and the shore
// (`LandWaterDepthPS`). Put after `scene.wgsl`, whose light and fog it takes from set 3.
//
// The client writes the water into its G-buffer and lights it with the rest; here each pixel does it all.

struct WaterLayer {
    // The rows of the texture transform. u.w: how much of the layer there is; v.w: its share of the second material.
    u: vec4<f32>,
    v: vec4<f32>,
};

// `water.rs` `WaterFog`.
struct WaterFog {
    above: vec4<f32>,
    under: vec4<f32>,
    colour: vec4<f32>,
    dim: vec4<f32>,
};

// `water_pass.rs` `GpuWater`.
struct Water {
    view_proj: mat4x4<f32>,
    // The camera; eye.w: 1 when it is under water.
    eye: vec4<f32>,
    right: vec4<f32>,
    up: vec4<f32>,
    forward: vec4<f32>,
    // The projection's x and y scale, and the clip planes.
    lens: vec4<f32>,
    // The size drawn in pixels.
    size: vec4<f32>,
    layers: array<WaterLayer, 128>,
    fogs: array<WaterFog, 16>,
};
@group(0) @binding(0) var<storage, read> water: Water;
// The scene behind the water as it was drawn, and how deep it is along the camera's axis.
@group(0) @binding(1) var behind_colour: texture_2d<f32>;
@group(0) @binding(2) var behind_depth: texture_2d<f32>;

// Each layer's colour and normal map, then the shore's.
@group(1) @binding(0) var layer_colour0: texture_2d<f32>;
@group(1) @binding(1) var layer_colour1: texture_2d<f32>;
@group(1) @binding(2) var layer_colour2: texture_2d<f32>;
@group(1) @binding(3) var layer_colour3: texture_2d<f32>;
@group(1) @binding(4) var shore_colour: texture_2d<f32>;
@group(1) @binding(5) var layer_normal0: texture_2d<f32>;
@group(1) @binding(6) var layer_normal1: texture_2d<f32>;
@group(1) @binding(7) var layer_normal2: texture_2d<f32>;
@group(1) @binding(8) var layer_normal3: texture_2d<f32>;
@group(1) @binding(9) var shore_normal: texture_2d<f32>;

struct WaterPush {
    // Which layers.
    layers: vec4<u32>,
    // The shore's layer, the fog, 1 for a lake's or a river's water, 1 with a shore.
    kind: vec4<u32>,
    // How fast the shore gives way with the depth, and how often its waves go round.
    shore: vec4<f32>,
};
var<immediate> wp: WaterPush;

// What the client's cleared depth holds where there is nothing.
const NOTHING: f32 = 65504.0;
// The lighting materials of the water: `LandWaterPresetId` of the `.map` file, which none sets, so the defaults
// (`0x140af074c`).
const WATER_LIGHT: vec2<f32> = vec2<f32>(5.0, 4.0);

struct WaterOut {
    @builtin(position) clip_pos: vec4<f32>,
    @location(0) world: vec3<f32>,
    @location(1) normal: vec3<f32>,
    @location(2) tangent: vec3<f32>,
    @location(3) binormal: vec3<f32>,
    @location(4) uv: vec2<f32>,
    @location(5) colour: vec4<f32>,
    @location(6) weights: vec4<f32>,
};

@vertex
fn vs_water(
    @location(0) position: vec3<f32>,
    @location(1) normal: vec3<f32>,
    @location(2) tangent: vec3<f32>,
    @location(3) binormal: vec3<f32>,
    @location(4) uv: vec2<f32>,
    @location(5) colour: vec4<f32>,
    @location(6) weights: vec4<f32>,
) -> WaterOut {
    var out: WaterOut;
    out.clip_pos = water.view_proj * vec4<f32>(position, 1.0);
    out.world = position;
    out.normal = normal;
    out.tangent = tangent;
    out.binormal = binormal;
    out.uv = uv;
    out.colour = colour;
    out.weights = weights;
    return out;
}

// A triangle over the whole frame.
@vertex
fn vs_cover(@builtin(vertex_index) i: u32) -> @builtin(position) vec4<f32> {
    return vec4<f32>(f32(i & 1u) * 4.0 - 1.0, f32(i >> 1u) * 4.0 - 1.0, 0.0, 1.0);
}

struct Behind {
    @location(0) colour: vec4<f32>,
    @location(1) depth: f32,
};

// Keep the scene drawn so far for `fs_water` (binding 1 its colour, binding 2 its depth buffer).
@fragment
fn fs_behind(@builtin(position) at: vec4<f32>) -> Behind {
    let pixel = vec2<i32>(at.xy);
    var out: Behind;
    out.colour = textureLoad(behind_colour, pixel, 0);
    let depth = textureLoad(behind_depth, pixel, 0).r;
    let near = water.lens.z;
    let far = water.lens.w;
    out.depth = select(near * far / (far - depth * (far - near)), NOTHING, depth >= 1.0);
    return out;
}

// The curve of water's fog `d` metres through it: linear in the distance where the air's is squared.
fn water_curve(c: vec2<f32>, d: f32) -> f32 {
    return clamp(exp2(d * c.x) * c.y - c.y, 0.0, 1.0);
}

// The world position `depth` along the camera's axis in the pixel of `p`.
fn at_depth(p: vec3<f32>, depth: f32) -> vec3<f32> {
    let ray = p - water.eye.xyz;
    return water.eye.xyz + ray * (depth / dot(ray, water.forward.xyz));
}

// What the camera sees `depth` along its axis at pixel `at`.
fn seen_at(at: vec2<f32>, depth: f32) -> vec3<f32> {
    let ndc = vec2<f32>(2.0 * at.x / water.size.x - 1.0, 1.0 - 2.0 * at.y / water.size.y);
    let ray = water.forward.xyz + water.right.xyz * (ndc.x / water.lens.x) + water.up.xyz * (ndc.y / water.lens.y);
    return water.eye.xyz + ray * depth;
}

fn depth_at(at: vec2<i32>) -> f32 {
    return textureLoad(behind_depth, clamp(at, vec2<i32>(0), vec2<i32>(water.size.xy) - vec2<i32>(1)), 0).r;
}

// The way to the pixel's neighbour along `step`, on whichever side lies nearer in depth.
fn across(at: vec2<i32>, depth: f32, step: vec2<i32>) -> vec3<f32> {
    let after = depth_at(at + step);
    let before = depth_at(at - step);
    let centre = vec2<f32>(at) + 0.5;
    let here = seen_at(centre, depth);
    if (abs(after - depth) < abs(before - depth)) {
        return seen_at(centre + vec2<f32>(step), after) - here;
    }
    return here - seen_at(centre - vec2<f32>(step), before);
}

// The normal of what lies behind pixel `at`. **PROVISIONAL**: the client reads it from the G-buffer, normal maps and
// all; here it is the ground's own, from the depths around.
fn normal_behind(at: vec2<i32>, depth: f32) -> vec3<f32> {
    let n = cross(across(at, depth, vec2<i32>(0, 2)), across(at, depth, vec2<i32>(2, 0)));
    return n / max(length(n), 1e-9);
}

struct Sheet {
    colour: vec4<f32>,
    // The bend along the texture's axes, and how much the water shines.
    bend: vec3<f32>,
};

// Where the texture of a layer is read.
fn water_uv(l: WaterLayer, uv: vec2<f32>) -> vec2<f32> {
    return vec2<f32>(dot(uv, l.u.xy) + l.u.z, dot(uv, l.v.xy) + l.v.z);
}

fn water_layer(l: WaterLayer, weight: f32, colour: vec4<f32>, map: vec4<f32>) -> Sheet {
    let bent = vec2<f32>(map.a - 0.5, 0.5 - map.g) * 2.0 * weight * l.u.w;
    var out: Sheet;
    out.colour = colour * weight * l.u.w;
    out.bend = vec3<f32>(bent.x * l.u.xy + bent.y * l.v.xy, map.b * weight);
    return out;
}

// What is seen `depth` deep behind the water at `p`: the scene there without the air's fog, which there is none of in the
// water, and with the water's.
fn through_water(pixel: vec2<i32>, p: vec3<f32>, depth: f32, kind: WaterFog) -> vec3<f32> {
    let there = at_depth(p, depth);
    var c = clamp(textureLoad(behind_colour, pixel, 0).rgb, vec3<f32>(0.0), vec3<f32>(1.0));
    // Under water the air behind the surface is left as it was drawn.
    if (water.eye.w > 0.5) {
        return c;
    }
    if (depth < NOTHING) {
        let air = fog_solid(there);
        c = clamp((c - air.rgb * air.a) / max(1.0 - air.a, 0.02), vec3<f32>(0.0), vec3<f32>(1.0));
    }
    let f = water_fog(kind, kind.above, distance(there, p), there);
    return kind.colour.rgb * f.x + c * f.y;
}

// How much fog, and how much of what lies past it, `d` metres of water leave at `p` (`FogPS`, the variants with t4 and
// t5): the fog's share, joined by the fade at the end of the view distance, and the rest, dimmed.
fn water_fog(kind: WaterFog, curves: vec4<f32>, d: f32, p: vec3<f32>) -> vec2<f32> {
    let fade = clamp(length(p.xz - lighting.fog.focus.xy) * lighting.fog.focus.z + lighting.fog.focus.w, 0.0, 1.0);
    var f = vec2<f32>(water_curve(curves.xy, d), water_curve(curves.zw, d));
    f += fade * (vec2<f32>(1.0) - f);
    return vec2<f32>(f.x, (1.0 - f.x) * (1.0 + f.y * (kind.dim.r - 1.0)));
}

@fragment
fn fs_water(in: WaterOut) -> @location(0) vec4<f32> {
    let pixel = vec2<i32>(in.clip_pos.xy);
    let kind = water.fogs[wp.kind.y];
    let depth = dot(in.world - water.eye.xyz, water.forward.xyz);
    let deep = max(depth_at(pixel), depth);

    // The layers, one over another.
    let l0 = water.layers[wp.layers.x];
    let l1 = water.layers[wp.layers.y];
    let l2 = water.layers[wp.layers.z];
    let l3 = water.layers[wp.layers.w];
    let uv0 = water_uv(l0, in.uv);
    let uv1 = water_uv(l1, in.uv);
    let uv2 = water_uv(l2, in.uv);
    let uv3 = water_uv(l3, in.uv);
    let w = in.weights;
    let s0 = water_layer(l0, w.x, textureSample(layer_colour0, samp, uv0), textureSample(layer_normal0, samp, uv0));
    let s1 = water_layer(l1, w.y, textureSample(layer_colour1, samp, uv1), textureSample(layer_normal1, samp, uv1));
    let s2 = water_layer(l2, w.z, textureSample(layer_colour2, samp, uv2), textureSample(layer_normal2, samp, uv2));
    let s3 = water_layer(l3, w.w, textureSample(layer_colour3, samp, uv3), textureSample(layer_normal3, samp, uv3));
    var colour = s0.colour + s1.colour + s2.colour + s3.colour;
    var bend = s0.bend + s1.bend + s2.bend + s3.bend;
    let second = dot(w, vec4<f32>(l0.v.w, l1.v.w, l2.v.w, l3.v.w));

    let view = normalize(in.world - water.eye.xyz);
    // The shore: how deep the ground is behind the surface, less the steeper it is. Its waves run in from there, along
    // the way the ground faces, and at the very edge the water gives way to the land.
    var edge = 0.0;
    if (wp.kind.w != 0u) {
        let ground = normal_behind(pixel, deep);
        let below = (deep - depth) / (clamp(ground.y, 0.0, 1.0) + 0.001);
        let facing = fract(atan2(-ground.z, -ground.x) * 0.159155 + 0.5) * wp.shore.y;
        let shore = water.layers[wp.kind.x];
        let shore_uv = water_uv(shore, vec2<f32>(facing, below));
        // The angle jumps by a turn: no gradient there.
        let grad = vec2<f32>(max(fwidth(below), 1e-4) * length(shore.v.xy), 0.0);
        let waves = textureSampleGrad(shore_colour, samp, shore_uv, grad, grad.yx);
        let map = textureSampleGrad(shore_normal, samp, shore_uv, grad, grad.yx);
        let reach = below * wp.shore.x * abs(dot(in.normal, view));
        let near = clamp(1.0 - reach, 0.0, 1.0);
        edge = clamp(1.0 - 16.0 * reach, 0.0, 1.0);
        bend = normalize(mix(bend, vec3<f32>(2.0 * (map.a - 0.5), 2.0 * (0.5 - map.g), map.b), near) + vec3<f32>(0.0, 0.0, 1e-6));
        colour = mix(colour, vec4<f32>(waves.rgb * waves.a, waves.a), near);
    }

    let n = normalize(in.normal + bend.x * in.tangent + bend.y * in.binormal);
    let glance = 1.0 - abs(dot(n, view));
    let mirror = 0.125 + 0.5 * glance * glance * glance * glance;
    let clear = 1.0 - colour.a;

    let behind = through_water(pixel, in.world, deep, kind);
    var c = mix(behind * (1.0 - mirror) * clear, behind, edge);

    // The deferred light over what the client leaves in its G-buffer.
    let albedo = clamp(colour.rgb * in.colour.rgb * colour.a * (1.0 - edge), vec3<f32>(0.0), vec3<f32>(1.0));
    let gloss = clamp(mirror * bend.z * (1.0 - edge) * select(clear, 1.0, wp.kind.z != 0u), 0.0, 1.0);
    c += deferred_light(n, view, albedo, vec3<f32>(0.0), gloss, clamp(second, 0.0, 1.0), WATER_LIGHT, sun_shadow(in.world, 1.0), 0u);

    // In the water's light pass (state 17) what is mirrored comes from the scene on screen, where the mirrored ray leaves
    // the camera, giving way to the sky's cube toward the top and the bottom. Both materials take the cube as it is (their
    // ramps 3 are 1, their tint and mip 0), so that the difference goes on top.
    let ray = reflect(view, n);
    let ahead = dot(ray, water.forward.xyz);
    if (ahead > 0.001) {
        let on_screen = vec2<f32>(dot(ray, water.right.xyz), dot(ray, water.up.xyz)) / ahead * water.lens.xy;
        let uv = clamp(vec2<f32>(0.5 + 0.5 * on_screen.x, 0.5 - 0.5 * on_screen.y), vec2<f32>(0.0), vec2<f32>(1.0));
        let screen = textureSampleLevel(behind_colour, samp_clamp, uv, 0.0).rgb;
        let cube = textureSampleLevel(env_map, env_sampler, ray, 0.0).rgb;
        c += gloss * (1.0 - abs(2.0 * uv.y - 1.0)) * (clamp(screen, vec3<f32>(0.0), vec3<f32>(1.0)) - cube);
    }
    let air = fog_solid(in.world);
    return vec4<f32>(mix(c, air.rgb, air.a), 1.0);
}

// The fog in the water the eye is in, over all that is seen from there (`FogPS` as `FUN_140261650` draws it with the eye
// under water): blended by ONE, SRC_ALPHA. wp.kind.y is the water's fog.
@fragment
fn fs_under(@builtin(position) at: vec4<f32>) -> @location(0) vec4<f32> {
    let kind = water.fogs[wp.kind.y];
    let p = seen_at(at.xy, depth_at(vec2<i32>(at.xy)));
    let f = water_fog(kind, kind.under, distance(p, water.eye.xyz), p);
    return vec4<f32>(kind.colour.rgb * f.x, f.y);
}
