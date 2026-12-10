// Scene shader for the login planet: textured, head-lit Lambert shading.
// Compiled to SPIR-V at startup by naga (see scene.rs).

struct Push {
    mvp: mat4x4<f32>,
    // xyz: world-space light direction. w: 1 = unlit (emissive skybox), 0 = lit.
    light_dir: vec4<f32>,
    // RGBA tint multiplied into the sampled texel (sky time-of-day tint; white
    // for the planet).
    tint: vec4<f32>,
};
// naga spells the push-constant address space `immediate`; its SPIR-V backend
// emits it as the PushConstant storage class.
var<immediate> pc: Push;

struct VsOut {
    @builtin(position) clip_pos: vec4<f32>,
    @location(0) normal: vec3<f32>,
    @location(1) uv: vec2<f32>,
};

@vertex
fn vs_main(
    @location(0) position: vec3<f32>,
    @location(1) normal: vec3<f32>,
    @location(2) uv: vec2<f32>,
) -> VsOut {
    var out: VsOut;
    out.clip_pos = pc.mvp * vec4<f32>(position, 1.0);
    out.normal = normal;
    out.uv = uv;
    return out;
}

@group(0) @binding(0) var tex: texture_2d<f32>;
@group(0) @binding(1) var samp: sampler;

@fragment
fn fs_main(in: VsOut) -> @location(0) vec4<f32> {
    let n = normalize(in.normal);
    // Soft directional light with generous ambient so the dark hemisphere still
    // reads (a planet lit by a star plus scattered light).
    let ndl = clamp(dot(n, normalize(pc.light_dir.xyz)), 0.0, 1.0);
    let lit = 0.45 + 0.55 * ndl;
    // Skybox models are emissive (stars, nebula) and drawn full-bright.
    let shade = mix(lit, 1.0, clamp(pc.light_dir.w, 0.0, 1.0));
    let texel = textureSample(tex, samp, in.uv) * pc.tint;
    // Alpha is carried through for the blended passes; the opaque pipeline has
    // blending disabled and ignores it.
    return vec4<f32>(texel.rgb * shade, texel.a);
}
