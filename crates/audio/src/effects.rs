//! The effects of the banks (`spec/rules/audio.md` §6.2): the equaliser and the compressor of the buses, and the radio
//! the communicator's voices come through. Each was read from the client's code and compared with it, run on the same
//! samples.

use crate::engine::RATE;
use crate::filter::{Kind, Filter};
use crate::hirc::{EffectSettings, Reader};

/// Plug-ins, by the ID the banks have: the number in the high half, its maker in bits 4 to 15, and 3 for an effect.
mod plugin {
    pub const EQUALISER: u32 = 0x69_0003;
    pub const COMPRESSOR: u32 = 0x6c_0003;
    pub const RADIO: u32 = 0x6e_1003;
}

/// An effect at work on a voice or a bus.
#[derive(Debug, Clone)]
pub(crate) enum Effect {
    Equaliser { bands: Vec<Vec<Filter>>, level: f32 },
    Compressor(Compressor),
    Radio(Vec<Radio>),
}

impl Effect {
    /// Whether it is one of those we have.
    pub fn is_known(settings: &EffectSettings) -> bool {
        matches!(settings.plugin, plugin::EQUALISER | plugin::COMPRESSOR | plugin::RADIO)
    }

    /// For `channels` channels, `None` for a plug-in that is not built. `across`: how many channels the client's bus has,
    /// silent ones too.
    pub fn new(settings: &EffectSettings, channels: usize, across: usize) -> Option<Effect> {
        let r = &mut Reader::new(&settings.parameters);
        match settings.plugin {
            plugin::EQUALISER => {
                let mut bands = Vec::new();
                for _ in 0..3 {
                    let (kind, decibels, hertz, quality, on) = (r.u32()?, r.f32()?, r.f32()?, r.f32()?, r.flag()?);
                    if on {
                        let filter = Filter::band(Kind::from_id(kind)?, decibels.into(), hertz.into(), quality.into());
                        bands.push(vec![filter; channels]);
                    }
                }
                Some(Effect::Equaliser { bands, level: gain(r.f32()?) })
            }
            plugin::COMPRESSOR => Some(Effect::Compressor(Compressor::new(r, channels, across)?)),
            plugin::RADIO => Some(Effect::Radio(vec![Radio::new(r)?; channels])),
            _ => None,
        }
    }

    /// Change a frame, a sample for each channel.
    pub fn run(&mut self, frame: &mut [f32]) {
        match self {
            Effect::Equaliser { bands, level } => {
                for (channel, v) in frame.iter_mut().enumerate() {
                    *v = bands.iter_mut().fold(*v, |v, band| band[channel].run(v)) * *level;
                }
            }
            Effect::Compressor(compressor) => compressor.run(frame),
            Effect::Radio(channels) => frame.iter_mut().zip(channels).for_each(|(v, radio)| *v = radio.run(*v)),
        }
    }
}

fn gain(decibels: f32) -> f32 {
    10f32.powf(decibels / 20.0)
}

/// Plug-in 0x6c (`FUN_14089f730`, `0x1408a0480`): turns down what is over a threshold, by the power of the last 23 ms.
#[derive(Debug, Clone)]
pub(crate) struct Compressor {
    /// Decibels.
    threshold: f32,
    /// What it changes each decibel over by.
    slope: f32,
    attack: f32,
    release: f32,
    window: f32,
    makeup: f32,
    across: f32,
    /// The mean square, and the decibels over that are being taken for, for all channels or each.
    state: Vec<(f32, f32)>,
}

impl Compressor {
    fn new(r: &mut Reader, channels: usize, across: usize) -> Option<Compressor> {
        let (threshold, ratio, attack, release, makeup) = (r.f32()?, r.f32()?, r.f32()?, r.f32()?, r.f32()?);
        let (_low_frequency, linked) = (r.flag()?, r.flag()?);
        let rate = RATE as f32;
        let time = |seconds: f32| (-2.2 / (rate * seconds)).exp();
        Some(Compressor {
            threshold,
            slope: 1.0 / ratio - 1.0,
            attack: time(attack),
            release: time(release),
            window: (-1.0 / (rate * 0.02322)).exp(),
            makeup: gain(makeup),
            across: if linked { across.max(channels) as f32 } else { 1.0 },
            state: vec![(0.0, 0.0); if linked { 1 } else { channels }],
        })
    }

    fn run(&mut self, frame: &mut [f32]) {
        let each = if self.state.len() == 1 { frame.len().max(1) } else { 1 };
        for (samples, (square, over)) in frame.chunks_mut(each).zip(&mut self.state) {
            let now = samples.iter().map(|v| v * v).sum::<f32>() / self.across + 1e-25;
            *square = now + (*square - now) * self.window;
            let target = (10.0 * square.log10() - self.threshold).max(0.0);
            let speed = if target >= *over { self.attack } else { self.release };
            *over = target + (*over - target) * speed;
            let gain = gain(*over * self.slope) * self.makeup;
            samples.iter_mut().for_each(|v| *v *= gain);
        }
    }
}

/// One channel of plug-in 0x6e of maker 0x100 (`FUN_1408d1e50`), a small speaker overdriven: into the band of a telephone,
/// through a drive that swells what is quiet, a speaker's resonances, and at a third of the rate.
///
/// Its other parts are off in both effects of the banks (an equaliser, noise) or do nothing there (the gravel of 16 bits),
/// and are left out, as are the other kinds of drive and the other 163 speakers. Its gate has a range of 0 dB, and so only
/// opens once, at the start.
#[derive(Debug, Clone)]
pub(crate) struct Radio {
    input: f32,
    /// Twice each way: 24 dB an octave.
    band: [Filter; 4],
    drive: Drive,
    speaker: [Filter; 7],
    /// How far the gate is open, and how much of the rest it opens each frame (`FUN_1408d6d40`).
    gate: f32,
    opening: f32,
    /// The sample held, and for how many more frames.
    held: (f32, u32),
    hold: u32,
    last: [Filter; 2],
    output: f32,
}

/// What the speaker with the number 69 has (`0x1408de7da`): hertz, quality and decibels.
const SPEAKER: u32 = 69;
const RESONANCES: [(f64, f64, f64); 5] =
    [(311.3, 16.0, 15.0), (500.0, 16.0, -9.0), (2700.0, 16.0, 10.5), (4328.96, 8.1, 14.36), (10_000.0, 16.0, 0.0)];
const SPEAKER_BAND: (f64, f64) = (307.56, 3479.29);
/// (`FUN_1408e47b0`)
const SPEAKER_DECIBELS: f32 = -7.0;

impl Radio {
    /// `FUN_1408d2bc0`, with what is said of the parts left out read past. `None` with a part on that is not built.
    fn new(r: &mut Reader) -> Option<Radio> {
        let on = r.flag()?;
        let (low_kind, low, _) = (r.u32()?, r.f32()?, r.f32()?);
        let (high_kind, high, _) = (r.u32()?, r.f32()?, r.f32()?);
        if !on || (low_kind, high_kind) != (1, 1) {
            return None;
        }
        let (drives, kind, amount, tone, uneven) = (r.flag()?, r.u32()?, r.f32()?, r.f32()?, r.f32()?);
        if !drives || kind != 0 || tone != 0.0 || uneven != 0.0 {
            return None;
        }
        let equaliser = r.flag()?;
        r.bytes(16)?;
        let noise = r.flag()?;
        r.bytes(24)?;
        let (speaks, speaker, size) = (r.flag()?, r.u32()?, r.f32()?);
        let (_gate, _threshold, range) = (r.flag()?, r.f32()?, r.f32()?);
        let opens_ms = r.f32()?;
        r.bytes(8)?;
        let (_crushes, _bits, hold, _) = (r.flag()?, r.u32()?, r.u32()?, r.f32()?);
        let (input, output, wet) = (r.f32()?, r.f32()?, r.f32()?);
        if equaliser || noise || !speaks || speaker != SPEAKER || range != 0.0 || wet != 100.0 {
            return None;
        }
        let size = f64::from(size) / 100.0;
        let pass = |band, hertz: f32| Filter::band(band, 0.0, hertz.into(), 1.0);
        let (above, below) = (pass(Kind::HighPass, high), pass(Kind::LowPass, low));
        let [a, b, c, d, e] = RESONANCES.map(|(hertz, quality, db)| Filter::resonance(hertz * size, quality, db));
        Some(Radio {
            input: gain(input),
            band: [above.clone(), above, below.clone(), below],
            drive: Drive::new(amount.into()),
            speaker: [Filter::first_high_pass(SPEAKER_BAND.0), a, b, c, d, e, Filter::first_low_pass(SPEAKER_BAND.1)],
            gate: 0.0,
            opening: 1.0 / (opens_ms * RATE as f32 / 1000.0).max(1.0),
            held: (0.0, 0),
            hold: hold.max(1),
            last: [Filter::first_high_pass(20.0), Filter::first_low_pass(20_000.0)],
            output: gain(output),
        })
    }

    fn run(&mut self, x: f32) -> f32 {
        let through = |filters: &mut [Filter], x| filters.iter_mut().fold(x, |x, filter| filter.run(x));
        let x = through(&mut self.band, x * self.input);
        let x = through(&mut self.speaker, self.drive.run(x)) * gain(SPEAKER_DECIBELS);
        self.gate += (1.0 - self.gate) * self.opening;
        let x = x * self.gate;
        self.held = match self.held {
            (held, left) if left > 1 => (held, left - 1),
            _ => (x, self.hold),
        };
        through(&mut self.last, self.held.0) * self.output
    }
}

/// The drive's first kind (`FUN_1408d4db0`, `FUN_1408d4fb0`): what is quiet is brought up, by a table of its level.
#[derive(Debug, Clone)]
struct Drive {
    table: Vec<f32>,
    level: Filter,
    attack: f32,
    release: f32,
    gain: f32,
    makeup: f32,
    steady: Filter,
}

/// 48 dB down, from where the table falls.
const DRIVE_FLOOR: f64 = -2.4;
/// (`0x140c132a0`, `0x140c13250`) The gain the drive is given back at each 5 %, and what its kind takes at the most, in dB.
const DRIVE_MAKEUP: [f64; 21] = [
    1.0, 2.2387, 2.0893, 1.4791, 1.0233, 0.7674, 0.5957, 0.4732, 0.3936, 0.335, 0.2884, 0.2512, 0.2239, 0.1995, 0.1841,
    0.1679, 0.1585, 0.1496, 0.1334, 0.1259, 0.1259,
];
const DRIVE_KIND_DECIBELS: f64 = -8.0;

impl Drive {
    /// `amount` in percent.
    fn new(amount: f64) -> Drive {
        let share = (amount / 100.0).clamp(0.0, 1.0);
        let floor = 10f64.powf(DRIVE_FLOOR);
        let power = 1.0 / (1.0 + 9.0 * share) - 1.0;
        let bend = |x: f64| (1.0 + x / floor).powf(power);
        // The most it takes away, given back in part (`FUN_1408d4250`).
        let step = share * 20.0;
        let at = (step as usize).min(DRIVE_MAKEUP.len() - 2);
        let back = DRIVE_MAKEUP[at] + (DRIVE_MAKEUP[at + 1] - DRIVE_MAKEUP[at]) * (step - at as f64);
        let most = (1.0 / floor).powf(power);
        let makeup = ((1.0 / most - 1.0) * share + 1.0) * back * 10f64.powf(share * DRIVE_KIND_DECIBELS / 20.0);
        let each = |ms: f64| (1.0 / (ms * f64::from(RATE) / 1000.0).max(1.0)) as f32;
        let root = share.sqrt();
        Drive {
            table: (0..257).map(|i| bend(f64::from(i.min(255)) / 256.0) as f32).collect(),
            level: Filter::first_low_pass(100.0 + 50.0 * share),
            attack: each(4.35 + 7.8 * root),
            release: each(0.85 - 0.5 * root),
            gain: 0.0,
            makeup: makeup as f32,
            steady: Filter::first_high_pass(20.0),
        }
    }

    fn run(&mut self, x: f32) -> f32 {
        let over = (x.abs().min(1.0) - 10f32.powf(DRIVE_FLOOR as f32)).max(0.0);
        let level = self.level.run(over * 0.5);
        let at = (level * 255.0).clamp(0.0, 255.0);
        let (i, t) = (at as usize, at.fract());
        let wanted = self.table[i] + (self.table[i + 1] - self.table[i]) * t;
        let off = wanted - self.gain;
        let speed = if off >= 0.0 { self.attack } else { self.release };
        // The louder it is, the faster.
        self.gain += (level * (1.0 - self.release) + speed) * off;
        self.steady.run((self.gain * x * self.makeup).clamp(-1.0, 1.0))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn effect(plugin: u32, parameters: &str, channels: usize, across: usize) -> Option<Effect> {
        let byte = |i| u8::from_str_radix(&parameters[i..i + 2], 16).unwrap();
        let parameters = (0..parameters.len()).step_by(2).map(byte).collect();
        Effect::new(&EffectSettings { plugin, parameters }, channels, across)
    }

    /// Two tones, a tenth as loud from the 4096th frame on.
    fn tones(n: usize) -> f32 {
        let tone = |hertz: f64| (std::f64::consts::TAU * hertz * n as f64 / f64::from(RATE)).sin();
        ((0.3 * tone(700.0) + 0.2 * tone(3100.0)) * if n < 4096 { 1.0 } else { 0.1 }) as f32
    }

    /// Run the tones through, the second channel half as loud, and compare with what the client's own code made of them.
    fn compare(mut effect: Effect, channels: usize, theirs: &[(usize, [f32; 2])]) {
        let mut theirs = theirs.iter().peekable();
        for n in 0..8192 {
            let mut frame = [tones(n), tones(n) * 0.5];
            effect.run(&mut frame[..channels]);
            if let Some((_, theirs)) = theirs.next_if(|(at, _)| *at == n) {
                let off = frame[..channels].iter().zip(theirs).map(|(a, b)| (a - b).abs()).fold(0.0, f32::max);
                assert!(off < 0.002, "{n}: {frame:?} is not {theirs:?}");
            }
        }
        assert!(theirs.next().is_none());
    }

    /// Structure_Voice.bnk, 77912639: the communicator's.
    const RADIO: &str = concat!(
        "010100000000a07f45000000000100000000000c440000000001000000000000c040000000000000000000010000000000",
        "7a440000000000000000000000e0c10020a8450040ce44000000000000a0c10000a04101450000000000be4201000020c2",
        "000000000000803f000020410000c8420101000000030000000000000000004041000040400000c842",
    );

    #[test]
    fn the_radio_sounds_as_the_clients() {
        let theirs = [
            (40, 0.27402), (500, -0.55912), (1500, 0.31617), (3000, 0.46164), (4095, 0.35922), (4200, -0.0714),
            (6000, 0.00445), (8000, 0.07704),
        ];
        compare(effect(plugin::RADIO, RADIO, 1, 1).unwrap(), 1, &theirs.map(|(n, v)| (n, [v, 0.0])));
        // One set otherwise is not played as something it is not.
        assert!(effect(plugin::RADIO, &RADIO.replacen("0145000000", "0146000000", 1), 1, 1).is_none());
    }

    #[test]
    fn the_compressor_goes_by_all_the_devices_channels() {
        // Init.bnk, 1978645540: the voices'.
        let settings = "000020c2666646406f12833acdcccc3d0000e0400101";
        let stereo = [
            (40, [-0.30795, -0.15397]), (500, [0.20251, 0.10126]), (1500, [-0.11468, -0.05734]), (3000, [-0.14957, -0.07479]),
            (4200, [0.01474, 0.00737]), (8000, [-0.02335, -0.01167]),
        ];
        compare(effect(plugin::COMPRESSOR, settings, 2, 2).unwrap(), 2, &stereo);
        let surround = [
            (40, [-0.41612, -0.20806]), (500, [0.29249, 0.14624]), (1500, [-0.16699, -0.08349]), (3000, [-0.21798, -0.10899]),
            (4200, [0.02147, 0.01074]), (8000, [-0.03393, -0.01697]),
        ];
        compare(effect(plugin::COMPRESSOR, settings, 2, 6).unwrap(), 2, &surround);
    }

    #[test]
    fn the_equaliser_has_its_three_bands() {
        // Structure_SFX.bnk, 662871910: a high-pass, a peak and a high shelf.
        let settings = concat!(
            "0100000000000000000034420000803f01060000000000a0400000a6420000803f01050000000000c0c1006005460000803f01",
            "0000000001",
        );
        let theirs = [
            (40, -0.08459), (500, 0.46684), (1500, -0.42462), (3000, -0.43035), (4095, -0.1337), (4200, 0.03698),
            (6000, 0.01699), (8000, -0.02877),
        ];
        compare(effect(plugin::EQUALISER, settings, 1, 1).unwrap(), 1, &theirs.map(|(n, v)| (n, [v, 0.0])));
        assert!(effect(0x73_0003, settings, 1, 1).is_none());
    }
}
