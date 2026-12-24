//! The wind that moves the ground clutter (`spec/rules/clutter.md` §6): the gusts of the skies' files, and what a unit
//! stirs up as it moves. Each is a source of force over a stretch of ground for a time; `scene/clutter_pass.rs` adds
//! them up over the ground around the camera and lets the grass swing.

use std::collections::HashMap;
use std::f32::consts::{PI, TAU};
use std::sync::Arc;

use glam::{Vec2, Vec3};
use openstar_vfs::sky::Sky;
use openstar_vfs::tbl::Tbl;
use openstar_vfs::FileSystem;

const WIND_TABLE: &str = "ClientData://DB/Wind.tbl";
const SPAWN_TABLE: &str = "ClientData://DB/WindSpawn.tbl";

/// What a moving unit stirs up (`FUN_1405b82a0`): the console variables' values at `0x140c4d650` to `0x140c4d830`.
const STIR_MS: f32 = 250.0;
const STIR_SIZE: f32 = 2.4;
const STIR_FORCE: f32 = 50.0;
/// How often it does so, walking and running, ms.
const STIR_EVERY: [f32; 2] = [250.0, 125.0];
/// Faster than this a unit runs, slower than the second it stands, m/s. **PROVISIONAL**: the client goes by the unit's
/// way of moving (`+0x1320`: 2 stands, 4 and up runs), which is not known here for the other units.
const RUNNING: f32 = 4.0;
const STANDING: f32 = 0.3;

/// A `Wind.tbl` row.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
struct Gust {
    /// 0 waves of force over the ground, 1 a push at one spot.
    kind: u32,
    duration: f32,
    radius: f32,
    /// Degrees, the second a change over its time.
    direction: [f32; 2],
    blend: [f32; 2],
    speed: f32,
    /// The least and the most of its waves.
    magnitude: [f32; 2],
    frequency: f32,
    offset_angle: f32,
    radial: bool,
    push: f32,
}

/// A `WindSpawn.tbl` row: ms between gusts, and degrees they blow toward.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
struct Spawn {
    interval: [f32; 2],
    direction: [f32; 2],
}

/// A gust blowing.
#[derive(Debug, Clone, Copy)]
struct Source {
    gust: Gust,
    at: Vec2,
    /// Radians it blows toward, on top of its own.
    angle: f32,
    /// What its force is multiplied by.
    strength: f32,
    age_ms: f32,
    /// Where its waves have moved to (`+0x78`, `+0x88`).
    phase: Vec2,
}

/// A source as `wind.wgsl` takes it.
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct WindSource {
    /// x, z, one over the radius, and 1 for a push.
    pub place: [f32; 4],
    /// The way it blows, then what its waves are multiplied by and what is added to them; for a push its force and how
    /// far it goes outward.
    pub force: [f32; 4],
    /// The waves' phases over the ground: `u = x · x + y · z + z'`, `v = −y · x + x · z + w`.
    pub waves: [f32; 4],
}

/// The wind for one frame.
#[derive(Debug, Clone, Default)]
pub struct WindFrame {
    pub dt: f32,
    pub sources: Vec<WindSource>,
}

impl Source {
    /// How strong it blows for its age (`FUN_140391c30`).
    fn envelope(&self) -> f32 {
        let blend_in = self.gust.blend[0].min(1.0);
        let blend_out = self.gust.blend[1].min(1.0 - blend_in);
        let done = self.age_ms / self.gust.duration;
        if done < blend_in {
            done / blend_in
        } else if 1.0 - done < blend_out {
            (1.0 - done).max(0.0) / blend_out
        } else {
            1.0
        }
    }

    fn toward(&self) -> f32 {
        let [from, change] = self.gust.direction.map(f32::to_radians);
        from + self.angle + change * self.age_ms / self.gust.duration
    }

    /// The waves' phase for each metre, `size` being the wind map's side: the client counts in parts of its map, so they
    /// are longer the further the clutter is drawn.
    fn per_metre(&self, size: f32) -> f32 {
        if self.gust.frequency == 0.0 { 0.0 } else { PI / (self.gust.frequency * size) }
    }

    /// `dt` seconds on. False once it has blown itself out.
    fn advance(&mut self, dt: f32, size: f32) -> bool {
        self.age_ms += dt * 1000.0;
        let toward = self.toward();
        // Its speed too is in parts of the map.
        let step = Vec2::from_angle(toward) * -(dt * self.gust.speed * size * self.per_metre(size));
        let turned = self.turned(step);
        self.phase = Vec2::new((self.phase.x + turned.x) % TAU, (self.phase.y + turned.y) % TAU);
        self.age_ms < self.gust.duration
    }

    fn turned(&self, v: Vec2) -> Vec2 {
        Vec2::from_angle(-(self.toward() + self.gust.offset_angle.to_radians())).rotate(v)
    }

    fn gpu(&self, size: f32) -> WindSource {
        let g = &self.gust;
        let fade = self.envelope() * self.strength;
        let blows = Vec2::from_angle(self.toward());
        if g.kind == 1 {
            let blows = if g.radial { Vec2::ZERO } else { blows };
            return WindSource {
                place: [self.at.x, self.at.y, 1.0 / g.radius, 1.0],
                force: [blows.x, blows.y, g.push * fade, if g.radial { 1.0 } else { 0.0 }],
                waves: [0.0; 4],
            };
        }
        let [least, most] = g.magnitude;
        let turn = Vec2::from_angle(-(self.toward() + g.offset_angle.to_radians())) * self.per_metre(size);
        WindSource {
            place: [self.at.x, self.at.y, 1.0 / g.radius, 0.0],
            force: [blows.x, blows.y, 0.5 * (most - least) * fade, 0.5 * (most + least) * fade],
            waves: [turn.x, -turn.y, self.phase.x, self.phase.y],
        }
    }
}

/// A unit seen last time: where, and how long since it stirred anything.
struct Mover {
    at: Vec3,
    since_ms: f32,
    seen: bool,
}

/// The sources blowing around the camera.
pub struct Winds {
    gusts: HashMap<u32, Gust>,
    spawns: HashMap<u32, Spawn>,
    sources: Vec<Source>,
    /// When each sky's track's gust of each key comes next: (sky, track, key).
    due: HashMap<(u32, usize, usize), f64>,
    movers: HashMap<u32, Mover>,
    clock_ms: f64,
    random: u32,
}

/// A table's rows of `N` columns, by `ID`; empty, with a warning, for a table without them.
fn rows<T, const N: usize>(fs: &FileSystem, path: &str, names: [&str; N], row: impl Fn(&Tbl, usize, [usize; N]) -> T) -> HashMap<u32, T> {
    let read = || -> anyhow::Result<HashMap<u32, T>> {
        let t = Tbl::parse(&fs.read(path)?)?;
        let column = |name: &str| t.field_index(name).ok_or_else(|| anyhow::anyhow!("no column {name}"));
        let id = column("ID")?;
        let mut columns = [0; N];
        for (c, name) in columns.iter_mut().zip(names) {
            *c = column(name)?;
        }
        Ok((0..t.record_count()).map(|r| (t.get_uint(r, id), row(&t, r, columns))).collect())
    };
    read().unwrap_or_else(|e| {
        log::warn!("{path}: {e:#}");
        HashMap::new()
    })
}

impl Winds {
    pub fn new(fs: &FileSystem) -> Winds {
        let gusts = rows(
            fs, WIND_TABLE,
            [
                "type", "duration", "radiusEnd", "direction", "directionDelta", "blendIn", "blendOut", "speed",
                "sine2DMagnitudeMin", "sine2DMagnitudeMax", "sine2DFrequency", "sine2DOffsetAngle", "localRadial",
                "localMagnitude",
            ],
            |t, r, c| {
                let f = |i: usize| t.get_single(r, c[i]);
                Gust {
                    kind: t.get_uint(r, c[0]),
                    duration: (t.get_uint(r, c[1]) as f32).max(1.0),
                    radius: f(2).max(0.01),
                    direction: [f(3), f(4)],
                    blend: [f(5), f(6)],
                    speed: f(7),
                    magnitude: [f(8), f(9)],
                    frequency: f(10),
                    offset_angle: f(11),
                    radial: t.get_uint(r, c[12]) != 0,
                    push: f(13),
                }
            },
        );
        let spawns = rows(
            fs, SPAWN_TABLE, ["intervalMin", "intervalMax", "directionMin", "directionMax"],
            |t, r, c| Spawn {
                interval: [t.get_uint(r, c[0]) as f32, t.get_uint(r, c[1]) as f32],
                direction: [t.get_single(r, c[2]), t.get_single(r, c[3])],
            },
        );
        Winds::with(gusts, spawns)
    }

    fn with(gusts: HashMap<u32, Gust>, spawns: HashMap<u32, Spawn>) -> Winds {
        Winds {
            gusts, spawns, sources: Vec::new(), due: HashMap::new(), movers: HashMap::new(), clock_ms: 0.0, random: 1,
        }
    }

    fn random(&mut self) -> f32 {
        self.random = self.random.wrapping_mul(0x19660D).wrapping_add(0x3C6EF35F);
        (f64::from(self.random) / 4_294_967_296.0) as f32
    }

    /// `dt` seconds on, around `focus`, where the camera looks: `skies` are those in effect and their weights at
    /// `time` of the day, `size` the side of the ground the wind is worked out over, and `units` those there are.
    pub fn tick(
        &mut self,
        dt: f32,
        focus: Vec3,
        size: f32,
        skies: &[(u32, Arc<Sky>, f32)],
        time: u32,
        units: impl Iterator<Item = (u32, Vec3)>,
    ) -> WindFrame {
        self.clock_ms += f64::from(dt) * 1000.0;
        self.sources.retain_mut(|s| s.advance(dt, size));
        for (id, sky, weight) in skies {
            for (track, wind) in sky.winds.iter().enumerate() {
                for (key, share) in wind.at(time) {
                    self.blow((*id, track, key), wind.values[key], weight * share, focus);
                }
            }
        }
        self.due.retain(|(sky, ..), _| skies.iter().any(|s| s.0 == *sky));
        self.stir(dt, focus, size, units);
        WindFrame { dt, sources: self.sources.iter().map(|s| s.gpu(size)).collect() }
    }

    /// Start the gust of a sky's track if its time has come (`FUN_1407d3e5d`, `FUN_1403693b0`).
    fn blow(&mut self, due: (u32, usize, usize), ids: openstar_vfs::sky::wind::WindIds, strength: f32, focus: Vec3) {
        if strength <= 0.0 || self.due.get(&due).is_some_and(|&at| self.clock_ms < at) {
            return;
        }
        let (Some(&gust), Some(&spawn)) = (self.gusts.get(&ids.wind), self.spawns.get(&ids.spawn)) else {
            self.due.insert(due, f64::INFINITY);
            return;
        };
        let [from, to] = spawn.direction;
        let angle = (from + (to - from) * self.random()).to_radians();
        self.sources.push(Source {
            gust, at: Vec2::new(focus.x, focus.z), angle, strength, age_ms: 0.0, phase: Vec2::ZERO,
        });
        // The next no sooner than half its time, `FUN_1403693b0`.
        let (least, most) = (spawn.interval[0].max(gust.duration * 0.5), spawn.interval[1].max(gust.duration));
        let wait = least + (most - least).max(0.0) * self.random();
        self.due.insert(due, self.clock_ms + f64::from(wait));
    }

    /// What the units on the move stir up.
    fn stir(&mut self, dt: f32, focus: Vec3, size: f32, units: impl Iterator<Item = (u32, Vec3)>) {
        for m in self.movers.values_mut() {
            m.seen = false;
        }
        for (unit, at) in units {
            if (at - focus).abs().max_element() > size * 0.5 {
                continue;
            }
            let m = self.movers.entry(unit).or_insert(Mover { at, since_ms: 0.0, seen: true });
            m.seen = true;
            m.since_ms += dt * 1000.0;
            let speed = (at - m.at).length() / dt.max(1e-3);
            m.at = at;
            let every = STIR_EVERY[usize::from(speed > RUNNING)];
            if speed < STANDING || m.since_ms < every {
                continue;
            }
            m.since_ms = 0.0;
            // **PROVISIONAL**: half of 2.4 times the cube root of how wide the unit's stand is, taken as one metre.
            let gust = Gust {
                kind: 1, duration: STIR_MS, radius: 0.5 * STIR_SIZE, radial: true, push: STIR_FORCE, ..Gust::default()
            };
            self.sources.push(Source {
                gust, at: Vec2::new(at.x, at.z), angle: 0.0, strength: 1.0, age_ms: 0.0, phase: Vec2::ZERO,
            });
        }
        self.movers.retain(|_, m| m.seen);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use openstar_vfs::sky::wind::WindIds;

    fn gust() -> Gust {
        Gust {
            duration: 4000.0, radius: 160.0, blend: [0.25, 0.5], speed: 0.2, magnitude: [5.0, 10.0], frequency: 0.0625,
            ..Gust::default()
        }
    }

    fn source(gust: Gust) -> Source {
        Source { gust, at: Vec2::ZERO, angle: 0.0, strength: 1.0, age_ms: 0.0, phase: Vec2::ZERO }
    }

    /// `wind.wgsl`'s force of a source at `d` from it.
    fn force(s: &WindSource, d: Vec2) -> Vec2 {
        let [_, _, reach, push] = s.place;
        let near = 1.0 - (d.length() * reach).clamp(0.0, 1.0);
        let [x, y, a, b] = s.force;
        if push > 0.5 {
            return (Vec2::new(x, y) + d.normalize_or_zero() * b) * a * near;
        }
        let [c, n, u, v] = s.waves;
        let (u, v) = (c * d.x + n * d.y + u, -n * d.x + c * d.y + v);
        Vec2::new(x, y) * (u.sin() * v.sin() * a + b).max(0.0) * near
    }

    #[test]
    fn a_gust_swells_and_dies_down() {
        let mut s = source(gust());
        let at = |s: &mut Source, ms: f32| {
            s.age_ms = ms;
            s.envelope()
        };
        assert_eq!([0.0, 500.0, 1000.0, 2000.0, 3000.0, 4000.0].map(|ms| at(&mut s, ms)), [0.0, 0.5, 1.0, 1.0, 0.5, 0.0]);
        let mut still = source(Gust { blend: [0.0, 0.0], ..gust() });
        assert_eq!([0.0, 3999.0].map(|ms| at(&mut still, ms)), [1.0, 1.0]);
    }

    #[test]
    fn its_waves_travel_the_way_it_blows() {
        let mut s = source(gust());
        (s.angle, s.age_ms) = (0.7, 1500.0);
        let toward = Vec2::from_angle(0.7);
        let before = s.gpu(128.0);
        // The force is a wave between 0 and 2.5 and 7.5 either way, all of it the way it blows.
        for d in [Vec2::ZERO, Vec2::new(3.0, 1.0), Vec2::new(-7.0, 11.0)] {
            let f = force(&before, d);
            assert!(f.perp_dot(toward).abs() < 1e-4 && f.dot(toward) > 0.0, "{f}");
        }
        assert!(s.advance(0.1, 128.0));
        let after = s.gpu(128.0);
        // A fifth of the map a second: 2.56 m in this tenth.
        let moved = toward * 2.56;
        for d in [Vec2::new(2.0, 5.0), Vec2::new(-4.0, 1.0)] {
            let near = |d: Vec2| 1.0 - d.length() / 160.0;
            let (a, b) = (force(&before, d).length() / near(d), force(&after, d + moved).length() / near(d + moved));
            assert!((a - b).abs() < 0.02, "{a} {b}");
        }
        assert!(!s.advance(3.0, 128.0));
    }

    #[test]
    fn the_skys_gusts_come_in_their_time() {
        let ids = WindIds { spawn: 1, wind: 2 };
        let spawn = Spawn { interval: [500.0, 1000.0], direction: [0.0, 360.0] };
        let mut w = Winds::with(HashMap::from([(2, gust())]), HashMap::from([(1, spawn)]));
        w.blow((9, 0, 0), ids, 0.5, Vec3::ONE);
        w.blow((9, 0, 0), ids, 0.5, Vec3::ONE);
        assert_eq!(w.sources.len(), 1);
        let next = w.due[&(9, 0, 0)];
        assert!((2000.0..=4000.0).contains(&next), "{next}");
        // An id the tables lack never blows.
        w.blow((9, 1, 0), WindIds { spawn: 1, wind: 3 }, 1.0, Vec3::ONE);
        assert_eq!((w.sources.len(), w.due[&(9, 1, 0)]), (1, f64::INFINITY));
    }

    #[test]
    fn a_runner_parts_the_grass() {
        let mut w = Winds::with(HashMap::new(), HashMap::new());
        let mut count = 0;
        for i in 0..60 {
            let at = Vec3::X * (i as f32 * 7.0 / 60.0);
            let frame = w.tick(1.0 / 60.0, at, 128.0, &[], 0, [(1, at), (2, Vec3::Z * 3.0)].into_iter());
            count = count.max(frame.sources.len());
        }
        // One every 125 ms, each for 250; the one that stands stirs nothing.
        assert!((2..=3).contains(&count), "{count}");
        let s = w.sources[0].gpu(128.0);
        assert!((force(&s, Vec2::new(0.6, 0.0)) - Vec2::new(25.0, 0.0)).length() < 1e-3);
    }
}
