//! Where sounds come from: the listener, the gains a direction gives, and the filter distance muffles with.

use std::f32::consts::{FRAC_PI_4, PI, TAU};

use crate::engine::RATE;
use crate::filter::{Kind, Filter};

/// The most channels of a media file that are heard.
pub(crate) const MAX_CHANNELS: usize = 8;

/// Where a game object is for the listener. The default is right in front of it, as one that was never placed.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Place {
    /// Metres.
    pub distance: f32,
    /// Radians from straight ahead, positive to the right.
    pub azimuth: f32,
}

impl Default for Place {
    fn default() -> Place {
        Place { distance: 1.0, azimuth: 0.0 }
    }
}

/// Who listens (`FUN_1406139c0`).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Listener {
    pub camera: [f32; 3],
    /// Where the camera looks, and its up.
    pub front: [f32; 3],
    pub top: [f32; 3],
    /// The unit the player controls.
    pub unit: Option<[f32; 3]>,
}

impl Listener {
    /// Where something is heard from: in its direction from the camera, at its distance from the player's unit
    /// (`0x14033fca0`). Without a unit both are from the camera (`0x14033fc60`).
    pub fn place(&self, at: [f32; 3]) -> Place {
        let offset = |from: [f32; 3]| std::array::from_fn::<f32, 3, _>(|i| at[i] - from[i]);
        let dot = |a: [f32; 3], b: [f32; 3]| a.iter().zip(b).map(|(a, b)| a * b).sum::<f32>();
        let length = |v: [f32; 3]| dot(v, v).sqrt();
        let from_camera = offset(self.camera);
        let distance = length(offset(self.unit.unwrap_or(self.camera)));
        let (f, t) = (self.front, self.top);
        let right = [f[1] * t[2] - f[2] * t[1], f[2] * t[0] - f[0] * t[2], f[0] * t[1] - f[1] * t[0]];
        let (side, ahead) = (dot(from_camera, right), dot(from_camera, f));
        let azimuth = if side == 0.0 && ahead == 0.0 { 0.0 } else { side.atan2(ahead) };
        Place { distance, azimuth }
    }
}

/// How a sound's channels go to the two sides.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) enum Panning {
    /// As they are.
    Flat,
    /// Between the sides, 0 to 1 from left to right, and 0 to 1 from behind to in front.
    Between { side: f32, front: f32 },
    /// From a direction, filling some percent of the circle around it.
    From { azimuth: f32, spread: f32 },
}

impl Panning {
    /// Each channel's gain to the left and the right.
    pub fn gains(self, channels: usize) -> [(f32, f32); MAX_CHANNELS] {
        match self {
            Panning::Flat => std::array::from_fn(|channel| flat(channel, channels)),
            Panning::Between { side, front } => {
                let (left, right) = between(side, front);
                // One channel goes to both sides; of more, each side's keep to it (`0x140864777`).
                std::array::from_fn(|channel| match flat(channel, channels) {
                    _ if channels == 1 => (left, right),
                    (l, r) => (l * left, r * right),
                })
            }
            Panning::From { azimuth, spread } => around(azimuth, spread, channels),
        }
    }
}

/// `FUN_140864810`: the channels are laid side by side over the stretch the sound fills, each heard from a few points
/// of its part, and together as loud as one.
fn around(azimuth: f32, spread: f32, channels: usize) -> [(f32, f32); MAX_CHANNELS] {
    let mut gains = [(0.0, 0.0); MAX_CHANNELS];
    // From 5.1 on, the low-frequency channel (the fourth) has no direction.
    let low = (channels >= 6).then_some(3);
    let placed = channels - low.map_or(0, |_| 1);
    let width = spread.clamp(0.0, 100.0) / 100.0 * TAU / placed.max(1) as f32;
    let points = (width / (PI / 2.0)).ceil() as usize + 1;
    for place in 0..placed.min(MAX_CHANNELS) {
        let middle = azimuth + width * (place as f32 - (placed as f32 - 1.0) / 2.0);
        let (mut left, mut right) = (0.0, 0.0);
        for point in 0..points {
            let (l, r) = sides(middle + width / points as f32 * (point as f32 - (points as f32 - 1.0) / 2.0));
            left += l;
            right += r;
        }
        let share = 1.0 / (points * placed) as f32;
        let channel = order(place, placed, low);
        gains[channel] = ((left * share).sqrt(), (right * share).sqrt());
    }
    gains
}

/// The channel `place` from the left, of those that have a direction (the table at `0x140c110c8`).
fn order(place: usize, placed: usize, low: Option<usize>) -> usize {
    let channel = match placed {
        // Left, centre, right, and a pair behind.
        3 => [0, 2, 1][place],
        4 => [2, 0, 1, 3][place],
        5 => [3, 0, 2, 1, 4][place],
        _ => place,
    };
    if low.is_some_and(|low| channel >= low) { channel + 1 } else { channel }
}

/// The power a direction gives each side (`FUN_140864130` for loudspeakers, `FUN_14087ab50`): it is shared by the two
/// of four speakers it is between, and the two behind are heard 3 dB less.
fn sides(azimuth: f32) -> (f32, f32) {
    // From the front right speaker towards the left, all the way round.
    let at = (FRAC_PI_4 - azimuth).rem_euclid(TAU);
    let share = at.sin().powi(2);
    match (at / (PI / 2.0)) as usize {
        // Front right to front left, to the back left, to the back right, and to the front right.
        0 => (share, 1.0 - share),
        1 => (share + (1.0 - share) / 2.0, 0.0),
        2 => ((1.0 - share) / 2.0, share / 2.0),
        _ => (0.0, 1.0 - share + share / 2.0),
    }
}

/// The gain a place between the speakers gives each side (`0x140864bab`): the front pair and the one behind share the
/// power, and that behind is heard 3 dB less, as in [`sides`].
fn between(side: f32, front: f32) -> (f32, f32) {
    let heard = front + (1.0 - front) / 2.0;
    (((1.0 - side) * heard).sqrt(), (side * heard).sqrt())
}

/// A channel's gain to the left and the right.
///
/// The centre and mono go to both sides at equal power (`FUN_140864b80`, `FUN_14087ab50`). **PROVISIONAL**: the
/// surrounds go to theirs at the same gain, and the low-frequency channel nowhere.
fn flat(channel: usize, channels: usize) -> (f32, f32) {
    const HALF: f32 = std::f32::consts::FRAC_1_SQRT_2;
    match (channel, channels) {
        (_, 1) => (HALF, HALF),
        (0, _) => (1.0, 0.0),
        (1, _) => (0.0, 1.0),
        // Quadraphonic has no centre; from 5.1 on they are centre, low, then the surrounds in pairs.
        (2, 4) => (HALF, 0.0),
        (3, 4) => (0.0, HALF),
        (2, _) => (HALF, HALF),
        (3, 6..) => (0.0, 0.0),
        (c, 6..) if c % 2 == 0 => (HALF, 0.0),
        (c, ..6) if c % 2 == 1 => (HALF, 0.0),
        _ => (0.0, HALF),
    }
}

/// The cutoff in hertz for a low-pass value of 0 to 100 (`FUN_14087c7e0`).
fn cutoff(low_pass: f32) -> f32 {
    if low_pass < 30.0 {
        7000.0 + (30.0 - low_pass) * 433.33334
    } else {
        16.797443 * ((100.0 - low_pass) * 0.124_328_13).exp2()
    }
}

/// What the low-pass value of a voice does to one channel of it (`FUN_1408722d0`).
#[derive(Debug, Clone, Default)]
pub(crate) struct LowPass {
    value: f32,
    filter: Filter,
}

impl LowPass {
    pub fn set(&mut self, value: f32) {
        let value = value.clamp(0.0, 100.0);
        if self.value != value {
            self.value = value;
            let hertz = f64::from(cutoff(value)).min(0.45 * f64::from(RATE));
            self.filter.retune(&Filter::band(Kind::LowPass, 0.0, hertz, 1.0));
        }
    }

    pub fn run(&mut self, x: f32) -> f32 {
        let y = self.filter.run(x);
        if self.value <= 0.1 { x } else { y }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const HALF: f32 = std::f32::consts::FRAC_1_SQRT_2;

    fn near(a: (f32, f32), b: (f32, f32)) -> bool {
        (a.0 - b.0).abs() < 1e-3 && (a.1 - b.1).abs() < 1e-3
    }

    #[test]
    fn heard_from_the_cameras_side_at_the_units_distance() {
        let (camera, unit) = ([0.0, 0.0, 0.0], Some([0.0, 0.0, -10.0]));
        let listener = Listener { camera, front: [0.0, 0.0, -1.0], top: [0.0, 1.0, 0.0], unit };
        let right = listener.place([10.0, 0.0, -10.0]);
        assert!((right.distance - 10.0).abs() < 1e-4 && (right.azimuth - FRAC_PI_4).abs() < 1e-4);
        assert!((listener.place([-3.0, 0.0, 0.0]).azimuth + PI / 2.0).abs() < 1e-4);
        let alone = Listener { unit: None, ..listener };
        assert_eq!(alone.place([0.0, 0.0, -10.0]), Place { distance: 10.0, azimuth: 0.0 });
        assert_eq!(alone.place(camera), Place { distance: 0.0, azimuth: 0.0 });
    }

    #[test]
    fn a_direction_gives_each_side_its_gain() {
        let mono = |azimuth: f32| Panning::From { azimuth: azimuth.to_radians(), spread: 0.0 }.gains(1)[0];
        assert!(near(mono(0.0), (HALF, HALF)), "{:?}", mono(0.0));
        assert!(near(mono(45.0), (0.0, 1.0)) && near(mono(-45.0), (1.0, 0.0)));
        assert!(near(mono(90.0), (0.0, 0.75f32.sqrt())), "{:?}", mono(90.0));
        assert!(near(mono(-135.0), (HALF, 0.0)) && near(mono(135.0), (0.0, HALF)));
        assert!(near(mono(180.0), (0.5, 0.5)), "{:?}", mono(180.0));
    }

    #[test]
    fn a_flat_sound_can_be_put_to_a_side() {
        let gains = |side, front, channels| Panning::Between { side, front }.gains(channels);
        assert!(near(gains(0.5, 1.0, 1)[0], (HALF, HALF)) && near(gains(0.0, 1.0, 1)[0], (1.0, 0.0)));
        assert!(near(gains(1.0, 0.0, 1)[0], (0.0, HALF)));
        let stereo = gains(0.5, 1.0, 2);
        assert!(near(stereo[0], (HALF, 0.0)) && near(stereo[1], (0.0, HALF)));
    }

    #[test]
    fn spread_keeps_the_channels_apart() {
        let stereo = |spread| Panning::From { azimuth: 0.0, spread }.gains(2);
        let together = stereo(0.0);
        assert!(near(together[0], (0.5, 0.5)) && near(together[1], (0.5, 0.5)));
        let apart = stereo(25.0);
        assert!(apart[0].0 > apart[0].1 && apart[1].1 > apart[1].0, "{apart:?}");
        assert!(near(apart[0], (apart[1].1, apart[1].0)));
    }

    #[test]
    fn the_filter_takes_the_high_notes() {
        assert_eq!((cutoff(0.0).round(), cutoff(100.0).round()), (20000.0, 17.0));
        let loudest = |low_pass: f32, hertz: f32| {
            let mut filter = LowPass::default();
            filter.set(low_pass);
            let wave = (0..RATE / 10).map(|i| (i as f32 * hertz * TAU / RATE as f32).sin());
            wave.map(|x| filter.run(x)).skip(2000).fold(0.0f32, |a, b| a.max(b.abs()))
        };
        assert!(loudest(0.0, 10000.0) > 0.98);
        assert!(loudest(50.0, 10000.0) < 0.05 && loudest(50.0, 100.0) > 0.98);
        // Half the power at the cutoff itself.
        assert!((loudest(50.0, cutoff(50.0)) - HALF).abs() < 0.02);
    }
}
