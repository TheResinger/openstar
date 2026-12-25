//! What a spell asks of its caster and target before it is cast, beyond what [`SpellCast`](crate::cast::SpellCast)
//! keeps, and the prompts its action bar button can show (`spec/rules/action-bar-button.md` §6, §7): the columns
//! `FUN_140568540` copies into the spell's descriptor for the cast check (`FUN_1403afb10`, `FUN_1403b0880`).

use std::collections::HashMap;

use openstar_tables::format::Tbl;

use crate::{column, Error};

/// `Spell4TargetMechanics.flags`: the spell may be cast on its caster (descriptor `+0x10c` bit 28).
pub const MECHANIC_ON_CASTER: u32 = 0x02;
/// `Spell4TargetMechanics.flags`: the caster must have a target of their own (descriptor `+0x10c` bit 30).
pub const MECHANIC_NEEDS_TARGET: u32 = 0x04;
/// `Spell4ValidTargets.targetBitmask`: not on players, not on others (descriptor `+0x110` bits 2 and 3).
pub const VALID_NOT_PLAYERS: u32 = 0x01;
pub const VALID_ONLY_PLAYERS: u32 = 0x04;

/// `Spell4CastResult` ids of the checks here.
pub const NO_TARGET: u16 = 91;
pub const TARGET_IS_CASTER: u16 = 32;
pub const CASTER_MUST_HAVE_TARGET: u16 = 31;
pub const TARGET_CANNOT_BE_PLAYER: u16 = 102;
pub const TARGET_CANNOT_BE_NPC: u16 = 103;
pub const TARGET_RANGE_MIN: u16 = 104;
pub const TARGET_RANGE_MAX: u16 = 105;
pub const TARGET_RANGE_VERTICAL: u16 = 183;
pub const NO_CHARGES: u16 = 182;

/// A prompt a spell's button shows while a prerequisite holds (`Spell4.spell4RunnerId00/01` and their columns).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Runner {
    /// The `Spell4Runner.tbl` row, 0 for none.
    pub id: u32,
    /// `runnerTargetTypeEnum`: whom the prerequisite is asked of, 0 the player and 1 the spell's target.
    pub target_type: u32,
    pub prerequisite: u32,
}

/// A `Spell4Runner.tbl` row: the sprite drawn over the icon, its tint and its speed.
#[derive(Debug, Clone, PartialEq)]
pub struct RunnerArt {
    pub sprite: String,
    pub tint: [f32; 4],
    pub rate: f32,
}

/// A spell's row of the checks.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct CastRules {
    /// `Spell4.targetVerticalRange` (descriptor `+0x74`), -1 for none.
    pub vertical_range: f32,
    /// `Spell4CCConditions` of the caster and the target: the states looked at and those they must be in
    /// (descriptor `+0x14c`, `+0x150`; `+0x158`, `+0x15c`).
    pub caster_cc: (u32, u32),
    pub target_cc: (u32, u32),
    /// `Spell4Conditions` of the target, as the caster's (descriptor `+0x140`, `+0x144`).
    pub target_conditions: (u32, u32),
    /// `Spell4.prerequisiteIdTargetCast` (descriptor `+0x16c`).
    pub target_prerequisite: u32,
    /// `Spell4TargetMechanics.flags`.
    pub mechanic_flags: u32,
    /// `Spell4ValidTargets.targetBitmask`.
    pub valid_targets: u32,
    pub runners: [Runner; 2],
}

/// The checks of every spell that has any, and the prompts.
#[derive(Debug, Clone, Default)]
pub struct CastRuleTable {
    rules: HashMap<u32, CastRules>,
    runners: HashMap<u32, RunnerArt>,
}

/// The tables [`CastRuleTable::from_tbls`] reads.
pub struct CastRuleTables<'a> {
    pub spell4: &'a Tbl,
    pub base: &'a Tbl,
    pub conditions: &'a Tbl,
    pub cc_conditions: &'a Tbl,
    pub mechanics: &'a Tbl,
    pub valid_targets: &'a Tbl,
    pub runners: &'a Tbl,
}

impl CastRuleTable {
    pub fn from_tbls(t: &CastRuleTables) -> Result<CastRuleTable, Error> {
        let pairs = |tbl: &Tbl, mask, value| -> Result<HashMap<u32, (u32, u32)>, Error> {
            let (id, mask, value) = (column(tbl, "ID")?, column(tbl, mask)?, column(tbl, value)?);
            Ok((0..tbl.row_count).map(|r| (tbl.u32(r, id), (tbl.u32(r, mask), tbl.u32(r, value)))).collect())
        };
        let conditions = pairs(t.conditions, "conditionMask", "conditionValue")?;
        let cc = pairs(t.cc_conditions, "ccStateMask", "ccStateFlagsRequired")?;
        let mechanics = pairs(t.mechanics, "flags", "flags")?;
        let valid = pairs(t.valid_targets, "targetBitmask", "targetBitmask")?;
        let b = |name| column(t.base, name);
        let (b_id, b_mechanic, b_valid) = (b("ID")?, b("spell4TargetMechanicId")?, b("spell4ValidTargetId")?);
        let flags = |rows: &HashMap<u32, (u32, u32)>, id| rows.get(&id).map_or(0, |r| r.0);
        let bases: HashMap<u32, (u32, u32)> = (0..t.base.row_count)
            .map(|r| {
                let mechanic = flags(&mechanics, t.base.u32(r, b_mechanic));
                (t.base.u32(r, b_id), (mechanic, flags(&valid, t.base.u32(r, b_valid))))
            })
            .collect();
        let s = |name| column(t.spell4, name);
        let (id, base_id, vertical) = (s("ID")?, s("spell4BaseIdBaseSpell")?, s("targetVerticalRange")?);
        let (caster_cc, target_cc) = (s("spell4CCConditionsIdCaster")?, s("spell4CCConditionsIdTarget")?);
        let (on_target, prerequisite) = (s("spell4ConditionsIdTarget")?, s("prerequisiteIdTargetCast")?);
        let runners = [
            (s("spell4RunnerId00")?, s("runnerTargetTypeEnum00")?, s("prerequisiteIdRunner00")?),
            (s("spell4RunnerId01")?, s("runnerTargetTypeEnum01")?, s("prerequisiteIdRunner01")?),
        ];
        let row = |r: usize| {
            let at = |c| t.spell4.u32(r, c);
            let (mechanic_flags, valid_targets) = bases.get(&at(base_id)).copied().unwrap_or_default();
            let of = |rows: &HashMap<u32, (u32, u32)>, c| rows.get(&at(c)).copied().unwrap_or_default();
            let rules = CastRules {
                vertical_range: t.spell4.f32(r, vertical),
                caster_cc: of(&cc, caster_cc),
                target_cc: of(&cc, target_cc),
                target_conditions: of(&conditions, on_target),
                target_prerequisite: at(prerequisite),
                mechanic_flags,
                valid_targets,
                runners: runners.map(|(i, k, p)| Runner { id: at(i), target_type: at(k), prerequisite: at(p) }),
            };
            (at(id), rules)
        };
        let rules = (0..t.spell4.row_count).map(row).collect();
        let n = |name| column(t.runners, name);
        let (id, sprite, rate) = (n("ID")?, n("spriteName")?, n("rate")?);
        let tint = [n("redTint")?, n("greenTint")?, n("blueTint")?, n("alphaTint")?];
        let art = |r: usize| RunnerArt {
            sprite: t.runners.str(r, sprite),
            tint: tint.map(|c| t.runners.f32(r, c)),
            rate: t.runners.f32(r, rate),
        };
        let runners = (0..t.runners.row_count).map(|r| (t.runners.u32(r, id), art(r))).collect();
        Ok(CastRuleTable { rules, runners })
    }

    /// The checks of `spell4_id`; one without a row asks for nothing.
    pub fn get(&self, spell4_id: u32) -> CastRules {
        self.rules.get(&spell4_id).cloned().unwrap_or(CastRules { vertical_range: -1.0, ..Default::default() })
    }

    pub fn runner_art(&self, id: u32) -> Option<&RunnerArt> {
        self.runners.get(&id)
    }

    /// Sets `spell4_id`'s checks (tests, tools).
    pub fn set(&mut self, spell4_id: u32, rules: CastRules) {
        self.rules.insert(spell4_id, rules);
    }

    /// Sets a prompt's art (tests, tools).
    pub fn set_runner_art(&mut self, id: u32, art: RunnerArt) {
        self.runners.insert(id, art);
    }
}

/// `FUN_1403b2c40`: the failure of a unit `in_state` some crowd control states against a `Spell4CCConditions` row, the
/// lowest state first: (`Cannot be`, `Must be`) as the caster's results or the target's. The results of the states up to
/// 4, 6 and 8 are read from the code, the others are the rows of `Spell4CastResult.tbl` with the state's name
/// **PROVISIONAL**.
pub fn cc_failure((mask, required): (u32, u32), caster: bool, in_state: impl Fn(u8) -> bool) -> Option<u16> {
    let state = (0..CC_RESULTS.len()).find(|&s| {
        let must = required >> s & 1 != 0;
        mask >> s & 1 != 0 && in_state(s as u8) != must
    })?;
    let (caster_cannot, caster_must, target_cannot, target_must) = CC_RESULTS[state];
    let must = required >> state & 1 != 0;
    Some(match (caster, must) {
        (true, false) => caster_cannot,
        (true, true) => caster_must,
        (false, false) => target_cannot,
        (false, true) => target_must,
    })
}

/// By `CCStates.tbl` id: the caster's `CannotBe` and `MustBe` result, then the target's.
const CC_RESULTS: [(u16, u16, u16, u16); 28] = [
    (73, 74, 122, 123),
    (75, 76, 124, 125),
    (77, 78, 126, 127),
    (79, 80, 128, 129),
    (81, 82, 130, 131),
    (200, 198, 201, 199),
    (85, 86, 134, 135),
    (204, 202, 205, 203),
    (158, 157, 161, 154),
    (159, 156, 160, 155),
    (159, 156, 160, 155),
    (208, 206, 209, 207),
    (212, 210, 213, 211),
    (216, 214, 217, 215),
    (220, 218, 221, 219),
    (224, 222, 225, 223),
    (228, 226, 229, 227),
    (232, 230, 233, 231),
    (236, 234, 237, 235),
    (240, 238, 241, 239),
    (244, 242, 245, 243),
    (248, 246, 249, 247),
    (260, 258, 261, 259),
    (266, 264, 267, 265),
    (271, 269, 272, 270),
    (292, 290, 293, 291),
    (297, 295, 298, 296),
    (302, 300, 303, 301),
];

/// The horizontal and vertical reach of a spell (`FUN_1407a17d0`, `FUN_1403b2240`): the failure of a target whose edge is
/// `distance` metres from the caster's edge and `height` above or below it.
pub fn range_failure(min: f32, max: f32, vertical: f32, distance: f32, height: f32) -> Option<u16> {
    if min > distance {
        return Some(TARGET_RANGE_MIN);
    }
    if distance > max {
        return Some(TARGET_RANGE_MAX);
    }
    (vertical > -1.0 && height > vertical).then_some(TARGET_RANGE_VERTICAL)
}

/// `FUN_1407a1750`: whether `now` meets a `casterInnateRequirementEval`: 0 to 4 are ==, >, >=, < and <= on the vital, 5
/// to 9 the same on its part of `max` in percent.
pub fn requirement_met(eval: u32, now: f32, max: f32, value: f32) -> bool {
    let now = if eval > 4 { now * 100.0 / max } else { now };
    match eval % 5 {
        _ if eval > 9 => false,
        0 => now == value,
        1 => now > value,
        2 => now >= value,
        3 => now < value,
        _ => now <= value,
    }
}

/// What the button of a spell the cast check refuses looks like (`FUN_1405c8130`). Its key is red whatever failed.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct RefusedLook {
    /// The icon is multiplied by 0.4.
    pub darkened: bool,
    /// How much of the icon's colour is left.
    pub saturation: f32,
}

impl RefusedLook {
    /// By the last failure the check listed: a cooldown (14 to 16) takes most of the colour and an item without charges
    /// (25) all of it; anything else darkens.
    pub fn of(last: u16) -> RefusedLook {
        match last {
            14..=16 => RefusedLook { darkened: false, saturation: 0.4 },
            25 => RefusedLook { darkened: false, saturation: 0.0 },
            _ => RefusedLook { darkened: true, saturation: 1.0 },
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_state_the_caster_must_not_be_in_refuses() {
        // Spell4CCConditions 4: stun, sleep, disarm and more, none of them wanted.
        let row = (0x0D0D_136B, 0);
        assert_eq!(cc_failure(row, true, |_| false), None);
        assert_eq!(cc_failure(row, true, |s| s == 0), Some(73));
        assert_eq!(cc_failure(row, false, |s| s == 8), Some(161));
        // It does not look at the root (2) or the silence (4).
        assert_eq!(cc_failure(row, true, |s| s == 2 || s == 4), None);
        assert_eq!(cc_failure((1 << 8, 1 << 8), false, |_| false), Some(154));
        assert_eq!(cc_failure((1 << 8, 1 << 8), false, |_| true), None);
    }

    #[test]
    fn the_reach_is_between_the_edges() {
        assert_eq!(range_failure(0.0, 25.0, -1.0, 25.0, 90.0), None);
        assert_eq!(range_failure(0.0, 25.0, -1.0, 25.1, 0.0), Some(TARGET_RANGE_MAX));
        assert_eq!(range_failure(5.0, 25.0, -1.0, 4.0, 0.0), Some(TARGET_RANGE_MIN));
        assert_eq!(range_failure(0.0, 25.0, 3.0, 10.0, 3.5), Some(TARGET_RANGE_VERTICAL));
    }

    #[test]
    fn a_requirement_compares_the_vital_or_its_percent() {
        // Rampage asks for 250 kinetic energy or more.
        assert!(!requirement_met(2, 249.0, 1000.0, 250.0));
        assert!(requirement_met(2, 250.0, 1000.0, 250.0));
        assert!(requirement_met(9, 30.0, 100.0, 30.0));
        assert!(!requirement_met(8, 30.0, 100.0, 30.0));
        assert!(!requirement_met(10, 1.0, 1.0, 1.0));
    }

    #[test]
    fn a_cooldown_greys_and_the_rest_darkens() {
        assert_eq!(RefusedLook::of(14), RefusedLook { darkened: false, saturation: 0.4 });
        assert_eq!(RefusedLook::of(25).saturation, 0.0);
        assert_eq!(RefusedLook::of(177), RefusedLook { darkened: true, saturation: 1.0 });
        assert!(RefusedLook::of(TARGET_RANGE_MAX).darkened);
    }
}
