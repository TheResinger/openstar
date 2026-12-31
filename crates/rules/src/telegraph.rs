//! The telegraphs a spell draws on the ground (`spec/rules/telegraphs.md`): which `TelegraphDamage` rows the client
//! shows and when, their shape and size, how strongly they are drawn over their life, and the colour each gets.
//!
//! - [`Telegraphs`]: the rows of each spell (`Spell4Telegraph.tbl`, `TelegraphDamage.tbl`).
//! - [`TelegraphRow::volumes`]: the shape (`FUN_14054d170`), growing in over the row's ramp (`FUN_14054da10`).
//! - [`Life`]: the fades, the wave and the flash at the end (`FUN_14054b1b0`).
//! - [`Class`] and [`COLOUR_SETS`]: whose telegraph it is and its colour (`FUN_14054cf70`, `FUN_140548db0`).
//!
//! **PROVISIONAL**: a charged spell's wave (method 7, one ramp per tier), the progress of method 2, and the
//! highlight of an interruptible multiphase cast (`FUN_14054ae10`) are not followed; those telegraphs use the plain
//! wave over their duration. A row's `prerequisiteIdCaster` is not checked.

use std::collections::HashMap;
use std::f32::consts::PI;

use openstar_tables::format::Tbl;

use crate::{cast::method, column, Error, Formulas};

/// `TelegraphDamage.telegraphDamageFlags`.
pub mod flags {
    /// Hit volumes the client never draws (`FUN_140542d90`).
    pub const HIDDEN: u32 = 0x140;
    /// Of those, the shapes of the ground reticle ([`super::Telegraphs::reticle_of`]), and the ones not even it shows.
    pub const RETICLE: u32 = 0x100;
    pub const NEVER: u32 = 0x40;
    /// The player's hit radius is not added to the size.
    pub const EXACT_SIZE: u32 = 0x200;
    /// Anchored at 0x07FF / 0x07F4 `positions_a`.
    pub const AT_POSITION_A: u32 = 0x1000;
    /// Timed from the last SpellGo, in the phases of `phaseFlags`.
    pub const PHASE_RELATIVE: u32 = 0x2000;
    /// Anchored at `positions_b`, which include the row's own offset and rotation.
    pub const AT_POSITION_B: u32 = 0x4000;
    /// Follows its unit's position but keeps the yaw it spawned with.
    pub const KEEP_YAW: u32 = 0x20000;
    pub const HIGHLIGHT: u32 = 0x80000;
    pub const NO_HIGHLIGHT: u32 = 0x100000;
    pub const NOT_REVERSED: u32 = 0x200000;
    pub const REVERSED: u32 = 0x400000;
    /// No wave and no flash.
    pub const STATIC: u32 = 0x1000000;
    pub const NO_FLASH: u32 = 0x2000000;
}

/// `TelegraphDamage.targetTypeFlags`.
pub mod target {
    pub const CASTER: u32 = 1;
    pub const PRIMARY: u32 = 2;
    pub const SECONDARY: u32 = 4;
    pub const CAST_POSITION: u32 = 8;
}

/// `TelegraphDamage.displayFlags`.
const SHOW_OWN: u32 = 1;
const SHOW_OTHERS: u32 = 2;
const SHOW_CASTING: u32 = 4;
pub const SHOW_EXECUTING: u32 = 8;
/// It ends with its cast, even when it has an end of its own (`FUN_1405465f0`).
pub const HELD_BY_CAST: u32 = 0x10;

/// `Spell4Base.telegraphFlagsEnum` (`tel + 0x8c`): the telegraph is an ally's when its row is beneficial and an enemy
/// creature's when not, whoever casts it (`FUN_14054cf70`), as a mine's is.
pub const BY_ROW: u32 = 1;
/// It shows for any caster but an ally as soon as the class's own setting is on (`FUN_14054abc0`).
pub const SHOWN_BY_CLASS: u32 = 2;

/// The client's `DAT_140c46468`: sizes at or below it count as none.
const EPSILON: f32 = 1e-5;
/// The shortest time the opacity takes to ramp (`FUN_14054dbc0`).
const MIN_FADE_MS: u32 = 100;
/// The flash when a telegraph runs out: its rise, then its fall for a player's and for anything else's.
const FLASH_RISE_MS: u32 = 100;
const FLASH_FALL_PLAYER_MS: u32 = 10;
const FLASH_FALL_MS: u32 = 300;
/// The mask's smallest value and half its range, less that (`DAT_140dc3354`, `DAT_140dc3358`).
const LEVEL_LOW: f32 = 0.5 / 64.0;
const LEVEL_HIGH: f32 = 0.5 - LEVEL_LOW;

/// The stage of a cast (`cast + 0x150`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Stage {
    /// 2: after SpellStart.
    Casting,
    /// 3: after a SpellGo.
    Executing,
}

/// A `TelegraphDamage.tbl` row.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct TelegraphRow {
    pub id: u32,
    /// 1 and 3 help, 0 and 2 harm (`telegraphSubtypeEnum`).
    pub subtype: u32,
    pub shape: u32,
    pub params: [f32; 6],
    pub start_ms: u32,
    /// 0 for one that lasts as long as its cast.
    pub end_ms: u32,
    pub ramp_in_ms: u32,
    pub ramp_out_ms: u32,
    pub offset: [f32; 3],
    pub rotation_degrees: f32,
    pub flags: u32,
    pub target_type: u32,
    pub phases: u32,
    pub display: u32,
    pub opacity_modifier: u32,
}

/// One volume of a telegraph, in the frame of its anchor: yaw 0 faces -z.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Volume {
    /// Ellipsoid radii; all 0 for no hole. An infinite y makes the hole a cylinder.
    pub inner: [f32; 3],
    pub outer: [f32; 3],
    /// The box the volume is clipped to.
    pub half: [f32; 3],
    /// The sector around -z, in radians.
    pub angle: f32,
    /// The turn about the shape's own origin, and the shape's centre before it.
    pub yaw: f32,
    pub centre: [f32; 3],
}

impl TelegraphRow {
    pub fn has(&self, flag: u32) -> bool {
        self.flags & flag != 0
    }

    /// Whether the telegraph helps those in it (`telegraphSubtypeEnum` 1 or 3).
    pub fn beneficial(&self) -> bool {
        matches!(self.subtype, 1 | 3)
    }

    /// `FUN_140542d90` and the viewer filter of `FUN_140546e60`: whether a cast in `stage` shows the row.
    pub fn shown(&self, stage: Stage, own_cast: bool) -> bool {
        let by_stage = match stage {
            Stage::Casting => SHOW_CASTING,
            Stage::Executing => SHOW_EXECUTING,
        };
        let viewer = match self.display & (SHOW_OWN | SHOW_OTHERS) {
            SHOW_OWN => own_cast,
            SHOW_OTHERS => !own_cast,
            _ => true,
        };
        !self.has(flags::HIDDEN) && self.display & by_stage != 0 && viewer && self.drawable()
    }

    /// Whether the row is a shape of the ground reticle and not of the cast (`FUN_14053a210`).
    pub fn of_reticle(&self) -> bool {
        self.has(flags::RETICLE) && !self.has(flags::NEVER)
    }

    /// How a row of the ground reticle is drawn: in full, with no wave, flash or pulse, as no cast is behind it
    /// (`FUN_14054b1b0`, tel `+0x128`).
    pub fn reticle_look(&self, looks: &Looks) -> Look {
        let peak = self.opacity(looks) * (LEVEL_HIGH - LEVEL_LOW) + LEVEL_LOW;
        Look { base: LEVEL_LOW, peak: peak.clamp(LEVEL_LOW, LEVEL_HIGH), wave: 1.0, wave_strength: 0.0 }
    }

    /// The rows `FUN_14054b1b0` accepts.
    fn drawable(&self) -> bool {
        self.shape <= 8 && self.subtype <= 3 && (self.end_ms == 0 || self.end_ms >= self.start_ms)
    }

    /// Whether the row spawns now (`FUN_140546e60`), `since_start` and `since_go` ms into its cast.
    pub fn due(&self, stage: Stage, phase: u8, since_start: u32, since_go: u32) -> bool {
        let elapsed = if self.has(flags::PHASE_RELATIVE) {
            let in_phase =
                self.phases == u32::MAX || 1u32.checked_shl(phase.into()).is_some_and(|b| self.phases & b != 0);
            if stage != Stage::Executing || !in_phase {
                return false;
            }
            since_go
        } else {
            since_start
        };
        elapsed >= self.start_ms && (self.end_ms == 0 || elapsed < self.end_ms)
    }

    /// `FUN_14054a430`: the wave runs inward, as it does for `cast_method` 1, 2, 3 and 10.
    pub fn reversed(&self, cast_method: u32) -> bool {
        !self.has(flags::STATIC | flags::NOT_REVERSED)
            && (self.has(flags::REVERSED) || matches!(cast_method, method::CHANNELED | method::PRESS_HOLD | 3 | 10))
    }

    /// tel `+0x130`: the pulsing look with the `Active` tiles.
    pub fn highlighted(&self, cast_method: u32) -> bool {
        !self.has(flags::NO_HIGHLIGHT) && (self.has(flags::HIGHLIGHT) || self.reversed(cast_method))
    }

    /// `FUN_14054da10`: parameter `i`, `age_ms` after the telegraph appeared. It grows from 0 over the ramp,
    /// overshoots by 7%, falls back 2% short and settles. `hit_radius`, the local player's, is added `times` over.
    fn size(&self, i: usize, times: f32, hit_radius: f32, age_ms: u32) -> f32 {
        let p = self.params[i];
        let r = if self.has(flags::EXACT_SIZE) { 0.0 } else { hit_radius * times };
        let step = (self.ramp_in_ms / 20).clamp(33, 200);
        let at = [0, self.ramp_in_ms, self.ramp_in_ms + step, self.ramp_in_ms + 2 * step];
        let to = [0.0, p * 1.07 + r, p * 0.98 + r, p + r];
        match (1..4).find(|&k| age_ms < at[k]) {
            Some(k) => {
                let f = (age_ms - at[k - 1]) as f32 / (at[k] - at[k - 1]) as f32;
                to[k - 1] + (to[k] - to[k - 1]) * f
            }
            None => p + r,
        }
    }

    /// `FUN_14054d170`: the telegraph's volumes, one, or two for a cross.
    pub fn volumes(&self, hit_radius: f32, age_ms: u32) -> Vec<Volume> {
        let size = |i, times| self.size(i, times, hit_radius, age_ms);
        let r = if self.has(flags::EXACT_SIZE) { 0.0 } else { hit_radius };
        let full = Volume {
            inner: [0.0; 3],
            outer: [0.0; 3],
            half: [0.0; 3],
            angle: 2.0 * PI,
            yaw: self.rotation_degrees.to_radians(),
            centre: [0.0; 3],
        };
        let round = |inner: f32, outer: f32| Volume { inner: hole(inner), outer: [outer; 3], half: [outer; 3], ..full };
        let cuboid = |x: f32, y: f32, z: f32| {
            let half = [x * 0.5, y * 0.5, z * 0.5];
            Volume { outer: [half.iter().map(|h| h * h).sum::<f32>().sqrt(); 3], half, ..full }
        };
        let angle = size(2, 0.0).to_radians();
        match self.shape {
            0 => vec![round(0.0, size(0, 1.0))],
            1 => vec![round(size(0, -1.0).max(0.0), size(1, 1.0))],
            2 => vec![cuboid(size(0, 2.0), size(1, 2.0), size(2, 2.0))],
            3 => vec![
                cuboid(size(0, 2.0), size(1, 2.0), size(2, 2.0)),
                cuboid(size(2, 2.0), size(1, 2.0), size(0, 2.0)),
            ],
            4 => {
                let inner = (self.params[0] - r).max(0.0);
                let outer = size(1, 1.0).max(inner);
                let mut angle = angle.clamp(0.0, 2.0 * PI);
                if !self.has(flags::EXACT_SIZE) {
                    angle += 2.0 * widening(angle, inner, outer, r);
                }
                vec![Volume { angle, ..round(inner, outer) }]
            }
            5 => vec![Volume {
                angle: (2.0 * PI - angle).clamp(0.0, 2.0 * PI),
                yaw: full.yaw + PI,
                ..round(size(0, -1.0).max(0.0), size(1, 1.0))
            }],
            6 => {
                let radii = [size(0, 1.0), size(1, 1.0), size(2, 1.0)];
                vec![Volume { outer: radii, half: radii, ..full }]
            }
            7 => {
                let v = cuboid(size(0, 2.0), size(1, 2.0), size(2, 1.0));
                vec![Volume { centre: [0.0, 0.0, -v.half[2]], ..v }]
            }
            8 => {
                let inner = (self.params[0] - r).max(0.0);
                let outer = size(1, 1.0).max(inner);
                let half = [3, 4, 5].map(|i| if self.params[i] > EPSILON { size(i, 2.0) * 0.5 } else { outer });
                vec![Volume { angle: angle.clamp(0.0, 2.0 * PI), half, ..round(inner, outer) }]
            }
            _ => Vec::new(),
        }
    }

    /// The radii (x, z) the wave runs between, inner and outer, around the anchor (tel `+0xa0`, `+0xb0`); `volume`
    /// is the telegraph's last one.
    pub fn wave_span(&self, volume: &Volume, hit_radius: f32, age_ms: u32) -> ([f32; 2], [f32; 2]) {
        let inner = volume.inner[0].min(volume.half[0]).min(volume.inner[2].min(volume.half[2]));
        // The forward rectangle's wave runs along it, not out from a centre.
        let outer = if self.shape == 7 {
            [f32::INFINITY, self.size(2, 1.0, hit_radius, age_ms)]
        } else {
            [volume.half[0].max(volume.half[2]); 2]
        };
        ([inner; 2], outer)
    }

    /// `FUN_14054ceb0`: `opacityModifier` 0, 1 and 2 pick `GameFormula` 0x381's floats, 3 and up draw it in full.
    fn opacity(&self, looks: &Looks) -> f32 {
        looks.opacity.get(self.opacity_modifier as usize).copied().unwrap_or(1.0)
    }
}

fn hole(radius: f32) -> [f32; 3] {
    if radius > 0.0 { [radius, f32::INFINITY, radius] } else { [0.0; 3] }
}

/// How much wider than its row a cone is drawn on each side, for the player's hit radius: at most 7 degrees.
fn widening(angle: f32, inner: f32, outer: f32, r: f32) -> f32 {
    let at = (outer - r).max(inner + r);
    let half = if angle < PI { angle * 0.5 } else { PI - angle * 0.5 }.max(0.01);
    let wide = ((half.tan() * at + r * 2.0) / (at + r).max(1.0)).atan();
    (wide - half).min(7f32.to_radians())
}

/// The numbers `GameFormula.tbl` gives the telegraphs.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Looks {
    /// 0x381 `datafloat0..02`.
    pub opacity: [f32; 3],
    /// 0x418 `datafloat0` (per second) and `datafloat01`: the highlight's pulse.
    pub pulse_rate: f32,
    pub pulse_size: f32,
}

impl Default for Looks {
    /// What the client uses without the rows.
    fn default() -> Looks {
        Looks { opacity: [0.75, 0.5, 0.25], pulse_rate: 1.0, pulse_size: 0.1 }
    }
}

impl Looks {
    pub fn from_formulas(formulas: &Formulas) -> Looks {
        let d = Looks::default();
        let (opacity, pulse) = (formulas.row(0x381), formulas.row(0x418));
        Looks {
            opacity: opacity.map_or(d.opacity, |f| [f.floats[0], f.floats[1], f.floats[2]]),
            pulse_rate: pulse.map_or(d.pulse_rate, |f| f.floats[0]),
            pulse_size: pulse.map_or(d.pulse_size, |f| f.floats[1]),
        }
    }
}

/// Who cast a telegraph, as its colour and the settings sort it (`FUN_14054cf70`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Class {
    EnemyPlayer,
    Ally,
    Own,
    EnemyNpc,
    /// An enemy player's that cannot hurt us.
    Harmless,
}

impl Class {
    /// Where the mask keeps the telegraph: its channel, and whether in the upper half of its range
    /// (`DAT_140c7d6f0`, which `FUN_140548db0` fills).
    pub fn slot(self, beneficial: bool) -> (usize, bool) {
        match (self, beneficial) {
            (Class::Own, _) => (0, false),
            (Class::Harmless, _) => (0, true),
            (Class::EnemyPlayer, false) => (1, false),
            (Class::EnemyNpc, false) => (1, true),
            (Class::Ally, true) => (2, false),
            (Class::EnemyPlayer, true) => (2, true),
            (Class::Ally, false) => (3, false),
            (Class::EnemyNpc, true) => (3, true),
        }
    }
}

/// RGB 0..255 of each mask channel's lower and upper half, as [`Class::slot`] gives them.
pub type ColourSet = [[[u8; 3]; 2]; 4];

/// `spell.telegraphColorSet` 0..3 (`FUN_140548db0`). Sets 4 and 5 are the player's own.
pub const COLOUR_SETS: [ColourSet; 4] = [
    colour_set([255, 44, 25], [230, 56, 255], [255, 152, 43], [52, 216, 0], [22, 209, 255]),
    colour_set([255, 129, 0], [220, 0, 85], [0, 170, 114], [128, 232, 0], [59, 20, 175]),
    colour_set([255, 211, 0], [0, 158, 142], [0, 179, 88], [255, 0, 0], [44, 23, 177]),
    colour_set([255, 0, 0], [255, 144, 0], [255, 225, 0], [0, 160, 138], [76, 16, 174]),
];

/// The built-in sets colour an enemy's telegraph alike whether a player or an NPC cast it.
const fn colour_set(
    enemy_harm: [u8; 3],
    enemy_help: [u8; 3],
    ally_harm: [u8; 3],
    ally_help: [u8; 3],
    own: [u8; 3],
) -> ColourSet {
    [[own, [168, 128, 128]], [enemy_harm, enemy_harm], [ally_help, enemy_help], [ally_harm, enemy_help]]
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Fade {
    In,
    Full,
    Out,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Flash {
    Rise,
    Fall,
}

/// The cast a telegraph belongs to, while it lasts.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CastClock {
    pub started_ms: u32,
    pub duration_ms: u32,
    /// `Spell4.spellDuration`, `u32::MAX` for one that lasts until it is ended.
    pub spell_duration_ms: u32,
}

/// How a telegraph is drawn this frame.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Look {
    /// The mask values away from the wave and at its crest, before [`in_half`].
    pub base: f32,
    pub peak: f32,
    /// How far the wave has come (0 the inner edge, 1 the outer), and its strength.
    pub wave: f32,
    pub wave_strength: f32,
}

/// What a telegraph has been through (`FUN_14054b1b0`). Times are on the client's millisecond clock.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Life {
    /// When its row's `telegraphTimeStartMs` came.
    started_ms: u32,
    appeared_ms: u32,
    fade: Fade,
    fade_since: u32,
    flash: Option<Flash>,
    flash_since: u32,
    /// When the wave reached the edge.
    complete_ms: Option<u32>,
}

impl Life {
    pub fn new(started_ms: u32, now: u32) -> Life {
        Life {
            started_ms,
            appeared_ms: now,
            fade: Fade::In,
            fade_since: now,
            flash: None,
            flash_since: now,
            complete_ms: None,
        }
    }

    pub fn age_ms(&self, now: u32) -> u32 {
        now.wrapping_sub(self.appeared_ms)
    }

    /// The cast or the unit it belongs to is gone: fade out.
    pub fn end(&mut self, now: u32) {
        if self.fade != Fade::Out {
            (self.fade, self.fade_since) = (Fade::Out, now);
        }
    }

    /// Move on to `now`; `None` once the telegraph is over. `cast` is its cast while it runs, `cast_method` the
    /// spell's, `player_cast` whether a player cast it.
    pub fn step(
        &mut self,
        now: u32,
        row: &TelegraphRow,
        cast: Option<CastClock>,
        cast_method: u32,
        player_cast: bool,
        looks: &Looks,
    ) -> Option<Look> {
        let since = |t: u32| now.wrapping_sub(t);
        let ends = row.end_ms != 0;
        let length = if ends { row.end_ms - row.start_ms } else { 0 };
        if self.fade == Fade::In && since(self.fade_since) >= row.ramp_in_ms {
            self.fade = Fade::Full;
            self.fade_since = if ends { self.fade_since.wrapping_add(row.ramp_in_ms) } else { now };
        }

        // Over, or fading out to its end; a flash is always played out first.
        let over = self.fade == Fade::Out && since(self.fade_since) >= row.ramp_out_ms;
        let age = since(self.started_ms);
        if ends && self.fade != Fade::Out && age.saturating_add(row.ramp_out_ms) >= length {
            self.end(now);
        } else if self.flash.is_none() && (over || (ends && age >= length)) {
            return None;
        }

        let reversed = row.reversed(cast_method);
        let mut progress = 1.0;
        let mut duration = length;
        let (mut wave, mut wave_strength) = (0.0, 0.0);
        if !row.has(flags::STATIC) {
            if length > 0 {
                progress = age as f32 / length as f32;
            } else if let Some(c) = cast {
                // One of a lasting cast runs for the spell's own duration, from when it appeared (`FUN_14054b1b0`).
                let lasting = cast_method == method::AURA;
                let from = if lasting { self.started_ms } else { c.started_ms };
                duration = if lasting { c.spell_duration_ms } else { c.duration_ms };
                progress = match duration {
                    0 => 1.0,
                    u32::MAX if lasting => 0.0,
                    d => since(from) as f32 / d as f32,
                };
            }
            if progress >= 1.0 && self.complete_ms.is_none() {
                self.complete_ms = Some(now);
            }
            (wave, wave_strength) = (progress, 1.0);
            if let Some(done) = self.complete_ms {
                // Past the edge it runs on a little, dying out.
                let took = done.wrapping_sub(self.started_ms).max(10);
                let past = (since(done) as f32 / took as f32).min(0.2);
                progress = 1.0 + past;
                (wave, wave_strength) = (progress, 1.0 - past * 5.0);
            }
            if reversed {
                wave = 1.0 - wave;
            }
        }

        // The flash starts 100 ms before the end, or at the end of one whose end could not be foreseen.
        let left = match self.complete_ms {
            None if duration > 0 && !reversed => Some(((1.0 - progress) * duration as f32) as u32),
            Some(done) if done == now => Some(0),
            _ => None,
        };
        let fall_ms = if player_cast { FLASH_FALL_PLAYER_MS } else { FLASH_FALL_MS };
        match self.flash {
            None if !row.has(flags::NO_FLASH) && left.is_some_and(|l| l < FLASH_RISE_MS) => {
                (self.flash, self.flash_since) = (Some(Flash::Rise), now);
            }
            Some(Flash::Rise) if since(self.flash_since) >= FLASH_RISE_MS => {
                (self.flash, self.flash_since) = (Some(Flash::Fall), now);
            }
            Some(Flash::Fall) if since(self.flash_since) >= fall_ms => {
                (self.flash, self.flash_since) = (None, now);
                if progress > 1.0 {
                    self.end(now);
                }
            }
            _ => {}
        }

        let mut strength = self.fade_level(now, row) * row.opacity(looks);
        if reversed {
            // Comes up over the first two seconds, or half of a shorter one.
            let lead = if duration == 0 { 0.5 } else { (2000.0 / duration as f32).min(0.5) };
            strength *= ((progress / lead).max(EPSILON).log10() + 1.0).clamp(0.1, 1.0);
        }
        let mut glow = 0.0;
        if !row.has(flags::STATIC | flags::NO_FLASH) {
            let full = LEVEL_HIGH * 0.5;
            let t = since(self.flash_since) as f32;
            glow = match self.flash {
                Some(Flash::Rise) => (t / FLASH_RISE_MS as f32).min(1.0) * full,
                Some(Flash::Fall) => (1.0 - t / fall_ms as f32).max(0.0) * full,
                None => 0.0,
            };
        }
        if row.highlighted(cast_method) {
            let turns = since(self.fade_since) as f32 * 0.001 * looks.pulse_rate;
            glow += (turns.fract() * 2.0 * PI).sin() * looks.pulse_size;
        }
        let level = |v: f32| v * (LEVEL_HIGH - LEVEL_LOW) + LEVEL_LOW;
        let peak = level(strength).clamp(LEVEL_LOW, LEVEL_HIGH);
        let base = level(glow).min(peak).max(LEVEL_LOW);
        Some(Look { base, peak, wave, wave_strength: wave_strength.clamp(0.0, 1.0) })
    }

    /// `FUN_14054dbc0`: 0.1 to 1 and back, only for a row with an end.
    fn fade_level(&self, now: u32, row: &TelegraphRow) -> f32 {
        let t = now.wrapping_sub(self.fade_since);
        let rise = |t: u32, over: u32| 0.1 + 0.9 * (t as f32 / over as f32).min(1.0);
        match self.fade {
            _ if row.end_ms == 0 => 1.0,
            Fade::In => rise(t, row.ramp_in_ms.max(MIN_FADE_MS)),
            Fade::Full if row.ramp_in_ms < MIN_FADE_MS => {
                rise(t.saturating_add(row.ramp_in_ms), MIN_FADE_MS - row.ramp_in_ms)
            }
            Fade::Full => 1.0,
            Fade::Out => 1.1 - rise(t, row.ramp_out_ms.max(MIN_FADE_MS)),
        }
    }
}

/// A mask value in its class's half of the range ([`Class::slot`]).
pub fn in_half(level: f32, upper: bool) -> f32 {
    (level + if upper { 0.5 } else { 0.0 }).min(1.0 - LEVEL_LOW)
}

/// The telegraphs of each spell.
#[derive(Debug, Clone, Default)]
pub struct Telegraphs {
    by_spell: HashMap<u32, Vec<TelegraphRow>>,
    /// The rows of the ground reticle.
    reticles: HashMap<u32, Vec<TelegraphRow>>,
}

impl Telegraphs {
    /// Reads `Spell4Telegraph.tbl` and `TelegraphDamage.tbl`, leaving out the rows the client never draws.
    pub fn from_tbls(spell4_telegraph: &Tbl, telegraph_damage: &Tbl) -> Result<Telegraphs, Error> {
        let t = telegraph_damage;
        let c = |name| column(t, name);
        let id = c("ID")?;
        let params = [c("param00")?, c("param01")?, c("param02")?, c("param03")?, c("param04")?, c("param05")?];
        let offset = [c("xPositionOffset")?, c("yPositionOffset")?, c("zPositionOffset")?];
        let (subtype, shape) = (c("telegraphSubtypeEnum")?, c("damageShapeEnum")?);
        let (start, end) = (c("telegraphTimeStartMs")?, c("telegraphTimeEndMs")?);
        let (ramp_in, ramp_out) = (c("telegraphTimeRampInMs")?, c("telegraphTimeRampOutMs")?);
        let (rotation, row_flags) = (c("rotationDegrees")?, c("telegraphDamageFlags")?);
        let (target_type, phases) = (c("targetTypeFlags")?, c("phaseFlags")?);
        let (display, opacity) = (c("displayFlags")?, c("opacityModifier")?);
        let mut rows = HashMap::new();
        for r in 0..t.row_count {
            let u = |col| t.u32(r, col);
            let f = |col| t.f32(r, col);
            let row = TelegraphRow {
                id: u(id),
                subtype: u(subtype),
                shape: u(shape),
                params: params.map(f),
                start_ms: u(start),
                end_ms: u(end),
                ramp_in_ms: u(ramp_in),
                ramp_out_ms: u(ramp_out),
                offset: offset.map(f),
                rotation_degrees: f(rotation),
                flags: u(row_flags),
                target_type: u(target_type),
                phases: u(phases),
                display: u(display),
                opacity_modifier: u(opacity),
            };
            let shown = !row.has(flags::HIDDEN) && row.display & (SHOW_CASTING | SHOW_EXECUTING) != 0;
            if (shown || row.of_reticle()) && row.drawable() {
                rows.insert(row.id, row);
            }
        }
        let s = spell4_telegraph;
        let (spell, telegraph) = (column(s, "spell4Id")?, column(s, "telegraphDamageId")?);
        let mut all = Telegraphs::default();
        for r in 0..s.row_count {
            if let Some(row) = rows.get(&s.u32(r, telegraph)) {
                all.add(s.u32(r, spell), *row);
            }
        }
        Ok(all)
    }

    /// Telegraphs given row by row, for tests.
    pub fn from_rows(rows: impl IntoIterator<Item = (u32, Vec<TelegraphRow>)>) -> Telegraphs {
        let mut all = Telegraphs::default();
        for (spell, rows) in rows {
            rows.into_iter().for_each(|row| all.add(spell, row));
        }
        all
    }

    fn add(&mut self, spell4_id: u32, row: TelegraphRow) {
        let rows = if row.of_reticle() { &mut self.reticles } else { &mut self.by_spell };
        rows.entry(spell4_id).or_default().push(row);
    }

    /// The shapes of the spell's ground reticle (`FUN_14053a210`). **PROVISIONAL**: a row's `prerequisiteIdCaster` is not
    /// asked; no reticle row of the shipped data has one.
    pub fn reticle_of(&self, spell4_id: u32) -> &[TelegraphRow] {
        self.reticles.get(&spell4_id).map_or(&[], Vec::as_slice)
    }

    pub fn of(&self, spell4_id: u32) -> &[TelegraphRow] {
        self.by_spell.get(&spell4_id).map_or(&[], Vec::as_slice)
    }

    /// How many spells have telegraphs.
    pub fn len(&self) -> usize {
        self.by_spell.len()
    }

    pub fn is_empty(&self) -> bool {
        self.by_spell.is_empty()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn row(shape: u32, params: &[f32]) -> TelegraphRow {
        let mut r = TelegraphRow { shape, display: SHOW_CASTING, opacity_modifier: 3, ..Default::default() };
        r.params[..params.len()].copy_from_slice(params);
        r
    }

    #[test]
    fn hidden_rows_and_other_viewers_see_nothing() {
        let r = row(0, &[5.0]);
        assert!(r.shown(Stage::Casting, false) && !r.shown(Stage::Executing, false));
        assert!(!TelegraphRow { flags: 0x40, ..r }.shown(Stage::Casting, true));
        let own = TelegraphRow { display: SHOW_CASTING | SHOW_OWN, ..r };
        assert!(own.shown(Stage::Casting, true) && !own.shown(Stage::Casting, false));
        let others = TelegraphRow { display: SHOW_CASTING | SHOW_OTHERS, ..r };
        assert!(!others.shown(Stage::Casting, true) && others.shown(Stage::Casting, false));
    }

    #[test]
    fn rows_spawn_on_their_clock() {
        let r = TelegraphRow { start_ms: 500, end_ms: 900, ..row(0, &[5.0]) };
        let at = |t| r.due(Stage::Casting, 0, t, 0);
        assert_eq!([at(499), at(500), at(899), at(900)], [false, true, true, false]);
        let phased = TelegraphRow { flags: flags::PHASE_RELATIVE, phases: 2, ..r };
        assert!(!phased.due(Stage::Casting, 1, 600, 600));
        assert!(!phased.due(Stage::Executing, 0, 600, 600));
        assert!(phased.due(Stage::Executing, 1, 5000, 600));
    }

    #[test]
    fn sizes_spring_in_and_take_the_hit_radius() {
        let r = TelegraphRow { ramp_in_ms: 400, ..row(0, &[10.0]) };
        let radius = |age| r.volumes(1.0, age)[0].outer[0];
        assert_eq!(radius(0), 0.0);
        assert!((radius(400) - 11.7).abs() < 1e-4);
        assert!((radius(433) - 10.8).abs() < 1e-4);
        assert_eq!(radius(466), 11.0);
        assert_eq!(TelegraphRow { flags: flags::EXACT_SIZE, ..r }.volumes(1.0, 9999)[0].outer[0], 10.0);
    }

    #[test]
    fn shapes() {
        let of = |shape, p: &[f32]| row(shape, p).volumes(1.0, 9999);
        let ring = of(1, &[4.0, 8.0])[0];
        assert_eq!((ring.inner, ring.outer[0]), ([3.0, f32::INFINITY, 3.0], 9.0));
        assert_eq!(row(1, &[4.0, 8.0]).wave_span(&ring, 1.0, 9999), ([3.0; 2], [9.0; 2]));
        let cross = of(3, &[2.0, 4.0, 20.0]);
        assert_eq!((cross[0].half, cross[1].half), ([2.0, 3.0, 11.0], [11.0, 3.0, 2.0]));
        // The forward rectangle starts at its origin and goes out along -z.
        let forward = of(7, &[4.0, 4.0, 19.0])[0];
        assert_eq!((forward.half, forward.centre), ([3.0, 3.0, 10.0], [0.0, 0.0, -10.0]));
        assert_eq!(row(7, &[4.0, 4.0, 19.0]).wave_span(&forward, 1.0, 9999).1, [f32::INFINITY, 20.0]);
        let cone = of(4, &[0.0, 10.0, 60.0])[0];
        assert!(cone.angle > 60f32.to_radians() && cone.angle <= 74.01f32.to_radians());
        let behind = of(5, &[0.0, 10.0, 90.0])[0];
        assert!((behind.angle - 270f32.to_radians()).abs() < 1e-5 && (behind.yaw - PI).abs() < 1e-6);
        let clipped = of(8, &[0.0, 10.0, 90.0, 6.0, 0.0, 0.0])[0];
        assert_eq!(clipped.half, [4.0, 11.0, 11.0]);
    }

    #[test]
    fn a_telegraph_fades_in_waves_flashes_and_ends() {
        let r = TelegraphRow { end_ms: 1000, ..row(0, &[5.0]) };
        let mut life = Life::new(0, 0);
        let mut step = |t| life.step(t, &r, None, 0, false, &Looks::default());
        let first = step(0).unwrap();
        assert!(first.peak < 0.1 && first.base == LEVEL_LOW && first.wave == 0.0);
        let half = step(500).unwrap();
        assert!((half.peak - LEVEL_HIGH).abs() < 0.01 && half.wave == 0.5 && half.wave_strength == 1.0);
        step(910).unwrap();
        assert!(step(960).unwrap().base > 0.05);
        assert!(step(1000).is_some());
        let last = (1001..2000).find(|&t| step(t).is_none()).expect("it ends");
        assert!((1300..1400).contains(&last), "{last}");
    }

    #[test]
    fn one_with_no_end_lasts_as_long_as_its_cast() {
        let r = row(0, &[5.0]);
        let mut life = Life::new(0, 0);
        let cast = Some(CastClock { started_ms: 0, duration_ms: 2000, spell_duration_ms: 0 });
        assert_eq!(life.step(1000, &r, cast, 0, true, &Looks::default()).unwrap().wave, 0.5);
        life.end(1010);
        assert!(life.step(1010, &r, None, 0, true, &Looks::default()).is_none());
        // A channelled spell's wave runs inward.
        let mut life = Life::new(0, 0);
        let look = life.step(500, &r, cast, method::CHANNELED, true, &Looks::default()).unwrap();
        assert_eq!(look.wave, 0.75);
    }

    #[test]
    fn one_of_a_lasting_cast_runs_for_the_spells_duration() {
        // *Nullifier*'s field (Spell4 58868): no cast time, a duration of 6 s and a row without an end.
        let r = row(0, &[5.0]);
        let run = |spell_duration_ms, now| {
            let cast = Some(CastClock { started_ms: 0, duration_ms: 0, spell_duration_ms });
            let mut life = Life::new(1000, 1000);
            life.step(1000, &r, cast, method::AURA, true, &Looks::default()).unwrap();
            life.step(now, &r, cast, method::AURA, true, &Looks::default()).unwrap()
        };
        // Halfway, the wave running inward.
        assert_eq!((run(6000, 4000).wave, run(6000, 4000).wave_strength), (0.5, 1.0));
        // One without an end stays at its start.
        assert_eq!(run(u32::MAX, 60_000).wave, 1.0);
    }

    #[test]
    fn classes_have_their_own_slots() {
        let all = [Class::EnemyPlayer, Class::Ally, Class::Own, Class::EnemyNpc, Class::Harmless];
        let slots: std::collections::HashSet<_> = all.iter().flat_map(|c| [c.slot(false), c.slot(true)]).collect();
        assert_eq!(slots.len(), 8);
        let (channel, upper) = Class::Own.slot(false);
        assert_eq!(COLOUR_SETS[0][channel][usize::from(upper)], [22, 209, 255]);
        assert_eq!(in_half(0.25, true), 0.75);
    }
}
