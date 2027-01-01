// The frame as drawn so far, turned to grey under the error screen: technique 2 of the client's
// `Shaders\ScreenPS.sho`, which mixes the screen below with its luminance by `fade`.

struct Push {
    fade: f32,
};
var<immediate> pc: Push;

@group(0) @binding(0) var below: texture_2d<f32>;

@vertex
fn vs_main(@builtin(vertex_index) i: u32) -> @builtin(position) vec4<f32> {
    // One triangle over the whole frame.
    return vec4<f32>(f32(i & 1u) * 4.0 - 1.0, f32(i >> 1u) * 4.0 - 1.0, 0.0, 1.0);
}

@fragment
fn fs_main(@builtin(position) at: vec4<f32>) -> @location(0) vec4<f32> {
    let c = textureLoad(below, vec2<i32>(at.xy), 0);
    let grey = vec3<f32>(dot(c.rgb, vec3<f32>(0.2125, 0.7154, 0.0721)));
    return vec4<f32>(mix(c.rgb, grey, pc.fade), 1.0);
}
