// The outline around the marked unit (see `scene/outline.rs`): the client's `edgePS`, variant 0
// (`spec/rules/unit-highlight.md` §3.3).

struct Push {
    // The outline's colour; its alpha is not read, as `edgePS` does not read it.
    colour: vec4<f32>,
    // Near, far.
    planes: vec4<f32>,
};

var<immediate> pc: Push;
@group(0) @binding(0) var depth: texture_depth_2d;
@group(0) @binding(1) var mask: texture_2d<f32>;

// Past the edge of the frame the edge's own pixel counts, as with the client's clamped samplers.
fn in_frame(p: vec2<i32>) -> vec2<i32> {
    return clamp(p, vec2<i32>(0), vec2<i32>(textureDimensions(depth)) - 1);
}

fn linear_depth(p: vec2<i32>) -> f32 {
    let d = textureLoad(depth, in_frame(p), 0);
    let near = pc.planes.x;
    let far = pc.planes.y;
    return near * far / (far - d * (far - near));
}

fn inside(p: vec2<i32>) -> bool {
    return textureLoad(mask, in_frame(p), 0).r > 0.5;
}

@vertex
fn vs_screen(@builtin(vertex_index) v: u32) -> @builtin(position) vec4<f32> {
    let uv = vec2<f32>(f32((v << 1u) & 2u), f32(v & 2u));
    return vec4<f32>(uv * 2.0 - 1.0, 0.0, 1.0);
}

@fragment
fn fs_edge(@builtin(position) position: vec4<f32>) -> @location(0) vec4<f32> {
    let p = vec2<i32>(position.xy);
    if (!inside(p)) {
        discard;
    }
    let here = linear_depth(p);
    var edge = 0.0;
    for (var y = -1; y <= 1; y++) {
        for (var x = -1; x <= 1; x++) {
            let q = p + vec2<i32>(x, y);
            if ((x != 0 || y != 0) && !inside(q) && linear_depth(q) - here > 0.01) {
                // The corners weigh half what the sides do.
                edge += select(0.5, 0.25, x != 0 && y != 0);
            }
        }
    }
    edge = min(edge, 1.0);
    return vec4<f32>(pc.colour.rgb * edge, edge);
}
