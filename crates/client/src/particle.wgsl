// Model effects' particles (spec/rules/particles.md §9): the base variants of the client's ParticleGPUVS and
// ParticlePS. The CPU moves the particles (particles.rs); here each one becomes a quad, its life curves are read from
// the ten samples the CPU baked, and its texture, colour and fades are applied.
//
// The particle array is read as it is laid out (0x1C bytes, 7 words): position (3 × f32), velocity (4 × f16),
// remaining and total life (i16 each), size × 255 (i16) and the spawn counter (u16).
//
// Not built yet: the +0x998 curves and the velocity kinds 3 and 4 (drawn as 1 and 2).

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
    // Columns, animates, loops, the scale of the effect's bone.
    sheet2: vec4<f32>,
    // Pulse mode, its low and high, the blend mode.
    pulse: vec4<f32>,
    // The model instance's tint, (1, 1, 1, 0) for none.
    tint: vec4<f32>,
    // The fade by the depth: its slope and offset. Whether a velocity-aligned quad's length follows the speed, and
    // that length as a multiple of the size.
    fade: vec4<f32>,
    // The particles' acceleration in the world. w: whether the normals point away from `centre`.
    acceleration: vec4<f32>,
    // How it is lit: 0 not at all, 1 per vertex, 2 by the normal map, 3 with a specular too; the share of the colour
    // the light leaves alone; the signs of the normal map's X and Y.
    light: vec4<f32>,
    // The specular colour and power.
    specular: vec4<f32>,
    // The target point in the world, and how far a normal map's normals turn to those from it.
    centre: vec4<f32>,
    // x: 1 when the particles are fogged. y: 1 / the size of the space they live in, in the world.
    fogged: vec4<f32>,
    // The axes, in the world, that a quad of orientation 3 or 4 is turned in (`quad_axes`).
    axes: array<vec4<f32>, 3>,
    // The texture blend over the life (0 none, 1 to t1 through the map t2, 2 the alpha gone through t2, 3 and 4 the
    // same with no map), where in the life it starts, 1 / how much of it it takes, its sharpness.
    blend: vec4<f32>,
};

struct Params {
    // The camera's rotation (view space about the eye) and projection.
    view: mat4x4<f32>,
    projection: mat4x4<f32>,
    // The eye in the world.
    eye: vec4<f32>,
    // Near and far planes.
    depth: vec4<f32>,
    // The sky's light, as scene.wgsl takes it: nine SH coefficients (9), the direction to the sun, the sun's colour
    // and its specular's.
    light: array<vec4<f32>, 12>,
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
// The normal map t4, or in texture blend 1, which no lit emitter has, the map t2.
@group(2) @binding(0) var t4: texture_2d<f32>;
// The texture blend's own: t1 in 1 and 3, the map t2 in 2.
@group(3) @binding(0) var blend_texture: texture_2d<f32>;

var<immediate> push: Push;

struct VsOut {
    @builtin(position) clip: vec4<f32>,
    @location(0) uv: vec2<f32>,
    @location(1) colour: vec4<f32>,
    // Distance in front of the camera.
    @location(2) depth: f32,
    // In view space: where it is, and the quad's normal and tangent (the direction of its U).
    @location(3) view: vec3<f32>,
    @location(4) normal: vec3<f32>,
    @location(5) tangent: vec3<f32>,
    // The place in the world.
    @location(6) place: vec3<f32>,
    // Its age, 0 to 1.
    @location(7) age: f32,
};

// The sky's ambient on normal `v` in view space (FUN_140262d50's packing: scene.wgsl `irradiance_sh`).
fn ambient(v: vec3<f32>) -> vec3<f32> {
    let n = (vec4<f32>(v, 0.0) * params.view).xyz;
    let b1 = 0.48860252 * 2.0 / 3.0;
    var c = params.light[0].rgb * 0.2820948;
    c += params.light[1].rgb * (-b1 * n.y);
    c += params.light[2].rgb * (b1 * n.z);
    c += params.light[3].rgb * (-b1 * n.x);
    c += params.light[4].rgb * (0.27313712 * n.x * n.y);
    c += params.light[5].rgb * (-0.27313712 * n.z * n.y);
    c += params.light[6].rgb * (0.078847893 * (3.0 * n.z * n.z - 1.0));
    c += params.light[7].rgb * (-0.27313712 * n.x * n.z);
    c += params.light[8].rgb * (0.13656856 * (n.x * n.x - n.y * n.y));
    return c;
}

// The direction to the sun in view space.
fn sun() -> vec3<f32> {
    return (params.view * vec4<f32>(params.light[9].xyz, 0.0)).xyz;
}

// The unit vector from the target point to `view`.
fn from_target(e: u32, view: vec3<f32>) -> vec3<f32> {
    let centre = (params.view * vec4<f32>(params.emitters[e].centre.xyz - params.eye.xyz, 1.0)).xyz;
    return (view - centre) / max(length(view - centre), 1e-6);
}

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

// `v` made a unit vector, or left as it is when it has no direction.
fn unit(v: vec3<f32>) -> vec3<f32> {
    return v / max(length(v), 1e-12);
}

// The turn of a quad by the angles about its axes: Z alone (mode 0), Z then X then Y (1), or Z then Y then X (2).
fn turned(mode: f32, angle: vec3<f32>) -> mat3x3<f32> {
    let c = cos(angle);
    let s = sin(angle);
    let z = mat3x3<f32>(vec3<f32>(c.z, s.z, 0.0), vec3<f32>(-s.z, c.z, 0.0), vec3<f32>(0.0, 0.0, 1.0));
    if mode < 0.5 {
        return z;
    }
    let x = mat3x3<f32>(vec3<f32>(1.0, 0.0, 0.0), vec3<f32>(0.0, c.x, s.x), vec3<f32>(0.0, -s.x, c.x));
    let y = mat3x3<f32>(vec3<f32>(c.y, 0.0, -s.y), vec3<f32>(0.0, 1.0, 0.0), vec3<f32>(s.y, 0.0, c.y));
    if mode < 1.5 {
        return y * x * z;
    }
    return x * y * z;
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
    let angle = v.angle.xyz + v.speed.xyz * t + 0.5 * v.accel.xyz * t * t;
    let turn = turned(look.y, angle);
    let offset = turn * vec3<f32>((corner.x - sc.x) * size, (sc.y - corner.y) * size, 0.0);
    // Its frame for the light: the vertex shader gives the turn's first and last row, not its columns.
    var tangent = vec3<f32>(turn[0].x, turn[1].x, turn[2].x);
    var normal = vec3<f32>(turn[0].z, turn[1].z, turn[2].z);

    let relative = world - params.eye.xyz;
    var view = (params.view * vec4<f32>(relative, 1.0)).xyz;
    if look.z > 0.5 {
        // Along the velocity, as it runs in the view, depth and all (ParticleGPUVS variants 60 and 64, keys 60 and
        // 120): half the size across it, the length × the stretch curve × the size along it, neither turned.
        let own = params.emitters[e].fogged.y;
        let speed = sc.w * length(velocity) * own;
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
            reach = min(reach, length(way) * own * sheet2.w);
        }
        tangent = across;
        normal = normalize(cross(across, along));
        view = view + (corner.x - sc.x) * 0.5 * size * across + (sc.y - corner.y) * reach * along;
    } else if look.x > 1.5 && look.x < 2.5 {
        // Upright: turning about the world's vertical to face the camera.
        let right = vec3<f32>(params.view[0].x, params.view[1].x, params.view[2].x);
        var flat_right = vec3<f32>(right.x, 0.0, right.z);
        if dot(flat_right, flat_right) < 1e-8 {
            flat_right = vec3<f32>(1.0, 0.0, 0.0);
        }
        let across = normalize(flat_right);
        let w = across * offset.x + vec3<f32>(0.0, offset.y, 0.0);
        tangent = (params.view * vec4<f32>(across * tangent.x + vec3<f32>(0.0, tangent.y, 0.0), 0.0)).xyz;
        normal = (params.view * vec4<f32>(cross(across, vec3<f32>(0.0, 1.0, 0.0)), 0.0)).xyz;
        view = (params.view * vec4<f32>(relative + w, 1.0)).xyz;
    } else if look.x > 0.5 && look.x < 1.5 {
        // Flat in the world's XZ plane. Here too the frame is rows, of the view's turn × the quad's.
        let w = vec3<f32>(offset.x, offset.z, offset.y);
        let c = cos(angle.z);
        let s = sin(angle.z);
        let u = (params.view * vec4<f32>(c, 0.0, -s, 0.0)).xyz;
        let up = params.view[1].xyz;
        let down = (params.view * vec4<f32>(s, 0.0, c, 0.0)).xyz;
        tangent = vec3<f32>(u.x, up.x, down.x);
        normal = vec3<f32>(u.y, up.y, down.y);
        view = (params.view * vec4<f32>(relative + w, 1.0)).xyz;
    } else if look.x > 2.5 {
        // In the XY plane of the world's axes (3) or the bone's (4), whatever the camera does (keys 6 and 8, turned 16
        // and 18): U and up go through them after the turn, each made unit again. The light's frame is rows of the
        // turn here too, not made unit (keys 1516 and 1518).
        let a = params.emitters[e].axes;
        let axes = mat3x3<f32>(a[0].xyz, a[1].xyz, a[2].xyz);
        let across = unit(axes * turn[0]);
        let up = unit(axes * turn[1]);
        let w = ((corner.x - sc.x) * across + (sc.y - corner.y) * up) * size;
        tangent = (params.view * vec4<f32>(axes * tangent, 0.0)).xyz;
        normal = (params.view * vec4<f32>(axes * normal, 0.0)).xyz;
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
    // texture, and a first frame of 1. Taken as a repeating sampler; the client goes by the texture's own address
    // flags (spec/rules/spell-animation.md 5.1), which are not read here.
    let cell = vec2<f32>(column, row) * sheet.xy;
    uv = uv * sheet.xy + cell - floor(cell + vec2<f32>(0.0001));

    var colour = mix(sa.xyz, sb.xyz, v.angle.w);
    let light = params.emitters[e].light.x;
    if light > 0.5 && light < 1.5 {
        var n = normal;
        if params.emitters[e].acceleration.w > 0.5 {
            n = from_target(e, view);
        }
        colour = colour * (ambient(n) + params.light[10].rgb * saturate(dot(n, sun())));
    }

    var out: VsOut;
    out.clip = params.projection * vec4<f32>(view, 1.0);
    out.uv = uv;
    out.colour = vec4<f32>(colour, alpha);
    out.age = age;
    out.depth = -view.z;
    out.view = view;
    out.normal = normal;
    out.tangent = tangent;
    // Back out of the view, which is a rotation alone.
    out.place = params.eye.xyz + (vec4<f32>(view, 0.0) * params.view).xyz;
    return out;
}

@fragment
fn fs_main(in: VsOut) -> @location(0) vec4<f32> {
    let e = push.emitter;
    var c = textureSample(t0, linear_sampler, in.uv);
    let map = textureSample(t4, linear_sampler, in.uv);
    let other = textureSample(blend_texture, linear_sampler, in.uv);
    let turn = params.emitters[e].blend;
    if turn.x > 0.5 {
        // ParticlePS keys 34, 66, 98 and 130.
        var k = (in.age - turn.y) * turn.z;
        if turn.x < 1.5 {
            k = k / max(map.r, 1e-6);
        } else if turn.x < 2.5 {
            k = k / max(other.a, 1e-6);
        }
        k = saturate((saturate(k) - 0.5) * turn.w + 0.5);
        if turn.x < 1.5 || turn.x > 2.5 && turn.x < 3.5 {
            c = mix(c, other, k);
        } else {
            c.a = c.a * (1.0 - k);
        }
    }
    c = c * in.colour;
    let light = params.emitters[e].light;
    var shine = 0.0;
    if light.x > 1.5 {
        // The normal map (X in its alpha, Y in its green, Z in its blue) in the quad's frame, not made unit again.
        let m = normalize(map.agb * 2.0 - 1.0);
        let side = cross(in.normal, in.tangent) * light.w;
        var n = in.tangent * light.z * m.x + side * m.y + in.normal * m.z;
        if params.emitters[e].acceleration.w > 0.5 {
            // With normals from the target point the client puts the normal through the frame a second time.
            let out = mix(in.normal, from_target(e, in.view), params.emitters[e].centre.w);
            n = in.tangent * n.x + side * n.y + out * n.z;
        }
        // PROVISIONAL: the sun's shadow (the draw's +0x2C) is taken as none.
        let facing = saturate(dot(n, sun()));
        var lit = c.rgb * (ambient(n) + params.light[10].rgb * facing);
        lit = mix(lit, c.rgb, light.y);
        if light.x > 2.5 {
            // The specular, by the map's red. It shows through the fades below.
            let specular = params.emitters[e].specular;
            let half_way = normalize(sun() - normalize(in.view));
            let k = pow(saturate(dot(n, half_way)), specular.w) * min(facing * 16.0, 1.0);
            lit += map.r * specular.rgb * params.light[11].rgb * k;
            shine = map.r * in.colour.a * k;
        }
        c = vec4<f32>(lit, c.a);
    }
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
    c.a = max(shine, c.a);
    let blend = params.emitters[e].pulse.w;
    // The fog goes over the lit and tinted colour, and into what each blend writes (particles.md §9.3's table).
    if params.emitters[e].fogged.x > 0.5 {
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
