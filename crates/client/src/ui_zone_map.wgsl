// The zone map's picture, after the client's own pixel shader (`Shaders/ZoneMapPS`, variants 0 and 2, described in
// `spec/rules/zone-map-window.md` §3): the zone's art under the hexes that are not explored or not in the zone, their
// edges, and the overlay types' hexes. The client draws the two in two passes over the same rect; here they are one.

struct Push {
    screen: vec2<f32>,
    alpha_only: u32,
    pad: u32,
};
var<immediate> pc: Push;

@group(0) @binding(0) var art: texture_2d<f32>;
@group(0) @binding(1) var samp: sampler;

// Must match `picture_words` in ui_zone_map.rs.
struct Map {
    // The hexes with a cell, [x0, y0, x1, y1).
    bounds: vec4<i32>,
    // The world x and z of the art's corner.
    origin: vec2<f32>,
    // The world units the whole art spans.
    span: f32,
    // The rows of colours: the overlay types', then the three hex states'.
    rows: u32,
    // Each row's fill and edge as RGBA floats, then a word per cell: the hex state, and the overlay type << 8.
    words: array<u32>,
};
@group(1) @binding(0) var<storage, read> map: Map;

const NO_OVERLAY: u32 = 255u;

struct VsOut {
    @builtin(position) pos: vec4<f32>,
    @location(0) uv: vec2<f32>,
    @location(1) color: vec4<f32>,
};

@vertex
fn vs_main(
    @location(0) pos: vec2<f32>,
    @location(1) uv: vec2<f32>,
    @location(2) color: vec4<f32>,
    @location(3) tile: vec4<f32>,
) -> VsOut {
    var o: VsOut;
    let ndc = pos / pc.screen * 2.0 - vec2<f32>(1.0, 1.0);
    o.pos = vec4<f32>(ndc.x, -ndc.y, 0.0, 1.0);
    o.uv = uv;
    o.color = color;
    return o;
}

fn hex_at(world: vec2<f32>) -> vec2<f32> {
    let x = world.x * 0.03125 + 1024.5;
    let z = world.y * 0.036084 + 1183.41333;
    let row = floor(z);
    let a = floor(x + z * 0.5) - 2.0 * row;
    let b = floor(a * 0.333333 + 0.001);
    let c = floor(x - z * 0.5) - row;
    let d = floor(((c - 3.0 * b) + (a - 3.0 * b) + 1.0) * 0.333333 + 0.001);
    return vec2<f32>(2.0 * b + row + d, floor((row - d) * 0.5));
}

// The hex state and the overlay type under a point. Past the bounds they are 0, as the client's hex textures read.
fn cell(world: vec2<f32>) -> vec2<u32> {
    let h = vec2<i32>(hex_at(world));
    if (h.x < map.bounds.x || h.y < map.bounds.y || h.x >= map.bounds.z || h.y >= map.bounds.w) {
        return vec2<u32>(0u, 0u);
    }
    let i = (h.y - map.bounds.y) * (map.bounds.z - map.bounds.x) + (h.x - map.bounds.x);
    let w = map.words[map.rows * 8u + u32(i)];
    return vec2<u32>(w & 0xffu, (w >> 8u) & 0xffu);
}

// A row's fill (0) or edge (1) colour; clear past the rows.
fn row_color(row: u32, edge: u32) -> vec4<f32> {
    if (row >= map.rows) {
        return vec4<f32>(0.0);
    }
    let i = row * 8u + edge * 4u;
    return vec4<f32>(
        bitcast<f32>(map.words[i]),
        bitcast<f32>(map.words[i + 1u]),
        bitcast<f32>(map.words[i + 2u]),
        bitcast<f32>(map.words[i + 3u]),
    );
}

@fragment
fn fs_main(i: VsOut) -> @location(0) vec4<f32> {
    let world = i.uv * map.span + map.origin;
    let step = vec2<f32>(dpdx(i.uv.x), dpdy(i.uv.y)) * map.span;

    // How much of an edge the pixel is, from the cells one pixel around it: a whole one with a different side
    // neighbour, half with a corner one. The edge takes the lowest value's colour.
    let centre = cell(world);
    var low = centre;
    var edge = vec2<f32>(0.0);
    for (var y = -1; y <= 1; y++) {
        for (var x = -1; x <= 1; x++) {
            if (x == 0 && y == 0) {
                continue;
            }
            let c = cell(world + vec2<f32>(f32(x), f32(y)) * step);
            low = min(low, c);
            edge += select(vec2<f32>(0.0), vec2<f32>(select(0.5, 1.0, x == 0 || y == 0)), c != centre);
        }
    }
    edge = min(edge, vec2<f32>(1.0));

    // The hexes bulge under a light from the north west, which falls off from the map's middle.
    let hex = hex_at(world);
    let odd = hex.x - 2.0 * floor(hex.x * 0.5);
    let d = world - (vec2<f32>(hex.x * 48.0, (2.0 * hex.y + odd) * 27.712812) - vec2<f32>(32768.0));
    let n = vec3<f32>(d * 0.03125, 6.0);
    let unit = n.yz * inverseSqrt(dot(n, n));
    let a = abs(d) * 0.036084;
    let out_from_centre = select(a.x * 0.866 + a.y * 0.5, a.y, abs(d.x) * 0.0625 < a.y);
    let flat_part = clamp((1.0 - out_from_centre) * 6.0, 0.0, 1.0);
    let slope = flat_part * (unit - vec2<f32>(0.0, 0.75)) + vec2<f32>(0.0, 0.75);
    let light = 0.707107 * (slope.y - slope.x);
    let off = vec3<f32>(0.5 - i.uv.x, 0.25, 0.5 - i.uv.y);
    let falloff = 0.125 / dot(off, off);

    let base_row = map.rows - 3u;
    var fill = row_color(base_row + min(centre.x, 2u), 0u);
    fill = vec4<f32>(fill.rgb * light * falloff, fill.a);
    let hexes = mix(fill, row_color(base_row + min(low.x, 2u), 1u), edge.x);
    var rgb = mix(textureSampleLevel(art, samp, i.uv, 0.0).rgb, hexes.rgb, hexes.a);

    // The overlay pass, over the first one.
    var over_row = centre.y;
    var over_edge = low.y;
    if (over_row == NO_OVERLAY) { over_row = map.rows; }
    if (over_edge == NO_OVERLAY) { over_edge = map.rows; }
    let overlay = mix(row_color(over_row, 0u), row_color(over_edge, 1u), edge.y);
    rgb = mix(rgb, overlay.rgb, overlay.a);
    return vec4<f32>(rgb, 1.0) * i.color;
}
