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

// Per-bone skinning matrices for the mesh being drawn. For static meshes this is
// a single identity matrix (and every vertex binds bone 0 with weight 1), so the
// skinning blend below reduces to the identity.
@group(1) @binding(0) var<storage, read> skin: array<mat4x4<f32>>;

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
    @location(3) bone_indices: vec4<u32>,
    @location(4) bone_weights: vec4<f32>,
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
