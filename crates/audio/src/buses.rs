//! The buses that do more than pass on what plays through them: those with effects, which are mixed apart, and those that
//! turn others down meanwhile (`spec/rules/audio.md` §6.2, §6.3).

use std::collections::{HashMap, HashSet};

use crate::effects::Effect;
use crate::engine::{frames, World};
use crate::hirc::{shape, Duck, Object};

/// A bus with effects: what plays into it is added up, goes through them, and on to the next one or out.
struct Mixed {
    bus: u32,
    effects: Vec<Effect>,
    sum: Vec<f32>,
    /// The gain of the last block, to slide from.
    gain: Option<f32>,
}

/// The mix of a block: what goes straight out, and what goes through buses with effects.
#[derive(Default)]
pub(crate) struct Buses {
    out: Vec<f32>,
    /// The deepest first, so that each is done before the one it plays into.
    mixed: Vec<Mixed>,
}

impl Buses {
    /// Those of the banks. `across`: how many channels the device has, by what the client's compressor is told of.
    pub fn new(world: &World, across: usize) -> Buses {
        let mut mixed: Vec<(usize, Mixed)> = Vec::new();
        for &bus in world.effect_buses() {
            let effects = world.effects_of_bus(bus).filter_map(|e| Effect::new(e, 2, across)).collect();
            mixed.push((world.buses_from(bus).count(), Mixed { bus, effects, sum: Vec::new(), gain: None }));
        }
        mixed.sort_by_key(|(depth, m)| (std::cmp::Reverse(*depth), m.bus));
        Buses { out: Vec::new(), mixed: mixed.into_iter().map(|(_, m)| m).collect() }
    }

    /// Begin a block of some frames.
    pub fn clear(&mut self, frames: usize) {
        for sum in std::iter::once(&mut self.out).chain(self.mixed.iter_mut().map(|m| &mut m.sum)) {
            sum.clear();
            sum.resize(frames * 2, 0.0);
        }
    }

    pub fn frames(&self) -> usize {
        self.out.len() / 2
    }

    /// Where what plays into a bus is added, interleaved stereo; `None` is straight out.
    pub fn into(&mut self, bus: Option<u32>) -> &mut [f32] {
        let Buses { out, mixed } = self;
        match bus.and_then(|bus| mixed.iter_mut().find(|m| m.bus == bus)) {
            Some(mixed) => &mut mixed.sum,
            None => out,
        }
    }

    /// Put each through its effects and into the next, and the whole into `out`.
    pub fn finish(&mut self, world: &World, out: &mut [f32]) {
        for i in 0..self.mixed.len() {
            let (gain, next) = world.mix_bus(self.mixed[i].bus);
            let this = &mut self.mixed[i];
            for frame in this.sum.as_chunks_mut::<2>().0 {
                this.effects.iter_mut().for_each(|effect| effect.run(frame));
            }
            let before = this.gain.replace(gain).unwrap_or(gain);
            let sum = std::mem::take(&mut this.sum);
            let count = (sum.len() / 2).max(1) as f32;
            for (n, (to, from)) in self.into(next).iter_mut().zip(&sum).enumerate() {
                *to += from * (before + (gain - before) * (n / 2) as f32 / count);
            }
            self.mixed[i].sum = sum;
        }
        out.copy_from_slice(&self.out);
    }
}

/// One bus turning another down (`FUN_14085c7e0`), and what gain it leaves it.
struct Ducked {
    by: u32,
    duck: Duck,
    recovery: u64,
    /// Whether something plays through it, or did until [`Ducked::recovery`] ago.
    on: bool,
    last_on: u64,
    from: f32,
    since: u64,
}

impl Ducked {
    /// The gain slides evenly but for its curve, not in decibels, and a falling one takes the curve mirrored
    /// (`FUN_140867fd0`, `0x1408682ae`).
    fn gain(&self, now: u64) -> f32 {
        let (to, ms, curve) = if self.on {
            let curve = if matches!(self.duck.curve, 0..=2 | 4 | 6..=8) { 8 - self.duck.curve } else { self.duck.curve };
            (10f32.powf(self.duck.decibels / 20.0), self.duck.fade_out, curve)
        } else {
            (1.0, self.duck.fade_in, self.duck.curve)
        };
        let time = frames(ms.into()) as f32;
        let gone = (now - self.since) as f32;
        if gone >= time { to } else { self.from + (to - self.from) * shape(curve, gone / time) }
    }

    fn turn(&mut self, on: bool, now: u64) {
        (self.from, self.since, self.on) = (self.gain(now), now, on);
    }
}

/// All of them.
#[derive(Default)]
pub(crate) struct Ducks {
    all: Vec<Ducked>,
    /// The buses something played through in this block.
    pub playing: HashSet<u32>,
    gains: HashMap<u32, f32>,
}

impl Ducks {
    pub fn load(&mut self, bus: u32, object: &Object) {
        let Object::Bus(_, ducking) = object else { return };
        self.all.retain(|d| d.by != bus);
        let recovery = frames(ducking.recovery.into()) as u64;
        self.all.extend(ducking.ducks.iter().map(|&duck| {
            Ducked { by: bus, duck, recovery, on: false, last_on: 0, from: 1.0, since: 0 }
        }));
    }

    /// Go on to the block that starts now, by what played in the last.
    pub fn next(&mut self, now: u64) {
        self.gains.clear();
        for ducked in &mut self.all {
            if self.playing.contains(&ducked.by) {
                ducked.last_on = now;
                if !ducked.on {
                    ducked.turn(true, now);
                }
            } else if ducked.on && now - ducked.last_on >= ducked.recovery {
                ducked.turn(false, now);
            }
            let gain = ducked.gain(now);
            if gain != 1.0 {
                *self.gains.entry(ducked.duck.bus).or_insert(1.0) *= gain;
            }
        }
        self.playing.clear();
    }

    /// What the others leave of a bus.
    pub fn gain(&self, bus: u32) -> f32 {
        self.gains.get(&bus).copied().unwrap_or(1.0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::engine::RATE;
    use crate::hirc::{Ducking, Node};

    #[test]
    fn a_ducked_bus_goes_down_and_comes_back_after_a_while() {
        let duck = Duck { bus: 2, decibels: -6.0206, fade_out: 100, fade_in: 200, curve: 4 };
        let mut ducks = Ducks::default();
        ducks.load(1, &Object::Bus(Node::default(), Ducking { recovery: 1000, ducks: vec![duck] }));
        let mut at = |ms: u64, plays: bool| {
            if plays {
                ducks.playing.insert(1);
            }
            ducks.next(ms * u64::from(RATE) / 1000);
            assert_eq!(ducks.gain(3), 1.0);
            ducks.gain(2)
        };
        let near = |a: f32, b: f32| assert!((a - b).abs() < 1e-3, "{a} is not {b}");
        near(at(0, false), 1.0);
        near(at(10, true), 1.0);
        near(at(60, true), 0.75);
        near(at(200, true), 0.5);
        // What played ended at 200: it comes back from 1200 on.
        near(at(1190, false), 0.5);
        near(at(1200, false), 0.5);
        near(at(1300, false), 0.75);
        near(at(1400, false), 1.0);
    }
}
