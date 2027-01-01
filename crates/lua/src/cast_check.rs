//! What an action bar button knows of its spell beyond the timers (`spec/rules/action-bar-button.md` §6 to §8): the
//! cast check's failures of the caster's states, crowd control, costs and target ([`Units::shown_failure`]), the prompt
//! that glows over the icon ([`Units::prompt`]), an ability's charges (0x0914) and what flashes when a cooldown is over
//! or a cast is cut short ([`ShortcutEvents`]).

use std::collections::HashMap;

use openstar_rules::buff::FOREVER;
use openstar_rules::cast::SpellCast;
use openstar_rules::cast_rules::{self as rules, CastRules, RefusedLook, RunnerArt};
use openstar_rules::unit::prop;
use openstar_rules::CombatUnit;

use crate::action_bar::CastCheck;
use crate::cast::CastEffect;
use crate::combat_state::Cooldown;
use crate::targeting::PlayerMotion;
use crate::unit::{UnitState, Units};
use crate::vehicle::{KIND_MOUNT, KIND_TAXI};

/// Unit kinds: a creature, a player, a ghost.
const KIND_CREATURE: u32 = 0;
const KIND_PLAYER: u32 = 20;
const KIND_GHOST: u32 = 23;
const PET_KINDS: [u32; 3] = [24, 25, 27];

/// `GameFormula.tbl` 415: the `Spell4` ids of the sprints on foot, on a hoverboard, in a vehicle and on a mount
/// (`FUN_1403982a0`).
const SPRINT_FORMULA: u32 = 415;

/// Bits of `Spell4Conditions.conditionMask` and `conditionValue`, with the results of a caster that is and must not be,
/// and one that is not and must be, then the same of a target (`FUN_1403afb10`, `FUN_1403b2240`), in the order they are
/// asked in. **PROVISIONAL**: how a target moves is not looked at, so it passes.
type State = (u32, [u16; 4]);
const DEAD: State = (0x001, [57, 58, 106, 107]);
const IN_COMBAT: State = (0x002, [59, 60, 108, 109]);
const MOVING: State = (0x008, [63, 64, 112, 113]);
const SWIMMING: State = (0x100, [279, 280, 138, 139]);
const JUMPING: State = (0x200, [171, 170, 172, 173]);
const IN_STEALTH: State = (0x010, [65, 66, 114, 115]);
const FALLING: State = (0x004, [310, 309, 311, 312]);
const SPRINTING: State = (0x400, [314, 313, 315, 316]);

/// `GameFormula.tbl` 1173, `datafloat0`: how deep in the water a mount is still called, 1 m without the row
/// (`FUN_14039a040`).
const MOUNT_DEPTH_FORMULA: u32 = 1173;

/// The conditions a button's own check leaves out (the failure list's `+0x1c`, `FUN_1405c8ec0`): steering and riding.
/// A press gets the player off first, so the bar stays lit on a mount.
pub(crate) const SHOWN_IGNORES: u32 = 0x060;

/// The `Spell4CastResult` ids of a cast that did not end badly (`0x1405c8ab0`): done, at its last channel, removed, and
/// at its last phase.
const ENDED_WELL: [u16; 4] = [0, 7, 8, 185];

/// An ability's charges (`world + 0x6d98`), by `Spell4Base` id.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub(crate) struct Charges {
    /// Those left (`+0x04`).
    pub left: u32,
    /// When the next one started to come back (`+0x08`), on the client clock, and how long it takes.
    pub recharge: Option<(u32, u32)>,
}

/// What the buttons flash for, since they last asked ([`Units::take_shortcut_events`]).
#[derive(Debug, Default)]
pub(crate) struct ShortcutEvents {
    /// The global cooldown was over.
    pub ready: bool,
    /// The spell and group cooldowns that were (kinds 1 and 2).
    pub ended: Vec<Cooldown>,
    /// The spells of the player's casts that were cut short.
    pub interrupted: Vec<u32>,
    /// The shortcuts whose activation was refused, whose buttons shake (`+0x148`).
    pub refused: Vec<Shaken>,
}

/// A button whose shortcut was refused (`FUN_1405c9590`, `FUN_1405c97a0`, `FUN_1405c9b90`; not an ability's).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Shaken {
    /// A slot of a shortcut bar.
    Bar(u8, u8),
    /// A built-in.
    Builtin(i32),
    /// The button of a thing that offers this spell (0x0176).
    Context(u32),
}

/// What the buttons remember between two looks.
#[derive(Debug, Default)]
pub(crate) struct ShortcutMemory {
    running: Vec<Cooldown>,
    interrupted: Vec<u32>,
    refused: Vec<Shaken>,
}

impl Units {
    /// The vital and its maximum, as `FUN_1403b1780` reads them for a requirement; `None` for a vital not known here.
    pub(crate) fn vital(&self, u: &UnitState, vital: u32) -> Option<(f32, f32)> {
        Some(match vital {
            1 => (u.health as f32, u.max_health() as f32),
            3 => (u.shield as f32, u.max_shield() as f32),
            15 => (u.focus, u.props.get(prop::MAX_FOCUS)),
            _ => {
                let i = crate::unit_lib::vital_resource(vital)?;
                (*u.resources.get(i)?, u.props.get(*prop::RESOURCE_MAX.get(i)?))
            }
        })
    }

    /// What the player's character is doing, which some spells ask about.
    pub fn set_player_motion(&self, motion: PlayerMotion) {
        self.player_motion.set(motion);
    }

    /// Whether `unit` is in one of the states a `Spell4Conditions` row can ask about.
    fn is_in(&self, unit: u32, bit: u32) -> bool {
        let Some(u) = self.get(unit) else { return false };
        match bit {
            _ if bit == DEAD.0 => u.dead || u.kind == KIND_GHOST,
            _ if bit == IN_COMBAT.0 => u.in_combat,
            _ if bit == IN_STEALTH.0 => u.stealthed,
            _ if bit == MOVING.0 => self.player_moves(unit, |m| m.moving),
            _ if bit == SWIMMING.0 => self.player_moves(unit, |m| m.swimming),
            _ if bit == JUMPING.0 => self.player_moves(unit, |m| m.jumping),
            _ if bit == FALLING.0 => self.player_moves(unit, |m| m.in_air),
            _ => {
                // Asked of the unit the player controls alone.
                self.controlled_unit() == Some(unit)
                    && (0..4).any(|i| {
                        let sprint = self.formulas().int(SPRINT_FORMULA, i, 0);
                        sprint != 0 && self.has_spell(unit, sprint)
                    })
            }
        }
    }

    fn player_moves(&self, unit: u32, how: impl Fn(&PlayerMotion) -> bool) -> bool {
        self.controlled_unit() == Some(unit) && how(&self.player_motion.get())
    }

    /// The first of `states` that is not as a `Spell4Conditions` row wants it.
    fn state_failure(&self, unit: u32, row: (u32, u32), states: &[State], target: bool) -> Option<u16> {
        let (mask, value) = row;
        let of = usize::from(target) * 2;
        states.iter().filter(|(bit, _)| mask & bit != 0).find_map(|&(bit, results)| {
            let must = value & bit != 0;
            (self.is_in(unit, bit) != must).then_some(results[of + usize::from(must)])
        })
    }

    /// 279 for a mount's spell (one with an effect of type 36) of a player on foot in water that is over their feet by more
    /// than `GameFormula` 1173 (`0x14039a135`), before all else is asked. The press is not sent. **PROVISIONAL**: only the
    /// spells with a mount's tag are known here, not the nine others with such an effect.
    pub(crate) fn mount_in_water(&self, spell4_id: u32) -> Option<u16> {
        let depth = self.player_motion.get().depth;
        let deep = depth > 0.0 && depth > self.formulas().float(MOUNT_DEPTH_FORMULA, 0, 1.0);
        let refused = deep && self.mounts.effects.contains_key(&spell4_id) && self.player_ridden(&[KIND_MOUNT]).is_none();
        refused.then_some(SWIMMING.1[0])
    }

    /// The caster's states and crowd control (`FUN_1403afb10`): the first state that refuses, else the first crowd
    /// control that does. `ignored` are the conditions left out.
    pub(crate) fn caster_failure(&self, caster: u32, spell4_id: u32, spell: &SpellCast, ignored: u32) -> Option<u16> {
        let (mask, value) = self.spells.caster_conditions(spell);
        let row = (mask & !ignored, value);
        self.state_failure(caster, row, &[DEAD, IN_COMBAT, MOVING], false)
            .or_else(|| self.riding_failure(spell, ignored).filter(|_| self.player() == Some(caster)))
            .or_else(|| self.state_failure(caster, row, &[SWIMMING, JUMPING, IN_STEALTH, FALLING, SPRINTING], false))
            .or_else(|| {
                let cc = self.spells.cast_rules.get(spell4_id).caster_cc;
                rules::cc_failure(cc, true, |state| self.in_cc_state(caster, state))
            })
    }

    /// `FUN_1403b1780`: the first vital that is not as `casterInnateRequirement0/1` asks. A spell with `propertyFlags` bit
    /// 2 may meet its caster prerequisite instead.
    pub(crate) fn requirement_failure(&self, caster: u32, spell: &SpellCast) -> Option<u16> {
        let u = self.get(caster)?;
        let failed = spell.innate_requirements.iter().filter(|r| r.0 != 0).find_map(|&(vital, value, eval)| {
            let (now, max) = self.vital(&u, vital)?;
            (!rules::requirement_met(eval, now, max, value as f32)).then(|| crate::action_bar::vital_failure(vital))
        })?;
        let instead = spell.caster_prerequisite != 0
            && spell.property_flags & 0x4 != 0
            && self.check_prerequisite(caster, spell.caster_prerequisite) == Some(true);
        (!instead).then_some(failed)
    }

    /// 169 for a spell that wants a weapon worn (`Spell4Base.weaponSlot` 1) without one in the weapon's slot
    /// (`FUN_1403ac780`); a `weaponSlot` of 2 is never let through (`0x1403b07a0` on).
    pub(crate) fn weapon_failure(&self, spell4_id: u32) -> Option<u16> {
        const WEAPON: u32 = 16;
        let refused = match self.spells.cast_rules.get(spell4_id).weapon_slot {
            rules::WEAPON_WORN => self.item_at(crate::item::EQUIPPED_LOCATION, WEAPON).is_none(),
            2 => true,
            _ => false,
        };
        refused.then_some(rules::NO_WEAPON)
    }

    /// What of the target refuses `spell4_id` on its button (`FUN_1403ae8c0`, `FUN_1403b0880`, `FUN_1403b2240`), the last
    /// failure the client lists. `target` is the unit the cast names, 0 for none.
    ///
    /// **PROVISIONAL**, not looked at: the line of sight and the spell's angle, the target's group and duels between
    /// players. Whether a cast on its own caster asks if they are invulnerable was not
    /// read, so it is asked of another unit only.
    fn target_failure(&self, caster: u32, target: u32, spell4_id: u32, rules: &CastRules) -> Option<u16> {
        let spell = self.spells.get(spell4_id)?;
        // A cast round its caster: its telegraph finds its targets, so none of them can be missing or too far.
        let round_caster = spell.is_self();
        let needs = rules.mechanic_flags & rules::MECHANIC_NEEDS_TARGET != 0;
        if caster == target && !round_caster && rules.mechanic_flags & rules::MECHANIC_ON_CASTER == 0 {
            return Some(rules::TARGET_IS_CASTER);
        }
        if needs && round_caster && self.current_target() == 0 {
            return Some(rules::CASTER_MUST_HAVE_TARGET);
        }
        if self.get(target).is_some() && rules.valid_targets & rules::VALID_ONLY_PARTY != 0 && !self.same_party(caster, target) {
            return Some(rules::TARGET_MUST_BE_PARTY);
        }
        if matches!(spell.target_type, 4 | 7 | 8) {
            return self.place_failure(spell4_id, caster);
        }
        self.get(target)?;
        if caster != target && self.cannot_be_target(target) {
            return Some(rules::TARGET_INVULNERABLE);
        }
        let states = [DEAD, IN_COMBAT, IN_STEALTH];
        let state = self.state_failure(target, rules.target_conditions, &states, true);
        let cc = || rules::cc_failure(rules.target_cc, false, |state| self.in_cc_state(target, state));
        if let Some(f) = state.or_else(cc) {
            return Some(f);
        }
        let reached = if caster == target {
            if !needs {
                return None;
            }
            self.current_target()
        } else {
            let kind = self.get(target).map_or(0, |u| u.kind);
            if PET_KINDS.contains(&kind) && rules.valid_targets & rules::VALID_NOT_PETS != 0 {
                return Some(rules::TARGET_CANNOT_BE_PET);
            }
            let player = kind == KIND_PLAYER;
            if player && rules.valid_targets & rules::VALID_NOT_PLAYERS != 0 {
                return Some(rules::TARGET_CANNOT_BE_PLAYER);
            }
            if !player && rules.valid_targets & rules::VALID_ONLY_PLAYERS != 0 {
                return Some(rules::TARGET_CANNOT_BE_NPC);
            }
            target
        };
        let (distance, height) = self.edges_between(caster, reached)?;
        rules::range_failure(spell.min_range, spell.max_range, rules.vertical_range, distance, height)
    }

    /// The first test of `FUN_1403b2240`: a unit is invulnerable (`+0x528`, 0x08F4) or on a taxi.
    fn cannot_be_target(&self, unit: u32) -> bool {
        self.get(unit).is_some_and(|u| {
            u.immunities[rules::INVULNERABLE] != 0 || self.get(u.riding.0).is_some_and(|ride| ride.kind == KIND_TAXI)
        })
    }

    /// `FUN_1403b43f0`: 92 while the unit a cast of `spell4_id` names is immune to it. **PROVISIONAL**: where the client asks
    /// it was not read, so it is listed for the button and does not stop a press, which the server then answers.
    fn immunity_failure(&self, spell4_id: u32) -> Option<u16> {
        let target = self.cast_target(spell4_id);
        let target = self.get(target).filter(|_| Some(target) != self.player())?;
        self.spells.cast_rules.get(spell4_id).immunity_failure(&target.immunities)
    }

    /// `FUN_1403ad540`: whether the unit a cast of `spell4_id` names is of the wrong side. Not built: the
    /// harvest node `FUN_140466b90` refuses, which answers 181 before it (`spec/rules/ability-queue.md`).
    pub(crate) fn faction_failure(&self, spell4_id: u32) -> Option<u16> {
        self.side_failure(self.player()?, self.cast_target(spell4_id), spell4_id)
    }

    /// The same of `caster` and `target`.
    fn side_failure(&self, caster: u32, target: u32, spell4_id: u32) -> Option<u16> {
        self.get(target).filter(|_| target != caster)?;
        let checks = self.spells.cast_rules.get(spell4_id);
        checks.faction_failure(self.disposition(caster, target), self.same_party(caster, target))
    }

    /// The check of a cast that is about to be sent (`FUN_1403988d0`): whether the server queues it, or the first failure
    /// and the unit the spell is asked about, which a cast refused for its range (105) is walked to. `check` is what the
    /// [cast check](Units::cast_check) says.
    ///
    /// With `player.moveToTargetOnSelfAOE` on, a harmful spell round its caster (`targetType` 2) is first asked of the
    /// unit they have targeted, for its range. A failure for riding gives way to any other.
    pub(crate) fn sent_check(&self, spell4_id: u32, check: &CastCheck) -> Result<bool, (u16, u32)> {
        let (Some(spell), Some(player)) = (self.spells.get(spell4_id), self.player()) else { return Ok(check.queued) };
        let (rules, aimed) = (self.spells.cast_rules.get(spell4_id), self.current_target());
        let harmful = spell.target_type == 2 && rules.mechanic_flags & rules::MECHANIC_HELPFUL == 0;
        if harmful && self.walk_settings.get().on_self_aoe && self.get(aimed).is_some() && check.failures.is_empty() {
            let failure = self.target_failure(player, aimed, spell4_id, &rules);
            if failure == Some(rules::TARGET_RANGE_MAX) {
                return Err((rules::TARGET_RANGE_MAX, aimed));
            }
        }
        let target = self.cast_target(spell4_id);
        let all = check.failures.iter().copied().chain(self.target_failure(player, target, spell4_id, &rules));
        let riding = self.riding_failure(spell, 0);
        let mut all = all.peekable();
        let Some(&first) = all.peek() else { return Ok(check.queued) };
        let other = all.find(|&f| Some(f) != riding).filter(|_| Some(first) == riding);
        Err((other.unwrap_or(first), target))
    }

    /// The check of a cast by a unit that is not the player (`FUN_14039ac90` and, for the button, `FUN_1405c8ec0` with its
    /// shortcut's caster): what the player's has, of the caster, but for what only a player has, which is the charges, the
    /// weapon and what they ride. The client asks nothing of a pet before its cast.
    ///
    /// **PROVISIONAL**: the client has cooldowns for every unit (`unit + 0x1608`), but 0x0804 names none; they are taken to
    /// be the player's.
    pub(crate) fn others_check(&self, caster: u32, spell4_id: u32, queue_max_ms: u32) -> CastCheck {
        let Some(spell) = self.spells.get(spell4_id) else { return CastCheck::default() };
        let target = self.bar_target(caster, spell4_id);
        let refused = |reason| CastCheck { failures: vec![reason], queued: false };
        if matches!(spell.target_type, 1 | 3 | 5 | 8) && target == 0 {
            return refused(rules::NO_TARGET);
        }
        if let Some(reason) = self.side_failure(caster, target, spell4_id) {
            return refused(reason);
        }
        let checks = self.spells.cast_rules.get(spell4_id);
        let timers = self.timers_check(spell4_id, queue_max_ms);
        let failures = self
            .caster_failure(caster, spell4_id, spell, SHOWN_IGNORES)
            .into_iter()
            .chain(timers.failures)
            .chain(self.requirement_failure(caster, spell))
            .chain(self.unpaid_cost(caster, spell4_id))
            .chain(self.target_failure(caster, target, spell4_id, &checks))
            .chain(self.caster_prerequisite_failure(caster, target, spell))
            .chain(self.target_prerequisite_failure(caster, target, &checks));
        CastCheck { failures: failures.collect(), queued: timers.queued }
    }

    /// 281 while `Spell4.prerequisiteIdTargetCast` does not hold for `target`.
    fn target_prerequisite_failure(&self, caster: u32, target: u32, checks: &CastRules) -> Option<u16> {
        let id = Some(checks.target_prerequisite).filter(|&id| id != 0 && target != 0)?;
        (self.check_prerequisite_about(target, caster, id) == Some(false)).then_some(PREREQ_TARGET_CAST)
    }

    /// The last failure the check of a button lists for `spell4_id` (`FUN_1405c8ec0`, `FUN_14039a040` without a cast), by
    /// which it is drawn ([`RefusedLook`]); `None` while it can be used.
    pub(crate) fn shown_failure(&self, spell4_id: u32, queue_max_ms: u32) -> Option<u16> {
        // What stops a press is tested after the caster, or alone.
        self.press_failure(spell4_id)
            .or_else(|| self.immunity_failure(spell4_id))
            .or_else(|| self.caster_failures(spell4_id, queue_max_ms, SHOWN_IGNORES).failures.last().copied())
    }

    /// What stops a press of `spell4_id` (`FUN_1405c9900`, `spec/rules/ability-queue.md` §3.1): the answer of the check that
    /// lists every failure, which is only one of the charges, the target or a prerequisite. The caster's states, cooldowns
    /// and costs are listed, for the button, and the press goes out all the same.
    pub(crate) fn press_failure(&self, spell4_id: u32) -> Option<u16> {
        let (spell, player) = (self.spells.get(spell4_id)?, self.player()?);
        if let Some(f) = self.mount_in_water(spell4_id) {
            return Some(f);
        }
        if self.out_of_charges(spell) {
            return Some(rules::NO_CHARGES);
        }
        if let Some(f) = self.faction_failure(spell4_id) {
            return Some(f);
        }
        let target = self.cast_target(spell4_id);
        if matches!(spell.target_type, 1 | 3 | 5 | 8) && target == 0 && self.current_target() == 0 {
            return Some(rules::NO_TARGET);
        }
        let checks = self.spells.cast_rules.get(spell4_id);
        self.target_failure(player, target, spell4_id, &checks)
            .or_else(|| self.caster_prerequisite_failure(player, target, spell))
            .or_else(|| self.target_prerequisite_failure(player, target, &checks))
    }

    /// `FUN_1403ace00`: 151 while `Spell4.prerequisiteIdCasterCast` does not hold. A spell with a vital requirement and
    /// `propertyFlags` bit 2 has it asked there. One that needs a condition not built counts as met.
    pub(crate) fn caster_prerequisite_failure(&self, caster: u32, target: u32, spell: &SpellCast) -> Option<u16> {
        let id = spell.caster_prerequisite;
        let asked = spell.innate_requirements.iter().any(|r| r.0 != 0) && spell.property_flags & 0x4 != 0;
        if id == 0 || asked {
            return None;
        }
        let met = match target {
            0 => self.check_prerequisite(caster, id),
            target => self.check_prerequisite_about(caster, target, id),
        };
        (met == Some(false)).then_some(PREREQ_CASTER_CAST)
    }

    /// The prompt over the icon of `spell4_id` (`FUN_1405c8600`): the first of its two runners whose prerequisite holds
    /// for the player or, with `runnerTargetTypeEnum` 1, for the spell's target, which must be a creature. The caller
    /// asks only for a spell the check lets through. A prerequisite that needs a condition not built shows nothing.
    pub(crate) fn prompt(&self, spell4_id: u32) -> Option<&RunnerArt> {
        let player = self.player()?;
        for runner in self.spells.cast_rules.get(spell4_id).runners.iter().filter(|r| r.id != 0) {
            let unit = match runner.target_type {
                0 => player,
                1 => {
                    let target = self.cast_target(spell4_id);
                    if self.get(target).is_none_or(|u| u.kind != KIND_CREATURE) {
                        return None;
                    }
                    target
                }
                _ => continue,
            };
            if self.check_prerequisite(unit, runner.prerequisite) == Some(true) {
                return self.spells.cast_rules.runner_art(runner.id);
            }
        }
        None
    }

    /// 0x0914 (`FUN_1405a6c90`): the charges of the ability with `base_id`, no more than it can have; its recharge starts
    /// when there are fewer and none runs, anew when one came back, and stops at the most.
    pub(crate) fn set_charges(&self, base_id: u32, left: u32) {
        let Some((most, recharge_ms)) = self.charge_record(base_id) else { return };
        let clock = self.clock();
        let mut all = self.charges.borrow_mut();
        let c = all.entry(base_id).or_default();
        let left = left.min(most);
        if left > c.left {
            c.recharge = None;
        }
        c.left = left;
        c.recharge = if left < most { c.recharge.or(Some((clock, recharge_ms))) } else { None };
    }

    /// The charges more the ability with `base_id` can have (`FUN_1405a76a0`, `world + 0x6db8`): those the effects of type 90 on
    /// the player give it, each until it ends. One without a length stays while its cast does.
    pub(crate) fn bonus_charges(&self, base_id: u32) -> u32 {
        let (Some(player), clock, casts) = (self.player(), self.clock(), self.casts.borrow()) else { return 0 };
        let on_player = casts.values().flat_map(|c| &c.targets).filter(|t| t.unit == player).flat_map(|t| &t.effects);
        let lasts = |e: &CastEffect| matches!(e.end_ms, 0 | FOREVER) || clock.wrapping_sub(e.started_ms) < e.end_ms;
        let of_ability = |e: &CastEffect| self.effect_timings.bonus_charges(e.effect_id).filter(|b| b.0 == base_id);
        on_player.filter(|e| lasts(e)).filter_map(of_ability).map(|(_, more)| more).sum()
    }

    /// The most charges the ability with `base_id` has at its current tier, the [bonus](Units::bonus_charges) with it, and
    /// its recharge in ms, with the player's cooldown modifier; `None` for one without any. **PROVISIONAL**: an ability
    /// whose own count is 0 gets none from a bonus; whether the client has a charge record for one was not read.
    fn charge_record(&self, base_id: u32) -> Option<(u32, u32)> {
        let spell4_id = self.ability_at_tier(base_id)?.1;
        let [most, recharge_ms, _] = self.spells.get(spell4_id)?.charges;
        let modifier = self.get(self.player()?)?.props.get(prop::COOLDOWN_REDUCTION_MODIFIER);
        (most != 0).then(|| (most + self.bonus_charges(base_id), (recharge_ms as f32 * modifier) as u32))
    }

    /// The charges left of `spell`'s ability, the most it has, and the part of the recharge that is left (`FUN_1405a6f40`).
    pub(crate) fn shown_charges(&self, spell: &SpellCast) -> Option<(u32, u32, f32)> {
        let (most, _) = self.charge_record(spell.base_id)?;
        let c = self.charges.borrow().get(&spell.base_id).copied().unwrap_or_default();
        let recharge = c.recharge.filter(|&(_, whole)| whole != 0).map_or(0.0, |(started, whole)| {
            whole.saturating_sub(self.clock().wrapping_sub(started)) as f32 / whole as f32
        });
        Some((c.left, most, recharge))
    }

    /// The charges left the server told of the ability with `base_id`, and the part of its recharge that is left.
    pub(crate) fn charges_told(&self, base_id: u32) -> Option<(u32, f32)> {
        let left = self.charges.borrow().get(&base_id)?.left;
        let spell = self.spells.get(self.ability_at_tier(base_id)?.1)?;
        Some((left, self.shown_charges(spell)?.2))
    }

    /// `FUN_1405a7020` and `FUN_1405a6c30`: an ability that has charges has none left. The check then lists nothing else.
    pub(crate) fn out_of_charges(&self, spell: &SpellCast) -> bool {
        self.shown_charges(spell).is_some_and(|(left, _, _)| left == 0)
    }

    /// A cast of the player's that ended with `reason`: the button flashes for one cut short.
    pub(crate) fn note_cast_end(&self, spell4_id: u32, reason: u16) {
        if !ENDED_WELL.contains(&reason) {
            self.shortcuts.borrow_mut().interrupted.push(spell4_id);
        }
    }

    /// The button of `shortcut` shakes.
    pub(crate) fn shake(&self, shortcut: Shaken) {
        self.shortcuts.borrow_mut().refused.push(shortcut);
    }

    /// What happened to the cooldowns and casts since the last call (`0x1405c8950`, `0x1405c8ab0`).
    ///
    /// **PROVISIONAL**: the client hears of a cooldown by an event that does not say here whether it began or ended; the
    /// check that no *other* one of the spell runs, and the names of the art, say it ended.
    pub(crate) fn take_shortcut_events(&self) -> ShortcutEvents {
        let now = self.cooldowns();
        let mut memory = self.shortcuts.borrow_mut();
        let runs = |c: &Cooldown| now.iter().any(|n| n.kind == c.kind && n.cooldown_id == c.cooldown_id);
        let ended: Vec<Cooldown> = memory.running.iter().filter(|c| !runs(c)).copied().collect();
        let ready = ended.iter().any(|c| c.kind == 0) && !now.iter().any(|c| c.kind == 0);
        memory.running = now;
        ShortcutEvents {
            ready,
            ended: ended.into_iter().filter(|c| c.kind != 0).collect(),
            interrupted: std::mem::take(&mut memory.interrupted),
            refused: std::mem::take(&mut memory.refused),
        }
    }

    /// Whether `events` end the last cooldown that held `spell4_id` back (`FUN_14046a690`): its own or one of its groups,
    /// with neither the global one nor another of it still running.
    pub(crate) fn off_cooldown(&self, spell4_id: u32, events: &ShortcutEvents) -> bool {
        let Some(spell) = self.spells.get(spell4_id) else { return false };
        let of = |c: &Cooldown| match c.kind {
            1 => c.cooldown_id == spell4_id,
            2 => c.cooldown_id != 0 && spell.cooldown_ids.contains(&c.cooldown_id),
            _ => false,
        };
        events.ended.iter().any(of) && !self.cooldowns().iter().any(|c| c.kind == 0 || c.spell4_id == spell4_id || of(c))
    }

    /// How the button of a spell refused with `failure` is drawn.
    pub(crate) fn refused_look(failure: Option<u16>) -> RefusedLook {
        failure.map_or(RefusedLook { darkened: false, saturation: 1.0 }, RefusedLook::of)
    }
}

/// `Spell4CastResult.tbl` 151 and 281, `Prereq_CasterCast` and `Prereq_TargetCast`.
const PREREQ_CASTER_CAST: u16 = 151;
const PREREQ_TARGET_CAST: u16 = 281;

/// The abilities' charges by `Spell4Base` id.
pub(crate) type ChargeMap = HashMap<u32, Charges>;
