// Scene shader for the PreGame backdrops: skies, map props and characters.
// Compiled to SPIR-V at startup by naga (see scene.rs).
//
// Two paths share it. The legacy path (skies, characters) samples one texture
// and is driven by the push constants. The layered path (map props) follows the
// client's `ModelPS` permutations: up to four material layers, each with a
// colour map and a normal/mask map, combined from the constants in `mat`.

struct Push {
    mvp: mat4x4<f32>,
    // xyz: world-space light direction (a layered effect draw has its skin's block in x, see `layered`). w: 1 =
    // unlit (emissive skybox), 0 = lit.
    light_dir: vec4<f32>,
    // RGBA tint multiplied into the sampled texel (sky time-of-day tint; white
    // for the planet).
    tint: vec4<f32>,
    // Material params: x = alpha-test cutoff (0 = none), y = 1 when opacity comes
    // from the texture alpha (else 1.0), z = 1 to invert that alpha.
    params: vec4<f32>,
    // Glow: x = source (0 constant, 1 texture alpha, 2 texture alpha inverted),
    // y = scale (the constant itself for source 0), z = 1 to output premultiplied
    // colour (the alpha pass blends colour as ONE / ONE_MINUS_SRC_ALPHA).
    glow: vec4<f32>,
};
// naga spells the push-constant address space `immediate`; its SPIR-V backend
// emits it as the PushConstant storage class.
var<immediate> pc: Push;

// Per-bone skinning matrices for the mesh being drawn. For static meshes this is
// a single identity matrix (and every vertex binds bone 0 with weight 1), so the
// skinning blend below reduces to the identity.
@group(1) @binding(0) var<storage, read> skin: array<mat4x4<f32>>;

struct VsOut {
    // Invariant: the outline's mask is drawn again at the depths the scene left.
    @builtin(position) @invariant clip_pos: vec4<f32>,
    @location(0) normal: vec3<f32>,
    @location(1) uv: vec2<f32>,
    // Vertex colour with RGB doubled, as `ModelVS` passes it (128 = neutral).
    @location(2) colour: vec4<f32>,
    // Layer blend weights (`ModelPS` input v5).
    @location(3) blend_weights: vec4<f32>,
    // Model-space position (the layered path's fades).
    @location(4) model_pos: vec3<f32>,
    // The second texture-coordinate set (layers pick theirs: `mat.uv_set`).
    @location(5) uv1: vec2<f32>,
    // Tangent and bitangent, skinned like the normal (`ModelVS` o8/o9).
    @location(6) tangent: vec3<f32>,
    @location(7) bitangent: vec3<f32>,
};

@vertex
fn vs_main(
    @location(0) position: vec3<f32>,
    @location(1) normal: vec3<f32>,
    @location(2) uv: vec2<f32>,
    @location(3) bone_indices: vec4<u32>,
    @location(4) bone_weights: vec4<f32>,
    @location(5) colour: vec4<f32>,
    @location(6) blend_weights: vec4<f32>,
    @location(7) uv1: vec2<f32>,
    @location(8) tangent: vec3<f32>,
    @location(9) bitangent: vec3<f32>,
) -> VsOut {
    // Linear-blend skinning: weighted sum of the four bound bones' transforms.
    let m = skin[bone_indices.x] * bone_weights.x
          + skin[bone_indices.y] * bone_weights.y
          + skin[bone_indices.z] * bone_weights.z
          + skin[bone_indices.w] * bone_weights.w;
    let skinned = m * vec4<f32>(position, 1.0);

    var out: VsOut;
    out.clip_pos = pc.mvp * vec4<f32>(skinned.xyz, 1.0);
    // Transform the normal by the same blend's linear part (good enough without
    // non-uniform scale); keep it unnormalized here, fs_main normalizes.
    out.normal = (m * vec4<f32>(normal, 0.0)).xyz;
    out.tangent = (m * vec4<f32>(tangent, 0.0)).xyz;
    out.bitangent = (m * vec4<f32>(bitangent, 0.0)).xyz;
    out.uv = uv;
    out.uv1 = uv1;
    out.colour = colour * vec4<f32>(2.0, 2.0, 2.0, 1.0);
    out.blend_weights = blend_weights;
    out.model_pos = skinned.xyz;
    return out;
}

@group(0) @binding(0) var tex: texture_2d<f32>;
// Every texture of the scene is read through set 3's samplers (`samp`, below),
// which follow the texture filter setting (`graphics.rs`).

// Layered material constants, laid out like the client's per-draw layer
// constant buffer (`FUN_1403283c0`, `ModelPS` cb1), plus a header.
struct Material {
    // x: layer count (0 = legacy single-texture path). y: output mode: 0 opaque,
    // 1 premultiplied by the output alpha (blend 2), 2 colour × opacity with
    // alpha 1 (blend 3, the client's ONE/ONE), 3 colour × opacity with the
    // output alpha (blend 4, SRC_ALPHA/ONE), 4 lerp(0.5, colour, opacity)
    // (blend 6, 2× modulate), 5 lerp(1, colour, opacity) / 2 (blend 5,
    // multiply, through the same 2× pipeline), 6 glass (a figure's blend 7, see
    // `layered`). z: alpha-test cutoff (discard
    // below). w: opacity floor.
    info: vec4<f32>,
    // Channel c of layer i at [4c + i]: a selector dotted with the layer's
    // (colour.a, normal.b, normal.r, 1). Channels: 0 height, 1 opacity,
    // 2 gloss, 3 glow, 4 shader.
    channels: array<vec4<f32>, 20>,
    // Per-layer glow colour (rgb).
    glow_colour: array<vec4<f32>, 4>,
    // Per-layer height-blend scale and offset (one layer per component).
    height_scale: vec4<f32>,
    height_offset: vec4<f32>,
    // Output-alpha fades, saturate(x · scale + bias): (near scale, near bias,
    // facing scale, facing bias). Near takes the view depth, facing |V·N|.
    fades: vec4<f32>,
    // Per-layer UV scale s from the layer's UV mode: the layer samples at
    // (s·u, s·v + 1 − s) (the client's DAT_140c79e10 table, applied in ModelVS).
    uv_scale: vec4<f32>,
    // x: the layer-combine family; y: one bit per layer that reads its
    // textures (see `layered`), and bit 4 when the forward fog spares it.
    combine: vec4<f32>,
    // Per-layer animated texture transform, rows 2i and 2i + 1 for layer i,
    // applied after the UV-mode scale: u' = dot(r0.xyw, (u, v, 1)), v' the
    // same with r1 (`scene.rs` `TextureAnimator`).
    uv_transform: array<vec4<f32>, 8>,
    // Per-layer texture-coordinate set: 1 = the vertex's second set
    // (TEXCOORD1), 0 = its first. The client picks the ModelVS variant per
    // submesh (record +0x28, one u16 per layer, 2 = second set).
    uv_set: vec4<f32>,
    // How the layers' colour maps, then their mask maps, are read outside
    // 0..1: U's mode + 4 × V's (0 clamp, 1 wrap, 2 mirror, 3 border).
    address: array<vec4<f32>, 2>,
};
@group(2) @binding(0) var colour0: texture_2d<f32>;
@group(2) @binding(1) var colour1: texture_2d<f32>;
@group(2) @binding(2) var colour2: texture_2d<f32>;
@group(2) @binding(3) var colour3: texture_2d<f32>;
@group(2) @binding(4) var mask0: texture_2d<f32>;
@group(2) @binding(5) var mask1: texture_2d<f32>;
@group(2) @binding(6) var mask2: texture_2d<f32>;
@group(2) @binding(7) var mask3: texture_2d<f32>;
@group(2) @binding(8) var<uniform> mat: Material;
// A skin's mask and ramp (`ModelPS` t12, t13), white without one.
@group(2) @binding(9) var skin_mask: texture_2d<f32>;
@group(2) @binding(10) var skin_ramp: texture_2d<f32>;

// Scene lighting (set 3, `scene.rs` `SceneLighting`): the shown sky's model
// SH, one RGB triple per coefficient in sh[0..9], the direction toward the sun
// in sh[9], the directional colour in sh[10], the sun's specular colour in
// sh[11] (w: 1 when the lighting tables loaded; sh[10].w: 1 when opaque draws
// write alpha 1, for a target drawn over something else), the sky dome's SH in
// sh[12..21] and the lighting tables' sizes in sh[21] (constant w, h, data
// w, h); the fog (`fog.wgsl`); the shadow map's constants; the clouds; the
// skies of the buildings' rooms; the models' lights and which of them reach
// where; then each drawn item, indexed by the draw's params.w.
struct Item {
    // Model-to-world.
    world: mat4x4<f32>,
    // rgb added to the lit colour of its pixels: the flash of a unit that is
    // hit and the pulse of a usable one (`highlight.rs`); 0 for the rest.
    // w: the colour of a drop's outline, one more than its 24 bits
    // (`scene.rs` `packed_outline`), 0 for a model with none.
    added: vec4<f32>,
    // x: how much of the sun the shadows baked into the map leave it, 1 for
    // what is not a map's prop. yzw: the tint of a building's prop, 1 for the
    // rest (`structure.rs`).
    light: vec4<f32>,
    // What room of a building it is in (`rooms.rs` `Numbers`). x: the sky that
    // lights it, 0 the open air's, else one more than its place in
    // `room_skies`. y: the room's number, which the lights that shine there
    // have a bit for, 0 the open air. z: how opaque it is, for the entries
    // that draw the see-through (`fs_faded_solid` and on).
    room: vec4<f32>,
};
// How the clouds are lit and what they shade (`scene/skies.rs` `CloudBlock`,
// `spec/rules/clouds.md`).
struct Clouds {
    // The clouds' own SH, one RGB triple per coefficient.
    sh: array<vec4<f32>, 9>,
    // The colours their textures' red channel looks up (`M3CloudPS` t5).
    ramp: array<vec4<f32>, 16>,
    // The point the camera looks at; w: how much of the sun a cloud takes
    // from what lies under it, 0 where there are none.
    focus: vec4<f32>,
    // x: how much of the fog they take.
    fog: vec4<f32>,
};
// A light that a model carries (`lights.rs` `LightBlock`): LightPS's cb0[7..16], in world space.
struct ModelLight {
    // Where it shines from; w: its intensity.
    position: vec4<f32>,
    // Which way; w: what a depth along -z is multiplied by for the way the light went.
    direction: vec4<f32>,
    // Its bone's axes. x.w: its kind, 0 a point, 1 a round cone, 2 one with an angle along x and one along y, 3 a round
    // beam, 4 a rectangular one. y.w and z.w: the low and the high 16 bits of the rooms it shines in.
    x: vec4<f32>,
    y: vec4<f32>,
    z: vec4<f32>,
    // w: where its mask near by lies and what it is, 0 for none (`lights.rs` `MaskPlace`); colour.w: its mask far off.
    ambient: vec4<f32>,
    colour: vec4<f32>,
    // Ramps as (scale, bias): its edge, the second pair along y; and over the distance, up nearby and down far off.
    edge: vec4<f32>,
    reach: vec4<f32>,
};
// How a sky lights what is in a room of a building it is the sky of: the client has such a block for each (`rooms.rs`).
struct RoomSky {
    // As `Lighting.sh` has them: the model SH, the way to the sun, the directional colour and the specular one, the dome.
    sh: array<vec4<f32>, 9>,
    toward: vec4<f32>,
    sun: vec4<f32>,
    specular: vec4<f32>,
    dome: array<vec4<f32>, 9>,
};
const ROOM_SKIES: u32 = 15u;
const MODEL_LIGHTS: u32 = 512u;
// The cells the view is cut into (`light_grid.rs`): across, down, into the depth; and half as many words as their lists
// have entries.
const GRID_TILES: vec3<f32> = vec3<f32>(16.0, 9.0, 24.0);
const GRID_CELLS: u32 = 3456u;
const GRID_WORDS: u32 = 16384u;
struct Lighting {
    sh: array<vec4<f32>, 22>,
    fog: Fog,
    // The shadow map's constants (`shadow.rs` `ShadowFit::constants`), zeros
    // without one: the rows from world to the map's texture coordinates and
    // depth, then the eye and the fade's scale, then a texel's size (x) and
    // whether there is a map (w).
    shadow: array<vec4<f32>, 5>,
    clouds: Clouds,
    // The rows from the world to a place on the screen and its depth; then the first slice's depth, the slices to an
    // octave of depth, and how many lights there are.
    grid: array<vec4<f32>, 4>,
    room_skies: array<RoomSky, ROOM_SKIES>,
    lights: array<ModelLight, MODEL_LIGHTS>,
    // For each cell where its list starts (from bit 8) and how long it is; and the lists, two lights to a word.
    grid_cells: array<u32, GRID_CELLS>,
    grid_lists: array<u32, GRID_WORDS>,
    items: array<Item>,
};
@group(3) @binding(0) var<storage, read> lighting: Lighting;
// The client's lighting tables (`scene.rs` `LightingTables`): MaterialConstant
// then MaterialData, one texel of four halves per element (r | g << 16,
// b | a << 16).
@group(3) @binding(1) var<storage, read> light_tables: array<vec2<u32>>;
// The sky rendered into a cube this frame (`env_map.rs`), in world axes: the
// deferred light's t7. Its alpha is the clouds' opacity.
@group(3) @binding(2) var env_map: texture_cube<f32>;
@group(3) @binding(3) var env_sampler: sampler;
// The scene's textures' samplers: `lod.textureFilter` and `lod.texLodBias`
// (`graphics.rs`), rewritten in place when they change. `samp` repeats both
// ways, the others hold the edge along both, V and U (`layer_texture`).
@group(3) @binding(4) var samp: sampler;
@group(3) @binding(5) var samp_clamp: sampler;
@group(3) @binding(6) var samp_clamp_v: sampler;
@group(3) @binding(7) var samp_clamp_u: sampler;
// The sun's shadow map (`LightSunSkyPS` t9) and its comparison sampler.
@group(3) @binding(8) var shadow_map: texture_depth_2d;
@group(3) @binding(9) var shadow_sampler: sampler_comparison;

// The pictures the lights shine through (`scene.rs` `LightMasks`), RGBA of 8 bits a texel.
@group(3) @binding(10) var<storage, read> light_masks: array<u32>;

// How much of the sun reaches world position `p`, 1 all of it
// (`LightSunSkyPS`, the variants with t9; `spec/rules/sun-shadows.md`): the
// mean of 3 × 3 comparisons a texel apart, giving way with the distance to
// `baked`, what the G-buffer's o2.z holds: the shadow baked into the terrain,
// or the prop's share of the sun (1 for other models). Without a map it is
// `baked` alone. The clouds take their part off either.
fn sun_shadow(p: vec3<f32>, baked: f32) -> f32 {
    return solid_shadow(p, baked) * cloud_shadow(p);
}

// Toward the sun that casts shadows (`DAT_140b7a860`), and how high over the
// point looked at the clouds' plane is (`DAT_140c403c0`).
const SHADOW_SUN: vec3<f32> = vec3<f32>(-0.5, 0.70710677, -0.5);
const CLOUD_PLANE: f32 = 500.0;

// How much of the sun the clouds leave world position `p`: the alpha of the
// sky's cube, which is their opacity, seen from the point the camera looks at
// toward where the light that reaches `p` passes the clouds' plane
// (`LightSunSkyPS`, cb0[13..14] of `FUN_14025e420`).
fn cloud_shadow(p: vec3<f32>) -> f32 {
    let strength = lighting.clouds.focus.w;
    if (strength <= 0.0) {
        return 1.0;
    }
    let from_focus = p - lighting.clouds.focus.xyz;
    let toward = from_focus + SHADOW_SUN * ((CLOUD_PLANE - from_focus.y) / SHADOW_SUN.y);
    return 1.0 - strength * textureSampleLevel(env_map, env_sampler, toward, 0.0).a;
}

fn solid_shadow(p: vec3<f32>, baked: f32) -> f32 {
    let from_eye = p - lighting.shadow[3].xyz;
    let near = dot(from_eye, from_eye) * lighting.shadow[3].w;
    let fade = near * near;
    if (lighting.shadow[4].w < 0.5 || fade >= 1.0) {
        return baked;
    }
    let at = vec4<f32>(p, 1.0);
    let uv = vec2<f32>(dot(at, lighting.shadow[0]), dot(at, lighting.shadow[1]));
    let depth = dot(at, lighting.shadow[2]);
    let texel = lighting.shadow[4].x;
    var lit = 0.0;
    for (var y = -1; y <= 1; y++) {
        for (var x = -1; x <= 1; x++) {
            let offset = vec2<f32>(f32(x), f32(y)) * texel;
            lit += textureSampleCompareLevel(shadow_map, shadow_sampler, uv + offset, depth);
        }
    }
    return mix(lit / 9.0, baked, fade);
}

// The sky dome's colour toward world direction `d` (`SkyVS`: SH at the vertex
// direction plus its gradient band; `SkyPS`: min 1.5).
// The dome's SH reaches SkyVS packed by `FUN_140262d50` (`FUN_1407cad20`,
// sky +0xED0: lighting block 1, verified with Frida), so it carries the same
// irradiance band weights as the model SH.
fn sky_dome(d: vec3<f32>) -> vec3<f32> {
    let n = normalize(d);
    return min(irradiance_sh(12u, n) + sky_band(n), vec3<f32>(1.5));
}

// A cloud (`M3CloudVS` and `M3CloudPS`, their variants 1): its texture's red
// looks up the colour in the sky's ramp, its alpha is how thick it is there,
// and its green how much of the sun shines through within 30 degrees of it.
// It is lit by the clouds' own SH toward where it is, doubled, and takes its
// part of the fog between.
fn cloud(in: VsOut) -> vec4<f32> {
    let at = (lighting.items[u32(pc.params.w + 0.5)].world * vec4<f32>(in.model_pos, 1.0)).xyz;
    let d = normalize(at);
    let t = textureSample(colour0, samp, in.uv);
    let x = clamp(t.r, 0.0, 1.0) * 15.0;
    let i = min(u32(x), 14u);
    let colour = mix(lighting.clouds.ramp[i].rgb, lighting.clouds.ramp[i + 1u].rgb, x - f32(i));
    let through = clamp(dot(lighting.sh[9].xyz, d) - 0.866025, 0.0, 1.0) * 7.464102 * t.g;
    var rgb = colour * pc.tint.rgb * 2.0 * cloud_light(d) + through * lighting.sh[10].rgb;
    if (lighting.fog.eye.w > 0.5) {
        // The sky manager's constants have no far fade.
        rgb = mix(rgb, fog_map(d).rgb, fog_curve(dot(at, at)) * lighting.clouds.fog.x);
    }
    let a = clamp(t.a * pc.tint.a, 0.0, 1.0);
    return vec4<f32>(max(rgb, vec3<f32>(0.0)) * a, a);
}

fn cloud_light(n: vec3<f32>) -> vec3<f32> {
    var s = lighting.clouds.sh;
    return irradiance(s, n);
}

// The model SH as the deferred light pass evaluates it: the coefficients
// packed by `FUN_140262d50` carry the irradiance (cosine-lobe) band weights
// 1, 2/3 and 1/4 (its constants 0.325735 = 0.48860252 · 2/3, 0.27313712 =
// 1.0925485 / 4, …), with no directional term.
fn irradiance_sh(at: u32, n: vec3<f32>) -> vec3<f32> {
    let s = array<vec4<f32>, 9>(
        lighting.sh[at], lighting.sh[at + 1u], lighting.sh[at + 2u], lighting.sh[at + 3u], lighting.sh[at + 4u],
        lighting.sh[at + 5u], lighting.sh[at + 6u], lighting.sh[at + 7u], lighting.sh[at + 8u],
    );
    return irradiance(s, n);
}

// The light without a direction of the sky an item is lit by (`Item.room`'s x) on a surface that faces `n`.
fn sky_light(sky: u32, n: vec3<f32>) -> vec3<f32> {
    if (sky > 0u) {
        var s = lighting.room_skies[sky - 1u].sh;
        return irradiance(s, n);
    }
    return irradiance_sh(0u, n);
}

// Call it with an array of the function's own: one straight out of a storage buffer does not compile on macOS, where the
// shader is translated for Metal (SPIRV-Cross gives the two different types).
fn irradiance(s: array<vec4<f32>, 9>, n: vec3<f32>) -> vec3<f32> {
    let x = n.x;
    let y = n.y;
    let z = n.z;
    let b1 = 0.48860252 * 2.0 / 3.0;
    var c = s[0].rgb * 0.2820948;
    c += s[1].rgb * (-b1 * y);
    c += s[2].rgb * (b1 * z);
    c += s[3].rgb * (-b1 * x);
    c += s[4].rgb * (0.27313712 * x * y);
    c += s[5].rgb * (-0.27313712 * z * y);
    c += s[6].rgb * (0.078847893 * (3.0 * z * z - 1.0));
    c += s[7].rgb * (-0.27313712 * x * z);
    c += s[8].rgb * (0.13656856 * (x * x - y * y));
    return c;
}

fn table_texel(i: u32) -> vec4<f32> {
    let t = light_tables[i];
    return vec4<f32>(unpack2x16float(t.x), unpack2x16float(t.y));
}

// MaterialConstant column `col` of lighting id `id` (read at the texel
// centre, as cb0[4]/cb0[5] address it).
fn light_constant(id: f32, col: u32) -> vec4<f32> {
    let size = lighting.sh[21];
    let row = min(u32(max(id, 0.0) + 0.5), u32(size.y) - 1u);
    return table_texel(row * u32(size.x) + col);
}

// MaterialData ramp k of lighting id `id` at x in [0, 1], filtered along x
// between texel centres (cb0[6..9]: u = x·(1 − 1/w) + 0.5/w, v at row
// 4·id + k).
fn light_ramp(id: f32, k: u32, x: f32) -> vec4<f32> {
    let size = lighting.sh[21];
    let w = u32(size.z);
    let row = min(u32(max(id, 0.0) + 0.5) * 4u + k, u32(size.w) - 1u);
    let base = u32(size.x * size.y) + row * w;
    let f = clamp(x, 0.0, 1.0) * f32(w - 1u);
    let i = min(u32(f), w - 1u);
    return mix(table_texel(base + i), table_texel(base + min(i + 1u, w - 1u)), f - f32(i));
}

// One lighting id's rim term (`LightSunSkyPS`, t6 row 4·id + 2): the ramp by
// facing, tinted toward the albedo by |w| − 1 and, when w ≥ 0, by the
// directional light.
fn light_rim(id: f32, facing: f32, albedo: vec3<f32>, sun: vec3<f32>) -> vec3<f32> {
    let r = light_ramp(id, 2u, facing);
    let tint = vec3<f32>(1.0) + (abs(r.w) - 1.0) * (albedo - vec3<f32>(1.0));
    return r.rgb * tint * select(vec3<f32>(1.0), sun, r.w >= 0.0);
}

// The client's deferred sun-and-sky light (`LightSunSkyPS.ps_4_0.sho`,
// shader 0, its lighting-mode-0 case), for a world-space normal `n`, view
// direction `v` (eye to point), diffuse albedo, emissive, gloss (G-buffer
// o1.w) and the mix `s` between lighting ids `ids` (o1.xy, o1.z).
//
// The pass works in view space: G-buffer normals and positions, and a sun
// direction (cb1[7]) and SH (cb1[0..6]) that the frame lighting already
// holds rotated into the same view space. Verified with Frida on the login
// screen (2026-12-11): cb1[7] = (−0.666, 0.293, −0.686) is our world sun
// expressed along the camera's (right, up, −forward), and cb1[0]'s linear
// terms are our world SH's rotated the same way (−0.115, 0.232, −0.045 vs
// −0.109, 0.235, −0.044). Every term is a dot product or an SH evaluation
// of rotated vectors, so it is evaluated here in world space. The login sun
// lights the planet from behind.
//
//
//   albedo · (SH(n) · const.rgb + ramp0(n·l · 0.5 + 0.5) · sun · shadow)
//   + emissive
//   + ramp1((n·h)⁴) · sun specular · lerp(1, albedo, ramp1.w) · gloss
//     · (0.2 + 0.8 · shadow) · ramp0.w
//   + rim
//   + env(reflect(v, n), mip const.w) desaturated by ramp3.w · lerp(1, albedo, ramp1.w)
//     · ramp3(facing) · gloss
//
// The SH is the model SH with irradiance weights and no directional term;
// "sun" is the directional colour (cb1[8]) and "sun specular" the sun track's
// colour (cb1[9]); `shadow` is `sun_shadow`'s. **PROVISIONAL**: the
// environment cube is our own render of the sky (`env_map.rs`); lighting mode 1 (refraction-like, ids 61, 64,
// 65, 67) is lit as mode 0; the gloss scale cb2[1].w (instance +0x28) is
// taken as 1.
//
// `sky` is the sky it is lit by, `Item.room`'s x. In a room of a building the
// client draws this pass with that sector's own (`FUN_140366730`), for which
// cb1[8].w is 1 and so nothing takes from the sun: neither the shadow map nor
// what was baked (`FUN_140372af0`, `0x140372ce0`). `shadow` is then 1, which
// the caller sees to. **PROVISIONAL**: the clouds take nothing either, and
// what a room's surfaces reflect is its sky's dome as SH alone, without the
// blur, the bands and the models of the cube the client renders for it.
fn deferred_light(
    n_world: vec3<f32>, v_world: vec3<f32>, albedo: vec3<f32>, emissive: vec3<f32>,
    gloss: f32, s: f32, ids: vec2<f32>, shadow: f32, sky: u32,
) -> vec3<f32> {
    let n = n_world;
    let v = v_world;
    var l = lighting.sh[9].xyz;
    var sun = lighting.sh[10].rgb;
    var sun_spec = lighting.sh[11].rgb;
    if (sky > 0u) {
        l = lighting.room_skies[sky - 1u].toward.xyz;
        sun = lighting.room_skies[sky - 1u].sun.rgb;
        sun_spec = lighting.room_skies[sky - 1u].specular.rgb;
    }
    let half_lambert = dot(n, l) * 0.5 + 0.5;
    let n_h = clamp(dot(n, normalize(l - v)), 0.0, 1.0);
    let n_h4 = n_h * n_h * n_h * n_h;
    let facing = clamp(-dot(n, v), 0.0, 1.0);

    let ambient = mix(light_constant(ids.x, 0u), light_constant(ids.y, 0u), s);
    let diffuse = mix(light_ramp(ids.x, 0u, half_lambert), light_ramp(ids.y, 0u, half_lambert), s);
    var c = albedo * (sky_light(sky, n) * ambient.rgb + diffuse.rgb * sun * shadow) + emissive;

    let lit = 0.2 + 0.8 * shadow;
    let spec = mix(light_ramp(ids.x, 1u, n_h4), light_ramp(ids.y, 1u, n_h4), s);
    let metal = vec3<f32>(1.0) + spec.w * (albedo - vec3<f32>(1.0));
    c += spec.rgb * sun_spec * metal * gloss * lit * diffuse.w;

    let rim_sun = sun * lit;
    c += mix(light_rim(ids.x, facing, albedo, rim_sun), light_rim(ids.y, facing, albedo, rim_sun), s);

    // Environment (LightSunSkyPS t7): the sky cube along the view ray
    // reflected about the normal, at the material's mip (constant w),
    // desaturated toward its luminance by ramp 3's w, then scaled by the same
    // metal tint as the specular, ramp 3's colour (by facing) and the gloss.
    // The client reflects in view space and rotates the ray to world by
    // cb0[10..12]; reflecting in world space is the same ray.
    let env_ramp = mix(light_ramp(ids.x, 3u, facing), light_ramp(ids.y, 3u, facing), s);
    let away = reflect(v_world, n_world);
    var env: vec3<f32>;
    if (sky > 0u) {
        var dome = lighting.room_skies[sky - 1u].dome;
        env = clamp(irradiance(dome, away), vec3<f32>(0.0), vec3<f32>(1.5));
    } else {
        env = textureSampleLevel(env_map, env_sampler, away, ambient.w).rgb;
    }
    env = mix(env, vec3<f32>(dot(env, vec3<f32>(0.2125, 0.7154, 0.0721))), env_ramp.w);
    c += env * metal * env_ramp.rgb * gloss;
    return c;
}

fn ramp(r: vec2<f32>, x: f32) -> f32 {
    return clamp(x * r.x + r.y, 0.0, 1.0);
}

// How much of light `l` reaches `d`, a point as seen from where it shines from: over the distance, and by its edge
// (`LightPS`, a variant for each kind; `spec/rules/model-lights.md` §4).
fn light_reach(l: ModelLight, d: vec3<f32>) -> f32 {
    let kind = l.x.w;
    if (kind > 2.5) {
        // Parallel: by the depth down -z, and by how far off the way the light went the point is.
        let depth = -dot(d, l.z.xyz);
        if (depth < 0.0) {
            return 0.0;
        }
        let off = d - l.direction.xyz * (depth * l.direction.w);
        var edge: f32;
        if (kind < 3.5) {
            edge = ramp(l.edge.xy, length(off));
        } else {
            edge = ramp(l.edge.xy, abs(dot(off, l.x.xyz))) * ramp(l.edge.zw, abs(dot(off, l.y.xyz)));
        }
        return edge * ramp(l.reach.xy, depth) * ramp(l.reach.zw, depth);
    }
    let distance = length(d);
    var edge = 1.0;
    if (kind > 1.5) {
        let along_x = normalize(d - dot(d, l.y.xyz) * l.y.xyz);
        let along_y = normalize(d - dot(d, l.x.xyz) * l.x.xyz);
        edge = ramp(l.edge.xy, dot(along_x, l.direction.xyz)) * ramp(l.edge.zw, dot(along_y, l.direction.xyz));
    } else if (kind > 0.5) {
        edge = ramp(l.edge.xy, dot(d, l.direction.xyz) / max(distance, 1e-6));
    }
    return edge * ramp(l.reach.xy, distance) * ramp(l.reach.zw, distance);
}

// Side `face` of the mask `code` names at `uv`, filtered between its texels and held at its edge.
fn mask_at(code: u32, face: u32, uv: vec2<f32>) -> vec3<f32> {
    let side = 4u << ((code >> 1u) & 7u);
    let at = clamp(uv * f32(side) - 0.5, vec2<f32>(0.0), vec2<f32>(f32(side) - 1.0));
    let low = vec2<u32>(at);
    let high = min(low + 1u, vec2<u32>(side - 1u));
    let first = (code >> 4u) * 4096u + face * side * side;
    let f = fract(at);
    let top = mix(unpack4x8unorm(light_masks[first + low.y * side + low.x]).rgb,
        unpack4x8unorm(light_masks[first + low.y * side + high.x]).rgb, f.x);
    let bottom = mix(unpack4x8unorm(light_masks[first + high.y * side + low.x]).rgb,
        unpack4x8unorm(light_masks[first + high.y * side + high.x]).rgb, f.x);
    return mix(top, bottom, f.y);
}

// What light `l`'s masks leave of it at `d`, a point as seen from where it shines from (`LightPS`, the variants with t6 and
// t7): the near one's colour going over into the far one's from where the light begins to where it ends. A cube is looked up
// by the way to the point in the light's own axes, z turned round, a flat one where the point is across the outer edge.
// **PROVISIONAL**: a cone's tip is left out of where a flat one lies.
fn light_mask(l: ModelLight, d: vec3<f32>, way: vec3<f32>) -> vec3<f32> {
    let near = u32(l.ambient.w + 0.5) - 1u;
    let far = u32(l.colour.w + 0.5) - 1u;
    var uv: vec2<f32>;
    var face = 0u;
    if ((near & 1u) == 1u) {
        let c = vec3<f32>(dot(way, l.x.xyz), dot(way, l.y.xyz), -dot(way, l.z.xyz));
        let a = abs(c);
        if (a.x >= a.y && a.x >= a.z) {
            face = select(1u, 0u, c.x > 0.0);
            uv = vec2<f32>(select(c.z, -c.z, c.x > 0.0), -c.y) / a.x;
        } else if (a.y >= a.z) {
            face = select(3u, 2u, c.y > 0.0);
            uv = vec2<f32>(c.x, select(-c.z, c.z, c.y > 0.0)) / a.y;
        } else {
            face = select(5u, 4u, c.z > 0.0);
            uv = vec2<f32>(select(-c.x, c.x, c.z > 0.0), -c.y) / max(a.z, 1e-6);
        }
    } else {
        // How far across it goes: a beam's half widths, or a cone's at a depth of 1.
        let ends = -l.edge.yw / select(l.edge.xz, vec2<f32>(1.0), l.edge.xz == vec2<f32>(0.0));
        var wide = vec2<f32>(ends.x, select(ends.x, ends.y, l.x.w > 3.5));
        if (l.x.w < 2.5) {
            let c = clamp(vec2<f32>(ends.x, select(ends.x, ends.y, l.x.w > 1.5)), vec2<f32>(1e-3), vec2<f32>(1.0));
            wide = sqrt(1.0 - c * c) / c * max(-dot(d, l.z.xyz), 1e-4);
        }
        uv = vec2<f32>(dot(d, l.x.xyz), -dot(d, l.y.xyz)) / max(wide, vec2<f32>(1e-4));
    }
    uv = uv * 0.5 + 0.5;
    let first = mask_at(near, face, uv);
    if (near == far) {
        return first;
    }
    let depth = select(length(d), -dot(d, l.z.xyz), l.x.w > 2.5);
    let begin = select(0.0, -l.reach.y / max(l.reach.x, 1e-6), l.reach.x > 0.0);
    let end = -l.reach.w / min(l.reach.z, -1e-6);
    return mix(first, mask_at(far, face, uv), clamp((depth - begin) / max(end - begin, 0.001), 0.0, 1.0));
}

// The cell of the view world position `p` is in.
fn light_cell(p: vec3<f32>) -> u32 {
    let at = vec4<f32>(p, 1.0);
    let depth = max(dot(at, lighting.grid[2]), 1e-3);
    let place = vec2<f32>(dot(at, lighting.grid[0]), dot(at, lighting.grid[1])) / depth;
    let tile = clamp(floor((place * 0.5 + 0.5) * GRID_TILES.xy), vec2<f32>(0.0), GRID_TILES.xy - 1.0);
    let first = lighting.grid[3].x;
    let slice = select(floor(1.0 + log2(depth / first) * lighting.grid[3].y), 0.0, depth < first);
    return u32((min(slice, GRID_TILES.z - 1.0) * GRID_TILES.y + tile.y) * GRID_TILES.x + tile.x);
}

// What the models' lights add at world position `p` to what `deferred_light` gives there, whose arguments the rest
// are (`LightPS.ps_4_0.sho`, its lighting-mode-0 case, a pass per light drawn ONE/ONE):
//
//   (albedo · (ambient · const.rgb + ramp0(n·l · 0.5 + 0.5) · colour)
//    + ramp1((n·h)⁴) · colour · lerp(1, albedo, ramp1.w) · gloss · ramp0.w) · reach · intensity
//
// There is no rim, no environment and no shadow. The lights gone through are those of the cell `p` is in
// (`light_grid.rs`), and of them those that shine in room `room` (`Item.room`'s y).
fn model_lights(
    p: vec3<f32>, n: vec3<f32>, v: vec3<f32>, albedo: vec3<f32>, gloss: f32, s: f32, ids: vec2<f32>, room: u32,
) -> vec3<f32> {
    var sum = vec3<f32>(0.0);
    if (lighting.grid[3].z < 0.5) {
        return sum;
    }
    let list = lighting.grid_cells[light_cell(p)];
    let end = (list >> 8u) + (list & 255u);
    let ambient = mix(light_constant(ids.x, 0u), light_constant(ids.y, 0u), s).rgb;
    for (var at = list >> 8u; at < end; at++) {
        let i = (lighting.grid_lists[at >> 1u] >> ((at & 1u) * 16u)) & 0xFFFFu;
        let l = lighting.lights[i];
        if (((u32(select(l.y.w, l.z.w, room > 15u)) >> (room & 15u)) & 1u) == 0u) {
            continue;
        }
        let d = p - l.position.xyz;
        let reach = light_reach(l, d) * l.position.w;
        if (reach <= 0.0) {
            continue;
        }
        var way = l.direction.xyz;
        if (l.x.w < 2.5) {
            way = d / max(length(d), 1e-6);
        }
        let half_lambert = 0.5 - 0.5 * dot(n, way);
        let n_h = clamp(-dot(n, normalize(v + way)), 0.0, 1.0);
        let n_h4 = n_h * n_h * n_h * n_h;
        let diffuse = mix(light_ramp(ids.x, 0u, half_lambert), light_ramp(ids.y, 0u, half_lambert), s);
        let spec = mix(light_ramp(ids.x, 1u, n_h4), light_ramp(ids.y, 1u, n_h4), s);
        let metal = vec3<f32>(1.0) + spec.w * (albedo - vec3<f32>(1.0));
        var part = reach * (albedo * (l.ambient.rgb * ambient + diffuse.rgb * l.colour.rgb)
            + spec.rgb * l.colour.rgb * metal * (gloss * diffuse.w));
        if (l.colour.w > 0.5) {
            part *= light_mask(l, d, way);
        }
        sum += part;
    }
    return sum;
}

// What the client's target keeps of the light passes' sum: it has 8 bits a channel, 1 at most, and the passes are added into it
// (`spec/rules/post-process.md` §2), before the fog goes over them. Ours would only be cut off after the fog.
fn light_target(rgb: vec3<f32>) -> vec3<f32> {
    return clamp(rgb, vec3<f32>(0.0), vec3<f32>(1.0));
}

// One layer after sampling: colour split by its glow, plus its channels.
struct Layer {
    diffuse: vec3<f32>,
    emissive: vec3<f32>,
    height: f32,
    opacity: f32,
    gloss: f32,
    shader: f32,
};

// A layer's texture coordinates under its UV-mode scale s: the client's
// table matrix diag(s, s) with translation (0, 1 − s), so the tiling is
// anchored at v = 1.
fn layer_uv(uv: vec2<f32>, s: f32) -> vec2<f32> {
    return vec2<f32>(uv.x * s, uv.y * s + 1.0 - s);
}

// Layer i's UV: its coordinate set, the UV-mode scale, then its texture
// animation (ModelVS: dp4 of TEXCOORD0 or TEXCOORD1 with the layer's rows).
fn animated_uv(in: VsOut, i: u32) -> vec2<f32> {
    let uv = select(in.uv, in.uv1, mat.uv_set[i] > 0.5);
    let p = vec3<f32>(layer_uv(uv, mat.uv_scale[i]), 1.0);
    return vec2<f32>(dot(uv_row(2u * i).xyw, p), dot(uv_row(2u * i + 1u).xyw, p));
}

// Row `row` of the texture animation: the mesh's own, on the scene's clock, or
// for an effect submesh its play's, in the two blocks after its render state
// (`scene.rs` `uv_blocks`).
fn uv_row(row: u32) -> vec4<f32> {
    if (pc.glow.w > 0.5) {
        let state = u32(pc.glow.w + 0.5) - 1u;
        if (lighting.items[state].world[2].z > 0.5) {
            return lighting.items[state + 1u + row / 4u].world[row % 4u];
        }
    }
    return mat.uv_transform[row];
}

// A coordinate along one axis for a sampler that holds the edge: mirrored
// (mode 2) back into 0..1.
fn folded(x: f32, mode: u32) -> f32 {
    return select(x, 1.0 - abs(x - 2.0 * floor(x * 0.5) - 1.0), mode == 2u);
}

// How much of the edge is left at `x` along an axis `size` texels long: with a
// border (mode 3, transparent black) it goes within a texel, as the filter
// blends the two.
fn inside(x: f32, size: f32, mode: u32) -> f32 {
    return select(1.0, clamp(min(x, 1.0 - x) * size + 0.5, 0.0, 1.0), mode == 3u);
}

// Texture `t` of a layer at `uv`, read outside 0..1 as `address` (one of
// `mat.address`) says: the client gives each of a model's textures its own
// sampler (`m3::TextureAddress`).
fn layer_texture(t: texture_2d<f32>, uv: vec2<f32>, address: f32) -> vec4<f32> {
    let modes = u32(address + 0.5);
    let u = modes & 3u;
    let v = modes >> 2u;
    if (u == 1u && v == 1u) {
        return textureSample(t, samp, uv);
    }
    let at = vec2<f32>(folded(uv.x, u), folded(uv.y, v));
    var c: vec4<f32>;
    if (u == 1u) {
        c = textureSample(t, samp_clamp_v, at);
    } else if (v == 1u) {
        c = textureSample(t, samp_clamp_u, at);
    } else {
        c = textureSample(t, samp_clamp, at);
    }
    let size = vec2<f32>(textureDimensions(t));
    return c * inside(uv.x, size.x, u) * inside(uv.y, size.y, v);
}

// Layer i's glow colour, and in w what its glow is multiplied by: the
// material's and 1, or for a submesh of a unit or a stage's model whose glow
// changes over its sequences, those at its own time, in the block that many
// after its render state (`scene.rs` `effect_state_block`).
fn glow_colour(i: i32) -> vec4<f32> {
    if (pc.glow.w > 0.5) {
        let state = u32(pc.glow.w + 0.5) - 1u;
        let after = u32(lighting.items[state].world[2].w + 0.5);
        if (after > 0u) {
            return lighting.items[state + after].world[i];
        }
    }
    return vec4<f32>(mat.glow_colour[i].rgb, 1.0);
}

// Layer i's channels: each is its selector dotted with (colour.a, mask.b,
// mask.r, 1) when the layer reads its textures (combine.y bit i), else with
// (0, 0, 0, 1), its constant term alone. The client compiles the texture terms
// out of permutations whose key bit for the layer is clear (`FUN_14030e690`).
fn shade_layer(i: i32, colour: vec4<f32>, mask: vec4<f32>) -> Layer {
    var src = vec4<f32>(0.0, 0.0, 0.0, 1.0);
    if (((u32(mat.combine.y + 0.5) >> u32(i)) & 1u) != 0u) {
        src = vec4<f32>(colour.a, mask.b, mask.r, 1.0);
    }
    var l: Layer;
    l.height = dot(mat.channels[i], src);
    l.opacity = dot(mat.channels[4 + i], src);
    l.gloss = dot(mat.channels[8 + i], src);
    l.shader = dot(mat.channels[16 + i], src);
    let tint = glow_colour(i);
    let glow = dot(mat.channels[12 + i], src) * tint.w;
    l.diffuse = colour.rgb * (1.0 - glow);
    l.emissive = colour.rgb * glow * tint.rgb;
    return l;
}

// A layer's weight in the height blends: (height · scale + offset) · its
// vertex blend weight. Layers past the material's count have zero constants
// (the client clears them too), so they weigh nothing.
fn layer_weight(l: Layer, i: i32, v5: vec4<f32>) -> f32 {
    return (l.height * mat.height_scale[i] + mat.height_offset[i]) * v5[i];
}

// What a skin's pass reads off its ramp (rgb and alpha), and how much it applies here.
struct SkinPass {
    ramp: vec4<f32>,
    gate: f32,
}

// A model skin (`scene.rs` `skin_block`, `spec/rules/spell-animation.md` §5.2), as the `ModelPS` permutations with
// cb3 read it (forward shaders 10025 and 10028, keys 0x9DB0 and 0x9DD0). The mask takes layer 3's coordinates.
fn skin_pass(in: VsOut, k: mat4x4<f32>, masks: texture_2d<f32>, ramps: texture_2d<f32>) -> SkinPass {
    let mask = textureSample(masks, samp, animated_uv(in, 3u));
    let m = dot(mask, k[1]) * k[2].x + k[2].y;
    var out: SkinPass;
    out.gate = select(0.0, select(1.0, mask.a, k[0].z > 0.5), m >= k[0].y);
    // **PROVISIONAL**: the ramp is held at its ends (its sampler, s13, is not traced; a dissolve run to its end
    // reads twice the ramp's length, which would bring the mesh back if it wrapped).
    let size = vec2<f32>(textureDimensions(ramps));
    let u = clamp(k[0].x - m, 0.5 / size.x, 1.0 - 0.5 / size.x);
    out.ramp = textureSampleLevel(ramps, samp, vec2<f32>(u, (k[0].w + 0.5) / size.y), 0.0);
    return out;
}

// The client's layer combine. The forward `ModelPS` permutation is keyed by
// the material's combine family (`m3::Material::combine_family`, material
// +0x10 through `DAT_140b64088`) and one bit per layer that reads its
// textures (`FUN_14030e690`; draw key 0xD80 + family · 0x80 + bits · 2, e.g.
// 0x9D90 shader 10021 for family 0). Per family, with c the layers' colours
// and op their opacities; output opacity is layer 0's unless noted:
//
// - 0: layer 0 alone.
// - 1, 2: layer 1 over layer 0 by t = v5.w · op1 · height0.
// - 3: additive, c0 + op1 · c1.
// - 4: multiply detail, c0 · lerp(1, c1, op1).
// - 5: overlay detail, c0 · (1 + op1 · (2 · c1 − 1)).
// - 6: four layers by normalised squared weights w (see `layer_weight`, using
//   v5.xyzw); opacity Σ w · op.
// - 7, 8: three base layers the same way (v5.xyz), then layer 3 laid over
//   them by (Σ w · height) · v5.w · op3; opacity Σ w · op over the base.
//
// Verified against the real client: the PreGame sky and planet draws use
// keys 0xD80/0xD90 (family 0), 0xF80 (4) and 0x1090..0x109E (6) (Frida,
// 2026-12-11). The normal maps mix as the colours do, but family 1 bends by
// layer 0's alone where 2 mixes both, and 7 leaves layer 3's out where 8 lays
// it over the base (see `normal_map`). Parallax is not applied.
fn layered(in: VsOut) -> vec4<f32> {
    let family = i32(mat.combine.x + 0.5);
    let v5 = in.blend_weights;
    var ls: array<Layer, 4>;
    let uv0 = animated_uv(in, 0u);
    let c0 = layer_texture(colour0, uv0, mat.address[0].x);
    let m0 = layer_texture(mask0, uv0, mat.address[1].x);
    ls[0] = shade_layer(0, c0, m0);
    let uv1 = animated_uv(in, 1u);
    let c1 = layer_texture(colour1, uv1, mat.address[0].y);
    let m1 = layer_texture(mask1, uv1, mat.address[1].y);
    ls[1] = shade_layer(1, c1, m1);
    let uv2 = animated_uv(in, 2u);
    let c2 = layer_texture(colour2, uv2, mat.address[0].z);
    let m2 = layer_texture(mask2, uv2, mat.address[1].z);
    ls[2] = shade_layer(2, c2, m2);
    let uv3 = animated_uv(in, 3u);
    let c3 = layer_texture(colour3, uv3, mat.address[0].w);
    let m3 = layer_texture(mask3, uv3, mat.address[1].w);
    ls[3] = shade_layer(3, c3, m3);
    // The normal map's x (alpha) and y (green), as stored.
    var normal_map = vec2<f32>(m0.a, m0.g);

    var diffuse = ls[0].diffuse;
    var emissive = ls[0].emissive;
    var opacity = ls[0].opacity;
    // The deferred G-buffer's gloss and lighting-id mix: layer 0's gloss and
    // shader channels (the family-0 deferred `ModelPS`, shader 1465 for key
    // 0x3190, writes o1.w = saturate(gloss · cb2[1].w) and o1.z = shader).
    // **PROVISIONAL**: the height-blended families are taken to weight them
    // like the colour; their deferred permutations are not disassembled.
    var gloss = ls[0].gloss;
    var shader = ls[0].shader;
    if (family == 1 || family == 2) {
        let t = v5.w * ls[1].opacity * ls[0].height;
        diffuse = mix(diffuse, ls[1].diffuse, t);
        emissive = mix(emissive, ls[1].emissive, t);
        if (family == 2) {
            normal_map = mix(normal_map, vec2<f32>(m1.a, m1.g), t);
        }
    } else if (family == 3) {
        diffuse += ls[1].opacity * ls[1].diffuse;
        emissive += ls[1].opacity * ls[1].emissive;
    } else if (family == 4 || family == 5) {
        var detail = mix(vec3<f32>(1.0), c1.rgb, ls[1].opacity);
        if (family == 5) {
            detail = vec3<f32>(1.0) + ls[1].opacity * (2.0 * c1.rgb - vec3<f32>(1.0));
        }
        diffuse *= detail;
        emissive *= detail;
    } else if (family >= 6) {
        let base = select(3, 4, family == 6);
        var h = vec4<f32>(0.0);
        for (var i = 0; i < 4; i++) {
            if (i < base) {
                h[i] = layer_weight(ls[i], i, v5);
            }
        }
        let w = h * h / max(dot(h, h), 1e-12);
        diffuse = vec3<f32>(0.0);
        emissive = vec3<f32>(0.0);
        opacity = 0.0;
        var height = 0.0;
        gloss = 0.0;
        shader = 0.0;
        for (var i = 0; i < 4; i++) {
            diffuse += w[i] * ls[i].diffuse;
            emissive += w[i] * ls[i].emissive;
            opacity += w[i] * ls[i].opacity;
            height += w[i] * ls[i].height;
            gloss += w[i] * ls[i].gloss;
            shader += w[i] * ls[i].shader;
        }
        normal_map = w.x * normal_map + w.y * vec2<f32>(m1.a, m1.g) + w.z * vec2<f32>(m2.a, m2.g)
            + w.w * vec2<f32>(m3.a, m3.g);
        if (family != 6) {
            let t = height * v5.w * ls[3].opacity;
            diffuse = mix(diffuse, ls[3].diffuse, t);
            emissive = mix(emissive, ls[3].emissive, t);
            if (family == 8) {
                normal_map = mix(normal_map, vec2<f32>(m3.a, m3.g), t);
            }
        }
    }

    // An effect submesh's skin (light_dir.x: one more than its block's index in set 3, 0 for none). A dissolve
    // (kind 1) scales the opacity of what is blended by the ramp's alpha, and cuts the rest out where that is under
    // 1/255 (the deferred shader 1469); a glow (kind 2) replaces the colour, below.
    var glow = false;
    if (pc.glow.w > 0.5 && pc.light_dir.x > 0.5) {
        let k = lighting.items[u32(pc.light_dir.x + 0.5) - 1u].world;
        let s = skin_pass(in, k, skin_mask, skin_ramp);
        glow = k[2].z > 1.5;
        if (glow) {
            diffuse = vec3<f32>(0.0);
            emissive = s.gate * s.ramp.a * k[3].a * s.ramp.rgb * k[3].rgb;
        } else if (s.gate > 0.5) {
            let blended = mat.info.y > 0.5 || lighting.items[u32(pc.glow.w + 0.5) - 1u].world[2].y > 0.5;
            if (blended) {
                opacity *= s.ramp.a;
            } else if (s.ramp.a < 1.0 / 255.0) {
                discard;
            }
        }
    }

    // Glass (the deferred `ModelPS` of blend 7, key 0x7990, shader 7969): its opacity is the share of the diffuse that
    // is lit, and what is left of it colours the lit scene behind (t10), which joins what it emits.
    // **PROVISIONAL**: the blend takes the scene's part by the colour's luminance, not by each channel.
    var through = 0.0;
    if (mat.info.y > 5.5) {
        through = dot(diffuse, vec3<f32>(0.2125, 0.7154, 0.0721)) * (1.0 - opacity);
        diffuse *= opacity;
    }

    let item = u32(pc.params.w + 0.5);
    // An instance's colour multiplies what its layers reflect and emit (`ModelPS` cb2[6..7], `InteriorPS` cb0[33..34]).
    diffuse *= lighting.items[item].light.yzw;
    emissive *= lighting.items[item].light.yzw;

    // The push tint is the sky model's time-of-day tint (white for props).
    let alpha = opacity * in.colour.a * pc.tint.a;
    var tested = alpha;
    var a = clamp(max(alpha, mat.info.w), 0.0, 1.0);
    var cutoff = mat.info.z;
    // An effect submesh (glow.w, below) fades as the forward `ModelPS` does it: its alpha test and floor come before
    // the render state's opacity, and once that is below 254/255 an opaque material (no cutoff) loses its floor and
    // tests against 1/255 (cb2[1], `spec/rules/spell-animation.md` §5.1). `draw_mesh` blends it from then on.
    var fades = false;
    if (pc.glow.w > 0.5) {
        fades = lighting.items[u32(pc.glow.w + 0.5) - 1u].world[2].y > 0.5 && mat.info.y < 0.5;
        var least = mat.info.w;
        if (fades && cutoff <= 0.0) {
            least = 0.0;
            cutoff = 1.0 / 255.0;
        }
        tested = opacity * in.colour.a;
        a = clamp(max(tested, least) * pc.tint.a, 0.0, 1.0);
    } else if (pc.light_dir.w > 0.5 && pc.tint.a < 254.0 / 255.0 && mat.info.y < 0.5) {
        // So does a sky's model while its sky gives way to another (`draw_mesh` blends it).
        fades = true;
        tested = opacity * in.colour.a;
        a = clamp(tested * pc.tint.a, 0.0, 1.0);
        cutoff = max(cutoff, 1.0 / 255.0);
    }
    if (tested < cutoff) {
        discard;
    }
    // Diffuse is lit by the sky SH on the normal brought to world space. An
    // empty sky gives no diffuse light at all; only emissive shows.
    let world = lighting.items[item].world;
    // The normal map bends the normal in every family, in the deferred, the
    // translucent and the forward `ModelPS` (shaders 1465, 1481, 1509, 1533,
    // 1561, 1585, 1635, 1747 for families 0 to 7 and key 0x359E for 8): x =
    // 2A − 1 along the tangent, y = 2G − 1 along the bitangent, z = sqrt(1 −
    // min(x² + y², 1)) along the normal, then normalised. **PROVISIONAL**: the
    // shaders' parallax offset (cb1[26..27]) is not applied.
    var model_normal = normalize(in.normal);
    let xy = normal_map * 2.0 - vec2<f32>(1.0);
    let z = sqrt(1.0 - min(dot(xy, xy), 1.0));
    let bent = xy.x * in.tangent + xy.y * in.bitangent + z * model_normal;
    if (dot(bent, bent) > 1e-12) {
        model_normal = normalize(bent);
    }
    let world_normal = normalize((world * vec4<f32>(model_normal, 0.0)).xyz);
    // The camera comes in the push constants in model space: eye in
    // params.xyz, view axis in glow.xyz (params.w is the item index above).
    let to_eye = pc.params.xyz - in.model_pos;
    // A spell effect submesh's render state (glow.w > 0: one more than its block's index in set 3, `scene.rs`
    // `effect_state_block`), as the forward `ModelPS` applies it (`spec/rules/spell-animation.md` §5.1): the state's
    // colour multiplies diffuse and emissive before the added colour (cb2[3]) joins the emissive; then the rim
    // (cb2[9], cb2[10].x), f = (1 − sat(N.z)^power) · strength on the view-space normal's z, pulls the emissive
    // towards its colour and takes f off the diffuse. The tint then leaves the colour alone.
    var tint_rgb = pc.tint.rgb;
    if (pc.glow.w > 0.5) {
        let state = lighting.items[u32(pc.glow.w + 0.5) - 1u].world;
        diffuse *= tint_rgb;
        // A glow is drawn as blend 4 (`FUN_140328ba4`), for which the added colour is zeroed.
        emissive = emissive * tint_rgb + select(state[0].xyz, vec3<f32>(0.0), glow);
        tint_rgb = vec3<f32>(1.0);
        let axis = normalize((world * vec4<f32>(pc.glow.xyz, 0.0)).xyz);
        let nz = clamp(dot(world_normal, -axis), 0.0, 1.0);
        // exp2(log2(·)) as the shader's log / exp: 0 when N.z is 0.
        let f = (1.0 - exp2(log2(nz) * state[2].x)) * state[1].w;
        emissive = mix(emissive, state[1].xyz, f);
        diffuse *= 1.0 - f;
    }
    // Sky models (light_dir.w = 1) are drawn unlit: full-bright diffuse.
    // **PROVISIONAL**: which lighting the client gives sky models is not yet
    // traced; the old single-texture path drew them full-bright too.
    // Deferred-lit materials (lighting ids in combine.zw) take the client's
    // deferred light when the lighting tables loaded. The rest are lit like
    // the forward `ModelPS`: the frame SH alone, no sun term, from cb0[0..6],
    // which `FUN_1403283c0` fills with the same irradiance-weighted packing
    // (`FUN_140262d50`) as the deferred pass. Its normals and that SH are in
    // the same view space (Frida: the login cloud draw's cb0[0..6] is our
    // world SH rotated to the camera), so it is evaluated in world space, as
    // `deferred_light` is.
    let room = vec2<u32>(lighting.items[item].room.xy + 0.5);
    var rgb: vec3<f32>;
    if (pc.light_dir.w > 0.5) {
        rgb = diffuse * in.colour.rgb + emissive;
    } else if (mat.combine.z >= 0.0 && lighting.sh[11].w > 0.5) {
        let view = normalize((world * vec4<f32>(-to_eye, 0.0)).xyz);
        // The G-buffer keeps one 8-bit colour, the two together, and in its
        // alpha the emissive's share of the luminance (`ModelPS` o0), which
        // the light pass splits again (its cb0[3] is (1, 0)): what is over 1
        // is lost, and the emissive takes the whole's hue.
        let luma = vec3<f32>(0.2125, 0.7154, 0.0721);
        let whole = diffuse * in.colour.rgb + emissive;
        let share = clamp(dot(emissive, luma) / (dot(whole, luma) + 0.001), 0.0, 1.0);
        let stored = clamp(whole, vec3<f32>(0.0), vec3<f32>(1.0));
        let at = (world * vec4<f32>(in.model_pos, 1.0)).xyz;
        let albedo = stored * (1.0 - share);
        gloss = clamp(gloss, 0.0, 1.0);
        var shadow = 1.0;
        if (room.x == 0u) {
            shadow = sun_shadow(at, lighting.items[item].light.x);
        }
        rgb = deferred_light(
            world_normal, view, albedo, stored * share, gloss, shader, mat.combine.zw, shadow, room.x,
        );
        rgb += model_lights(at, world_normal, view, albedo, gloss, shader, mat.combine.zw, room.y);
        rgb = light_target(rgb);
    } else {
        // In a room of a building too it is the open air's (`structure-i3.md` §4).
        rgb = diffuse * irradiance_sh(0u, world_normal) * in.colour.rgb + emissive;
    }
    rgb *= tint_rgb;
    // A drop's outline: the shell its model carries under lighting id 56,
    // which `FUN_1403da9c0` names with the colour, half of it neutral as in the
    // other tints of a model (the plain grey is 0.394, and nearly white in the
    // real client). **PROVISIONAL**: that the colour stands in place of the
    // shell's light was not read.
    let outline = lighting.items[item].added.w;
    if (outline > 0.5 && mat.combine.z < 0.0 && mat.combine.w == 56.0) {
        let bits = u32(outline - 0.5);
        rgb = vec3<f32>(vec3<u32>(bits >> 16u, bits >> 8u, bits) & vec3<u32>(255u)) * (2.0 / 255.0);
    }
    // The unit's added colour, before the post-processing. **PROVISIONAL**: how
    // the client's shader combines it was not read (`unit-highlight.md` §4).
    rgb += lighting.items[item].added.rgb;

    // The fades scale only the output alpha (ModelPS).
    let facing = abs(dot(normalize(to_eye), normalize(in.normal)));
    let depth = dot(-to_eye, pc.glow.xyz);
    let fade = clamp(depth * mat.fades.x + mat.fades.y, 0.0, 1.0)
             * clamp(facing * mat.fades.z + mat.fades.w, 0.0, 1.0);
    let mode = i32(mat.info.y + 0.5);
    if (pc.light_dir.w < 0.5) {
        let at = (world * vec4<f32>(in.model_pos, 1.0)).xyz;
        if (mat.combine.z >= 0.0 || (mode == 0 && !fades)) {
            // In the G-buffer or in the translucent one: `FogPS` goes over its colour and leaves its opacity.
            // **PROVISIONAL**: so is what is opaque in the forward pass, whose blend state is not read.
            let fog = fog_solid(at);
            rgb = mix(rgb, fog.rgb, fog.a);
        } else if ((u32(mat.combine.y + 0.5) & 16u) == 0u) {
            // The forward `ModelPS`: toward what the blend leaves alone (cb2[0]), and an alpha blend's opacity goes too.
            let clear = 1.0 - fog_amount(at);
            rgb = mix(vec3<f32>(select(select(0.0, 1.0, mode == 5), 0.5, mode == 4)), rgb, clear);
            if (mode == 1 || fades) {
                a *= clear;
            }
        }
    }
    if (mode == 6) {
        return vec4<f32>(rgb, 1.0 - clamp(through, 0.0, 1.0));
    }
    if (mode == 1 || fades) {
        return vec4<f32>(rgb * a * fade, a * fade);
    }
    if (mode == 2) {
        return vec4<f32>(rgb * a, 1.0);
    }
    if (mode == 3) {
        return vec4<f32>(rgb * a, a * fade);
    }
    // Modulating blends: lerp from the neutral colour to the colour by
    // opacity (the fades scale only the output alpha, which the blend
    // ignores), 0.5 for blend 6 and white, halved for the 2× pipeline, for
    // blend 5.
    if (mode == 4) {
        return vec4<f32>(mix(vec3<f32>(0.5), rgb, a), a * fade);
    }
    if (mode == 5) {
        return vec4<f32>(mix(vec3<f32>(1.0), rgb, a) * 0.5, a * fade);
    }
    return vec4<f32>(rgb, select(a, 1.0, lighting.sh[10].w > 0.5));
}

// Emitted light of a fully glowing texel, as a multiple of its colour.
const GLOW_BOOST: f32 = 1.2;

@fragment
fn fs_main(in: VsOut) -> @location(0) vec4<f32> {
    return shade(in);
}

// A see-through model (`scene.rs` `Pass::Faded`): what `fs_main` gives, by the
// opacity of its item. What is opaque of it covers its pixel, whatever its
// alpha says; what blends is premultiplied; what glows is weighed by its alpha.
fn item_opacity() -> f32 {
    return lighting.items[u32(pc.params.w + 0.5)].room.z;
}

@fragment
fn fs_faded_solid(in: VsOut) -> @location(0) vec4<f32> {
    return vec4<f32>(shade(in).rgb, 1.0) * item_opacity();
}

@fragment
fn fs_faded_alpha(in: VsOut) -> @location(0) vec4<f32> {
    return shade(in) * item_opacity();
}

@fragment
fn fs_faded_additive(in: VsOut) -> @location(0) vec4<f32> {
    let c = shade(in);
    return vec4<f32>(c.rgb, c.a * item_opacity());
}

// The glow an effect that hangs on a unit gives the unit's own model (`scene.rs` `Scene::draw_unit_glows`,
// `spec/rules/spell-animation.md` §5.2): the effect's mask and ramp, from its own material set, over each submesh of the
// unit, by the unit's coordinates and opacity. light_dir.x is one more than its skin's block, as in `layered`.
@group(4) @binding(9) var unit_skin_mask: texture_2d<f32>;
@group(4) @binding(10) var unit_skin_ramp: texture_2d<f32>;

@fragment
fn fs_unit_glow(in: VsOut) -> @location(0) vec4<f32> {
    let k = lighting.items[u32(pc.light_dir.x + 0.5) - 1u].world;
    let s = skin_pass(in, k, unit_skin_mask, unit_skin_ramp);
    let a = clamp(shadow_opacity(in, 0u, colour0, mask0) * in.colour.a, 0.0, 1.0);
    if (a < max(mat.info.z, 1.0 / 255.0)) {
        discard;
    }
    let at = (lighting.items[u32(pc.params.w + 0.5)].world * vec4<f32>(in.model_pos, 1.0)).xyz;
    let glow = s.gate * s.ramp.a * k[3].a * s.ramp.rgb * k[3].rgb * (1.0 - fog_amount(at));
    return vec4<f32>(glow * a * item_opacity(), 1.0);
}

// The outline's mask (`scene/outline.rs`): 1 wherever `fs_main` leaves a pixel.
@fragment
fn fs_mask(in: VsOut) -> @location(0) vec4<f32> {
    let drawn = shade(in);
    // Read, so that the shading, and what it discards, is not dropped as unused.
    return vec4<f32>(1.0, 1.0, 1.0, max(drawn.a, 1.0));
}

// Cuts the holes of an alpha-tested material out of the shadow map
// (`scene/shadow_pass.rs`), as `ModelPS` does with draw key 0x1200 (shaders 10
// and 30): layer 0's opacity against the cutoff, or in the height-blended
// families the layers' opacities by their vertex weights as they stand.
@fragment
fn fs_shadow(in: VsOut) {
    if (mat.info.x < 0.5) {
        // The legacy path, as `shade` cuts it.
        let uv_s = select(pc.glow.w, 1.0, pc.glow.w <= 0.0);
        let a = textureSample(tex, samp, layer_uv(in.uv, uv_s)).a;
        if (pc.params.y > 0.5 && select(a, 1.0 - a, pc.params.z > 0.5) < pc.params.x) {
            discard;
        }
        return;
    }
    var opacity = shadow_opacity(in, 0u, colour0, mask0);
    if (mat.combine.x > 5.5) {
        opacity = opacity * in.blend_weights.x
            + shadow_opacity(in, 1u, colour1, mask1) * in.blend_weights.y
            + shadow_opacity(in, 2u, colour2, mask2) * in.blend_weights.z
            + shadow_opacity(in, 3u, colour3, mask3) * in.blend_weights.w;
    }
    if (opacity * in.colour.a < mat.info.z) {
        discard;
    }
}

// Layer i's opacity channel.
fn shadow_opacity(in: VsOut, i: u32, colour: texture_2d<f32>, mask: texture_2d<f32>) -> f32 {
    let uv = animated_uv(in, i);
    let c = layer_texture(colour, uv, mat.address[0][i]);
    let m = layer_texture(mask, uv, mat.address[1][i]);
    return shade_layer(i32(i), c, m).opacity;
}

// A terrain cell, as `LandPS` writes it into the G-buffer (`spec/rules/terrain.md`), and lit from there as a model is.
//
// Set 2 holds the colour maps (colour0..3) and normal maps (mask0..3) of the cell's four `WorldLayer`s, the tile's
// blend-map atlas (skin_mask, cell fields 17 and 18 added up) and its colour-map atlas (skin_ramp, field 13), both at
// in.uv. The files hold one level of each cell's maps, and so do we read: a smaller level would run the cells, and the
// unused rows between them, together, and bring in layers a cell does not have as bright dashes along its edge. Of `mat`
// it reads what `scene.rs` `set_land_layer` puts there.
fn land(in: VsOut) -> vec4<f32> {
    let blend = textureSampleLevel(skin_mask, samp, in.uv, 0.0);
    // Blend R, G, B weigh layers 0..2 and layer 3 takes the rest: with that mapping each layer's weight agrees across cell
    // edges to DXT precision, whichever order the neighbours list their layers in (`world.rs` `blend_channel_mapping`).
    let rest = 1.0 - blend.r - blend.g - blend.b;
    let there = step(vec4<f32>(0.5), mat.combine);
    var w = clamp(vec4<f32>(blend.rgb, rest), vec4<f32>(0.0), vec4<f32>(1.0)) * blend.a * there;
    // What no layer covers is grey.
    let bare = 1.0 - dot(w, vec4<f32>(1.0));

    let uv0 = land_uv(in, 0u);
    let uv1 = land_uv(in, 1u);
    let uv2 = land_uv(in, 2u);
    let uv3 = land_uv(in, 3u);
    let colours = mat4x4<f32>(
        textureSample(colour0, samp, uv0), textureSample(colour1, samp, uv1),
        textureSample(colour2, samp, uv2), textureSample(colour3, samp, uv3),
    );
    let normals = mat4x4<f32>(
        land_normal(textureSample(mask0, samp, uv0), 0u), land_normal(textureSample(mask1, samp, uv1), 1u),
        land_normal(textureSample(mask2, samp, uv2), 2u), land_normal(textureSample(mask3, samp, uv3), 3u),
    );

    var n = normalize(in.normal);
    // `lod.landLod` 1 and 2: the layer that stands higher at a place covers the others, and the normal maps bend the
    // light. 2 also shifts the maps by their heights, by an amount not known (`spec/rules/terrain.md` §4).
    if (pc.params.x > 0.5) {
        let heights = vec4<f32>(normals[0].r, normals[1].r, normals[2].r, normals[3].r);
        let h = (w * (heights * mat.height_scale + mat.height_offset) + vec4<f32>(0.001)) * there;
        w = h * h * ((1.0 - bare) / max(dot(h, h), 1e-9));
        n = normalize(
            land_bend(normals[0], 0u, n) * w.x + land_bend(normals[1], 1u, n) * w.y + land_bend(normals[2], 2u, n) * w.z
                + land_bend(normals[3], 3u, n) * w.w + n * bare,
        );
    }

    // Each layer's alpha is how much of it glows, and the rest of that how much it shines.
    let glows = vec4<f32>(colours[0].a, colours[1].a, colours[2].a, colours[3].a);
    let part = vec4<f32>(mat.glow_colour[0].a, mat.glow_colour[1].a, mat.glow_colour[2].a, mat.glow_colour[3].a);
    let emits = w * glows * part;
    let gloss = dot(w, glows * (1.0 - part));
    let second = dot(w, vec4<f32>(normals[0].b, normals[1].b, normals[2].b, normals[3].b));
    // The colour map tints by twice its RGB, and its alpha is the shadow baked into the ground (t10 scaled by cb0[4] =
    // (2, 1, 0, 0), `FUN_1403613f0`; o2.z).
    let map = textureSampleLevel(skin_ramp, samp, in.uv, 0.0);
    let tint = map.rgb * 2.0 * in.colour.rgb;
    let painted = colours * w - colours * emits;
    let glow = colours[0].rgb * mat.glow_colour[0].rgb * emits.x + colours[1].rgb * mat.glow_colour[1].rgb * emits.y
        + colours[2].rgb * mat.glow_colour[2].rgb * emits.z + colours[3].rgb * mat.glow_colour[3].rgb * emits.w;
    // The G-buffer's one 8-bit colour and the emissive's share of it, as `layered` splits them.
    let luma = vec3<f32>(0.2125, 0.7154, 0.0721);
    let emissive = glow * tint;
    let whole = (painted.rgb + vec3<f32>(0.5 * bare)) * tint + emissive;
    let share = clamp(dot(emissive, luma) / (dot(whole, luma) + 0.001), 0.0, 1.0);
    let stored = clamp(whole, vec3<f32>(0.0), vec3<f32>(1.0));
    let albedo = stored * (1.0 - share);

    // The shadow takes from the sun, and the fog goes over what is lit (`LightSunSkyPS`, `LightPS`, then `FogPS`).
    let shadow = sun_shadow(in.model_pos, map.a);
    let fog = fog_solid(in.model_pos);
    var lit: vec3<f32>;
    if (lighting.sh[11].w > 0.5) {
        // The two lighting ids the map's file gives the land (`TerrainPresetId`, `0x1402dbf30`), or without one 2 and 3
        // (`0x140af0748`), as all maps but Arcterra and the Hall of the Hundred do.
        let ids = vec2<f32>(2.0, 3.0);
        let view = normalize(in.model_pos - lighting.fog.eye.xyz);
        lit = deferred_light(n, view, albedo, stored * share, gloss, second, ids, shadow, 0u)
            + model_lights(in.model_pos, n, view, albedo, gloss, second, ids, 0u);
    } else {
        let sun = lighting.sh[10].rgb * max(dot(n, lighting.sh[9].xyz), 0.0);
        lit = albedo * (irradiance_sh(0u, n) + sun * shadow) + stored * share;
    }
    return vec4<f32>(mix(light_target(lit), fog.rgb, fog.a), 1.0);
}

// Where layer i of the land's maps is read: over world X and Z, or with a `Projection` of 1 or 2 over X or Z and down.
fn land_uv(in: VsOut, i: u32) -> vec2<f32> {
    let way = mat.combine[i] % 4.0;
    var at = in.uv1;
    if (way > 1.5) {
        at = vec2<f32>(select(in.uv1.y, in.uv1.x, way < 2.5), -in.model_pos.y);
    }
    return at * mat.uv_scale[i];
}

// Layer i's normal map's texel, or without one the empty one's (`Art\Dev\BLANK_Normal.tex`).
fn land_normal(texel: vec4<f32>, i: u32) -> vec4<f32> {
    return select(texel, vec4<f32>(0.0, 128.0 / 255.0, 1.0, 128.0 / 255.0), mat.combine[i] > 4.5);
}

// Layer i's normal in the world on ground whose own is n: its map's x and y along the way its texture runs
// (`LandVS`, by the layer's `Projection`).
fn land_bend(texel: vec4<f32>, i: u32, n: vec3<f32>) -> vec3<f32> {
    let way = mat.combine[i] % 4.0;
    let xy = vec2<f32>(2.0 * texel.a - 1.0, 1.0 - 2.0 * texel.g);
    let z = sqrt(1.0 - min(dot(xy, xy), 1.0));
    // N x Z, and X x N, which is also the down of a layer on the level.
    let across = vec3<f32>(n.y, -n.x, 0.0);
    let along = vec3<f32>(0.0, -n.z, n.y);
    let t = select(across, along, way > 2.5);
    let b = select(along, n * n.y - vec3<f32>(0.0, 1.0, 0.0), way > 1.5);
    return t * (xy.x * inverseSqrt(dot(t, t) + 1e-6)) + b * (xy.y * inverseSqrt(dot(b, b) + 1e-3)) + n * z;
}

fn shade(in: VsOut) -> vec4<f32> {
    if (pc.light_dir.w > 7.5) {
        return cloud(in);
    }
    // The fog over the sky (light_dir.w = 5, `scene/fog.rs` `build_sky_fog_mesh`): the client's `fogSkyPS` pass, the
    // fog map × the horizon's colour doubled, blended by its density and the sky's share of the fog.
    if (pc.light_dir.w > 4.5) {
        if (lighting.fog.eye.w < 0.5) {
            return vec4<f32>(0.0);
        }
        let map = fog_map(normalize(in.model_pos));
        let a = clamp(map.a * lighting.fog.up.w * lighting.fog.horizon.a, 0.0, 1.0);
        return vec4<f32>(clamp(map.rgb * lighting.fog.horizon.rgb, vec3<f32>(0.0), vec3<f32>(1.0)) * a, a);
    }
    // The land past the view distance (light_dir.w = 4): `LandLowPS`, the fog map's colour and nothing else, between the
    // view distance and `lod.farFogDistance`.
    if (pc.light_dir.w > 3.5) {
        let flat = length(in.model_pos.xz - lighting.fog.focus.xy);
        if (lighting.fog.eye.w < 0.5 || flat < lighting.fog.land.z || flat > lighting.fog.land.w) {
            discard;
        }
        return vec4<f32>(fog_land(fog_map(normalize(in.model_pos - lighting.fog.eye.xyz)).rgb, flat), 1.0);
    }
    // World terrain (`scene/world_view.rs`, light_dir.w = 3): world-space geometry.
    if (pc.light_dir.w > 2.5) {
        return land(in);
    }
    if (pc.light_dir.w > 1.5) {
        return vec4<f32>(sky_dome(in.model_pos), 1.0);
    }
    let n = normalize(in.normal);
    if (mat.info.x > 0.5) {
        return layered(in);
    }
    // Legacy path: a stand-in directional light with generous ambient (the world's figures and the costume windows';
    // the PreGame stage's go through `layered`, whose light their rigs give).
    let ndl = clamp(dot(n, normalize(pc.light_dir.xyz)), 0.0, 1.0);
    let lit = 0.45 + 0.55 * ndl;
    // Skybox models are emissive (stars, nebula) and drawn full-bright.
    let shade = mix(lit, 1.0, clamp(pc.light_dir.w, 0.0, 1.0));
    // Layer 0's UV-mode tiling (glow.w; 0 from draws that set none = 1).
    let uv_s = select(pc.glow.w, 1.0, pc.glow.w <= 0.0);
    let sampled = textureSample(tex, samp, layer_uv(in.uv, uv_s));
    var a = 1.0;
    if (pc.params.y > 0.5) {
        a = select(sampled.a, 1.0 - sampled.a, pc.params.z > 0.5);
    }
    if (pc.params.x > 0.0 && a < pc.params.x) {
        discard;
    }
    // Glow (self-illumination): a glowing texel ignores the light and also emits
    // on top, unattenuated by its opacity, so a mostly-clear glowing surface (the
    // Mordesh tanks) still reads bright over what's behind it.
    var glow = pc.glow.y;
    if (pc.glow.x > 1.5) {
        glow = (1.0 - sampled.a) * pc.glow.y;
    } else if (pc.glow.x > 0.5) {
        glow = sampled.a * pc.glow.y;
    }
    glow = clamp(glow, 0.0, 1.0);
    var texel = vec4<f32>(sampled.rgb, a) * pc.tint;
    // The item's colour and its added colour, as in `layered`.
    texel = vec4<f32>(texel.rgb * lighting.items[u32(pc.params.w + 0.5)].light.yzw, texel.a);
    var lit_rgb = texel.rgb * mix(shade, 1.0, glow) + lighting.items[u32(pc.params.w + 0.5)].added.rgb;
    var emissive = texel.rgb * (glow * GLOW_BOOST);
    if (pc.light_dir.w < 0.5) {
        let at = (lighting.items[u32(pc.params.w + 0.5)].world * vec4<f32>(in.model_pos, 1.0)).xyz;
        if (abs(pc.glow.z) > 0.5) {
            let fog = fog_solid(at);
            lit_rgb = mix(lit_rgb, fog.rgb, fog.a);
            emissive *= 1.0 - fog.a;
        } else {
            let clear = 1.0 - fog_amount(at);
            lit_rgb *= clear;
            emissive *= clear;
        }
    }
    if (pc.glow.z > 0.5) {
        return vec4<f32>(lit_rgb * texel.a + emissive, texel.a);
    }
    // The opaque pipeline (glow.z = −1) has blending disabled and ignores alpha; the additive
    // one scales colour by it.
    let solid = pc.glow.z < -0.5 && lighting.sh[10].w > 0.5;
    return vec4<f32>(lit_rgb + emissive, select(texel.a, 1.0, solid));
}
