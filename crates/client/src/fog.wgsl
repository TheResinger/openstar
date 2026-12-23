// The fog of the world's scene (`spec/rules/fog.md`), shared by the shaders that draw into it: `scene/fog.rs`
// `with_fog` puts this after each, with FOG_BLOCK standing for where that shader keeps the constants.
//
// The client draws its fog in passes over the G-buffer's depth (`FogPS`) and in the shaders of what is drawn after it
// (`ModelPS`, `ParticlePS`, `RibbonPS`), from a small map of the fog's colour toward each direction of the view (`SkyVS`
// and `SkyPS`, their variants 1). Here each pixel works out both for itself.

struct Fog {
    // The fog's light, SH in world axes, one RGB triple per coefficient.
    sh: array<vec4<f32>, 9>,
    // The dome's bands, top to bottom: the colour that multiplies the light, and how dense the fog is there.
    bands: array<vec4<f32>, 16>,
    // The heights of the bands' rings, four to a vector.
    heights: array<vec4<f32>, 4>,
    // Where the dome's top points; w: how much of the fog is laid over the sky.
    up: vec4<f32>,
    // The eye in the world; w: 1 with fog, 0 without.
    eye: vec4<f32>,
    // The X and Z the far fade is measured from, and its scale and offset.
    focus: vec4<f32>,
    // The distance curve's exponent and scale (`FogPS` cb1[1].xy).
    curve: vec4<f32>,
    // What the fog is multiplied by over the sky and on the farthest land.
    horizon: vec4<f32>,
    // The far land's turn to that, by its distance: scale and offset; then where that land starts and ends.
    land: vec4<f32>,
    // The sky's own dome: where its top points, and the colour of each band, added to its light.
    sky_up: vec4<f32>,
    sky_bands: array<vec4<f32>, 16>,
};

// The fog's light toward world direction `n`, with the irradiance weights `FUN_140262d50` packs the SH with.
fn fog_light(n: vec3<f32>) -> vec3<f32> {
    let b1 = 0.48860252 * 2.0 / 3.0;
    var c = FOG_BLOCK.sh[0].rgb * 0.2820948;
    c += b1 * (FOG_BLOCK.sh[2].rgb * n.z - FOG_BLOCK.sh[1].rgb * n.y - FOG_BLOCK.sh[3].rgb * n.x);
    c += 0.27313712 * (FOG_BLOCK.sh[4].rgb * n.x * n.y - FOG_BLOCK.sh[5].rgb * n.z * n.y - FOG_BLOCK.sh[7].rgb * n.x * n.z);
    c += 0.078847893 * FOG_BLOCK.sh[6].rgb * (3.0 * n.z * n.z - 1.0);
    c += 0.13656856 * FOG_BLOCK.sh[8].rgb * (n.x * n.x - n.y * n.y);
    return c;
}

// Where world direction `d` meets a dome whose top points to `up`, as `openstar_vfs::sky::fog::fog_band` finds it: the
// band above, and how far it is toward the next one down.
fn dome_ring(d: vec3<f32>, up: vec3<f32>) -> vec2<f32> {
    let y = clamp(dot(d, up), -1.0, 1.0);
    let height = y / sqrt(max(1.0 - y * y, 1e-8));
    // The last ring above it.
    var i = 0u;
    for (var step = 8u; step > 0u; step = step >> 1u) {
        if (height < FOG_BLOCK.heights[(i + step) >> 2u][(i + step) & 3u]) {
            i += step;
        }
    }
    i = min(i, 14u);
    let above = FOG_BLOCK.heights[i >> 2u][i & 3u];
    let below = FOG_BLOCK.heights[(i + 1u) >> 2u][(i + 1u) & 3u];
    var t = (above - height) / (above - below);
    // The two ends are cones, from a ring to a pole.
    if (i == 0u) {
        t = 1.0 - (below - height) / (below - height - above);
    } else if (i == 14u) {
        t = (above - height) / (above - height - below);
    }
    return vec2<f32>(f32(i), clamp(t, 0.0, 1.0));
}

// The fog's band toward world direction `d`.
fn fog_band(d: vec3<f32>) -> vec4<f32> {
    let ring = dome_ring(d, FOG_BLOCK.up.xyz);
    let i = u32(ring.x);
    return mix(FOG_BLOCK.bands[i], FOG_BLOCK.bands[i + 1u], ring.y);
}

// The sky's.
fn sky_band(d: vec3<f32>) -> vec3<f32> {
    let ring = dome_ring(d, FOG_BLOCK.sky_up.xyz);
    let i = u32(ring.x);
    return mix(FOG_BLOCK.sky_bands[i].rgb, FOG_BLOCK.sky_bands[i + 1u].rgb, ring.y);
}

// The fog map toward world direction `d`: the fog's colour, and its density. The client's holds 8 bits a channel.
fn fog_map(d: vec3<f32>) -> vec4<f32> {
    let band = fog_band(d);
    return vec4<f32>(clamp(2.0 * fog_light(d) * band.rgb, vec3<f32>(0.0), vec3<f32>(1.0)), band.a);
}

fn fog_curve(x: f32) -> f32 {
    return clamp(exp2(x * FOG_BLOCK.curve.x) * FOG_BLOCK.curve.y - FOG_BLOCK.curve.y, 0.0, 1.0);
}

// Both kinds of fog together: `near`, by the distance from the eye, and the fade to nothing but fog at the end of the
// view distance, by the level distance `flat` from the point the camera looks at.
fn fog_both(near: f32, flat: f32) -> f32 {
    let far = clamp(flat * FOG_BLOCK.focus.z + FOG_BLOCK.focus.w, 0.0, 1.0);
    return near + far * (1.0 - near);
}

// The colour the farthest land takes, `flat` from the point the camera looks at.
fn fog_land(colour: vec3<f32>, flat: f32) -> vec3<f32> {
    let t = clamp(flat * FOG_BLOCK.land.x + FOG_BLOCK.land.y, 0.0, 1.0);
    return colour * mix(vec3<f32>(1.0), FOG_BLOCK.horizon.rgb, t);
}

// The fog on what the client keeps in its G-buffer (`FogPS`) at world position `p`: its colour, and how much of it.
fn fog_solid(p: vec3<f32>) -> vec4<f32> {
    if (FOG_BLOCK.eye.w < 0.5) {
        return vec4<f32>(0.0);
    }
    let ray = p - FOG_BLOCK.eye.xyz;
    let distance = length(ray);
    let map = fog_map(ray / max(distance, 1e-6));
    let flat = length(p.xz - FOG_BLOCK.focus.xy);
    return vec4<f32>(fog_land(map.rgb, flat), fog_both(fog_curve(map.a * (distance * distance + distance)), flat));
}

// How much fog what is drawn after that has in front of it at `p` (`ModelPS`, `ParticlePS`, `RibbonPS`): the density
// of the map and the odd metre are not in their curve.
fn fog_amount(p: vec3<f32>) -> f32 {
    if (FOG_BLOCK.eye.w < 0.5) {
        return 0.0;
    }
    let ray = p - FOG_BLOCK.eye.xyz;
    return fog_both(fog_curve(dot(ray, ray)), length(p.xz - FOG_BLOCK.focus.xy));
}

// A particle's or a ribbon's colour `c` at `p` with the fog in front of it: toward the fog's colour in an alpha blend
// (mode 0), toward what the blend leaves alone in the others (1 multiply, 2 additive, 3 2× multiply), so that they
// vanish in it (`spec/rules/particles.md` §9.3).
fn fog_over(c: vec3<f32>, p: vec3<f32>, blend: f32) -> vec3<f32> {
    let f = fog_amount(p);
    if (blend > 2.5) {
        return mix(c, vec3<f32>(0.5), f);
    }
    if (blend > 1.5) {
        return c * (1.0 - f);
    }
    if (blend > 0.5) {
        return mix(c, vec3<f32>(1.0), f);
    }
    if (f <= 0.0) {
        return c;
    }
    return mix(c, fog_map(normalize(p - FOG_BLOCK.eye.xyz)).rgb, f);
}
