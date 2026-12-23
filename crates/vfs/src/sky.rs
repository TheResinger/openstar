//! Minimal loader for WildStar's **sky** format (`.sky`).
//!
//! A `.sky` describes a skybox: a set of model references (dome/box/planet/
//! nebula meshes drawn around the camera) plus time-of-day lighting, fog and
//! cloud tracks. This loader reads the **model list** (each entry an archive
//! path to an `.m3` plus a sort order, kind and placement track) and the four
//! **lighting blocks**, which it accumulates into second-order SH the way the
//! client does (`FUN_1407d3ff0`), plus the sun and light-colour tracks that
//! make the directional term of model lighting, the post-processing
//! track (bloom and colour grade) and the **particulates**, the particle
//! models that are its weather (`spec/rules/weather.md`). [`fog`] reads the
//! fog's tracks (`spec/rules/fog.md`) and [`wind`] the winds that blow under the sky (`spec/rules/clutter.md` §6).
//! Clouds are not read yet.
//!
//! On-disk magic is the four bytes `YKSX` (`0x58534B59` read little-endian),
//! version 16, with a fixed `0x4C0`-byte header. The layout is verified against
//! the real `.sky` files the PreGame scenes and the world use.

use std::convert::TryInto;

pub mod color_lut;
pub mod fog;
pub mod wind;

pub use color_lut::{ColorLut, COLOR_LUT_SIZE};

/// One sampled value from a [`SkyModel`]'s time-of-day track: where the model
/// sits on the sky dome (a direction) and the colour it is tinted.
#[derive(Debug, Clone, Copy)]
pub struct SkyModelValue {
    /// Elevation above the horizon, in degrees.
    pub elevation: f32,
    /// Azimuth around the horizon, in degrees.
    pub azimuth: f32,
    /// RGBA tint multiplied into the model's material.
    pub tint: [f32; 4],
}

/// A per-model time-of-day track: direction + tint keyed by second-of-day.
///
/// Times (`keys`) run `0..86400` and wrap, exactly like the game clock. An
/// empty track means the model is placed at identity with a white tint.
#[derive(Debug, Clone, Default)]
pub struct SkyTrack {
    /// Key times in seconds-of-day, ascending.
    pub keys: Vec<u32>,
    /// One value per key.
    pub values: Vec<SkyModelValue>,
}

/// A skybox model reference resolved from a `.sky`.
#[derive(Debug, Clone)]
pub struct SkyModel {
    /// Draw/sort order within the skybox (lower drawn first).
    pub sort_order: u16,
    /// Kind flags (bit `0x1` = celestial billboard sprite, bit `0x2` =
    /// animates with time of day).
    pub kind: u16,
    /// Archive path to the model (`Art\Sky\...\Foo.m3`, backslashes, no prefix).
    pub path: String,
    /// Direction/tint track sampled by time of day.
    pub track: SkyTrack,
}

/// Seconds in a game day; track key times wrap at this value.
pub const SECONDS_PER_DAY: u32 = 86_400;

impl SkyModel {
    /// Sample the track at `time` (seconds-of-day), wrapping across midnight the
    /// way the game clock does. Returns `None` for an empty track (the caller
    /// should leave the model at identity with a white tint).
    pub fn sample(&self, time: u32) -> Option<SkyModelValue> {
        let keys = &self.track.keys;
        let values = &self.track.values;
        match keys.len() {
            0 => None,
            1 => values.first().copied(),
            count => {
                // Wraps across midnight. **PROVISIONAL**: not traced to the client's sampler.
                let mut passed = 0usize;
                while passed < count && keys[passed] <= time {
                    passed += 1;
                }
                let (previous, now) = if passed > 0 {
                    (passed - 1, time)
                } else {
                    (count - 1, time + SECONDS_PER_DAY)
                };
                let next = if passed == count { 0 } else { passed };
                let numerator = now.wrapping_sub(keys[previous]) as i64;
                let mut denominator = keys[next] as i64 - keys[previous] as i64;
                if previous > next {
                    denominator += SECONDS_PER_DAY as i64;
                }
                let t = if denominator == 0 {
                    0.0
                } else {
                    numerator as f32 / denominator as f32
                };
                Some(lerp_value(values[previous], values[next], t))
            }
        }
    }
}

fn lerp_value(a: SkyModelValue, b: SkyModelValue, t: f32) -> SkyModelValue {
    let l = |x: f32, y: f32| x + (y - x) * t;
    SkyModelValue {
        elevation: l(a.elevation, b.elevation),
        azimuth: l(a.azimuth, b.azimuth),
        tint: [
            l(a.tint[0], b.tint[0]),
            l(a.tint[1], b.tint[1]),
            l(a.tint[2], b.tint[2]),
            l(a.tint[3], b.tint[3]),
        ],
    }
}

/// A generic time-of-day track of fixed-size float records, sampled with
/// clamping (before the first key it holds the first value, after the last key
/// the last value). This is how the light tracks are sampled; only the model
/// tracks wrap across midnight. Read in the client for the fog's distance track
/// (`FUN_1407d8b00`), whose siblings sample the others.
#[derive(Debug, Clone, Default)]
pub struct FloatTrack {
    /// Key times in seconds-of-day, ascending.
    pub keys: Vec<u32>,
    /// `keys.len() * width` floats, one record per key.
    pub values: Vec<f32>,
    /// Floats per record.
    pub width: usize,
}

impl FloatTrack {
    /// Sample the track at `time`, linearly interpolating each float. `None`
    /// for an empty track.
    pub fn sample(&self, time: u32) -> Option<Vec<f32>> {
        let count = self.keys.len();
        let w = self.width;
        let record = |i: usize| &self.values[i * w..(i + 1) * w];
        match count {
            0 => None,
            1 => Some(record(0).to_vec()),
            _ => {
                // First key strictly after `time`.
                let hi = self.keys.partition_point(|&k| k <= time);
                if hi == 0 {
                    return Some(record(0).to_vec());
                }
                if hi == count {
                    return Some(record(count - 1).to_vec());
                }
                let (k0, k1) = (self.keys[hi - 1], self.keys[hi]);
                let t = if k1 == k0 { 0.0 } else { (time - k0) as f32 / (k1 - k0) as f32 };
                let (a, b) = (record(hi - 1), record(hi));
                Some(a.iter().zip(b).map(|(x, y)| x + (y - x) * t).collect())
            }
        }
    }
}

/// One of the four lighting blocks of a `.sky` (block 0 lights models, 1 the
/// sky dome, 2 fog, 3 clouds; **PROVISIONAL** for 1-3). Each holds arrays of
/// light tracks of each kind plus a base SH track.
#[derive(Debug, Clone, Default)]
pub struct SkyLightBlock {
    /// `u32` at the block start. It is not read when the client builds the
    /// block's SH (`FUN_1407d3ff0` starts at the counts) and is set on blocks
    /// with and without lights alike, so its meaning is unknown.
    pub flag: u32,
    /// RGBA colour.
    pub ambient: Vec<FloatTrack>,
    /// Direction (elevation, azimuth in degrees, 2 reserved) + RGBA colour.
    pub directional: Vec<FloatTrack>,
    /// Direction + sky colour + ground colour.
    pub hemisphere: Vec<FloatTrack>,
    /// Direction + colour + cone angle (radians).
    pub cone: Vec<FloatTrack>,
    /// Direction + colour + radius + distance.
    pub sphere: Vec<FloatTrack>,
    /// 27 raw SH coefficients (9 per channel, R then G then B).
    pub sh: Vec<FloatTrack>,
    /// One more raw SH track added last.
    pub base_sh: FloatTrack,
}

/// Size in bytes of one lighting block in the header.
const LIGHT_BLOCK_SIZE: usize = 152;
/// Header offset of the first lighting block.
const LIGHT_BLOCKS_OFFSET: usize = 40;
/// Number of lighting blocks.
const LIGHT_BLOCK_COUNT: usize = 4;
/// SH coefficients per colour channel (bands 0–2).
pub const SH_COEFFICIENTS: usize = 9;

/// Real SH basis constants (`FUN_140262900`, `FUN_1407d3ff0`).
const Y00: f32 = 0.282_094_8;
const Y1: f32 = 0.488_602_52;
const Y2A: f32 = 1.092_548_5;
const Y20: f32 = 0.315_391_57;
const Y22: f32 = 0.546_274_24;
/// `2·√π`: an ambient colour `c` adds `c · 2√π` to the DC term, so that the
/// evaluated SH (`DC · Y00`) returns exactly `c`.
const TWO_SQRT_PI: f32 = 3.544_907_8;

/// The nine real SH basis functions in the client's sign convention, for a unit
/// direction `d` (`FUN_140262900`).
pub fn sh_basis(d: [f32; 3]) -> [f32; SH_COEFFICIENTS] {
    let [x, y, z] = d;
    [
        Y00,
        -Y1 * y,
        Y1 * z,
        -Y1 * x,
        Y2A * x * y,
        -Y2A * z * y,
        Y20 * (3.0 * z * z - 1.0),
        -Y2A * x * z,
        Y22 * (x * x - y * y),
    ]
}

/// A light's direction from its (elevation, azimuth) in degrees. The client
/// builds `(cos az · cos el, sin el, sin az · cos el)` (`FUN_1407d3ff0`).
pub fn light_direction(elevation_deg: f32, azimuth_deg: f32) -> [f32; 3] {
    let (el, az) = (elevation_deg.to_radians(), azimuth_deg.to_radians());
    [az.cos() * el.cos(), el.sin(), az.sin() * el.cos()]
}

/// Second-order SH lighting, one RGB triple per coefficient.
pub type ShRgb = [[f32; 3]; SH_COEFFICIENTS];

/// Evaluate SH lighting for unit normal `n`: `Σ sh[i] · basis[i](n)`, with no
/// cosine-lobe convolution, as the client evaluates it (`FUN_140262900`).
pub fn evaluate_sh(sh: &ShRgb, n: [f32; 3]) -> [f32; 3] {
    let basis = sh_basis(n);
    let mut out = [0.0; 3];
    for (coeff, b) in sh.iter().zip(basis) {
        for c in 0..3 {
            out[c] += coeff[c] * b;
        }
    }
    out
}

impl SkyLightBlock {
    /// Accumulate the block's lights into SH at `time` (seconds-of-day), in the
    /// client's order (`FUN_1407d3ff0`): ambient, directional, hemisphere, SH,
    /// cone, sphere, then the base SH. An empty block yields zero.
    pub fn sh(&self, time: u32) -> ShRgb {
        let mut sh: ShRgb = [[0.0; 3]; SH_COEFFICIENTS];
        for t in &self.ambient {
            if let Some(v) = t.sample(time) {
                for c in 0..3 {
                    sh[0][c] += v[c] * TWO_SQRT_PI;
                }
            }
        }
        for t in &self.directional {
            if let Some(v) = t.sample(time) {
                add_directional(&mut sh, [v[4], v[5], v[6]], light_direction(v[0], v[1]));
            }
        }
        for t in &self.hemisphere {
            if let Some(v) = t.sample(time) {
                add_hemisphere(&mut sh, [v[4], v[5], v[6]], [v[8], v[9], v[10]], light_direction(v[0], v[1]));
            }
        }
        for t in &self.sh {
            if let Some(v) = t.sample(time) {
                add_raw(&mut sh, &v);
            }
        }
        for t in &self.cone {
            if let Some(v) = t.sample(time) {
                add_cone(&mut sh, [v[4], v[5], v[6]], light_direction(v[0], v[1]), v[8]);
            }
        }
        for t in &self.sphere {
            if let Some(v) = t.sample(time) {
                let d = light_direction(v[0], v[1]);
                let (radius, distance) = (v[8], v[9]);
                add_sphere(&mut sh, [v[4], v[5], v[6]], d.map(|x| x * distance), radius);
            }
        }
        if let Some(v) = self.base_sh.sample(time) {
            add_raw(&mut sh, &v);
        }
        sh
    }
}

/// Add a raw 27-float SH record (R coefficients, then G, then B).
fn add_raw(sh: &mut ShRgb, v: &[f32]) {
    for (i, coefficient) in sh.iter_mut().enumerate() {
        for (c, channel) in coefficient.iter_mut().enumerate() {
            *channel += v.get(c * SH_COEFFICIENTS + i).copied().unwrap_or(0.0);
        }
    }
}

/// `FUN_1401af0b0` scales a directional light's colour by this before
/// projecting it (verified: the login sky's forward SH in the real client,
/// cb0[0..6], is ≈ 2.9× what the unscaled projection gives).
const DIRECTIONAL_SCALE: f32 = 2.956_793;

/// Project a directional light: the basis at its direction times its colour
/// × [`DIRECTIONAL_SCALE`] (`FUN_1401af0b0`).
fn add_directional(sh: &mut ShRgb, colour: [f32; 3], d: [f32; 3]) {
    for (coeff, b) in sh.iter_mut().zip(sh_basis(d)) {
        for c in 0..3 {
            coeff[c] += b * colour[c] * DIRECTIONAL_SCALE;
        }
    }
}

// The hemisphere (`FUN_1401aefa0`), cone (`FUN_1401af310`) and sphere
// (`FUN_1401af740`) projections are checked against the binary.

fn add_hemisphere(sh: &mut ShRgb, sky: [f32; 3], ground: [f32; 3], d: [f32; 3]) {
    for c in 0..3 {
        let average = (sky[c] + ground[c]) * 0.5;
        let delta = (sky[c] - average) * 3.069_980_1;
        sh[0][c] += average * 5.317_361_4;
        sh[1][c] += delta * -d[1];
        sh[2][c] += delta * d[2];
        sh[3][c] += delta * -d[0];
    }
}

/// Project a cone light (`FUN_1401af310`): below 0.0001 rad it is a
/// directional light; otherwise the colour is divided by `sin²(angle)` first.
fn add_cone(sh: &mut ShRgb, colour: [f32; 3], d: [f32; 3], angle: f32) {
    if angle < 0.000_1 {
        add_directional(sh, colour, d);
        return;
    }
    let sin2 = angle.sin() * angle.sin();
    add_lobe(sh, colour.map(|v| v / sin2), d, angle);
}

/// The SH of a uniform disc of half-angle `angle` toward `d`, shared by the
/// cone (`FUN_1401af310`) and the sphere (`FUN_1401af740`).
fn add_lobe(sh: &mut ShRgb, colour: [f32; 3], d: [f32; 3], angle: f32) {
    let [x, y, z] = d;
    let (cos_a, sin_a) = (angle.cos(), angle.sin());
    let c0 = 1.772_453_9 - cos_a * 1.772_453_9;
    let c1 = sin_a * sin_a * 3.069_980_1 * 0.5;
    let c2 = (cos_a * cos_a - 1.0) * (cos_a * -3.963_327_4) * 0.5;
    let k = 8.660_254_5;
    let q = [
        x * k * y * 0.2,
        y * k * z * -0.2,
        z * z - x * x * 0.5 - y * y * 0.5,
        x * k * z * -0.2,
        x * x * k * 0.1 - y * y * k * 0.1,
    ];
    for c in 0..3 {
        let v = colour[c];
        sh[0][c] += c0 * v;
        sh[1][c] += c1 * v * -y;
        sh[2][c] += c1 * v * z;
        sh[3][c] += c1 * v * -x;
        for (i, qi) in q.iter().enumerate() {
            sh[4 + i][c] += c2 * v * qi;
        }
    }
}

/// Project a sphere light (`FUN_1401af740`): a lobe of half-angle
/// `asin(radius / distance)` toward it, with no colour divide and no
/// directional fallback. **PROVISIONAL**: inside the sphere the decompiled
/// angle is unassigned; π/2 is assumed.
fn add_sphere(sh: &mut ShRgb, colour: [f32; 3], position: [f32; 3], radius: f32) {
    let length = position.iter().map(|v| v * v).sum::<f32>().sqrt();
    let d = if length > 0.0 { position.map(|v| v / length) } else { [0.0; 3] };
    let angle = if length <= radius { std::f32::consts::FRAC_PI_2 } else { (radius / length).asin() };
    add_lobe(sh, colour, d, angle);
}

/// The client's default scale on the sky's directional-light colour
/// (`DAT_140c56220`, a per-setting tunable whose shipped values are all 3.0).
pub const LIGHT_COLOUR_SCALE: f32 = 3.0;
/// The client's default scale on the model SH (`DAT_140c561c0`, all 1.0).
pub const SH_SCALE: f32 = 1.0;

/// How a sky lights the scene at one time of day: the dome colour, and the
/// model lighting: the frame lighting the client
/// assembles in `FUN_1407c4fc0` and evaluates as
/// `SH(n) + light_colour · saturate(n · light_dir)` (`FUN_140262900`).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ModelLighting {
    /// Lighting block 0's SH × [`SH_SCALE`].
    pub sh: ShRgb,
    /// The sky dome's colour as SH: lighting block 1. `SkyVS` colours each
    /// dome vertex with this SH at its direction plus a gradient band colour,
    /// and `SkyPS` clamps the result to 1.5. **PROVISIONAL**: that block 1
    /// feeds those constants (cb0[8..14]) is not traced in the client; any
    /// scale the client applies is not traced either. The gradient bands are not read
    /// (both PreGame skies' bands are black).
    pub dome_sh: ShRgb,
    /// Unit vector toward the sun, from the sun track (header 672).
    pub light_dir: [f32; 3],
    /// The colour track at header 648 × [`LIGHT_COLOUR_SCALE`]. Black when
    /// the track is empty.
    pub light_colour: [f32; 3],
    /// The sun track's own colour (header 672, value bytes 16..28) ×
    /// [`LIGHT_COLOUR_SCALE`]: frame lighting `+0xa0` (`FUN_1407c4fc0`, from
    /// `vtbl+0xc8`, scaled by the same `DAT_140c56220`), which
    /// `LightSunSkyPS` takes as cb1[9], the colour of the sun's specular term.
    /// Black when the track is empty.
    pub sun_colour: [f32; 3],
    /// The bloom and colour grade the frame ends with (header 760).
    pub post: PostProcess,
}

impl ModelLighting {
    /// Two skies' light, `share` of it the `other`'s, as the client adds its skies up by their weights
    /// (`FUN_1407c4fc0`).
    pub fn blend(&self, other: &ModelLighting, share: f32) -> ModelLighting {
        let mix = |a: f32, b: f32| a + (b - a) * share;
        fn each<const N: usize>(a: [f32; N], b: [f32; N], mix: impl Fn(f32, f32) -> f32) -> [f32; N] {
            std::array::from_fn(|i| mix(a[i], b[i]))
        }
        let sh = |a: &ShRgb, b: &ShRgb| std::array::from_fn(|i| each(a[i], b[i], mix));
        let (a, b) = (&self.post, &other.post);
        ModelLighting {
            sh: sh(&self.sh, &other.sh),
            dome_sh: sh(&self.dome_sh, &other.dome_sh),
            // A sky without a sun leaves the other's where it is.
            light_dir: match (self.light_colour, other.light_colour) {
                ([0.0, 0.0, 0.0], _) => other.light_dir,
                (_, [0.0, 0.0, 0.0]) => self.light_dir,
                _ => {
                    let d = each(self.light_dir, other.light_dir, mix);
                    let length = d.iter().map(|c| c * c).sum::<f32>().sqrt();
                    if length > 1e-4 { d.map(|c| c / length) } else { other.light_dir }
                }
            },
            light_colour: each(self.light_colour, other.light_colour, mix),
            sun_colour: each(self.sun_colour, other.sun_colour, mix),
            post: PostProcess {
                tint: each(a.tint, b.tint, mix),
                pivot_scale: mix(a.pivot_scale, b.pivot_scale),
                saturation: mix(a.saturation, b.saturation),
                contrast: mix(a.contrast, b.contrast),
                brightness: mix(a.brightness, b.brightness),
                exponent: mix(a.exponent, b.exponent),
                bloom_threshold: mix(a.bloom_threshold, b.bloom_threshold),
                bloom_intensity: mix(a.bloom_intensity, b.bloom_intensity),
                bloom_power: mix(a.bloom_power, b.bloom_power),
            },
        }
    }
}

/// One sample of a sky's post-processing track (header 760, 24 floats per
/// key): the block the client hands, unchanged, to its bloom chain
/// (`FUN_140258740`) and to the final `WorldPS` grade (`FUN_140258cc0`).
/// Verified with Frida on the login screen: the live block equals
/// `Planets_Character_Login.sky`'s key byte for byte. The field roles come
/// from how those two functions place the floats in the shader constants.
/// Floats 4, 5 and 10–14 are not even blended between the skies
/// (`FUN_1407c53a1`). 18–23 are not used by either pass (**PROVISIONAL**:
/// the exe also names `LuminanceMin`, `StarBright`, `StarAttenuation`,
/// `StarAdd`, `Decay`, `Weight` and `Exposure` near `BloomBright`, `BloomAdd`
/// and `BloomExp`, which may be some of them).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PostProcess {
    /// Floats 0–2: the colour the luminance is tinted toward when
    /// desaturating (`WorldPS` cb0[1].rgb).
    pub tint: [f32; 3],
    /// Float 3: the contrast pivot is `tint × pivot_scale` (cb0[2].rgb).
    pub pivot_scale: f32,
    /// Float 6: `lerp(luma·tint, colour, saturation)` (cb0[0].y).
    pub saturation: f32,
    /// Float 7: `lerp(pivot, colour, contrast)` (cb0[0].z).
    pub contrast: f32,
    /// Float 8: final multiplier (cb0[0].w).
    pub brightness: f32,
    /// Float 9: the scene colour is raised to this power before the bloom is
    /// added (cb0[2].w).
    pub exponent: f32,
    /// Float 15 (+0x3c): subtracted in `BrightPassPS` (cb0[0].x).
    pub bloom_threshold: f32,
    /// Float 16 (+0x40): `AccPS`'s vertex colour, quantised to a byte.
    pub bloom_intensity: f32,
    /// Float 17 (+0x44): `BrightPassPS`'s power (cb0[0].y).
    pub bloom_power: f32,
}

impl PostProcess {
    /// No bloom and an identity grade, for a scene without a sky.
    pub const NEUTRAL: PostProcess = PostProcess {
        tint: [0.5; 3],
        pivot_scale: 1.0,
        saturation: 1.0,
        contrast: 1.0,
        brightness: 1.0,
        exponent: 1.0,
        bloom_threshold: 0.0,
        bloom_intensity: 0.0,
        bloom_power: 1.0,
    };

    /// What a sky without the track has (`0x1407d3b51..0x1407d3cc0`, and `0x1407c7e0e..0x1407c8016` for the weight left
    /// without one): the values of variables that no name sets, and `ppp.gamma` for the exponent. 40 of the 1290
    /// skies, tests for the most part. **PROVISIONAL**: the exponent is that variable's default here, whatever it is.
    pub const UNSET: PostProcess = PostProcess {
        tint: [1.0; 3],
        pivot_scale: 1.0,
        saturation: 1.0,
        contrast: 1.0,
        brightness: 1.0,
        exponent: 1.0,
        bloom_threshold: 1.3,
        bloom_intensity: 1.0,
        bloom_power: 1.0,
    };

    fn from_record(v: &[f32]) -> PostProcess {
        PostProcess {
            tint: [v[0], v[1], v[2]],
            pivot_scale: v[3],
            saturation: v[6],
            contrast: v[7],
            brightness: v[8],
            exponent: v[9],
            bloom_threshold: v[15],
            bloom_intensity: v[16],
            bloom_power: v[17],
        }
    }
}

/// The direction toward the sun from its (elevation, azimuth) in degrees:
/// `(−sin az · cos el, sin el, −cos az · cos el)` (`FUN_1407c4fc0`, frame
/// lighting +0xb0). Note the sky lights' own directions use a different
/// convention ([`light_direction`]).
pub fn sun_direction(elevation_deg: f32, azimuth_deg: f32) -> [f32; 3] {
    let (el, az) = (elevation_deg.to_radians(), azimuth_deg.to_radians());
    [-(az.sin() * el.cos()), el.sin(), -(az.cos() * el.cos())]
}

/// The parsed parts of a `.sky` this crate understands.
#[derive(Debug, Clone)]
pub struct Sky {
    pub models: Vec<SkyModel>,
    /// How fast one sky gives way to an overriding one while this one shows, in shares a second (header `0x10`,
    /// `FUN_1407d2f00`). 0.6 in most.
    pub blend_rate: f32,
    /// The four lighting blocks (0 models, 1 sky dome, 2 fog, 3 clouds).
    pub blocks: Vec<SkyLightBlock>,
    /// RGBA colour track at header 648: the
    /// colour of the directional term (`vtbl+0xd0`, `FUN_1407d7260`, object
    /// +0x9b0).
    pub light_colour: FloatTrack,
    /// Sun track at header 672: direction (elevation, azimuth, 2 reserved) +
    /// RGBA colour (`vtbl+0xc8`, `FUN_1407d7240`, object +0x9d0).
    pub sun: FloatTrack,
    /// Post-processing track at header 760 ([`PostProcess`]).
    pub post: FloatTrack,
    /// The particle models played around the viewer (header `0x340`): the archive path of each slot, empty for an
    /// unused one. The client uses the first [`MAX_PARTICULATES`].
    pub particulates: Vec<String>,
    /// Whether the sky has a say in the weather (`FUN_1407d5df0`): it lists a particulate, and the first has a string,
    /// even an empty one or `None.m3`. The skies that do not are left out of the particulates' blend.
    pub sets_particulates: bool,
    /// The fog's tracks ([`Sky::fog`] samples them).
    pub fog: fog::FogTracks,
    /// The archive path of the sky's colour correction (header `0x4b0`), empty in most.
    pub color_lut_path: String,
    /// The cube it names, once [`Sky::read_color_lut`] has read it.
    pub color_lut: Option<ColorLut>,
    /// The winds that blow under it, each a kind and when it comes over the day ([`wind`]).
    pub winds: Vec<wind::WindTrack>,
}

/// How many of a sky's particulates the client loads (`FUN_1407d24d0`).
pub const MAX_PARTICULATES: usize = 4;

impl Sky {
    /// How the sky lights models at `time` (seconds-of-day), with the client's
    /// default scales. Lighting block 0 supplies the SH (the frame SH that the
    /// client's evaluator reads comes from the first block's accumulation).
    /// **PROVISIONAL**: the client also adds a night-ambient track × a
    /// tunable whose static value is 0; it is left out, and neither PreGame sky
    /// has one. With several skies the client blends by weight; this is one sky.
    pub fn model_lighting(&self, time: u32) -> ModelLighting {
        let mut sh = self.blocks.first().map(|b| b.sh(time)).unwrap_or([[0.0; 3]; SH_COEFFICIENTS]);
        for c in sh.iter_mut().flatten() {
            *c *= SH_SCALE;
        }
        let light_dir = self
            .sun
            .sample(time)
            .map(|v| sun_direction(v[0], v[1]))
            .unwrap_or_else(|| sun_direction(0.0, 0.0));
        let light_colour = self
            .light_colour
            .sample(time)
            .map(|v| [v[0], v[1], v[2]].map(|x| x * LIGHT_COLOUR_SCALE))
            .unwrap_or([0.0; 3]);
        let sun_colour = self
            .sun
            .sample(time)
            .filter(|v| v.len() >= 7)
            .map(|v| [v[4], v[5], v[6]].map(|x| x * LIGHT_COLOUR_SCALE))
            .unwrap_or([0.0; 3]);
        let dome_sh = self.blocks.get(1).map(|b| b.sh(time)).unwrap_or([[0.0; 3]; SH_COEFFICIENTS]);
        let post = self
            .post
            .sample(time)
            .filter(|v| v.len() >= POST_VALUE_SIZE / 4)
            .map(|v| PostProcess::from_record(&v))
            .unwrap_or(PostProcess::UNSET);
        ModelLighting { sh, dome_sh, light_dir, light_colour, sun_colour, post }
    }
}

/// Errors produced while parsing a `.sky` file.
#[derive(Debug, thiserror::Error)]
pub enum SkyError {
    #[error("too short to be a sky file ({0} bytes)")]
    TooShort(usize),
    #[error("not a sky file (missing YKSX signature)")]
    BadSignature,
    #[error("unsupported sky version {0}")]
    BadVersion(u32),
    #[error("{0}")]
    Malformed(String),
}

type Result<T> = std::result::Result<T, SkyError>;

const MAGIC: u32 = 0x5853_4B59; // "YKSX"
const VERSION: u32 = 16;
const HEADER_SIZE: usize = 0x4C0;
const MODELS_DESCRIPTOR: usize = 744;
const MODEL_RECORD_SIZE: usize = 48;
/// Offset of the track descriptor within a 48-byte model record.
const MODEL_TRACK_OFFSET: usize = 24;
/// Size of one track value: Direction (elev f32, azim f32, 8 reserved) + Tint rgba.
const MODEL_VALUE_SIZE: usize = 32;
/// Header offset of [`Sky::blend_rate`].
const BLEND_RATE_OFFSET: usize = 0x10;
/// Header offset of the post-processing track descriptor.
const POST_DESCRIPTOR: usize = 760;
/// Size of one post-processing record: 24 floats.
const POST_VALUE_SIZE: usize = 96;
/// Header offset of the particulate list's count and offset (u64 each).
const PARTICULATES_DESCRIPTOR: usize = 0x340;
/// Size of one entry of it: a string's length in UTF-16 units with its terminator, and its offset (u64 each).
const PARTICULATE_ENTRY_SIZE: usize = 16;
/// Header offset of the colour correction's path (`FUN_1407d5eb0`, `0x1407d2e70`): its length and its offset from the
/// header's end.
const COLOR_LUT_DESCRIPTOR: usize = 0x4b0;

impl Sky {
    /// Parse the model list from a `.sky` file's bytes.
    pub fn parse(bytes: &[u8]) -> Result<Sky> {
        if bytes.len() < HEADER_SIZE {
            return Err(SkyError::TooShort(bytes.len()));
        }
        if u32_at(bytes, 0)? != MAGIC {
            return Err(SkyError::BadSignature);
        }
        let version = u32_at(bytes, 4)?;
        if version != VERSION {
            return Err(SkyError::BadVersion(version));
        }

        let models = read_models(bytes)?;
        let blocks = (0..LIGHT_BLOCK_COUNT)
            .map(|i| read_light_block(bytes, LIGHT_BLOCKS_OFFSET + i * LIGHT_BLOCK_SIZE))
            .collect::<Result<Vec<_>>>()?;
        let light_colour = read_float_track(bytes, HEADER_SIZE, 648, 16)?;
        let sun = read_float_track(bytes, HEADER_SIZE, 672, 32)?;
        let post = read_float_track(bytes, HEADER_SIZE, POST_DESCRIPTOR, POST_VALUE_SIZE)?;
        let (particulates, sets_particulates) = read_particulates(bytes)?;
        let fog = fog::FogTracks::read(bytes)?;
        let winds = wind::read(bytes)?;
        let blend_rate = f32_at(bytes, BLEND_RATE_OFFSET)?;
        let color_lut_path = read_utf16(bytes, HEADER_SIZE, COLOR_LUT_DESCRIPTOR)?;
        Ok(Sky {
            models, blend_rate, blocks, light_colour, sun, post, particulates, sets_particulates, fog, winds, color_lut_path,
            color_lut: None,
        })
    }

    /// Read the colour correction the sky names, if it names one, with `read` giving a file by its archive path.
    pub fn read_color_lut<E: std::fmt::Display>(&mut self, read: impl FnOnce(&str) -> std::result::Result<Vec<u8>, E>) {
        if self.color_lut_path.is_empty() {
            return;
        }
        let lut = read(&self.color_lut_path).map_err(|e| e.to_string());
        match lut.and_then(|b| ColorLut::from_tex(&b).map_err(|e| e.to_string())) {
            Ok(lut) => self.color_lut = Some(lut),
            Err(e) => log::warn!("sky colour correction {}: {e}", self.color_lut_path),
        }
    }
}

/// Read the particulate list (`spec/rules/weather.md` §1): the paths, and whether the first entry has a string. The
/// entries' offsets count from the end of the entries.
fn read_particulates(bytes: &[u8]) -> Result<(Vec<String>, bool)> {
    let malformed = || SkyError::Malformed("particulate list out of bounds".into());
    let count = usize::try_from(u64_at(bytes, PARTICULATES_DESCRIPTOR)?).map_err(|_| malformed())?;
    if count == 0 {
        return Ok((Vec::new(), false));
    }
    let offset = usize::try_from(u64_at(bytes, PARTICULATES_DESCRIPTOR + 8)?).map_err(|_| malformed())?;
    let start = HEADER_SIZE.checked_add(offset).ok_or_else(malformed)?;
    let nested = count
        .checked_mul(PARTICULATE_ENTRY_SIZE)
        .and_then(|n| n.checked_add(start))
        .filter(|&end| end <= bytes.len())
        .ok_or_else(malformed)?;
    let paths = (0..count).map(|i| read_utf16(bytes, nested, start + i * PARTICULATE_ENTRY_SIZE));
    Ok((paths.collect::<Result<_>>()?, u32_at(bytes, start)? != 0))
}

/// Read a lighting block at header offset `at`: flag `u32`, reserved `u32`,
/// then six arrays of track descriptors (ambient, directional, hemisphere,
/// cone, sphere, SH) at +8 + 16·k, the base SH track at +104 and the gradient
/// track at +128 (not read here). Value sizes, which the real files parse
/// with: 16, 32, 48, 48, 48 and 108 bytes.
fn read_light_block(bytes: &[u8], at: usize) -> Result<SkyLightBlock> {
    let array = |k: usize, value_size: usize| read_track_array(bytes, at + 8 + 16 * k, value_size);
    Ok(SkyLightBlock {
        flag: u32_at(bytes, at)?,
        ambient: array(0, 16)?,
        directional: array(1, 32)?,
        hemisphere: array(2, 48)?,
        cone: array(3, 48)?,
        sphere: array(4, 48)?,
        sh: array(5, 108)?,
        base_sh: read_float_track(bytes, HEADER_SIZE, at + 104, 108)?,
    })
}

/// Read an array of track descriptors (count `u32` at `at`, offset `u64` at
/// `at + 8` relative to the header end). The tracks' own offsets are relative
/// to the 16-aligned end of the descriptor array.
fn read_track_array(bytes: &[u8], at: usize, value_size: usize) -> Result<Vec<FloatTrack>> {
    let count = u32_at(bytes, at)? as usize;
    if count == 0 {
        return Ok(Vec::new());
    }
    let start = HEADER_SIZE
        .checked_add(u64_at(bytes, at + 8)? as usize)
        .ok_or_else(|| SkyError::Malformed("light array offset overflow".into()))?;
    let nested = start + align_up_16(24 * count);
    (0..count).map(|i| read_float_track(bytes, nested, start + 24 * i, value_size)).collect()
}

/// Read one track descriptor at `at` (count, keys offset, values offset, both
/// relative to `base`) holding `value_size`-byte float records.
fn read_float_track(bytes: &[u8], base: usize, at: usize, value_size: usize) -> Result<FloatTrack> {
    let width = value_size / 4;
    let count = u32_at(bytes, at)? as usize;
    if count == 0 {
        return Ok(FloatTrack { width, ..Default::default() });
    }
    let keys_at = base + u64_at(bytes, at + 8)? as usize;
    let values_at = base + u64_at(bytes, at + 16)? as usize;
    let keys = (0..count).map(|i| u32_at(bytes, keys_at + 4 * i)).collect::<Result<Vec<_>>>()?;
    let values = (0..count * width)
        .map(|i| f32_at(bytes, values_at + 4 * i))
        .collect::<Result<Vec<_>>>()?;
    Ok(FloatTrack { keys, values, width })
}

fn read_models(bytes: &[u8]) -> Result<Vec<SkyModel>> {
    let count = u32_at(bytes, MODELS_DESCRIPTOR)? as usize;
    if count == 0 {
        return Ok(Vec::new());
    }
    let offset = u64_at(bytes, MODELS_DESCRIPTOR + 8)? as usize;
    let start = HEADER_SIZE
        .checked_add(offset)
        .ok_or_else(|| SkyError::Malformed("model offset overflow".into()))?;
    let table_len = count
        .checked_mul(MODEL_RECORD_SIZE)
        .ok_or_else(|| SkyError::Malformed("model table overflow".into()))?;
    if start + table_len > bytes.len() {
        return Err(SkyError::Malformed("model table out of bounds".into()));
    }
    // Strings referenced by the records live after the (16-aligned) table.
    let nested = start + align_up_16(table_len);

    let mut models = Vec::with_capacity(count);
    for i in 0..count {
        let r = start + i * MODEL_RECORD_SIZE;
        let sort_order = u16_at(bytes, r)?;
        let kind = u16_at(bytes, r + 2)?;
        let path = read_utf16(bytes, nested, r + 8)?;
        if !path.is_empty() {
            let track = read_track(bytes, nested, r + MODEL_TRACK_OFFSET)?;
            models.push(SkyModel {
                sort_order,
                kind,
                path,
                track,
            });
        }
    }
    // Draw back-to-front: lower sort order first.
    models.sort_by_key(|m| m.sort_order);
    Ok(models)
}

fn align_up_16(v: usize) -> usize {
    (v + 15) & !15
}

/// Read a model's direction/tint track from the descriptor at `at`
/// (count `u32` at `at`, keys `u64` at `at+8`, values `u64` at `at+16`, both
/// offsets relative to `nested`). An out-of-bounds or empty track yields an
/// empty [`SkyTrack`] rather than an error, so the model still renders.
fn read_track(bytes: &[u8], nested: usize, at: usize) -> Result<SkyTrack> {
    let count = u32_at(bytes, at)? as usize;
    if count == 0 {
        return Ok(SkyTrack::default());
    }
    let keys_off = u64_at(bytes, at + 8)? as usize;
    let values_off = u64_at(bytes, at + 16)? as usize;
    let keys_start = match nested.checked_add(keys_off) {
        Some(v) => v,
        None => return Ok(SkyTrack::default()),
    };
    let values_start = match nested.checked_add(values_off) {
        Some(v) => v,
        None => return Ok(SkyTrack::default()),
    };
    if keys_start + count * 4 > bytes.len()
        || values_start + count * MODEL_VALUE_SIZE > bytes.len()
    {
        return Ok(SkyTrack::default());
    }

    let mut keys = Vec::with_capacity(count);
    let mut values = Vec::with_capacity(count);
    for i in 0..count {
        keys.push(u32_at(bytes, keys_start + i * 4)?);
        let v = values_start + i * MODEL_VALUE_SIZE;
        values.push(SkyModelValue {
            elevation: f32_at(bytes, v)?,
            azimuth: f32_at(bytes, v + 4)?,
            tint: [
                f32_at(bytes, v + 16)?,
                f32_at(bytes, v + 20)?,
                f32_at(bytes, v + 24)?,
                f32_at(bytes, v + 28)?,
            ],
        });
    }
    Ok(SkyTrack { keys, values })
}

/// Read a UTF-16LE string from an array descriptor at `at` (count `u32` at `at`,
/// `u64` offset at `at + 8`) relative to `nested`, trimmed at the first NUL.
fn read_utf16(bytes: &[u8], nested: usize, at: usize) -> Result<String> {
    let count = u32_at(bytes, at)? as usize;
    if count == 0 {
        return Ok(String::new());
    }
    let offset = u64_at(bytes, at + 8)? as usize;
    let data = nested
        .checked_add(offset)
        .ok_or_else(|| SkyError::Malformed("string offset overflow".into()))?;
    if data + count * 2 > bytes.len() {
        return Ok(String::new());
    }
    let mut units = Vec::with_capacity(count);
    for i in 0..count {
        let u = u16::from_le_bytes([bytes[data + i * 2], bytes[data + i * 2 + 1]]);
        if u == 0 {
            break;
        }
        units.push(u);
    }
    Ok(String::from_utf16_lossy(&units))
}

fn u16_at(b: &[u8], at: usize) -> Result<u16> {
    b.get(at..at + 2)
        .map(|s| u16::from_le_bytes(s.try_into().unwrap()))
        .ok_or_else(|| SkyError::Malformed(format!("read past end at 0x{at:X}")))
}

fn u32_at(b: &[u8], at: usize) -> Result<u32> {
    b.get(at..at + 4)
        .map(|s| u32::from_le_bytes(s.try_into().unwrap()))
        .ok_or_else(|| SkyError::Malformed(format!("read past end at 0x{at:X}")))
}

fn f32_at(b: &[u8], at: usize) -> Result<f32> {
    b.get(at..at + 4)
        .map(|s| f32::from_le_bytes(s.try_into().unwrap()))
        .ok_or_else(|| SkyError::Malformed(format!("read past end at 0x{at:X}")))
}

fn u64_at(b: &[u8], at: usize) -> Result<u64> {
    b.get(at..at + 8)
        .map(|s| u64::from_le_bytes(s.try_into().unwrap()))
        .ok_or_else(|| SkyError::Malformed(format!("read past end at 0x{at:X}")))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rejects_short_and_bad_signature() {
        assert!(matches!(Sky::parse(&[0u8; 8]), Err(SkyError::TooShort(_))));
        let mut buf = vec![0u8; HEADER_SIZE];
        buf[0] = b'X';
        assert!(matches!(Sky::parse(&buf), Err(SkyError::BadSignature)));
    }

    #[test]
    fn accepts_empty_model_list() {
        let mut buf = vec![0u8; HEADER_SIZE];
        buf[0..4].copy_from_slice(&MAGIC.to_le_bytes());
        buf[4..8].copy_from_slice(&VERSION.to_le_bytes());
        // models count at 744 left zero
        let sky = Sky::parse(&buf).expect("empty sky parses");
        assert!(sky.models.is_empty());
    }

    fn model_with(keys: Vec<u32>, elevs: Vec<f32>) -> SkyModel {
        let values = elevs
            .into_iter()
            .map(|e| SkyModelValue {
                elevation: e,
                azimuth: 0.0,
                tint: [1.0, 1.0, 1.0, 1.0],
            })
            .collect();
        SkyModel {
            sort_order: 0,
            kind: 0,
            path: "x".into(),
            track: SkyTrack { keys, values },
        }
    }

    /// A header-only sky whose model lighting block holds one ambient light.
    fn sky_with_ambient(colour: [f32; 4]) -> Vec<u8> {
        let mut buf = vec![0u8; HEADER_SIZE + 64];
        buf[0..4].copy_from_slice(&MAGIC.to_le_bytes());
        buf[4..8].copy_from_slice(&VERSION.to_le_bytes());
        // Block 0's ambient array: one descriptor at the header end.
        let at = LIGHT_BLOCKS_OFFSET + 8;
        buf[at..at + 4].copy_from_slice(&1u32.to_le_bytes());
        // The descriptor: one key; keys and values after the aligned array.
        let d = HEADER_SIZE;
        buf[d..d + 4].copy_from_slice(&1u32.to_le_bytes());
        buf[d + 8..d + 16].copy_from_slice(&0u64.to_le_bytes());
        buf[d + 16..d + 24].copy_from_slice(&16u64.to_le_bytes());
        let values = HEADER_SIZE + 32 + 16;
        for (i, c) in colour.iter().enumerate() {
            buf[values + 4 * i..values + 4 * i + 4].copy_from_slice(&c.to_le_bytes());
        }
        buf
    }

    /// A header-only sky with a particulate list of these strings, each written with its terminator, after 8 bytes
    /// of something else.
    fn sky_with_particulates(paths: &[&str]) -> Vec<u8> {
        let mut buf = vec![0u8; HEADER_SIZE + 8];
        buf[0..4].copy_from_slice(&MAGIC.to_le_bytes());
        buf[4..8].copy_from_slice(&VERSION.to_le_bytes());
        buf[0x340..0x348].copy_from_slice(&(paths.len() as u64).to_le_bytes());
        buf[0x348..0x350].copy_from_slice(&8u64.to_le_bytes());
        let mut strings: Vec<u8> = Vec::new();
        for path in paths {
            let units: Vec<u16> = path.encode_utf16().chain([0]).collect();
            buf.extend((units.len() as u64).to_le_bytes());
            buf.extend((strings.len() as u64).to_le_bytes());
            strings.extend(units.iter().flat_map(|u| u.to_le_bytes()));
        }
        buf.extend(strings);
        buf
    }

    #[test]
    fn one_skys_light_goes_over_to_anothers() {
        let mut sky = sky_with_particulates(&[]);
        sky[0x10..0x14].copy_from_slice(&0.6f32.to_le_bytes());
        let sky = Sky::parse(&sky).unwrap();
        assert_eq!(sky.blend_rate, 0.6);
        let day = ModelLighting { light_colour: [2.0; 3], light_dir: [1.0, 0.0, 0.0], ..sky.model_lighting(0) };
        let mut dead = ModelLighting { light_colour: [0.0; 3], light_dir: [0.0, 1.0, 0.0], ..day };
        dead.sh[0] = [4.0; 3];
        dead.post.saturation = 0.0;
        assert_eq!((day.blend(&dead, 0.0), day.blend(&dead, 1.0).sh), (day, dead.sh));
        let half = day.blend(&dead, 0.5);
        assert_eq!((half.sh[0], half.post.saturation, half.light_colour), ([2.0; 3], 0.5, [1.0; 3]));
        // The sun stays where it is as it goes out.
        assert_eq!(half.light_dir, day.light_dir);
    }

    #[test]
    fn reads_the_particulate_list() {
        let (snow, mist) = (r"Art\FX\Snow\Snow.m3", r"Art\FX\Mist\Mist.m3");
        let sky = Sky::parse(&sky_with_particulates(&[snow, "", mist])).unwrap();
        assert_eq!(sky.particulates, [snow, "", mist]);
        assert!(sky.sets_particulates);
        // An empty first string still has its terminator, so the sky still counts (`FUN_1407d5df0`).
        let sky = Sky::parse(&sky_with_particulates(&[""])).unwrap();
        assert_eq!((sky.particulates, sky.sets_particulates), (vec![String::new()], true));
        let sky = Sky::parse(&sky_with_particulates(&[])).unwrap();
        assert_eq!((sky.particulates.len(), sky.sets_particulates), (0, false));
    }

    #[test]
    fn a_particulate_list_past_the_end_is_an_error() {
        let mut buf = sky_with_particulates(&["a"]);
        buf[0x340..0x348].copy_from_slice(&1000u64.to_le_bytes());
        assert!(Sky::parse(&buf).is_err());
        buf[0x340..0x348].copy_from_slice(&u64::MAX.to_le_bytes());
        assert!(Sky::parse(&buf).is_err());
    }

    /// Needs the game data: `OPENSTAR_DATA_PATH=<Patch dir> cargo test -p openstar-vfs -- --ignored particulates`.
    #[test]
    #[ignore]
    fn real_skies_particulates_load() {
        let Ok(patch) = std::env::var("OPENSTAR_DATA_PATH") else { return };
        let fs = crate::FileSystem::mount(&patch).unwrap();
        let mut skies: std::collections::BTreeMap<String, Vec<String>> = Default::default();
        let paths = fs.archives().iter().flat_map(|a| {
            let files = a.walk().into_iter().map(|(path, _)| format!("{}://{path}", a.name()));
            files.filter(|p| p.to_ascii_lowercase().ends_with(".sky")).collect::<Vec<_>>()
        });
        for path in paths {
            let Ok(sky) = Sky::parse(&fs.read(&path).unwrap()) else { continue };
            assert!(sky.particulates.len() <= MAX_PARTICULATES, "{path}");
            for p in sky.particulates.into_iter().filter(|p| !p.is_empty()) {
                skies.entry(p).or_default().push(path.clone());
            }
        }
        assert!(!skies.is_empty());
        for (p, used) in &skies {
            let model = fs.read(&format!("ClientData://{}", p.replace('\\', "/"))).ok();
            let model = model.and_then(|b| crate::m3::Model::parse(&b).ok());
            let Some(model) = model else {
                eprintln!("{p}: no model ({} skies)", used.len());
                continue;
            };
            eprintln!("{p}: {} skies, e.g. {}; {} submeshes", used.len(), used[0], model.submeshes.len());
            for fx in &model.effects {
                let Some(e) = &fx.emitter else { continue };
                eprintln!(
                    "  kind {} mode {} on {:?} burst {:?} life {:?} max {:?} size {:?} wind {} follow {} inherit {} \
                     fogged {} lit {} respawn {:?} flags {:#x} speed {:?} dir {:?} extra {:?} accel {:?}",
                    e.kind, fx.mode, fx.enabled, e.burst, e.lifetime, e.max_particles, e.size, fx.wind,
                    fx.follow_emitter, fx.inherit_motion, fx.fogged, fx.lighting, e.respawn, e.flags, e.speed,
                    e.direction, e.extra_velocity, e.acceleration
                );
            }
        }
    }

    #[test]
    fn a_sky_names_its_colour_correction() {
        let mut buf = sky_with_particulates(&[]);
        assert_eq!(Sky::parse(&buf).unwrap().color_lut_path, "");
        let path: Vec<u16> = r"Art\Sky\Lut\A.tex".encode_utf16().chain([0]).collect();
        buf[0x4b0..0x4b8].copy_from_slice(&(path.len() as u64).to_le_bytes());
        buf[0x4b8..0x4c0].copy_from_slice(&8u64.to_le_bytes());
        buf.extend(path.iter().flat_map(|u| u.to_le_bytes()));
        let mut sky = Sky::parse(&buf).unwrap();
        assert_eq!(sky.color_lut_path, r"Art\Sky\Lut\A.tex");
        sky.read_color_lut(|_| Err::<Vec<u8>, _>("not there"));
        assert_eq!(sky.color_lut, None);
    }

    /// The post track's fields land where `FUN_140258740`/`FUN_140258cc0`
    /// read them, using the login sky's record; without a track they are the client's own.
    #[test]
    fn post_process_track_reads_bloom_and_grade() {
        let mut buf = vec![0u8; HEADER_SIZE + 16 + POST_VALUE_SIZE];
        buf[0..4].copy_from_slice(&MAGIC.to_le_bytes());
        buf[4..8].copy_from_slice(&VERSION.to_le_bytes());
        assert_eq!(Sky::parse(&buf).unwrap().model_lighting(0).post, PostProcess::UNSET);
        let d = POST_DESCRIPTOR;
        buf[d..d + 4].copy_from_slice(&1u32.to_le_bytes());
        buf[d + 8..d + 16].copy_from_slice(&0u64.to_le_bytes());
        buf[d + 16..d + 24].copy_from_slice(&16u64.to_le_bytes());
        let record: [f32; 24] = [
            0.5, 0.5, 0.5, 1.0, 0.0, 0.0, 1.0, 1.05, 1.05, 1.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0,
            0.984_375, 1.0, 0.960_937_5, 8.4375, 0.703_125, 0.5625, 0.0, 0.0,
        ];
        for (i, v) in record.iter().enumerate() {
            let at = HEADER_SIZE + 16 + 4 * i;
            buf[at..at + 4].copy_from_slice(&v.to_le_bytes());
        }
        let post = Sky::parse(&buf).unwrap().model_lighting(0).post;
        assert_eq!(post.tint, [0.5; 3]);
        assert_eq!((post.saturation, post.contrast, post.brightness), (1.0, 1.05, 1.05));
        assert_eq!(post.exponent, 1.0);
        assert_eq!((post.bloom_threshold, post.bloom_intensity, post.bloom_power), (0.0, 0.984_375, 1.0));
    }

    #[test]
    fn ambient_light_evaluates_to_its_colour() {
        let sky = Sky::parse(&sky_with_ambient([0.25, 0.5, 1.0, 1.0])).expect("parses");
        assert_eq!(sky.blocks.len(), 4);
        assert_eq!(sky.blocks[0].ambient.len(), 1);
        let sh = sky.model_lighting(21_600).sh;
        // Ambient only fills the DC term, so every normal sees the colour.
        for n in [[0.0, 1.0, 0.0], [1.0, 0.0, 0.0], [0.0, 0.0, -1.0]] {
            let rgb = evaluate_sh(&sh, n);
            for (got, want) in rgb.iter().zip([0.25, 0.5, 1.0]) {
                assert!((got - want).abs() < 1e-5, "{rgb:?} at {n:?}");
            }
        }
    }

    #[test]
    fn empty_lighting_is_black() {
        let mut buf = vec![0u8; HEADER_SIZE];
        buf[0..4].copy_from_slice(&MAGIC.to_le_bytes());
        buf[4..8].copy_from_slice(&VERSION.to_le_bytes());
        let sky = Sky::parse(&buf).expect("parses");
        let lighting = sky.model_lighting(21_600);
        assert_eq!(lighting.sh, [[0.0; 3]; SH_COEFFICIENTS]);
        assert_eq!(lighting.light_colour, [0.0; 3]);
    }

    #[test]
    fn directional_light_is_brightest_facing_it() {
        let mut block = SkyLightBlock::default();
        // Straight overhead (elevation 90), white.
        block.directional.push(FloatTrack {
            keys: vec![0],
            values: vec![90.0, 0.0, 0.0, 0.0, 1.0, 1.0, 1.0, 1.0],
            width: 8,
        });
        let sh = block.sh(0);
        let d = light_direction(90.0, 0.0);
        assert!((d[1] - 1.0).abs() < 1e-6);
        let up = evaluate_sh(&sh, [0.0, 1.0, 0.0])[0];
        let side = evaluate_sh(&sh, [1.0, 0.0, 0.0])[0];
        let down = evaluate_sh(&sh, [0.0, -1.0, 0.0])[0];
        // Unconvolved second-order SH rings (the band-2 back lobe), so only
        // the facing direction is guaranteed brightest.
        assert!(up > side && up > down, "up {up} side {side} down {down}");
        // A projected delta evaluated at its own direction: Σ basis², times
        // the client's directional scale.
        let expected: f32 = sh_basis(d).iter().map(|b| b * b).sum::<f32>() * DIRECTIONAL_SCALE;
        assert!((up - expected).abs() < 1e-5);
    }

    #[test]
    fn sun_direction_points_up_at_zenith() {
        let d = sun_direction(90.0, 123.0);
        assert!(d[0].abs() < 1e-6 && (d[1] - 1.0).abs() < 1e-6 && d[2].abs() < 1e-6);
        // Azimuth 0 on the horizon is −Z.
        let d = sun_direction(0.0, 0.0);
        assert!((d[2] + 1.0).abs() < 1e-6);
    }

    #[test]
    fn float_track_clamps_and_interpolates() {
        let t = FloatTrack { keys: vec![100, 200], values: vec![0.0, 10.0], width: 1 };
        assert_eq!(t.sample(0), Some(vec![0.0]));
        assert_eq!(t.sample(150), Some(vec![5.0]));
        assert_eq!(t.sample(86_000), Some(vec![10.0]));
        assert_eq!(FloatTrack::default().sample(0), None);
    }

    #[test]
    fn single_key_track_samples_constant() {
        let m = model_with(vec![0], vec![42.0]);
        assert_eq!(m.sample(10_000).unwrap().elevation, 42.0);
    }

    #[test]
    fn track_interpolates_and_wraps() {
        // Keys at 06:00 (elev 0) and 18:00 (elev 90).
        let m = model_with(vec![21_600, 64_800], vec![0.0, 90.0]);
        // Noon is halfway between the two keys.
        let noon = m.sample(43_200).unwrap().elevation;
        assert!((noon - 45.0).abs() < 1e-3, "noon elevation {noon}");
        // Midnight wraps from the last key (90) back to the first (0): 06:00 of
        // 24h span means a 12h gap plus 6h = t = 0.5 → 45 between 90 and 0.
        let midnight = m.sample(0).unwrap().elevation;
        assert!((midnight - 45.0).abs() < 1e-3, "midnight elevation {midnight}");
    }
}
