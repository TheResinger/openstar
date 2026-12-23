//! The fog of a `.sky`: how far it reaches, and its colour toward each direction (`spec/rules/fog.md`); and the bands of
//! the two domes, the fog's and the sky's own.

use super::{read_float_track, FloatTrack, Result, ShRgb, Sky, HEADER_SIZE, SH_COEFFICIENTS};

/// Header offset of the fog distance track (`FogDistance`): start, end, sky start, sky end, cloud fog, sky fog.
const DISTANCE_DESCRIPTOR: usize = 0x2D0;
const DISTANCE_VALUE_SIZE: usize = 24;
/// Header offset of the horizon's colour track (`HorizonFogMod`), RGBA.
const HORIZON_DESCRIPTOR: usize = 0x3C8;
const HORIZON_VALUE_SIZE: usize = 16;
/// Header offset of the fog dome's gradient: the third lighting block's, at its `+0x80`. A record is the pitch and the
/// yaw in degrees, 8 bytes unused and an RGBA for each of the dome's [`FOG_BANDS`].
const GRADIENT_DESCRIPTOR: usize = 0x1D8;
/// The same of the sky's own dome: the second lighting block's.
const SKY_GRADIENT_DESCRIPTOR: usize = 0x140;
const GRADIENT_VALUE_SIZE: usize = 16 + 16 * FOG_BANDS;

/// Header offset of the first of the liquids' colour tracks (`LiquidColor0..7`), one after the other: a record is the
/// colour of the fog in the liquid and what it dims by, both RGBA (`FUN_1407d13d0`).
const LIQUID_DESCRIPTOR: usize = 0x3E0;
const LIQUID_DESCRIPTOR_SIZE: usize = 0x18;
const LIQUID_VALUE_SIZE: usize = 32;
/// Liquids a sky colours, by `WorldWaterFog.skyColorIndex`.
pub const LIQUIDS: usize = 8;

/// Rings of the client's dome mesh, the two poles among them.
pub const FOG_BANDS: usize = 16;

/// The height of each ring of the dome, whose rings but the poles have a radius of 1 (`FUN_1407cb5a0`: the first of the
/// sixteen values at `0x140c3acf0`, less each of the others in turn): the tangents of 82.5° down to 0° by 7.5°, then of
/// −30° and −60°, between a pole at 10 and one at −5.
pub const FOG_BAND_HEIGHTS: [f32; FOG_BANDS] = [
    10.0, 7.595_754, 3.732_051, 2.414_214, 1.732_051, 1.303_226, 1.0, 0.767_327, 0.577_35, 0.414_213, 0.267_949,
    0.131_652, 0.0, -0.577_35, -1.732_051, -5.0,
];

/// A sky's fog tracks. All are sampled clamped, not wrapping across midnight (`FUN_1407d8b00`).
#[derive(Debug, Clone, Default)]
pub struct FogTracks {
    pub distance: FloatTrack,
    pub horizon: FloatTrack,
    pub gradient: FloatTrack,
    pub sky_gradient: FloatTrack,
    pub liquids: [FloatTrack; LIQUIDS],
}

/// A dome's bands at one time of day.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Gradient {
    /// The direction the dome's top points to.
    pub up: [f32; 3],
    /// Top to bottom. The sky's add their colour to its light; the fog's multiply it, doubled, and their alpha is how
    /// dense the fog is there.
    pub bands: [[f32; 4]; FOG_BANDS],
}

impl Default for Gradient {
    fn default() -> Gradient {
        Gradient { up: [0.0, 1.0, 0.0], bands: [[0.0; 4]; FOG_BANDS] }
    }
}

impl Gradient {
    fn sample(track: &FloatTrack, time: u32) -> Gradient {
        let mut gradient = Gradient::default();
        if let Some(v) = track.sample(time) {
            gradient.up = dome_up(v[0], v[1]);
            for (band, c) in gradient.bands.iter_mut().zip(v[4..].chunks_exact(4)) {
                band.copy_from_slice(c);
            }
        }
        gradient
    }

    /// Two skies' bands, `share` of them the `other`'s ([`SkyFog::blend`]).
    pub fn blend(&self, other: &Gradient, share: f32) -> Gradient {
        let up = lerp(self.up, other.up, share);
        let length = up.iter().map(|c| c * c).sum::<f32>().sqrt();
        Gradient {
            up: if length > 1e-4 { up.map(|c| c / length) } else { other.up },
            bands: std::array::from_fn(|i| lerp(self.bands[i], other.bands[i], share)),
        }
    }
}

fn lerp<const N: usize>(a: [f32; N], b: [f32; N], t: f32) -> [f32; N] {
    std::array::from_fn(|i| a[i] + (b[i] - a[i]) * t)
}

/// How a sky colours one kind of liquid (`spec/rules/water.md` §6).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Liquid {
    /// The colour of the fog in it.
    pub colour: [f32; 4],
    /// What that, and what is seen through the liquid, is multiplied by with depth: 1 leaves it.
    pub dim: [f32; 4],
}

impl Default for Liquid {
    /// Without the track (`FUN_1407d3560`).
    fn default() -> Liquid {
        Liquid { colour: [0.0, 0.0, 0.0, 1.0], dim: [1.0; 4] }
    }
}

/// A sky's fog at one time of day.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SkyFog {
    /// The fog's range in metres. The curve's middle is halfway between them; no fog when the end is not past the start.
    pub start: f32,
    pub end: f32,
    /// How much of the fog the clouds take. Not used yet (the sky's clouds are not drawn).
    pub cloud_fog: f32,
    /// How much of the fog is laid over the sky.
    pub sky_fog: f32,
    /// What the fog over the sky and the farthest land is multiplied by, doubled: 0.5 leaves it.
    pub horizon: [f32; 4],
    /// The third lighting block's SH: the fog's light.
    pub sh: ShRgb,
    pub gradient: Gradient,
    pub liquids: [Liquid; LIQUIDS],
}

impl Default for SkyFog {
    /// What the client takes for a sky without the tracks (`FUN_1407d3560`): the console variables' values at
    /// `0x140c55f80`, `0x140c55fe0`, `0x140c56040` and `0x140c560a0`, and grey for the horizon. The light and the
    /// bands are 0.
    fn default() -> SkyFog {
        SkyFog {
            start: 50.0,
            end: 700.0,
            cloud_fog: 0.5,
            sky_fog: 0.0,
            horizon: [0.5; 4],
            sh: [[0.0; 3]; SH_COEFFICIENTS],
            gradient: Gradient::default(),
            liquids: [Liquid::default(); LIQUIDS],
        }
    }
}

impl SkyFog {
    /// Two skies' fog, `share` of it the `other`'s, as the client adds its skies up by their weights before it makes the
    /// curve's constants (`FUN_1407c4fc0`). A sky without a distance track has the defaults here already, which is what
    /// the client gives its weight.
    pub fn blend(&self, other: &SkyFog, share: f32) -> SkyFog {
        let ranges = |f: &SkyFog| [f.start, f.end, f.cloud_fog, f.sky_fog];
        let [start, end, cloud_fog, sky_fog] = lerp(ranges(self), ranges(other), share);
        SkyFog {
            start,
            end,
            cloud_fog,
            sky_fog,
            horizon: lerp(self.horizon, other.horizon, share),
            sh: std::array::from_fn(|i| lerp(self.sh[i], other.sh[i], share)),
            gradient: self.gradient.blend(&other.gradient, share),
            liquids: std::array::from_fn(|i| Liquid {
                colour: lerp(self.liquids[i].colour, other.liquids[i].colour, share),
                dim: lerp(self.liquids[i].dim, other.liquids[i].dim, share),
            }),
        }
    }
}

impl FogTracks {
    pub(super) fn read(bytes: &[u8]) -> Result<FogTracks> {
        let track = |at, size| read_float_track(bytes, HEADER_SIZE, at, size);
        let mut liquids = <[FloatTrack; LIQUIDS]>::default();
        for (i, liquid) in liquids.iter_mut().enumerate() {
            *liquid = track(LIQUID_DESCRIPTOR + i * LIQUID_DESCRIPTOR_SIZE, LIQUID_VALUE_SIZE)?;
        }
        Ok(FogTracks {
            distance: track(DISTANCE_DESCRIPTOR, DISTANCE_VALUE_SIZE)?,
            horizon: track(HORIZON_DESCRIPTOR, HORIZON_VALUE_SIZE)?,
            gradient: track(GRADIENT_DESCRIPTOR, GRADIENT_VALUE_SIZE)?,
            sky_gradient: track(SKY_GRADIENT_DESCRIPTOR, GRADIENT_VALUE_SIZE)?,
            liquids,
        })
    }
}

impl Sky {
    /// The sky's fog at `time` (seconds of day).
    pub fn fog(&self, time: u32) -> SkyFog {
        let mut fog = SkyFog { sh: self.blocks.get(2).map_or([[0.0; 3]; SH_COEFFICIENTS], |b| b.sh(time)), ..SkyFog::default() };
        if let Some(v) = self.fog.distance.sample(time) {
            (fog.start, fog.end, fog.cloud_fog, fog.sky_fog) = (v[0], v[1], v[4], v[5]);
        }
        if let Some(v) = self.fog.horizon.sample(time) {
            fog.horizon = [v[0], v[1], v[2], v[3]];
        }
        fog.gradient = Gradient::sample(&self.fog.gradient, time);
        for (liquid, track) in fog.liquids.iter_mut().zip(&self.fog.liquids) {
            if let Some(v) = track.sample(time) {
                *liquid = Liquid { colour: std::array::from_fn(|i| v[i]), dim: std::array::from_fn(|i| v[4 + i]) };
            }
        }
        fog
    }

    /// The bands of the sky's own dome at `time`, which add to its light (`SkyVS` variant 0, `FUN_1407cad20`).
    pub fn dome_gradient(&self, time: u32) -> Gradient {
        Gradient::sample(&self.fog.sky_gradient, time)
    }
}

/// Where the dome's top points once turned by its gradient's pitch and yaw, in degrees: the second row of the matrix
/// `FUN_1407cb160` gives the dome. Every shipped sky has 0 for both.
fn dome_up(pitch: f32, yaw: f32) -> [f32; 3] {
    let ((sp, cp), (sy, cy)) = (pitch.to_radians().sin_cos(), yaw.to_radians().sin_cos());
    [sy * sp, cp, cy * sp]
}

/// The two bands a direction lies between and how far it is toward the second, from the sine `y` of its elevation
/// over the dome's plane: where its ray meets the dome's mesh, a cylinder with a cone at each end.
pub fn fog_band(y: f32) -> (usize, usize, f32) {
    let last = FOG_BANDS - 1;
    let height = y / (1.0 - y * y).max(1e-12).sqrt();
    // Between the outer rings and the poles the mesh is a cone.
    let cone = |ring: usize, pole: usize| {
        let (ring, pole) = (FOG_BAND_HEIGHTS[ring], FOG_BAND_HEIGHTS[pole]);
        ((ring - height) / (ring - height - pole)).clamp(0.0, 1.0)
    };
    if height >= FOG_BAND_HEIGHTS[1] {
        return (1, 0, cone(1, 0));
    }
    if height <= FOG_BAND_HEIGHTS[last - 1] {
        return (last - 1, last, cone(last - 1, last));
    }
    let i = (1..last - 1).find(|&i| height > FOG_BAND_HEIGHTS[i + 1]).unwrap_or(last - 2);
    let (a, b) = (FOG_BAND_HEIGHTS[i], FOG_BAND_HEIGHTS[i + 1]);
    (i, i + 1, (a - height) / (a - b))
}

#[cfg(test)]
mod tests {
    use super::super::{FloatTrack, Sky, MAGIC, VERSION};
    use super::*;

    #[test]
    fn one_skys_fog_goes_over_to_anothers() {
        let day = SkyFog { start: 100.0, end: 500.0, sky_fog: 1.0, sh: [[2.0; 3]; SH_COEFFICIENTS], ..SkyFog::default() };
        let mut dead = SkyFog::default();
        dead.gradient.bands[3] = [1.0; 4];
        assert_eq!((day.blend(&dead, 0.0), day.blend(&dead, 1.0)), (day, dead));
        let half = day.blend(&dead, 0.5);
        assert_eq!((half.start, half.end, half.sky_fog, half.sh[0]), (75.0, 600.0, 0.5, [1.0; 3]));
        assert_eq!((half.gradient.bands[3], half.gradient.up), ([0.5; 4], [0.0, 1.0, 0.0]));
    }

    /// A sky with one record of `value` at each of `keys` in the track at `at`.
    fn sky_with(at: usize, keys: &[u32], values: &[f32]) -> Sky {
        let mut buf = vec![0u8; HEADER_SIZE];
        buf[0..4].copy_from_slice(&MAGIC.to_le_bytes());
        buf[4..8].copy_from_slice(&VERSION.to_le_bytes());
        buf[at..at + 4].copy_from_slice(&(keys.len() as u32).to_le_bytes());
        buf[at + 16..at + 24].copy_from_slice(&(4 * keys.len() as u64).to_le_bytes());
        buf.extend(keys.iter().flat_map(|k| k.to_le_bytes()));
        buf.extend(values.iter().flat_map(|v| v.to_le_bytes()));
        Sky::parse(&buf).expect("parses")
    }

    #[test]
    fn a_sky_colours_its_liquids() {
        let last = LIQUID_DESCRIPTOR + 7 * LIQUID_DESCRIPTOR_SIZE;
        let sky = sky_with(last, &[0, 100], &[0.0, 0.2, 0.4, 1.0, 1.0, 1.0, 1.0, 1.0, 1.0, 0.4, 0.4, 1.0, 0.5, 0.0, 1.0, 1.0]);
        let fog = sky.fog(50);
        assert_eq!(fog.liquids[6], Liquid::default());
        let (colour, dim) = (fog.liquids[7].colour, fog.liquids[7].dim);
        assert!((colour[0] - 0.5).abs() < 1e-6 && (colour[1] - 0.3).abs() < 1e-6, "{colour:?}");
        assert!((dim[0] - 0.75).abs() < 1e-6 && (dim[1] - 0.5).abs() < 1e-6, "{dim:?}");
        let half = fog.blend(&SkyFog::default(), 0.5).liquids[7];
        assert!((half.colour[0] - 0.25).abs() < 1e-6 && (half.dim[0] - 0.875).abs() < 1e-6);
    }

    #[test]
    fn a_sky_without_tracks_has_the_clients_defaults() {
        let mut buf = vec![0u8; HEADER_SIZE];
        buf[0..4].copy_from_slice(&MAGIC.to_le_bytes());
        buf[4..8].copy_from_slice(&VERSION.to_le_bytes());
        let fog = Sky::parse(&buf).unwrap().fog(43_200);
        assert_eq!(fog, SkyFog::default());
        assert_eq!((fog.start, fog.end, fog.sky_fog), (50.0, 700.0, 0.0));
    }

    #[test]
    fn the_distances_are_sampled_over_the_day() {
        let sky = sky_with(DISTANCE_DESCRIPTOR, &[3600, 7200], &[
            0.0, 200.0, 0.0, 0.0, 0.5, 0.0, //
            100.0, 600.0, 0.0, 0.0, 0.25, 1.0,
        ]);
        let fog = sky.fog(5400);
        assert_eq!((fog.start, fog.end, fog.cloud_fog, fog.sky_fog), (50.0, 400.0, 0.375, 0.5));
        // Held at the ends: no wrap across midnight.
        assert_eq!(sky.fog(0).end, 200.0);
        assert_eq!(sky.fog(80_000).end, 600.0);
    }

    #[test]
    fn the_horizon_and_the_gradient_are_read() {
        assert_eq!(sky_with(HORIZON_DESCRIPTOR, &[0], &[0.1, 0.2, 0.3, 1.0]).fog(0).horizon, [0.1, 0.2, 0.3, 1.0]);
        let mut record = vec![0.0; 4 + 4 * FOG_BANDS];
        for (i, v) in record[4..].iter_mut().enumerate() {
            *v = i as f32;
        }
        let g = sky_with(GRADIENT_DESCRIPTOR, &[0], &record).fog(0).gradient;
        assert_eq!(g.up, [0.0, 1.0, 0.0]);
        assert_eq!((g.bands[0], g.bands[15]), ([0.0, 1.0, 2.0, 3.0], [60.0, 61.0, 62.0, 63.0]));
        let sky = sky_with(SKY_GRADIENT_DESCRIPTOR, &[0], &record);
        assert_eq!((sky.dome_gradient(0), sky.fog(0).gradient), (g, Gradient::default()));
    }

    #[test]
    fn directions_fall_between_the_dome_rings() {
        let at = |degrees: f32| fog_band(degrees.to_radians().sin());
        let near = |got: (usize, usize, f32), want: (usize, usize, f32)| {
            assert_eq!((got.0, got.1), (want.0, want.1), "{got:?}");
            assert!((got.2 - want.2).abs() < 2e-3, "{got:?} {want:?}");
        };
        near(at(90.0), (1, 0, 1.0));
        near(at(-90.0), (14, 15, 1.0));
        // The horizon is ring 12, 45° ring 6; both ends of a span give the same colour.
        near(at(0.01), (11, 12, 1.0));
        near(at(45.01), (5, 6, 1.0));
        near(at(-15.0), (12, 13, 0.464));
        near(at(82.51), (1, 0, 0.0));
        near(at(-60.01), (14, 15, 0.0));
    }

    #[test]
    fn a_turned_dome_leans_its_top() {
        let up = dome_up(90.0, 0.0);
        assert!((up[2] - 1.0).abs() < 1e-6 && up[1].abs() < 1e-6);
        assert_eq!(FloatTrack::default().sample(0), None);
    }
}
