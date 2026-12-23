// The wind over the ground around the camera (`wind.rs`, `scene/clutter_pass.rs`), after the client's `WindSine2dPS`,
// `WindLocalPS` and `WindPhysicsPS` (`FUN_14035dbe0`, `spec/rules/clutter.md` §6). The client draws them into three
// textures in turn; here one pass over a buffer does all three for each half metre of ground.

// Rust: `wind.rs` `WindSource`.
struct Source {
    place: vec4<f32>,
    force: vec4<f32>,
    waves: vec4<f32>,
}

// Rust: `scene/clutter_pass.rs` `WindBlock`.
struct Wind {
    // xy: the ground's corner it starts at (x and z), z: a texel's size, w: how many texels a side.
    ground: vec4<f32>,
    // x: the time gone by (s), y: what is left of the speed and the bend after it, z: how hard the bend pulls back,
    // w: how many sources there are.
    step: vec4<f32>,
    sources: array<Source, 64>,
}

@group(0) @binding(0) var<uniform> wind: Wind;
// By texel, wrapped around the ground: the speed the bend changes at (xy) and the bend (zw), along x and z.
@group(0) @binding(1) var<storage, read_write> bends: array<vec4<f32>>;

fn source_force(s: Source, p: vec2<f32>) -> vec2<f32> {
    let d = p - s.place.xy;
    let far = length(d);
    let near = 1.0 - clamp(far * s.place.z, 0.0, 1.0);
    if (s.place.w > 0.5) {
        return (s.force.xy + d / max(far, 1e-4) * s.force.w) * s.force.z * near;
    }
    let u = s.waves.x * d.x + s.waves.y * d.y + s.waves.z;
    let v = -s.waves.y * d.x + s.waves.x * d.y + s.waves.w;
    return s.force.xy * max(sin(u) * sin(v) * s.force.z + s.force.w, 0.0) * near;
}

@compute @workgroup_size(8, 8)
fn cs_wind(@builtin(global_invocation_id) id: vec3<u32>) {
    let side = u32(wind.ground.w);
    if (id.x >= side || id.y >= side) {
        return;
    }
    // The ground this texel stands for: its place in the wrapped map, moved by whole maps to where the camera is.
    let size = wind.ground.z * wind.ground.w;
    let texel = vec2<f32>(id.xy) * wind.ground.z;
    let p = texel + ceil((wind.ground.xy - texel) / size) * size;
    let at = id.y * side + id.x;
    let was = bends[at];
    var force = -wind.step.z * was.zw;
    for (var i = 0u; i < u32(wind.step.w); i++) {
        force += source_force(wind.sources[i], p);
    }
    let speed = force * wind.step.x + was.xy * wind.step.y;
    bends[at] = vec4<f32>(speed, speed * wind.step.x + was.zw * wind.step.y);
}
