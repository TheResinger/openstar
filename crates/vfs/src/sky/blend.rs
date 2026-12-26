//! The skies in effect added up by their weights (`FUN_1407c4fc0`, `spec/rules/weather.md` §4). Every property of a sky
//! (its light, its fog's distance, its models, ...) has shares of its own: a sky that does not set one is left out of it,
//! and the others make up for it.

use super::clouds::{CloudLight, RAMP_COLOURS};
use super::fog::{Gradient, Liquid, SkyFog, FOG_BANDS};
use super::*;

/// The groups of weights: the terrain's skies, and two that override them, the last over all.
pub const GROUPS: usize = 3;

/// A sky's weight in each group.
pub type Weights = [f32; GROUPS];

/// A group with a total at or under this has no say.
const NOTHING: f32 = 1e-5;

/// Each sky's share of a property that `has` tells whether it sets, and what is left for the client's default. `over` is
/// how far each overriding group is in. A group none of whose skies sets the property leaves it to those under it
/// (`FUN_1407c8af0`, `FUN_1407c9ad0`).
pub fn shares(weights: &[Weights], over: [f32; GROUPS - 1], has: impl Fn(usize) -> bool) -> (Vec<f32>, f32) {
    let totals: Weights = std::array::from_fn(|g| {
        weights.iter().enumerate().filter(|&(i, _)| has(i)).map(|(_, w)| w[g]).sum()
    });
    let mut scale = [0.0; GROUPS];
    let mut left = 1.0;
    for g in (0..GROUPS).rev().filter(|&g| totals[g] > NOTHING) {
        let share = if g == 0 { left } else { over[g - 1].clamp(0.0, 1.0) * left };
        scale[g] = share / totals[g];
        left -= share;
    }
    let share = |(i, w): (usize, &Weights)| if has(i) { (0..GROUPS).map(|g| w[g] * scale[g]).sum() } else { 0.0 };
    (weights.iter().enumerate().map(share).collect(), left.clamp(0.0, 1.0))
}

/// What the skies in effect amount to at one time of day.
#[derive(Debug, Clone, PartialEq)]
pub struct Blended {
    pub light: ModelLighting,
    pub fog: SkyFog,
    /// The bands of the sky's own dome.
    pub dome: Gradient,
    pub clouds: CloudLight,
    /// How strong each sky's models are drawn.
    pub models: Vec<f32>,
    /// Each sky's share of the colour correction ([`ColorLut::composite`]).
    pub color_luts: Vec<f32>,
}

/// Add up `skies` at `time` (seconds of day).
///
/// The second group, that of the room of a building the camera is in, has no say in how the open air is lit (`light`'s SH, its sun and
/// its colours): the client adds the skies up once without it for that (`FUN_140356560` from `0x14036DE98`) and once with it
/// for what is seen of the sky and the grade (`0x1403600D9`; `spec/rules/structure-i3.md` §4).
pub fn blend(skies: &[(&Sky, Weights)], over: [f32; GROUPS - 1], time: u32) -> Blended {
    let weights: Vec<Weights> = skies.iter().map(|s| s.1).collect();
    let part = |has: &dyn Fn(&Sky) -> bool| shares(&weights, over, |i| has(skies[i].0));
    let outside = |has: &dyn Fn(&Sky) -> bool| shares(&weights, [0.0, over[1]], |i| has(skies[i].0));
    // The sum over the skies of `value`, each by its share.
    fn sum<const N: usize>(shares: &[f32], value: impl Fn(usize) -> Option<[f32; N]>) -> [f32; N] {
        let mut total = [0.0; N];
        for (i, &share) in shares.iter().enumerate().filter(|s| *s.1 > 0.0) {
            for (t, v) in total.iter_mut().zip(value(i).unwrap_or([0.0; N])) {
                *t += v * share;
            }
        }
        total
    }
    // The first `N` floats of a track of sky `i`.
    fn at<const N: usize>(track: &FloatTrack, time: u32) -> Option<[f32; N]> {
        let v = track.sample(time)?;
        v.get(..N)?.try_into().ok()
    }
    // One lighting block, its SH and its gradient, which share their weight.
    let block = |k: usize, gradient: fn(&Sky) -> Option<&FloatTrack>| {
        let (shares, _) = if k == 0 { outside(&|s| s.sets_block(k)) } else { part(&|s| s.sets_block(k)) };
        let mut sh: ShRgb = [[0.0; 3]; SH_COEFFICIENTS];
        for (i, &share) in shares.iter().enumerate().filter(|s| *s.1 > 0.0) {
            let one = skies[i].0.blocks.get(k).map(|b| b.sh(time)).unwrap_or([[0.0; 3]; SH_COEFFICIENTS]);
            for (t, v) in sh.iter_mut().flatten().zip(one.iter().flatten()) {
                *t += v * share;
            }
        }
        (sh, sum::<{ 4 + 4 * FOG_BANDS }>(&shares, |i| at(gradient(skies[i].0)?, time)))
    };
    let (sh, _) = block(0, |_| None);
    let (dome_sh, dome) = block(1, |s| Some(&s.fog.sky_gradient));
    let (fog_sh, fog_bands) = block(2, |s| Some(&s.fog.gradient));
    let (cloud_sh, ramp) = block(3, |s| Some(&s.clouds.ramp));

    let (shares, _) = outside(&|s| !s.sun.keys.is_empty());
    // The angles are added up as they are, in degrees.
    let [elevation, azimuth, _, _, r, g, b, _] = sum::<8>(&shares, |i| at(&skies[i].0.sun, time));
    let (shares, _) = outside(&|s| !s.light_colour.keys.is_empty());
    let light_colour = sum::<3>(&shares, |i| at(&skies[i].0.light_colour, time));

    let (shares, rest) = part(&|s| !s.post.keys.is_empty());
    let mut post = sum::<{ POST_VALUE_SIZE / 4 }>(&shares, |i| at(&skies[i].0.post, time));
    for (total, unset) in post.iter_mut().zip(PostProcess::UNSET.record()) {
        *total += unset * rest;
    }

    let default = SkyFog::default();
    let (shares, rest) = part(&|s| !s.fog.distance.keys.is_empty());
    let [start, end, _, _, cloud_fog, sky_fog] = sum::<6>(&shares, |i| at(&skies[i].0.fog.distance, time));
    let (tinted, untinted) = part(&|s| !s.fog.horizon.keys.is_empty());
    let horizon = sum::<4>(&tinted, |i| at(&skies[i].0.fog.horizon, time));

    // Each liquid is a property of its own (`0x1407c7390`, which skies set it `FUN_1407d5e70`); there is no default.
    let liquids = std::array::from_fn(|liquid| {
        let (shares, _) = part(&|s| !s.fog.liquids[liquid].keys.is_empty());
        let v = sum::<8>(&shares, |i| at(&skies[i].0.fog.liquids[liquid], time));
        Liquid { colour: std::array::from_fn(|i| v[i]), dim: std::array::from_fn(|i| v[4 + i]) }
    });

    let (shown, whole) = part(&|s| !s.clouds.opacity.keys.is_empty());
    let [opacity] = sum::<1>(&shown, |i| at(&skies[i].0.clouds.opacity, time));
    let bands = Gradient::from_record(&ramp).bands;
    Blended {
        light: ModelLighting {
            sh: sh.map(|c| c.map(|v| v * SH_SCALE)),
            dome_sh,
            light_dir: sun_direction(elevation, azimuth),
            light_colour: light_colour.map(|c| c * LIGHT_COLOUR_SCALE),
            sun_colour: [r, g, b].map(|c| c * LIGHT_COLOUR_SCALE),
            post: PostProcess::from_record(&post),
        },
        fog: SkyFog {
            start: start + default.start * rest,
            end: end + default.end * rest,
            cloud_fog: cloud_fog + default.cloud_fog * rest,
            sky_fog: sky_fog + default.sky_fog * rest,
            horizon: std::array::from_fn(|i| horizon[i] + default.horizon[i] * untinted),
            sh: fog_sh,
            gradient: Gradient::from_record(&fog_bands),
            liquids,
        },
        dome: Gradient::from_record(&dome),
        clouds: CloudLight {
            sh: cloud_sh,
            ramp: std::array::from_fn::<_, RAMP_COLOURS, _>(|i| bands[i].map(|c| c.clamp(0.0, 1.0))),
            opacity: opacity + whole,
        },
        models: part(&|s| !s.models.is_empty()).0,
        color_luts: part(&|s| s.color_lut.is_some()).0,
    }
}

impl Sky {
    /// Whether the sky has a say in what lighting block `k` lights (`FUN_1407d5c50` and the three after it): a light of
    /// any kind or a gradient. Raw SH counts in the first alone, and the base SH in none.
    fn sets_block(&self, k: usize) -> bool {
        let lights = self.blocks.get(k).is_some_and(|b| {
            [&b.ambient, &b.directional, &b.hemisphere, &b.cone, &b.sphere].iter().any(|l| !l.is_empty())
                || (k == 0 && !b.sh.is_empty())
        });
        let gradient = match k {
            1 => !self.fog.sky_gradient.keys.is_empty(),
            2 => !self.fog.gradient.keys.is_empty(),
            3 => !self.clouds.ramp.keys.is_empty(),
            _ => self.model_gradient,
        };
        lights || gradient
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sky() -> Sky {
        let mut buf = vec![0u8; HEADER_SIZE];
        buf[0..4].copy_from_slice(&MAGIC.to_le_bytes());
        buf[4..8].copy_from_slice(&VERSION.to_le_bytes());
        Sky::parse(&buf).unwrap()
    }

    fn track(value: &[f32]) -> FloatTrack {
        FloatTrack { keys: vec![0], values: value.to_vec(), width: value.len() }
    }

    fn near(a: f32, b: f32) {
        assert!((a - b).abs() < 1e-4, "{a} {b}");
    }

    #[test]
    fn a_sky_that_does_not_set_a_thing_leaves_it_to_the_others() {
        let w = [[0.75, 0.0, 0.0], [0.25, 0.0, 0.0]];
        assert_eq!(shares(&w, [0.0; 2], |_| true), (vec![0.75, 0.25], 0.0));
        assert_eq!(shares(&w, [0.0; 2], |i| i == 1), (vec![0.0, 1.0], 0.0));
        assert_eq!(shares(&w, [0.0; 2], |_| false), (vec![0.0, 0.0], 1.0));
        assert_eq!(shares(&[], [0.0; 2], |_| true), (vec![], 1.0));
    }

    #[test]
    fn an_overriding_sky_goes_over_only_what_it_sets() {
        let w = [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]];
        assert_eq!(shares(&w, [0.5, 0.5], |_| true), (vec![0.25, 0.25, 0.5], 0.0));
        assert_eq!(shares(&w, [0.5, 0.5], |i| i != 2), (vec![0.5, 0.5, 0.0], 0.0));
        // With nothing under it the rest is the default's.
        assert_eq!(shares(&w, [0.0, 0.25], |i| i == 2), (vec![0.0, 0.0, 0.25], 0.75));
    }

    #[test]
    fn two_skies_light_and_fog_add_up() {
        let (mut day, mut dead) = (sky(), sky());
        day.fog.distance = track(&[100.0, 500.0, 0.0, 0.0, 0.5, 1.0]);
        day.light_colour = track(&[2.0, 2.0, 2.0, 1.0]);
        day.sun = track(&[30.0, 90.0, 0.0, 0.0, 1.0, 1.0, 1.0, 1.0]);
        dead.blocks[0].ambient = vec![track(&[1.0, 1.0, 1.0, 1.0])];
        dead.fog.horizon = track(&[0.1; 4]);
        let mut post = [0.0; POST_VALUE_SIZE / 4];
        (post[6], post[7]) = (0.0, 1.0);
        dead.post = track(&post);
        let place = [1.0, 0.0, 0.0];
        let alone = blend(&[(&day, place), (&dead, [0.0, 0.0, 1.0])], [0.0; 2], 0);
        assert_eq!((alone.fog.end, alone.light.sh[0]), (500.0, [0.0; 3]));
        let half = blend(&[(&day, place), (&dead, [0.0, 0.0, 1.0])], [0.0, 0.5], 0);
        // The dead's sky sets no distance and no sun, so the day's stand; the day no light on models.
        assert_eq!((half.fog.start, half.fog.end, half.fog.sky_fog), (100.0, 500.0, 1.0));
        assert_eq!(half.light.light_dir, sun_direction(30.0, 90.0));
        near(half.light.light_colour[0], 2.0 * LIGHT_COLOUR_SCALE);
        near(half.light.sh[0][0], 0.5 * TWO_SQRT_PI);
        near(half.fog.horizon[0], 0.5 * 0.1 + 0.5 * 0.5);
        near(half.light.post.saturation, 0.5);
        assert_eq!(half.models, [0.0, 0.0]);
        assert_eq!(half.clouds.opacity, 1.0);
        // The same sky in both groups is one sky.
        let both = blend(&[(&day, [1.0, 0.0, 1.0])], [0.0, 0.5], 0);
        assert_eq!((both.fog.start, both.fog.end), (100.0, 500.0));
    }

    #[test]
    fn a_rooms_sky_leaves_the_open_airs_light_alone() {
        let lit = |v: f32| {
            let mut s = sky();
            s.blocks[0].ambient = vec![track(&[v, v, v, 1.0])];
            s.blocks[1].ambient = vec![track(&[v, v, v, 1.0])];
            s.light_colour = track(&[v, v, v, 1.0]);
            s.sun = track(&[30.0 * v, 0.0, 0.0, 0.0, v, v, v, 1.0]);
            s.fog.distance = track(&[0.0, 100.0 * v, 0.0, 0.0, 0.0, 0.0]);
            s
        };
        let (place, room) = (lit(1.0), lit(2.0));
        let skies = [(&place, [1.0, 0.0, 0.0]), (&room, [0.0, 1.0, 0.0])];
        let (open, inside) = (blend(&skies, [0.0; 2], 0), blend(&skies, [1.0, 0.0], 0));
        assert_eq!((inside.light.sh, inside.light.light_dir), (open.light.sh, open.light.light_dir));
        assert_eq!((inside.light.light_colour, inside.light.sun_colour), (open.light.light_colour, open.light.sun_colour));
        // What is seen of the sky is the room's.
        near(inside.light.dome_sh[0][0], 2.0 * open.light.dome_sh[0][0]);
        assert_eq!((open.fog.end, inside.fog.end), (100.0, 200.0));
    }

    #[test]
    fn neighbouring_cells_fogs_meet_halfway() {
        let (mut near_fog, mut far_fog) = (sky(), sky());
        near_fog.fog.distance = track(&[0.0, 200.0, 0.0, 0.0, 0.0, 0.0]);
        far_fog.fog.distance = track(&[100.0, 600.0, 0.0, 0.0, 1.0, 1.0]);
        let mut bands = [0.0; 4 + 4 * FOG_BANDS];
        bands[4..8].copy_from_slice(&[1.0; 4]);
        far_fog.fog.gradient = track(&bands);
        let b = blend(&[(&near_fog, [0.5, 0.0, 0.0]), (&far_fog, [0.5, 0.0, 0.0])], [0.0; 2], 0);
        assert_eq!((b.fog.start, b.fog.end, b.fog.cloud_fog, b.fog.sky_fog), (50.0, 400.0, 0.5, 0.5));
        // Only one of them has a gradient, which is whole.
        assert_eq!((b.fog.gradient.bands[0], b.fog.gradient.up), ([1.0; 4], [0.0, 1.0, 0.0]));
    }

    #[test]
    fn each_liquid_is_coloured_by_the_skies_that_colour_it() {
        let (mut lake, mut river, mut dead) = (sky(), sky(), sky());
        lake.fog.liquids[1] = track(&[0.2, 0.4, 0.6, 1.0, 0.5, 0.5, 0.5, 1.0]);
        lake.fog.liquids[2] = track(&[1.0; 8]);
        river.fog.liquids[1] = track(&[0.6, 0.0, 0.2, 1.0, 1.0, 1.0, 1.0, 1.0]);
        dead.fog.liquids[2] = FloatTrack { keys: vec![0, 100], values: [[0.0; 8], [0.5; 8]].concat(), width: 8 };
        // Across a cell's border both colour the first, the lake's sky alone the second, and none the third.
        let border = [(&lake, [0.75, 0.0, 0.0]), (&river, [0.25, 0.0, 0.0])];
        let liquids = blend(&border, [0.0; 2], 0).fog.liquids;
        near(liquids[1].colour[0], 0.3);
        near(liquids[1].dim[0], 0.625);
        assert_eq!(liquids[2], Liquid { colour: [1.0; 4], dim: [1.0; 4] });
        assert_eq!(liquids[3], Liquid::default());
        // The dead's sky goes over the one it colours, by how far it is in and by its own clock.
        let over = [(&lake, [1.0, 0.0, 0.0]), (&dead, [0.0, 0.0, 1.0])];
        let at = |share, time| blend(&over, [0.0, share], time).fog.liquids;
        assert_eq!(at(1.0, 0)[1], lake.fog(0).liquids[1]);
        near(at(0.5, 0)[2].colour[0], 0.5);
        near(at(0.5, 100)[2].colour[0], 0.75);
        near(at(1.0, 50)[2].dim[0], 0.25);
    }

    #[test]
    fn skies_without_a_colour_cube_take_no_part() {
        let with = |byte: u8| Sky { color_lut: Some(ColorLut::flat(byte)), ..sky() };
        let (dark, white, none) = (with(0), with(255), sky());
        // The first texel, black, and one of the last, bright red and blue, of what the skies' cubes amount to.
        let cube = |skies: &[(&Sky, Weights)], over: [f32; 2]| {
            let shares = blend(skies, over, 0).color_luts;
            let cubes: Vec<_> = skies.iter().zip(shares).filter_map(|(s, w)| Some((s.0.color_lut.as_ref()?, w))).collect();
            let texel = |i: usize| -> [u8; 3] { ColorLut::composite(&cubes).rgba()[4 * i..4 * i + 3].try_into().unwrap() };
            (texel(0), texel(15 + 256 * 15))
        };
        let place = |w: f32| [w, 0.0, 0.0];
        let over = [0.0, 0.0, 1.0];
        assert_eq!(cube(&[(&none, place(1.0)), (&none, over)], [0.0, 0.5]), ([0; 3], [255, 0, 255]));
        // The dead's sky has none: the place keeps its own.
        assert_eq!(cube(&[(&dark, place(1.0)), (&none, over)], [0.0, 1.0]), ([0; 3], [0; 3]));
        assert_eq!(cube(&[(&none, place(1.0)), (&dark, over)], [0.0, 0.5]), ([0; 3], [128, 0, 128]));
        assert_eq!(cube(&[(&dark, place(1.0)), (&white, over)], [0.0, 0.25]), ([64; 3], [64; 3]));
        // Across a cell's border, and with a sky without one beside them.
        assert_eq!(cube(&[(&dark, place(0.75)), (&white, place(0.25))], [0.0; 2]), ([64; 3], [64; 3]));
        assert_eq!(cube(&[(&white, place(0.25)), (&none, place(0.75))], [0.0; 2]), ([255; 3], [255; 3]));
    }

    #[test]
    fn a_lone_sky_is_itself() {
        let mut s = sky();
        s.fog.distance = track(&[1.0, 2.0, 0.0, 0.0, 3.0, 4.0]);
        s.sun = track(&[30.0, 0.0, 0.0, 0.0, 1.0, 2.0, 3.0, 1.0]);
        let b = blend(&[(&s, [1.0, 0.0, 0.0])], [0.0; 2], 0);
        assert_eq!((b.fog, b.light), (s.fog(0), s.model_lighting(0)));
    }
}
