// The ground clutter (`clutter.rs`, `scene/clutter_pass.rs`), after the client's `ClutterVS` variant 3 and `ClutterPS`
// variant 2 (`spec/rules/clutter.md` §5). It stands behind `scene.wgsl` and `fog.wgsl`, whose lighting and set 3 it
// uses: the client's writes the translucent G-buffer, which the deferred light, the fog and the composite then take.

// Its textures hold their edges (`FUN_1403748e0` asks for them with address flags 0).

// Rust: `scene/clutter_pass.rs` `ClutterBlock`.
struct Clutter {
    view_proj: mat4x4<f32>,
    // xyz: the eye.
    eye: vec4<f32>,
    // xy: the opacity's scale and offset by the distance; z: the wind map's texels a metre; w: its texels a side, 0
    // without wind.
    fade: vec4<f32>,
}
@group(1) @binding(0) var<uniform> clutter: Clutter;
@group(1) @binding(1) var<storage, read> clutter_bends: array<vec4<f32>>;
@group(2) @binding(0) var clutter_colour: texture_2d<f32>;
@group(2) @binding(1) var clutter_normal: texture_2d<f32>;

struct ClutterIn {
    @location(0) position: vec3<f32>,
    @location(1) tangent: vec3<f32>,
    @location(2) bitangent: vec3<f32>,
    @location(3) uv: vec2<f32>,
    @location(4) colour: vec4<f32>,
    @location(5) sway: f32,
    // The piece: its model to world by rows, the ground's normal and sunlight, its tint, what is added, its glow.
    @location(6) row0: vec4<f32>,
    @location(7) row1: vec4<f32>,
    @location(8) row2: vec4<f32>,
    @location(9) normal: vec4<f32>,
    @location(10) tint: vec4<f32>,
    @location(11) added: vec4<f32>,
    @location(12) glow: vec4<f32>,
}

struct ClutterOut {
    // Invariant: the colour is drawn at the depths of the pass before it.
    @builtin(position) @invariant clip: vec4<f32>,
    @location(0) uv: vec2<f32>,
    @location(1) world: vec3<f32>,
    @location(2) colour: vec4<f32>,
    @location(3) added: vec3<f32>,
    @location(4) glow: vec4<f32>,
    // w: the sunlight.
    @location(5) normal: vec4<f32>,
    @location(6) tangent: vec3<f32>,
    @location(7) bitangent: vec3<f32>,
}

fn clutter_bend(cell: vec2<i32>) -> vec2<f32> {
    let side = i32(clutter.fade.w);
    let at = ((cell % side) + side) % side;
    return clutter_bends[at.y * side + at.x].zw;
}

@vertex
fn vs_clutter(in: ClutterIn) -> ClutterOut {
    let local = vec4<f32>(in.position, 0.0);
    var offset = vec3<f32>(dot(in.row0, local), dot(in.row1, local), dot(in.row2, local));
    let origin = vec3<f32>(in.row0.w, in.row1.w, in.row2.w);
    if (clutter.fade.w > 0.5 && in.sway > 0.0) {
        // Bent over by the wind, as long as it was, by the vertex's share.
        let at = (origin.xz + offset.xz) * clutter.fade.z;
        let cell = vec2<i32>(floor(at));
        let f = at - floor(at);
        let bend = mix(
            mix(clutter_bend(cell), clutter_bend(cell + vec2<i32>(1, 0)), f.x),
            mix(clutter_bend(cell + vec2<i32>(0, 1)), clutter_bend(cell + vec2<i32>(1, 1)), f.x), f.y,
        );
        let reach = length(offset) + 0.001;
        let bent = normalize(offset / reach + vec3<f32>(bend.x, 0.0, bend.y)) * reach;
        offset += (bent - offset) * in.sway;
    }
    var out: ClutterOut;
    out.world = origin + offset;
    out.clip = clutter.view_proj * vec4<f32>(out.world, 1.0);
    out.uv = in.uv;
    out.colour = clamp(in.colour * in.tint, vec4<f32>(0.0), vec4<f32>(1.0)) * vec4<f32>(4.0, 4.0, 4.0, 1.0);
    out.added = in.added.rgb * 2.0;
    out.glow = in.glow * vec4<f32>(2.0, 2.0, 2.0, 1.0);
    // Lit as the ground it stands on is: only the normal map's axes are the model's.
    out.normal = in.normal;
    let t = vec4<f32>(in.tangent, 0.0);
    let b = vec4<f32>(in.bitangent, 0.0);
    out.tangent = vec3<f32>(dot(in.row0, t), dot(in.row1, t), dot(in.row2, t));
    out.bitangent = vec3<f32>(dot(in.row0, b), dot(in.row1, b), dot(in.row2, b));
    return out;
}

// How much of it shows over what is behind (the G-buffer's o2.w).
fn clutter_opacity(in: ClutterOut) -> f32 {
    let far = length(in.world - clutter.eye.xyz);
    return clamp(far * clutter.fade.x + clutter.fade.y, 0.0, 1.0) * in.colour.a;
}

// The depths alone, so that only the nearest piece shows at each pixel, as in the client's G-buffer.
@fragment
fn fs_clutter_depth(in: ClutterOut) {
    if (textureSample(clutter_colour, samp_clamp, in.uv).a < 0.5 || clutter_opacity(in) <= 0.0) {
        discard;
    }
}

@fragment
fn fs_clutter(in: ClutterOut) -> @location(0) vec4<f32> {
    let texel = textureSample(clutter_colour, samp_clamp, in.uv);
    if (texel.a < 0.5) {
        discard;
    }
    // r: how much glows, or else shines; b: the mix of the two lighting ids; a and g: the normal's x and y.
    let mask = textureSample(clutter_normal, samp_clamp, in.uv);
    let colour = texel.rgb * in.colour.rgb + in.added;
    let glows = mask.r * in.glow.a;
    let emissive = colour * glows * in.glow.rgb;
    // The G-buffer's one 8-bit colour and the emissive's share of it, as `shade` splits them.
    let luma = vec3<f32>(0.2125, 0.7154, 0.0721);
    let whole = colour * (1.0 - glows) + emissive;
    let share = clamp(dot(emissive, luma) / (dot(whole, luma) + 0.001), 0.0, 1.0);
    let stored = clamp(whole, vec3<f32>(0.0), vec3<f32>(1.0));

    let xy = vec2<f32>(mask.a, mask.g) * 2.0 - vec2<f32>(1.0);
    let z = sqrt(1.0 - min(dot(xy, xy), 1.0));
    let n = normalize(xy.x * normalize(in.tangent + vec3<f32>(1e-6)) + xy.y * normalize(in.bitangent + vec3<f32>(1e-6))
        + z * normalize(in.normal.xyz));
    let view = normalize(in.world - clutter.eye.xyz);
    let shadow = sun_shadow(in.world, in.normal.w);
    var rgb: vec3<f32>;
    if (lighting.sh[11].w > 0.5) {
        // The ids the map's file gives the clutter, 2 and 3 in all of them.
        rgb = deferred_light(
            n, view, stored * (1.0 - share), stored * share, clamp(mask.r * (1.0 - in.glow.a), 0.0, 1.0), mask.b,
            vec2<f32>(2.0, 3.0), shadow, 0u,
        );
        // In the G-buffer when the client draws the models' lights.
        rgb += model_lights(
            in.world, n, view, stored * (1.0 - share), clamp(mask.r * (1.0 - in.glow.a), 0.0, 1.0), mask.b,
            vec2<f32>(2.0, 3.0), 0u,
        );
        rgb = light_target(rgb);
    } else {
        let sun = lighting.sh[10].rgb * max(dot(n, lighting.sh[9].xyz), 0.0) * shadow;
        rgb = stored * (1.0 - share) * (irradiance_sh(0u, n) + sun) + stored * share;
    }
    let fog = fog_solid(in.world);
    return vec4<f32>(mix(rgb, fog.rgb, fog.a), clutter_opacity(in));
}
