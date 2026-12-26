//! Second order filters: the low-pass a voice's distance gives it, and what the effects are made of.

use std::f64::consts::{PI, SQRT_2, TAU};

use crate::engine::RATE;

/// The kinds of band an equaliser has (plug-in 0x69), by their number.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) enum Kind {
    LowPass,
    HighPass,
    BandPass,
    Notch,
    LowShelf,
    HighShelf,
    Peak,
}

impl Kind {
    pub fn from_id(id: u32) -> Option<Kind> {
        use Kind::*;
        [LowPass, HighPass, BandPass, Notch, LowShelf, HighShelf, Peak].get(id as usize).copied()
    }
}

/// `y = b0 x + b1 x1 + b2 x2 - a1 y1 - a2 y2`, for one channel.
#[derive(Debug, Default, Clone, PartialEq)]
pub(crate) struct Filter {
    b: [f32; 3],
    a: [f32; 2],
    x: [f32; 2],
    y: [f32; 2],
}

impl Filter {
    pub fn new(b: [f64; 3], a: [f64; 2]) -> Filter {
        Filter { b: b.map(|v| v as f32), a: a.map(|v| v as f32), ..Filter::default() }
    }

    /// Take another's coefficients and keep what went through this one.
    pub fn retune(&mut self, to: &Filter) {
        (self.a, self.b) = (to.a, to.b);
    }

    pub fn run(&mut self, x: f32) -> f32 {
        let y = self.b[0] * x + self.b[1] * self.x[0] + self.b[2] * self.x[1]
            - self.a[0] * self.y[0]
            - self.a[1] * self.y[1];
        self.x = [x, self.x[0]];
        self.y = [y, self.y[0]];
        y
    }

    /// An equaliser's band. The passes are Butterworth whatever the quality, and the shelves have a slope of 1. Every
    /// equaliser of the banks was compared with the client's own code (`FUN_1408bf110`) run on the same noise.
    pub fn band(kind: Kind, decibels: f64, hertz: f64, quality: f64) -> Filter {
        let (s, c) = (TAU * hertz / f64::from(RATE)).sin_cos();
        let gain = 10f64.powf(decibels / 40.0);
        let width = s / (2.0 * quality);
        let (b, a) = match kind {
            Kind::LowPass => ([(1.0 - c) / 2.0, 1.0 - c, (1.0 - c) / 2.0], [1.0 + s / SQRT_2, -2.0 * c, 1.0 - s / SQRT_2]),
            Kind::HighPass => {
                ([(1.0 + c) / 2.0, -1.0 - c, (1.0 + c) / 2.0], [1.0 + s / SQRT_2, -2.0 * c, 1.0 - s / SQRT_2])
            }
            Kind::BandPass => ([width, 0.0, -width], [1.0 + width, -2.0 * c, 1.0 - width]),
            Kind::Notch => ([1.0, -2.0 * c, 1.0], [1.0 + width, -2.0 * c, 1.0 - width]),
            Kind::Peak => (
                [1.0 + width * gain, -2.0 * c, 1.0 - width * gain],
                [1.0 + width / gain, -2.0 * c, 1.0 - width / gain],
            ),
            Kind::LowShelf | Kind::HighShelf => {
                // A high shelf is a low one with the cosine the other way.
                let c = if kind == Kind::LowShelf { c } else { -c };
                let (up, down, slope) = (gain + 1.0, gain - 1.0, (2.0 * gain).sqrt() * s);
                let b1 = 2.0 * gain * (down - up * c);
                let a1 = -2.0 * (down + up * c);
                let turn = if kind == Kind::LowShelf { 1.0 } else { -1.0 };
                (
                    [gain * (up - down * c + slope), turn * b1, gain * (up - down * c - slope)],
                    [up + down * c + slope, turn * a1, up + down * c - slope],
                )
            }
        };
        Filter::new(b.map(|v| v / a[0]), [a[1] / a[0], a[2] / a[0]])
    }

    /// `tan(pi f / rate)`, as `FUN_1408d93b0` holds the frequency between 10 Hz and 22 kHz.
    fn warp(hertz: f64) -> f64 {
        (PI * (hertz / f64::from(RATE)).clamp(1.0 / 4800.0, 11.0 / 24.0)).tan()
    }

    /// A first order low-pass (`FUN_1408d93b0`).
    pub fn first_low_pass(hertz: f64) -> Filter {
        let k = Filter::warp(hertz);
        Filter::new([k / (1.0 + k), k / (1.0 + k), 0.0], [(k - 1.0) / (1.0 + k), 0.0])
    }

    /// A first order high-pass (`FUN_1408d91c0`).
    pub fn first_high_pass(hertz: f64) -> Filter {
        let k = Filter::warp(hertz);
        Filter::new([1.0 / (1.0 + k), -1.0 / (1.0 + k), 0.0], [(k - 1.0) / (1.0 + k), 0.0])
    }

    /// The speaker's resonances (`FUN_1408d9680`): a peak whose sides are pulled up with its frequency.
    pub fn resonance(hertz: f64, quality: f64, decibels: f64) -> Filter {
        let (k, at) = (Filter::warp(hertz), hertz / f64::from(RATE));
        let gain = 10f64.powf(decibels.abs() / 20.0);
        let width = (1.0 + k) / quality;
        let share = decibels.abs() / 18.0;
        let level = ((at * gain * width + 1.0 - at) * share + 1.0 - share).clamp(1.0, gain);
        let side = |level: f64, width: f64| [level + width * k + k * k, 2.0 * k * k - 2.0 * level, level - width * k + k * k];
        // A dip is the peak the other way up.
        let (raised, flat) = (side(level, gain * width), side(1.0, width));
        let (b, a) = if decibels >= 0.0 { (raised, flat) } else { (flat, raised) };
        Filter::new(b.map(|v| v / a[0]), [a[1] / a[0], a[2] / a[0]])
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn near(filter: &Filter, b: [f32; 3], a: [f32; 2]) {
        let off = filter.b.iter().zip(b).chain(filter.a.iter().zip(a)).map(|(x, y)| (x - y).abs()).fold(0.0, f32::max);
        assert!(off < 1e-4, "{filter:?} is not {b:?} {a:?}");
    }

    /// What the client's own code sets for the communicator's effect (`FUN_1408d2380`), at 48 kHz.
    #[test]
    fn the_radios_filters_are_the_clients() {
        near(&Filter::band(Kind::HighPass, 0.0, 560.0, 1.0), [0.949_493, -1.898_986_1, 0.949_493], [-1.896_432_8, 0.901_539_4]);
        near(&Filter::band(Kind::LowPass, 0.0, 4090.0, 1.0), [0.051_417, 0.102_834, 0.051_417], [-1.264_176_1, 0.469_844_1]);
        near(&Filter::first_high_pass(307.56), [0.980_264_84, -0.980_264_84, 0.0], [-0.960_529_7, 0.0]);
        near(&Filter::first_low_pass(3479.29), [0.188_139_42, 0.188_139_42, 0.0], [-0.623_721_1, 0.0]);
        near(&Filter::resonance(311.3 * 0.95, 16.0, 15.0), [1.005_693, -1.996_040_8, 0.991_844_4], [-1.996_040_8, 0.997_537_3]);
        near(&Filter::resonance(500.0 * 0.95, 16.0, -9.0), [0.996_379_7, -1.984_934_4, 0.992_397_8], [-1.984_934_4, 0.988_777_5]);
    }

    #[test]
    fn bands_do_what_their_names_say() {
        let level = |band, decibels, at: f64| {
            let mut filter = Filter::band(band, decibels, 1000.0, 1.0);
            let wave = (0..RATE / 4).map(|i| (TAU * at * f64::from(i) / f64::from(RATE)).sin() as f32);
            20.0 * wave.map(|x| filter.run(x)).skip(6000).fold(0.0f32, |a, b| a.max(b.abs())).log10()
        };
        assert!((level(Kind::HighPass, 0.0, 1000.0) + 3.01).abs() < 0.05 && level(Kind::HighPass, 0.0, 100.0) < -39.0);
        assert!((level(Kind::LowPass, 0.0, 1000.0) + 3.01).abs() < 0.05 && level(Kind::LowPass, 0.0, 100.0).abs() < 0.05);
        assert!((level(Kind::LowShelf, -10.0, 50.0) + 10.0).abs() < 0.1 && level(Kind::LowShelf, -10.0, 15_000.0).abs() < 0.1);
        assert!((level(Kind::HighShelf, 6.0, 15_000.0) - 6.0).abs() < 0.1 && level(Kind::HighShelf, 6.0, 50.0).abs() < 0.1);
        assert!((level(Kind::Peak, 6.0, 1000.0) - 6.0).abs() < 0.05 && level(Kind::Peak, 6.0, 50.0).abs() < 0.1);
        assert!(level(Kind::BandPass, 0.0, 1000.0).abs() < 0.05 && level(Kind::Notch, 0.0, 1000.0) < -40.0);
    }
}
