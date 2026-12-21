//! The missiles a spell launches (`Spell4ClientMissile.tbl`, `spec/rules/spell-visuals-and-beams.md` §3 and
//! `spec/rules/audio.md` §8.7): when, from whom to whom, how they fly and how long they last, and their sounds. The
//! client makes a `CSpellMissile` for each (`FUN_140545d40`, `FUN_1406008c0`); here only what its sounds need is
//! kept.

use std::collections::HashMap;

use openstar_tables::format::Tbl;

use crate::{column, Error};

/// `Spell4ClientMissile.flags`: ends with its cast (`0x07FE`), not only after its `duration`.
const CAST_BOUND: u32 = 0x8;
/// `Spell4ClientMissile.flags`: launched only when the local player is one of its ends (`FUN_140545d40`).
const LOCAL_ONLY: u32 = 0x800;
/// `Spell4ClientMissile.flags`: launched from places the cast holds (`FUN_1405458e0`), not followed here.
const FROM_PLACES: u32 = 0x1000;
/// `Spell4ClientMissile.flags`: launched at the ground (`FUN_1405458e0`), not followed here.
const AT_GROUND: u32 = 0x400;
/// `Spell4ClientMissile.flags`: its `duration` counts from its launch, not from when it is made (`FUN_14061fdb0`:
/// the missile's flag 0x400, which `FUN_1406008c0` makes of this row flag).
const DURATION_FROM_LAUNCH: u32 = 0x10000;
/// The acceleration of a beam given neither a speed nor one, in m/s² (`FUN_14061a840`).
const BEAM_ACCELERATION: f32 = 5.0;
/// `duration` for one that lasts until its cast ends.
const UNTIL_CAST_ENDS: u32 = u32::MAX;

/// The four sounds of a missile, `SoundEvent` ids, 0 for none.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct MissileSounds {
    /// Posted on the missile's emitter on its first update (`FUN_14061b900`, missile `+0x418`).
    pub birth: u32,
    /// Posted as a pair when it is launched (`FUN_14061a840`, `+0x40c`, `+0x410`): the stop is posted when the
    /// missile ends (`FUN_140622b70`).
    pub loop_start: u32,
    pub loop_stop: u32,
    /// Posted where it hits (`FUN_14061b900`, `+0x668`): on the unit hit.
    pub death: u32,
}

impl MissileSounds {
    pub fn is_silent(&self) -> bool {
        self.birth == 0 && self.loop_start == 0 && self.death == 0
    }
}

/// One `Spell4ClientMissile` row, as far as its sounds go.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct Missile {
    pub id: u32,
    /// Launched when the cast starts (0x07FF, `castStage` 1) and not when it goes off (0x07F4, 0).
    pub at_start: bool,
    /// Flies from the cast's target, not its caster (`originUnitEnum` 1).
    pub from_target: bool,
    /// `targetFlags`: 1 to the caster, 2 to the cast's target, 4 to each unit hit.
    pub target_flags: u32,
    /// Milliseconds after its stage.
    pub delay_ms: u32,
    /// A beam: drawn between its ends, and lasting its `duration` (`missileType` 1 or 3, or a `beamPath`).
    pub beam: bool,
    /// Ends when its cast ends.
    pub cast_bound: bool,
    pub local_only: bool,
    /// Its `duration` counts from its launch.
    pub duration_from_launch: bool,
    /// Milliseconds; [`u32::MAX`] until its cast ends, 0 for none.
    pub duration_ms: u32,
    /// Metres a second, and its gain each second.
    pub speed: f32,
    pub acceleration: f32,
    /// The cast phases it is launched in, by bit (`u32::MAX` for all).
    pub phases: u32,
    pub sounds: MissileSounds,
}

impl Missile {
    /// How long it takes to fly `distance` metres, in milliseconds: at once with neither a speed nor an acceleration.
    ///
    /// **PROVISIONAL**: the flight is taken as a straight line at a speed growing by the acceleration; the client's
    /// trajectories (`trajAnchorPath`, `parabolaHeightScale`) and its speeds for missiles timed to the cast
    /// (`FUN_14061a840`, row flag 0x40) are not followed.
    pub fn flight_ms(&self, distance: f32) -> f32 {
        let distance = distance.max(0.0);
        let (v, a) = (self.speed, self.acceleration);
        let seconds = if a > 0.0 {
            (-v + (v * v + 2.0 * a * distance).sqrt()) / a
        } else if v > 0.0 {
            distance / v
        } else {
            0.0
        };
        seconds * 1000.0
    }

    /// How long it lasts after it is made, in milliseconds: `None` until its impact (a missile that is no beam) or
    /// its cast's end (`FUN_14061a840`, `FUN_14061fdb0`).
    pub fn lasts_ms(&self) -> Option<u32> {
        (self.beam && self.duration_ms != 0 && self.duration_ms != UNTIL_CAST_ENDS).then_some(self.duration_ms)
    }

    /// Whether its cast's end ends it (`FUN_1406008c0` from 0x07FE): one bound to the cast, and a beam with no
    /// duration of its own.
    ///
    /// **PROVISIONAL** for a beam with a `duration` of 0 that is not bound to its cast: the client gives it no timer,
    /// and what else ends it is not traced.
    pub fn ends_with_cast(&self) -> bool {
        self.cast_bound || (self.beam && self.lasts_ms().is_none())
    }
}

/// A missile to launch: the row, and the units at its two ends.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Launch {
    pub missile: Missile,
    pub from: u32,
    pub to: u32,
}

/// What [`SpellMissiles::launches`] needs to know of a cast.
#[derive(Debug, Clone, Copy, Default)]
pub struct MissileCast<'a> {
    pub spell4_id: u32,
    pub caster: u32,
    pub target: u32,
    /// Its phase (cast `+0x1b0`), `None` for none.
    pub phase: Option<u8>,
    /// The units the cast hit (0x07F4's targets, cast `+0x48`); empty at its start.
    pub hit: &'a [u32],
    /// The local player's unit.
    pub player: Option<u32>,
    /// Whether flag 4 launches at the caster too: bit 0x20000000 at `+0x10c` of the spell's runtime data
    /// (`FUN_140545760`), which is no table column. **PROVISIONAL**: where it comes from is not traced; the client
    /// leaves the caster out when it is clear.
    pub hits_caster: bool,
}

/// Every spell's missiles that make a sound.
#[derive(Debug, Clone, Default)]
pub struct SpellMissiles {
    by_spell: HashMap<u32, Vec<Missile>>,
}

impl SpellMissiles {
    /// `Spell4.spell4ClientMissileId00..05` and their `Spell4ClientMissile` rows. Rows no sound plays from are left
    /// out, and so are those the client launches from places or at the ground.
    pub fn from_tbls(spell4: &Tbl, missiles: &Tbl) -> Result<SpellMissiles, Error> {
        let m = |name| column(missiles, name);
        let (id, kind, stage, origin, targets) =
            (m("ID")?, m("missileType")?, m("castStage")?, m("originUnitEnum")?, m("targetFlags")?);
        let (delay, flags, duration, speed, acc, phases) =
            (m("clientDelay")?, m("flags")?, m("duration")?, m("speedMps")?, m("accMpss")?, m("phaseFlags")?);
        let (birth, loop_start, loop_stop, death) =
            (m("soundEventIdBirth")?, m("soundEventIdLoopStart")?, m("soundEventIdLoopStop")?, m("soundEventIdDeath")?);
        let beam_path = missiles.column_index("beamPath");
        let mut rows = HashMap::new();
        for r in 0..missiles.row_count {
            let kind = missiles.u32(r, kind);
            let flags = missiles.u32(r, flags);
            let sounds = MissileSounds {
                birth: missiles.u32(r, birth),
                loop_start: missiles.u32(r, loop_start),
                loop_stop: missiles.u32(r, loop_stop),
                death: missiles.u32(r, death),
            };
            // FUN_1405458e0: only types 1 to 3, and not from places or at the ground.
            if sounds.is_silent() || !(1..=3).contains(&kind) || flags & (FROM_PLACES | AT_GROUND) != 0 {
                continue;
            }
            let origin = missiles.u32(r, origin);
            if origin > 1 {
                continue;
            }
            let has_beam = beam_path.is_some_and(|c| !missiles.str(r, c).is_empty());
            let speed = missiles.u32(r, speed) as f32;
            let mut acceleration = missiles.f32(r, acc);
            let beam = kind != 2 || has_beam;
            if beam && speed == 0.0 && acceleration == 0.0 {
                acceleration = BEAM_ACCELERATION;
            }
            let missile = Missile {
                id: missiles.u32(r, id),
                at_start: missiles.u32(r, stage) == 1,
                from_target: origin == 1,
                target_flags: missiles.u32(r, targets),
                delay_ms: missiles.u32(r, delay),
                beam,
                // FUN_140545d40: types 1 and 3 always end with their cast.
                cast_bound: flags & CAST_BOUND != 0 || kind != 2,
                local_only: flags & LOCAL_ONLY != 0,
                duration_from_launch: flags & DURATION_FROM_LAUNCH != 0,
                duration_ms: missiles.u32(r, duration),
                speed,
                acceleration,
                phases: missiles.u32(r, phases),
                sounds,
            };
            rows.insert(missile.id, missile);
        }
        let mut by_spell: HashMap<u32, Vec<Missile>> = HashMap::new();
        let spell_id = column(spell4, "ID")?;
        let columns = (0..6)
            .map(|n| spell4.column_index(&format!("spell4ClientMissileId{n:02}")))
            .collect::<Vec<_>>();
        for r in 0..spell4.row_count {
            for c in columns.iter().flatten() {
                if let Some(missile) = rows.get(&spell4.u32(r, *c)) {
                    by_spell.entry(spell4.u32(r, spell_id)).or_default().push(*missile);
                }
            }
        }
        Ok(SpellMissiles { by_spell })
    }

    pub fn len(&self) -> usize {
        self.by_spell.len()
    }

    pub fn is_empty(&self) -> bool {
        self.by_spell.is_empty()
    }

    /// The missiles a cast launches as it starts (`at_start`) or goes off (`FUN_140546060`, `FUN_1405458e0`,
    /// `FUN_140545760`).
    pub fn launches(&self, cast: &MissileCast, at_start: bool) -> Vec<Launch> {
        let mut out = Vec::new();
        for missile in self.by_spell.get(&cast.spell4_id).into_iter().flatten() {
            if missile.at_start != at_start {
                continue;
            }
            if missile.phases != u32::MAX && !cast.phase.is_some_and(|p| p < 32 && missile.phases >> p & 1 != 0) {
                continue;
            }
            let from = if missile.from_target { cast.target } else { cast.caster };
            if from == 0 {
                continue;
            }
            let mut add = |to: u32| {
                // FUN_140545d40: one for the local player goes only to or from them.
                if to != 0 && (!missile.local_only || cast.player.is_some_and(|p| p == from || p == to)) {
                    out.push(Launch { missile: *missile, from, to });
                }
            };
            if missile.target_flags & 1 != 0 {
                add(cast.caster);
            }
            let to_target = missile.target_flags & 2 != 0 && cast.target != 0;
            if to_target {
                add(cast.target);
            }
            if missile.target_flags & 4 != 0 {
                for &unit in cast.hit {
                    let skip = (unit == cast.caster && !cast.hits_caster) || (unit == cast.target && to_target) || unit == from;
                    if !skip {
                        add(unit);
                    }
                }
            }
        }
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::spell_visual::tests::tbl;

    const COLUMNS: [&str; 15] = [
        "ID",
        "missileType",
        "castStage",
        "originUnitEnum",
        "targetFlags",
        "clientDelay",
        "flags",
        "duration",
        "speedMps",
        "accMpss",
        "phaseFlags",
        "soundEventIdBirth",
        "soundEventIdLoopStart",
        "soundEventIdLoopStop",
        "soundEventIdDeath",
    ];

    fn missiles() -> SpellMissiles {
        let all = u32::MAX;
        let rows: [&[u32]; 5] = [
            // A bolt at the target when the cast goes off, with all four sounds.
            &[1, 2, 0, 0, 2, 100, 0, 0, 20, 0, all, 11, 12, 13, 14],
            // A beam from the start to each unit hit, until the cast ends.
            &[2, 1, 1, 0, 4, 0, 0, all, 0, 0, all, 21, 0, 0, 0],
            // Silent, and of a type that is never launched.
            &[3, 2, 0, 0, 2, 0, 0, 0, 20, 0, all, 0, 0, 0, 0],
            &[4, 0, 0, 0, 2, 0, 0, 0, 20, 0, all, 41, 0, 0, 0],
            // Only in phase 1, only for the local player.
            &[5, 2, 0, 0, 2, 0, LOCAL_ONLY, 0, 10, 0, 0b10, 51, 0, 0, 0],
        ];
        let missiles = tbl("Spell4ClientMissile", &COLUMNS, &rows);
        let spell4 = tbl(
            "Spell4",
            &["ID", "spell4ClientMissileId00", "spell4ClientMissileId01", "spell4ClientMissileId02"],
            &[&[7, 1, 2, 3], &[8, 4, 5, 0]],
        );
        SpellMissiles::from_tbls(&spell4, &missiles).unwrap()
    }

    fn cast(hit: &[u32]) -> MissileCast<'_> {
        MissileCast { spell4_id: 7, caster: 1, target: 2, hit, player: Some(1), ..MissileCast::default() }
    }

    #[test]
    fn launches_by_stage_and_target() {
        let m = missiles();
        let at_start = m.launches(&cast(&[]), true);
        assert!(at_start.is_empty(), "no unit hit yet: {at_start:?}");
        let go = m.launches(&cast(&[1, 2, 3]), false);
        assert_eq!(go.iter().map(|l| (l.missile.id, l.from, l.to)).collect::<Vec<_>>(), [(1, 1, 2)]);
        let beams = m.launches(&cast(&[1, 2, 3]), true);
        // The caster is no target of flag 4.
        assert_eq!(beams.iter().map(|l| l.to).collect::<Vec<_>>(), [2, 3]);
        assert!(beams[0].missile.beam && beams[0].missile.cast_bound);
        assert_eq!(beams[0].missile.lasts_ms(), None);
        assert_eq!(beams[0].missile.acceleration, BEAM_ACCELERATION);
    }

    #[test]
    fn phases_and_the_local_player() {
        let m = missiles();
        let mut c = MissileCast { spell4_id: 8, ..cast(&[]) };
        assert!(m.launches(&c, false).is_empty(), "type 0 and no phase");
        c.phase = Some(1);
        assert_eq!(m.launches(&c, false).len(), 1);
        c.player = Some(9);
        assert!(m.launches(&c, false).is_empty());
    }

    #[test]
    fn flight_times() {
        let m = Missile { speed: 20.0, ..Missile::default() };
        assert_eq!(m.flight_ms(10.0), 500.0);
        let m = Missile { acceleration: 5.0, ..Missile::default() };
        assert!((m.flight_ms(10.0) - 2000.0).abs() < 1e-3);
        assert_eq!(Missile::default().flight_ms(10.0), 0.0);
    }
}
