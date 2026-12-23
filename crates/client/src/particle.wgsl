// Model effects' particles (spec/rules/particles.md §9): the base variants of the client's ParticleGPUVS and
// ParticlePS. The CPU moves the particles (particles.rs); here each one becomes a quad, its life curves are read from
// the ten samples the CPU baked, and its texture, colour and fades are applied.
//
// The particle array is read as it is laid out (0x1C bytes, 7 words): position (3 × f32), velocity (4 × f16),
// remaining and total life (i16 each), size × 255 (i16) and the spawn counter (u16).
//
// Not built yet: lighting (rec+0x18), the texture blend (+0x984, t1 and t2), the +0x998 curves, orientations 3
// and 4 and the velocity kinds 3 and 4 (drawn as 1 and 2).

struct Sample {
    // Colour curve A's RGB and the opacity.
    a: vec4<f32>,
    // Colour curve B's RGB and the size curve.
    b: vec4<f32>,
    // The pivot (UV), the stretch, the speed curve.
    c: vec4<f32>,
};

struct Variation {
    // X, Y, Z rotation angle; the colour mix.
    angle: vec4<f32>,
    // X, Y, Z rotation speed (per s); the first sheet frame.
    speed: vec4<f32>,
    // X, Y, Z rotation acceleration (per s²); the pulse period (ms).
    accel: vec4<f32>,
    // U, V flip signs.
    flip: vec4<f32>,
};

struct Emitter {
    samples: array<Sample, 10>,
    variations: array<Variation, 32>,
    // Orientation, rotation mode, the velocity kind (0 for none), the soft-particle distance.
    look: vec4<f32>,
    // A sheet frame's size in UV, ms per frame, frame count.
    sheet: vec4<f32>,
    // Columns, animates, loops, the model's scale.
    sheet2: vec4<f32>,
    // Pulse mode, its low and high, the blend mode.
    pulse: vec4<f32>,
    // The model instance's tint, (1, 1, 1, 0) for none.
    tint: vec4<f32>,
    // The fade by the depth: its slope and offset. Whether a velocity-aligned quad's length follows the speed, and
    // that length as a multiple of the size.
    fade: vec4<f32>,
    // The particles' acceleration in the world.
    // w: 1 when the particles are fogged.
    acceleration: vec4<f32>,
};

struct Params {
    // The camera's rotation (view space about the eye) and projection.
    view: mat4x4<f32>,
    projection: mat4x4<f32>,
    // The eye in the world.
    eye: vec4<f32>,
    // Near and far planes.
    depth: vec4<f32>,
    // `fog.wgsl`.
    fog: Fog,
    emitters: array<Emitter>,
};

struct Push {
    emitter: u32,
    first: u32,
};

@group(0) @binding(0) var<storage, read> params: Params;
@group(0) @binding(1) var<storage, read> particles: array<u32>;
@group(0) @binding(2) var scene_depth: texture_depth_2d;
@group(0) @binding(3) var linear_sampler: sampler;
@group(1) @binding(0) var t0: texture_2d<f32>;

var<immediate> push: Push;

struct VsOut {
    @builtin(position) clip: vec4<f32>,
    @location(0) uv: vec2<f32>,
    @location(1) colour: vec4<f32>,
    // Distance in front of the camera.
    @location(2) depth: f32,
    // The place in the world.
    @location(3) place: vec3<f32>,
};

fn low_i16(w: u32) -> f32 {
    return f32(bitcast<i32>(w << 16u) >> 16u);
}

fn high_i16(w: u32) -> f32 {
    return f32(bitcast<i32>(w) >> 16u);
}

fn rotate(v: vec2<f32>, angle: f32) -> vec2<f32> {
    let c = cos(angle);
    let s = sin(angle);
    return vec2<f32>(c * v.x - s * v.y, s * v.x + c * v.y);
}

@vertex
fn vs_main(@builtin(vertex_index) vertex: u32, @builtin(instance_index) instance: u32) -> VsOut {
    let e = push.emitter;
    let base = (push.first + instance) * 7u;
    let world = vec3<f32>(
        bitcast<f32>(particles[base]),
        bitcast<f32>(particles[base + 1u]),
        bitcast<f32>(particles[base + 2u]),
    );
    let velocity = vec3<f32>(unpack2x16float(particles[base + 3u]), unpack2x16float(particles[base + 4u]).x);
    let life = particles[base + 5u];
    let remaining = low_i16(life);
    let total = max(high_i16(life), 1.0);
    let packed = particles[base + 6u];
    let size0 = low_i16(packed) / 255.0;
    let counter = packed >> 16u;

    // The curves: the age (clamped below 1) between the baked samples.
    let age_ms = total - remaining;
    let age = clamp(age_ms / total, 0.0, 0.999);
    let t = age_ms * 0.001;
    let at = age * 9.0;
    let i = u32(at);
    let f = at - f32(i);
    let s0 = params.emitters[e].samples[i];
    let s1 = params.emitters[e].samples[i + 1u];
    let sa = mix(s0.a, s1.a, f);
    let sb = mix(s0.b, s1.b, f);
    let sc = mix(s0.c, s1.c, f);
    let v = params.emitters[e].variations[counter % 32u];
    let look = params.emitters[e].look;
    let sheet = params.emitters[e].sheet;
    let sheet2 = params.emitters[e].sheet2;
    let pulse = params.emitters[e].pulse;

    var size = size0 * sb.w * sheet2.w;
    var alpha = sa.w;
    // The pulse: a triangle wave over the variation's period.
    if pulse.x > 0.5 && v.accel.w > 0.0 {
        let p = 1.0 - abs(2.0 * fract(age_ms / v.accel.w) - 1.0);
        let k = mix(pulse.y, pulse.z, p);
        if pulse.x < 1.5 {
            size = size * k;
        } else {
            alpha = alpha * k;
        }
    }

    // The quad's corner (a strip: 0,0 1,0 0,1 1,1) about the pivot, V down the screen.
    let corner = vec2<f32>(f32(vertex & 1u), f32(vertex >> 1u));
    var offset = vec3<f32>((corner.x - sc.x) * size, (sc.y - corner.y) * size, 0.0);
    let angle = v.angle.xyz + v.speed.xyz * t + 0.5 * v.accel.xyz * t * t;
    offset = vec3<f32>(rotate(offset.xy, angle.z), offset.z);
    if look.y > 0.5 {
        // PROVISIONAL: the other two axes' order is not traced.
        let yz = rotate(offset.yz, angle.x);
        offset = vec3<f32>(offset.x, yz.x, yz.y);
        let zx = rotate(offset.zx, angle.y);
        offset = vec3<f32>(zx.y, offset.y, zx.x);
    }

    let relative = world - params.eye.xyz;
    var view = (params.view * vec4<f32>(relative, 1.0)).xyz;
    if look.z > 0.5 {
        // Along the velocity, as it runs in the view, depth and all (ParticleGPUVS variants 60 and 64, keys 60 and
        // 120): half the size across it, the length × the stretch curve × the size along it, neither turned.
        let speed = sc.w * length(velocity);
        let moving = (params.view * vec4<f32>(velocity, 0.0)).xyz;
        var along = vec3<f32>(0.0, 1.0, 0.0);
        if dot(moving, moving) > 1e-12 {
            along = normalize(moving);
        }
        // Flying straight at the camera there is no across to it but the screen's.
        var across = vec3<f32>(1.0, 0.0, 0.0);
        if along.z <= 0.99 && dot(along.xy, along.xy) > 1e-12 {
            across = vec3<f32>(normalize(vec2<f32>(along.y, -along.x)), 0.0);
        }
        let fade = params.emitters[e].fade;
        var reach = size * sc.z * fade.w * select(1.0, speed, fade.z > 0.5);
        if look.z > 1.5 && look.z < 2.5 || look.z > 3.5 {
            // No longer than the way it has come.
            let way = velocity * sc.w * t + params.emitters[e].acceleration.xyz * (0.5 * t * t);
            reach = min(reach, length(way) * sheet2.w);
        }
        view = view + (corner.x - sc.x) * 0.5 * size * across + (sc.y - corner.y) * reach * along;
    } else if look.x > 1.5 && look.x < 2.5 {
        // Upright: turning about the world's vertical to face the camera.
        let right = vec3<f32>(params.view[0].x, params.view[1].x, params.view[2].x);
        var flat_right = vec3<f32>(right.x, 0.0, right.z);
        if dot(flat_right, flat_right) < 1e-8 {
            flat_right = vec3<f32>(1.0, 0.0, 0.0);
        }
        let w = normalize(flat_right) * offset.x + vec3<f32>(0.0, offset.y, 0.0);
        view = (params.view * vec4<f32>(relative + w, 1.0)).xyz;
    } else if look.x > 0.5 && look.x < 1.5 {
        // Flat in the world's XZ plane.
        let w = vec3<f32>(offset.x, offset.z, offset.y);
        view = (params.view * vec4<f32>(relative + w, 1.0)).xyz;
    } else {
        view = view + offset;
    }

    // The texture: flipped by the variation, then the sheet's frame.
    var uv = corner;
    if v.flip.x < 0.0 {
        uv.x = 1.0 - uv.x;
    }
    if v.flip.y < 0.0 {
        uv.y = 1.0 - uv.y;
    }
    var frame = v.speed.w;
    if sheet2.y > 0.5 {
        frame = frame + floor(age_ms / sheet.z);
        if sheet2.z > 0.5 {
            frame = frame - floor(frame / sheet.w) * sheet.w;
        } else {
            frame = min(frame, sheet.w - 1.0);
        }
    }
    let column = frame - floor(frame / sheet2.x) * sheet2.x;
    let row = floor(frame / sheet2.x);
    // A frame past the texture's edge comes round again: the stun stars (Stun_15.m3) have one frame, the whole
    // texture, and a first frame of 1. PROVISIONAL: taken as a repeating sampler, whose state is not traced.
    let cell = vec2<f32>(column, row) * sheet.xy;
    uv = uv * sheet.xy + cell - floor(cell + vec2<f32>(0.0001));

    var out: VsOut;
    out.clip = params.projection * vec4<f32>(view, 1.0);
    out.uv = uv;
    out.colour = vec4<f32>(mix(sa.xyz, sb.xyz, v.angle.w), alpha);
    out.depth = -view.z;
    // Back out of the view, which is a rotation alone.
    out.place = params.eye.xyz + (vec4<f32>(view, 0.0) * params.view).xyz;
    return out;
}

@fragment
fn fs_main(in: VsOut) -> @location(0) vec4<f32> {
    let e = push.emitter;
    var c = textureSample(t0, linear_sampler, in.uv) * in.colour;
    // The instance's tint: with its w set the colour turns grey and takes the tint's, else it is multiplied by it.
    let tint = params.emitters[e].tint;
    if tint.w != 0.0 {
        c = vec4<f32>(dot(c.rgb, vec3<f32>(0.21, 0.72, 0.07)) * tint.rgb, c.a);
    } else {
        c = vec4<f32>(c.rgb * tint.rgb, c.a);
    }
    // Gone within a unit of the camera, or for environment particles from 7 units away to 10.
    let fade = params.emitters[e].fade;
    c.a = c.a * saturate(in.depth * fade.x + fade.y);
    // Soft particles: fade out over rec+0x88 in front of what is behind.
    let soft = params.emitters[e].look.w;
    if soft > 0.0 {
        let d = textureLoad(scene_depth, vec2<i32>(in.clip.xy), 0);
        let near = params.depth.x;
        let far = params.depth.y;
        let scene = near * far / (far - d * (far - near));
        c.a = c.a * saturate((scene - in.depth) / soft);
    }
    let blend = params.emitters[e].pulse.w;
    if params.emitters[e].acceleration.w > 0.5 {
        c = vec4<f32>(fog_over(c.rgb, in.place, blend), c.a);
    }
    if blend > 0.5 && blend < 1.5 {
        // Multiply: what the blend leaves alone where the particle is clear.
        return vec4<f32>(vec3<f32>(1.0) + c.a * (c.rgb - vec3<f32>(1.0)), c.a);
    }
    if blend > 2.5 {
        // 2× multiply.
        return vec4<f32>(vec3<f32>(0.5) + c.a * (c.rgb - vec3<f32>(0.5)), c.a);
    }
    return c;
}
