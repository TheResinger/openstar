// Model effects' ribbons (spec/rules/particles.md §11.7 and §11.8): the unlit variants of the client's RibbonVS and
// RibbonPS. The CPU lays the strip's vertices (ribbons.rs); here the texture coordinate is stretched, turned and put
// in its sheet frame, the textures are blended over the life, and the tint and the soft edge applied.
//
// Not built yet: lighting and the normal map, the distortion map and water.

struct Params {
    // The camera's rotation (view space about the eye) and projection.
    view: mat4x4<f32>,
    projection: mat4x4<f32>,
    eye: vec4<f32>,
    // Near and far planes.
    depth: vec4<f32>,
    // The particles' light, which shares the buffer; the ribbons are unlit.
    light: array<vec4<f32>, 12>,
    // `fog.wgsl`.
    fog: Fog,
};

struct Ribbon {
    // The texture matrix's rows; the soft-edge distance, and the blend mode.
    row_u: vec4<f32>,
    row_v: vec4<f32>,
    // A sheet frame's place and size in the texture.
    sheet: vec4<f32>,
    // The oldest end's U, 1 / the length in U, and whether the texture is stretched over it; the texture blend.
    stretch: vec4<f32>,
    // The texture blend's range over the remaining life, and its sharpness; 1 when the ribbon is fogged.
    range: vec4<f32>,
    // The model instance's tint times the intensity.
    tint: vec4<f32>,
};

struct Push {
    ribbon: u32,
    first: u32,
};

@group(0) @binding(0) var<storage, read> params: Params;
@group(0) @binding(2) var scene_depth: texture_depth_2d;
@group(0) @binding(4) var<storage, read> ribbons: array<Ribbon>;
@group(0) @binding(5) var repeating: sampler;
@group(1) @binding(0) var t0: texture_2d<f32>;
@group(2) @binding(0) var t1: texture_2d<f32>;
@group(3) @binding(0) var t2: texture_2d<f32>;

var<immediate> push: Push;

struct VsOut {
    @builtin(position) clip: vec4<f32>,
    @location(0) uv: vec2<f32>,
    @location(1) colour: vec4<f32>,
    // Remaining life ÷ life.
    @location(2) left: f32,
    // Distance in front of the camera.
    @location(3) depth: f32,
    // The place in the world.
    @location(4) place: vec3<f32>,
};

@vertex
fn vs_main(
    @location(0) position: vec3<f32>,
    @location(1) colour: vec4<f32>,
    @location(2) uv: vec2<f32>,
    @location(3) left: f32,
) -> VsOut {
    let r = ribbons[push.ribbon];
    let view = params.view * vec4<f32>(position, 1.0);
    var u = uv.x;
    if r.stretch.z > 0.5 {
        u = (u - r.stretch.x) * r.stretch.y;
    }
    let at = vec3<f32>(u, uv.y, 1.0);
    var out: VsOut;
    out.clip = params.projection * view;
    out.uv = vec2<f32>(dot(r.row_u.xyz, at), dot(r.row_v.xyz, at)) * r.sheet.zw + r.sheet.xy;
    out.colour = colour;
    out.left = left;
    out.depth = -view.z;
    out.place = params.eye.xyz + position;
    return out;
}

@fragment
fn fs_main(in: VsOut) -> @location(0) vec4<f32> {
    let r = ribbons[push.ribbon];
    var c = textureSample(t0, repeating, in.uv);
    let other = textureSample(t1, repeating, in.uv);
    let map = textureSample(t2, repeating, in.uv).r;
    let mode = i32(r.stretch.w);
    if mode != 0 {
        let past = in.left - r.range.x;
        var scale = 0.0;
        if r.range.y != r.range.x {
            scale = 1.0 / (r.range.y - r.range.x);
        }
        var k = 0.0;
        if mode == 1 {
            // This mode alone does not divide by the range.
            k = saturate(past / max(map, 1e-6));
        } else if mode == 2 {
            k = saturate(past * scale / max(map, 1e-6));
        } else {
            k = saturate(past * scale);
        }
        if mode < 3 {
            k = saturate((k - 0.5) * r.range.z + 0.5);
        }
        if mode == 1 || mode == 3 {
            c = mix(c, other, k);
        } else {
            c = c * (1.0 - k);
        }
    }
    c = c * in.colour;
    // The instance's tint: with its w set the colour turns grey and takes the tint's, else it is multiplied by it.
    if r.tint.w != 0.0 {
        c = vec4<f32>(dot(c.rgb, vec3<f32>(0.21, 0.72, 0.07)) * r.tint.rgb, c.a);
    } else {
        c = vec4<f32>(c.rgb * r.tint.rgb, c.a);
    }
    let soft = r.row_u.w;
    if soft > 0.0 {
        let d = textureLoad(scene_depth, vec2<i32>(in.clip.xy), 0);
        let near = params.depth.x;
        let far = params.depth.y;
        let scene = near * far / (far - d * (far - near));
        c.a = c.a * saturate((scene - in.depth) / soft);
    }
    let blend = r.row_v.w;
    if r.range.w > 0.5 {
        c = vec4<f32>(fog_over(c.rgb, in.place, blend), c.a);
    }
    if blend > 0.5 && blend < 1.5 {
        // Multiply: what the blend leaves alone where the ribbon is clear.
        return vec4<f32>(vec3<f32>(1.0) + c.a * (c.rgb - vec3<f32>(1.0)), c.a);
    }
    if blend > 2.5 {
        // 2× multiply.
        return vec4<f32>(vec3<f32>(0.5) + c.a * (c.rgb - vec3<f32>(0.5)), c.a);
    }
    return c;
}
