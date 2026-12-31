//! `Prerequisite.tbl` and the part of the client's prerequisite checker (`FUN_1404a1ca0`, one entry
//! `FUN_1404a2100`) built so far. [`Units::check_entry`] has a rule per `prerequisiteTypeId`, which
//! `spec/rules/prerequisites.md` §2 lists with those not built. A type not built is unknown, and so is a
//! prerequisite that needs one; the types the client itself has no check for ([`never_passes`]) fail.
//!
//! Nothing is kept: each check reads the state as it is, so what follows a prerequisite follows its state as often as
//! it asks (the units' activation rows after every message, the communicator on its scans).
//!
//! The checker's context ([`Context`]) carries the unit, the unit it is about (`+0x08`: the creature whose activation is
//! asked, [`Units::check_prerequisite_about`]) and a level the caller asks about (`+0x2c`), which only types 224 and
//! 225 read ([`Units::check_prerequisite_at`]).

use std::collections::HashMap;

use openstar_rules::CombatUnit;

use crate::unit::Units;

/// A `Prerequisite.tbl` row.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct PrerequisiteRow {
    /// `flags`: bit 0 makes the entries OR, else they AND.
    pub flags: u32,
    /// `prerequisiteTypeId0..2`, `prerequisiteComparisonId0..2`, `objectId0..2`, `value0..2`.
    pub entries: [PrerequisiteEntry; 3],
}

/// One condition of a prerequisite.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct PrerequisiteEntry {
    pub kind: u32,
    pub comparison: u32,
    pub object: u32,
    pub value: u32,
}

/// `GameFormula.tbl` row 942: `dataint0` is the first level that grants AMP power (type 225, `FUN_14049f010`; 6
/// without the row).
pub const AMP_POWER_LEVEL_FORMULA: u32 = 942;

/// `Prerequisite.tbl` by `ID`.
pub type Prerequisites = HashMap<u32, PrerequisiteRow>;

/// `FUN_1404a2090`: `actual` against `value` by comparison 1 `==`, 2 `!=`, 3 `>`, 4 `>=`, 5 `<`, 6 `<=`; any
/// other comparison fails.
pub fn compare(comparison: u32, actual: u32, value: u32) -> bool {
    match comparison {
        1 => actual == value,
        2 => actual != value,
        3 => actual > value,
        4 => actual >= value,
        5 => actual < value,
        6 => actual <= value,
        _ => false,
    }
}

/// The checks that only know comparison 1 (`holds`) and 2 (not `holds`); any other fails.
fn equality(comparison: u32, holds: bool) -> bool {
    match comparison {
        1 => holds,
        2 => !holds,
        _ => false,
    }
}

/// The unit kind of a player.
const KIND_PLAYER: u32 = 20;
/// The unit kind of a ghost.
const KIND_GHOST: u32 = 23;

/// The item masks (`FUN_1403ac590`, `FUN_1403ac840`) of types 13 (worn), 14 and 51, and 246.
const ITEMS_WORN: u32 = 0x1;
const ITEMS_HELD: u32 = 0x303;
const ITEMS_ANYWHERE: u32 = 0x707;

/// The types the client's checker fails whatever the comparison: those `FUN_1404a2100` has no case for, and those whose
/// check is the stub `0x140001ba0` (returns 0), which only the server can tell.
pub fn never_passes(kind: u32) -> bool {
    matches!(
        kind,
        // No case (`0x1404a4817`).
        17 | 21 | 32 | 45 | 57 | 58 | 72 | 75 | 132 | 144 | 156..=158 | 161 | 165 | 181 | 202 | 247 | 249 | 257 | 258
            | 274 | 282 | 284 | 296..
            // The stub.
            | 27 | 29 | 30 | 46..=49 | 76 | 96..=101 | 126 | 127 | 142 | 147 | 153 | 154 | 163 | 164 | 166..=169 | 180
            | 189 | 192 | 193 | 203 | 222 | 242 | 243 | 259 | 271 | 272 | 276..=278 | 283 | 285 | 294
    )
}

/// What a prerequisite is asked about.
#[derive(Debug, Clone, Copy)]
struct Context {
    /// `+0x00`.
    unit: u32,
    /// `+0x08`: the other unit, none for most callers.
    about: Option<u32>,
    /// `+0x2c`.
    level: Option<u32>,
}

/// `FUN_1404a2010`: [`compare`] for floats.
fn compare_f32(comparison: u32, actual: f32, value: f32) -> bool {
    match comparison {
        1 => actual == value,
        2 => actual != value,
        3 => actual > value,
        4 => actual >= value,
        5 => actual < value,
        6 => actual <= value,
        _ => false,
    }
}

impl Units {
    /// Sets `Prerequisite.tbl`.
    pub fn with_prerequisites(mut self, rows: Prerequisites) -> Units {
        self.prerequisites = rows;
        self
    }

    /// Sets the prerequisites' failure texts (`Prerequisite.localizedTextIdFailure`, row `+0x38`) by id.
    pub fn with_prerequisite_failure_texts(mut self, texts: HashMap<u32, String>) -> Units {
        self.prerequisite_failures = texts;
        self
    }

    /// The failure text of prerequisite `id` (`FUN_1402259c0`, then `FUN_14034bdd0` on the row's `+0x38` when it is
    /// non-zero); empty for an unknown row, a row without one, or with the texts not loaded. **PROVISIONAL**: the
    /// row's `+0x38` is taken to be `localizedTextIdFailure`.
    pub fn prerequisite_failure_text(&self, id: u32) -> &str {
        self.prerequisite_failures.get(&id).map_or("", String::as_str)
    }

    /// `FUN_1404a1ca0(checker, unit, id)` for the unit `unit`: `None` when it needs a condition not built here. An
    /// unknown id fails, as in the client.
    pub fn check_prerequisite(&self, unit: u32, id: u32) -> Option<bool> {
        self.check(&Context { unit, about: None, level: None }, id, 0)
    }

    /// [`Units::check_prerequisite`] with the unit it is about in the checker's context (`+0x08`): the creature whose
    /// activation or model state is asked (`FUN_14046c4d0`, `FUN_14046c580`, `FUN_14046c700`), while `unit` is the
    /// local player.
    pub fn check_prerequisite_about(&self, unit: u32, about: u32, id: u32) -> Option<bool> {
        self.check(&Context { unit, about: Some(about), level: None }, id, 0)
    }

    /// [`Units::check_prerequisite`] with the level the caller asks about in the checker's context (`+0x2c`), as
    /// `FUN_1404af7d0` sets it.
    pub fn check_prerequisite_at(&self, unit: u32, level: u32, id: u32) -> Option<bool> {
        self.check(&Context { unit, about: None, level: Some(level) }, id, 0)
    }

    fn check(&self, ctx: &Context, id: u32, depth: u32) -> Option<bool> {
        let Some(row) = self.prerequisites.get(&id) else { return Some(false) };
        let all = row.flags & 1 == 0;
        // The entries stop at the first empty one; AND stops at a failure, OR at a pass.
        // An entry with a condition not built here leaves the answer open only when no other entry settles it.
        let mut open = false;
        for e in row.entries.iter().take_while(|e| e.kind != 0) {
            match self.check_entry(ctx, e, depth) {
                Some(pass) if pass != all => return Some(pass),
                Some(_) => {}
                None => open = true,
            }
        }
        (!open).then_some(all)
    }

    /// `FUN_1404a2100`.
    fn check_entry(&self, ctx: &Context, e: &PrerequisiteEntry, depth: u32) -> Option<bool> {
        let (unit, asked) = (ctx.unit, ctx.level);
        if never_passes(e.kind) {
            return Some(false);
        }
        match e.kind {
            // The unit's level (`unit + 0x3c`, else `+ 0x38`); no unit fails.
            1 => Some(self.get(unit).is_some_and(|u| compare(e.comparison, u.level, e.value))),
            // FUN_14049c560 (`+0x40`): the class (`unit + 0xdc`) of the unit, or of the local player without one.
            3 => {
                let class = self.get(unit).or_else(|| self.get(self.player()?)).map_or(23, |u| u.class_id);
                Some(equality(e.comparison, class == e.value))
            }
            // Another prerequisite (`objectId`), negated by comparison 2.
            11 if depth < 16 => {
                let pass = self.check(ctx, e.object, depth + 1)?;
                Some(if e.comparison == 2 { !pass } else { pass })
            }
            // FUN_14049c800 (`+0x80`): whether the unit is dead (`+0x250`) or a ghost, as 0 or 1, is `value`.
            // **PROVISIONAL**: its `+0x254`, which counts as dead too, is not read; no unit fails (the client reads it
            // without asking).
            12 => Some(self.get(unit).is_some_and(|u| {
                equality(e.comparison, u32::from(u.dead || u.kind == KIND_GHOST) == e.value)
            })),
            // FUN_14049cbb0 (`+0xe0`) and FUN_14049ccc0 (`+0xe8`): the unit rides any vehicle, or a mount (kind 7), which is
            // creature `objectId` unless that is 0, in its seat `value` (`unit + 0xc8`) unless that is -1.
            83 | 84 => {
                let (vehicle, _, seat) = self.get(unit).map_or((0, 0, 0), |u| u.riding);
                let rides = self.get(vehicle).filter(|_| vehicle != 0).is_some_and(|v| {
                    let kind = v.kind == crate::vehicle::KIND_MOUNT || (e.kind == 83 && matches!(v.kind, 3 | 9));
                    kind && (e.object == 0 || v.creature_id == e.object) && (e.value == u32::MAX || seat == e.value)
                });
                Some(equality(e.comparison, rides))
            }
            // FUN_14049c4e0 (`+0x30`) and FUN_14049c5e0 (`+0x50`): the local player's race (`unit + 0xd8`, 17 without
            // one) and sex (`unit + 0x34`, 3 without one), whatever the unit.
            2 => Some(equality(e.comparison, self.local_player().map_or(17, |p| p.race) == e.value)),
            10 => Some(equality(e.comparison, self.local_player().map_or(3, |p| p.sex) == e.value)),
            // FUN_14049c620 (`+0x58`): the faction the unit's faction object (`unit + 0x118`) holds, 0 without one.
            4 => Some(self.get(unit).is_some_and(|u| equality(e.comparison, u.faction == e.value))),
            // FUN_14049f690 (`+0x418`): the quest's state (`FUN_1405fbc40`), 4 to 7 counting as 0, is `value`.
            6 => {
                let state = match self.quest_state(e.object) {
                    4..=7 => 0,
                    s => s,
                };
                Some(equality(e.comparison, state == e.value))
            }
            // FUN_14049f770 (`+0x428`): whether the achievement's entry has a completion time (`+0x20`), as 0 or 1, is
            // `value`.
            7 => {
                let done = self.achievements.borrow().progress.get(&e.object).is_some_and(|r| r.value_c != 0);
                Some(equality(e.comparison, u32::from(done) == e.value))
            }
            // FUN_14049f810 (`+0x430`, `FUN_140642a00`): the achievement's progress bit `value` of its two words.
            // **PROVISIONAL**: they (`+0x14`, `+0x18`) are taken as the record's first two values.
            201 => {
                let bits = |r: &openstar_wire::AchievementRecord| u64::from(r.value_a) | u64::from(r.value_b) << 32;
                let set = self
                    .achievements
                    .borrow()
                    .progress
                    .get(&e.object)
                    .is_some_and(|r| bits(r).checked_shr(e.value).is_some_and(|b| b & 1 != 0));
                Some(equality(e.comparison, set))
            }
            // FUN_14049d1c0 (`+0x120`), FUN_14049d200 (`+0x128`) and FUN_14049d240 (`+0x130`): the local player has item
            // `value` (`FUN_1403ac590`), worn, worn or carried, or anywhere; the unit is not read.
            13 => Some(equality(e.comparison, self.item_count(ITEMS_WORN, e.value) != 0)),
            14 => Some(equality(e.comparison, self.item_count(ITEMS_HELD, e.value) != 0)),
            246 => Some(equality(e.comparison, self.item_count(ITEMS_ANYWHERE, e.value) != 0)),
            // FUN_14049d280 (`+0x138`): how many of item `objectId` it wears and carries (`FUN_1403ac840`).
            51 => Some(compare(e.comparison, self.item_count(ITEMS_HELD, e.object), e.value)),
            // FUN_1404a4ec0: the unit holds a target node (`unit + 0x15c8`) of a cast of spell `value`, that is, the
            // spell is on it; no unit fails.
            15 => Some(self.spell_on(Some(unit), e)),
            // 0x1404a2b5a: a spell on the unit is in spell group `objectId`; no unit fails.
            129 => Some(self.get(unit).is_some() && {
                let casts = self.casts.borrow();
                let mut on_unit = casts.values().filter(|c| c.targets.iter().any(|t| t.unit == unit));
                equality(e.comparison, on_unit.any(|c| self.spells.cast_rules.in_group(c.spell4_id, e.object)))
            }),
            // FUN_1404a4fe0: an effect of `Spell4Effects` row `objectId` is on the unit (`unit + 0x15d0`); no unit fails.
            // **PROVISIONAL**: the effect's vtable `+0x30` is taken to give the row's id, as the objects are such ids.
            102 => Some(self.get(unit).is_some() && {
                let casts = self.casts.borrow();
                let mut effects = casts.values().flat_map(|c| &c.targets).filter(|t| t.unit == unit).flat_map(|t| &t.effects);
                equality(e.comparison, effects.any(|x| x.effect_id == e.object))
            }),
            // FUN_14049d820: the player's ability with the base of spell `objectId` is at that spell's tier or above. A
            // spell not known fails whatever the comparison, and so does another unit.
            // **PROVISIONAL**: a path ability's own tier (`FUN_1403bad30`) is not told apart.
            233 => Some(self.player() == Some(unit) && self.spells.get(e.object).is_some_and(|wanted| {
                let tier = self.ability_at_tier(wanted.base_id).and_then(|(_, now)| Some(self.spells.get(now)?.tier));
                tier.is_some_and(|tier| equality(e.comparison, tier >= wanted.tier))
            })),
            // The same of both units (`0x1404a2a79`), each by the comparison.
            279 => Some(self.spell_on(Some(unit), e) && self.spell_on(ctx.about, e)),
            // FUN_1404a4f60: the stacks (`node + 0x50`) of spell `objectId` on the unit.
            59 => Some(self.stacks_on(Some(unit), e)),
            // The same of both units (`0x1404a2ab4`).
            280 => Some(self.stacks_on(Some(unit), e) && self.stacks_on(ctx.about, e)),
            // FUN_1404699f0 and FUN_14046a110: the spells and the stacks (types 15 and 59) that the other unit cast
            // (`cast + 0x154`). Without that unit only comparison 2 passes; no unit fails.
            50 | 60 => Some(self.get(unit).is_some() && match ctx.about {
                None => e.comparison == 2,
                Some(caster) => {
                    let spell = if e.kind == 50 { e.value } else { e.object };
                    let nodes = self.spell_nodes(Some(unit), Some(caster), spell).unwrap_or_default();
                    match e.kind {
                        50 => equality(e.comparison, !nodes.is_empty()),
                        _ => compare(e.comparison, nodes.iter().sum(), e.value),
                    }
                }
            }),
            // FUN_14049f4d0 (`+0x408`): how many of the quest's objective in slot 0 to 5 are done, all it needs once the
            // quest is completed (`FUN_140551840`), 0 for a quest not in the log (`FUN_1406113b0`).
            22 | 23 | 33..=36 => {
                let slot = if e.kind < 24 { e.kind - 22 } else { e.kind - 31 };
                let (needed, done) = self.quest_objective_count(e.object, slot).unwrap_or_default();
                let count = if self.quest_state(e.object) == 3 { needed } else { done };
                Some(compare(e.comparison, count, e.value))
            }
            // FUN_14049f3d0 (`+0x3f8`): the quest is active (`FUN_140552f50`) and its objective in slot `value` is not
            // complete (`FUN_1405510d0`) and is open (`FUN_140553790`).
            43 => Some(equality(e.comparison, self.quest_objective_open(e.object, e.value))),
            // FUN_14049f460 (`+0x400`): the quest's objective in slot `value` is complete (`FUN_1405510d0`), as it is for
            // a completed quest.
            68 => Some(equality(e.comparison, self.quest_objective_done(e.object, e.value as usize))),
            // FUN_14049f5b0 (`+0x410`): the quest is active and the bit of the checklist unit (`+0x35f8`) in its
            // checklist objective in slot `value` is set (`FUN_140551730`). The unit is the one that is no player; with
            // none, or an unknown quest, only comparison 2 passes.
            94 => {
                let known = self.quest_data.quests.contains_key(&e.object);
                let bit = |unit| known && self.quest_checklist_bit(e.object, e.value, self.checklist_index(unit));
                Some(equality(e.comparison, self.checklist_unit(ctx).is_some_and(bit)))
            }
            // FUN_14049e680 (`+0x2a0`): the current zone (`world + 0x74ec`) is `value` or under it.
            26 => Some(equality(e.comparison, self.is_zone_in_zone(self.zone_state().current, e.value))),
            // FUN_14049e780 (`+0x2c8`): the current world is `objectId`.
            109 => Some(equality(e.comparison, self.current_world() == e.object)),
            // FUN_14049ef70 (`+0x3a0`): the world's difficulty (`world + 0x6424`) is `value`.
            143 => Some(equality(e.comparison, self.world.borrow().difficulty == e.value)),
            // FUN_14049e640 (`+0x290`, `+0x298`): the player sees phase `value` (`world + 0x6750`).
            24 | 25 => Some(equality(e.comparison, self.phase_masks.get().1 >> (e.value & 0x1f) & 1 != 0)),
            // The unit is a player (`unit + 0x80`, `0x1404a22d4`); no unit fails.
            39 => Some(self.get(unit).is_some_and(|u| equality(e.comparison, u.kind == KIND_PLAYER))),
            // FUN_1404a4d90, FUN_1404a4cf0: the unit's health and shield in percent; `0x1404a237e`, `0x1404a2338`: as they
            // are.
            40 => Some(self.get(unit).is_some_and(|u| {
                compare_f32(e.comparison, u.health as f32 * 100.0 / u.max_health() as f32, e.value as f32)
            })),
            215 => Some(self.get(unit).is_some_and(|u| {
                compare_f32(e.comparison, u.shield as f32 * 100.0 / u.max_shield() as f32, e.value as f32)
            })),
            80 => Some(self.get(unit).is_some_and(|u| compare(e.comparison, u.health, e.value))),
            216 => Some(self.get(unit).is_some_and(|u| compare(e.comparison, u.shield, e.value))),
            // The unit is in stealth (`unit + 0x54` above 1); no unit fails.
            116 => Some(self.get(unit).is_some_and(|u| equality(e.comparison, u.stealthed))),
            // The unit's level to the other unit's (`0x1404a2183`); without that one only comparison 2 passes.
            131 => Some(self.get(unit).is_some_and(|u| match ctx.about.and_then(|a| self.get(a)) {
                Some(other) => compare(e.comparison, u.level, other.level),
                None => e.comparison == 2,
            })),
            // FUN_14049f990 (`+0x440`), FUN_14049fa80 (`+0x450`) and FUN_14049fac0 (`+0x458`): challenge `objectId` is
            // running (entry `+0x30`), the player is where it starts (`+0x2c`), it is on cooldown (`+0x34`).
            69 => Some(self.challenge_is(e, |c| c.is_activated)),
            74 => Some(self.challenge_is(e, |c| c.in_start_area)),
            125 => Some(self.challenge_is(e, |c| c.is_in_cooldown)),
            // FUN_14049f9d0 (`+0x448`): its tier (`+0x20`) is above `value`; FUN_14049fbe0 (`+0x460`): its count (`+0x14`).
            70 => Some(self.challenge_is(e, |c| c.current_tier > e.value)),
            160 => {
                let count = self.challenges().get(e.object).map_or(0, |c| c.current_count);
                Some(compare(e.comparison, count, e.value))
            }
            // FUN_14049fe10 (`+0x490`): the player's mission `objectId` is complete (its vtable `+0x38`).
            67 => Some(equality(e.comparison, self.mission_record(e.object).is_some_and(|r| r.complete))),
            // FUN_14049fff0 (`+0x4b8`): as type 94, of the progress bits of the player's mission `objectId`
            // (`FUN_1403d7bc0`, vtable `+0x40`).
            107 => {
                let progress = self.mission_record(e.object).map_or(0, |r| r.progress);
                let bit = |unit| match self.checklist_index(unit) {
                    -1 => false,
                    index => progress >> (index & 0x1f) & 1 != 0,
                };
                Some(equality(e.comparison, self.checklist_unit(ctx).is_some_and(bit)))
            }
            // FUN_1404a0360 (`+0x508`): the state of the player's mission (its vtable `+0xd0`), 0 without a record.
            155 => Some(compare(e.comparison, self.mission_state(e.object).unwrap_or(0), e.value)),
            // FUN_14049fe80 (`+0x498`): the mission's progress bit `value` (its vtable `+0x50`); no unit fails.
            220 => Some(self.get(unit).is_some() && {
                let progress = self.mission_record(e.object).map_or(0, |r| r.progress);
                equality(e.comparison, progress >> (e.value & 0x1f) & 1 != 0)
            }),
            // FUN_14049f0f0: the tier of the tradeskill of `TradeskillTier` row `objectId`, 0 when it is not active, against
            // the row's own. PROVISIONAL: a row that does not exist fails.
            19 => {
                let tradeskills = &self.tradeskill_tables().tradeskills;
                let row = tradeskills.iter().find_map(|(&skill, def)| {
                    let i = def.tiers.iter().position(|t| t.id == e.object && e.object != 0)?;
                    Some((skill, i as u32 + 1))
                });
                Some(row.is_some_and(|(skill, tier)| {
                    let has = self.profession(skill).filter(|p| p.active).map_or(0, |p| p.tier);
                    compare(e.comparison, has, tier)
                }))
            }
            // FUN_14049ffb0 (`+0x4b0`): the level of the active path, 0 without a path manager.
            91 => {
                let level = self.paths().map_or(0, |_| self.unit_path_level(self.player().unwrap_or(0)));
                Some(compare(e.comparison, level, e.value))
            }
            // FUN_1404a0540 (`+0x538`): the player is in public event `objectId` (`event + 0x18`).
            117 => Some(equality(e.comparison, self.in_public_event(e.object))),
            // FUN_1404a0590 (`+0x540`): the status (`objective + 0x10`) of event objective `objectId` is `value`, 0 in an
            // event the player is not in.
            118 => Some(equality(e.comparison, self.event_objective(e.object).status == e.value)),
            // FUN_1404a0650 (`+0x548`): as type 94, of an event objective's count.
            119 => {
                let bit = |unit| match self.checklist_index(unit) {
                    index @ 0.. => self.event_objective(e.object).count >> (index & 0x1f) & 1 != 0,
                    _ => false,
                };
                Some(equality(e.comparison, self.checklist_unit(ctx).is_some_and(bit)))
            }
            // FUN_1404a0760 (`+0x550`): the player is in event `objectId`, on team `value` (`event + 0xb8`) unless that
            // is 0.
            120 => {
                let team = self.public_events().get(&e.object).filter(|event| event.result.is_none()).map(|event| event.team);
                Some(equality(e.comparison, team.is_some_and(|t| e.value == 0 || t == e.value)))
            }
            // FUN_1404a09d0 (`+0x568`): the event objective's count (`objective + 0x18`), of a checklist (types 4 and
            // 18) its set bits.
            123 => {
                let row = self.public_event_tables.objectives.get(&e.object);
                let count = self.event_objective(e.object).count;
                let count = if row.is_some_and(|r| matches!(r.kind, 4 | 18)) { count.count_ones() } else { count };
                Some(compare(e.comparison, count, e.value))
            }
            // FUN_1404a1620 (`+0x670`) and FUN_1404a1670 (`+0x678`): the entitlement's count (`FUN_1403d2140`), of a player
            // or a ghost.
            226 | 273 => Some(self.get(unit).is_some_and(|u| matches!(u.kind, KIND_PLAYER | KIND_GHOST)) && {
                let count = self.entitlement_count(e.object);
                if e.kind == 226 { equality(e.comparison, count != 0) } else { compare(e.comparison, count, e.value) }
            }),
            // The unit is in combat (`+0x2ac`, `0x1404a3045`), `value` unread; no unit fails.
            28 => Some(self.get(unit).is_some_and(|u| equality(e.comparison, u.in_combat))),
            // 0x1404a2523 (`+0x2d8`): the unit is under crowd control state `value`; no unit fails.
            56 => Some(
                self.get(unit).is_some()
                    && equality(e.comparison, u8::try_from(e.value).is_ok_and(|state| self.in_cc_state(unit, state))),
            ),
            // 0x1404a24ad (`+0x21c`): the unit's class resource `objectId`, 0 from 11 on; no unit fails.
            64 => Some(self.get(unit).is_some_and(|u| {
                let have = u.resources.get(e.object as usize).copied().unwrap_or(0.0);
                compare_f32(e.comparison, have, e.value as f32)
            })),
            // FUN_1404a4e30 and 0x1404a23cb: vital `objectId`, in percent of its maximum as floats or as it is in whole
            // numbers; no unit fails. A vital not known here leaves it open.
            71 | 73 => {
                let Some(u) = self.get(unit) else { return Some(false) };
                let (now, max) = self.vital(&u, e.object)?;
                Some(match e.kind {
                    71 => compare_f32(e.comparison, now * 100.0 / max, e.value as f32),
                    _ => compare(e.comparison, now as u32, e.value),
                })
            }
            // FUN_14049c7b0 (`+0x78`): the unit is the local player.
            63 => Some(equality(e.comparison, self.player() == Some(unit))),
            // FUN_14049fd50 (`+0x478`): the path manager's active path (`DAT_140c65970 + 0x08`), whatever the unit;
            // without a path manager no path is active.
            52 => Some(equality(e.comparison, self.paths().is_some_and(|p| p.active == e.value))),
            // The unit's own level (`unit + 0x38`, not the mentored one); no unit fails. **PROVISIONAL**: no
            // mentoring is modelled, so this is the same level as type 1.
            177 => Some(self.get(unit).is_some_and(|u| compare(e.comparison, u.level, e.value))),
            // FUN_14049efc0 (`+0x3b8`): whether the asked level's `XpPerLevel` row has `abilityPointsPerLevel`
            // (`+0x0c`); without that row it fails whatever the comparison.
            224 => {
                let points = self.xp.borrow().ability_points.get(&asked?).copied();
                Some(points.is_some_and(|p| equality(e.comparison, p != 0)))
            }
            // FUN_14049f010 (`+0x3c0`): whether the asked level is at least `GameFormula` 942's `dataint0`.
            225 => {
                let first = self.formulas().int(AMP_POWER_LEVEL_FORMULA, 0, 6);
                Some(equality(e.comparison, asked? as i32 >= first as i32))
            }
            // FUN_14049d760 (`+0x198`): whether the local player has AMP `objectId` in the current spec, the pending
            // ones included; any other unit fails whatever the comparison.
            227 => Some(self.player() == Some(unit) && {
                let spec = self.abilities.borrow().spec;
                equality(e.comparison, self.amp_in_spec(e.object, spec, false))
            }),
            // FUN_14049d7b0 (`+0x1a0`): the local player has unlocked AMP `objectId`; any other unit fails.
            231 => Some(self.player() == Some(unit) && equality(e.comparison, self.amp_unlocked(e.object))),
            // FUN_14049c6a0 (checker vtable 0x140b67740 `+0x60`): the unit's base faction (`unit + 0x110`, 0x0262
            // `initial_faction_id`; 0 without one), only by comparison 1 `==` or 2 `!=`; anything else, or no
            // unit, fails. **PROVISIONAL**: the faction object's `vtable + 0x18` is taken as its `Faction2` id.
            250 => Some(self.get(unit).is_some_and(|u| equality(e.comparison, u.initial_faction == e.value))),
            // FUN_1404a18f0 (`+0x6c8`): the local player's saved rank of Primal Matrix node `objectId`; any other
            // unit fails.
            292 => Some(
                self.player() == Some(unit) && compare(e.comparison, self.primal_matrix_rank(e.object), e.value),
            ),
            _ => None,
        }
    }

    pub(crate) fn local_player(&self) -> Option<std::cell::Ref<'_, crate::unit::UnitState>> {
        self.get(self.player()?)
    }

    /// The stacks of each target node of spell `spell` on `unit` (`unit + 0x15c8`, `node + 0x50`), those `caster` cast
    /// alone if given; `None` for no unit.
    /// **PROVISIONAL**: the cast's vtable `+0x08`, by which the nodes are told, is read as its `Spell4` id.
    fn spell_nodes(&self, unit: Option<u32>, caster: Option<u32>, spell: u32) -> Option<Vec<u32>> {
        let unit = unit.filter(|&u| self.get(u).is_some())?;
        let casts = self.casts.borrow();
        let of = |c: &&crate::cast::Cast| c.spell4_id == spell && caster.is_none_or(|by| c.caster == by);
        let nodes = casts.values().filter(of).flat_map(|c| &c.targets).filter(|t| t.unit == unit);
        Some(nodes.map(|t| t.stacks.into()).collect())
    }

    /// Whether a cast of `spell` is on `unit` (`FUN_140469990`).
    pub(crate) fn has_spell(&self, unit: u32, spell: u32) -> bool {
        self.spell_nodes(Some(unit), None, spell).is_some_and(|nodes| !nodes.is_empty())
    }

    /// `FUN_1404a4ec0`: whether spell `value` is on `unit`; no unit fails.
    fn spell_on(&self, unit: Option<u32>, e: &PrerequisiteEntry) -> bool {
        self.spell_nodes(unit, None, e.value).is_some_and(|nodes| equality(e.comparison, !nodes.is_empty()))
    }

    /// `FUN_1404a4f60`: the stacks of spell `objectId` on `unit` to `value`; no unit fails.
    fn stacks_on(&self, unit: Option<u32>, e: &PrerequisiteEntry) -> bool {
        self.spell_nodes(unit, None, e.object).is_some_and(|nodes| compare(e.comparison, nodes.iter().sum(), e.value))
    }

    /// The unit a checklist condition is about: the first of the context's two that is no player and no ghost.
    fn checklist_unit(&self, ctx: &Context) -> Option<u32> {
        let person = |u: u32| self.get(u).is_none_or(|u| matches!(u.kind, KIND_PLAYER | KIND_GHOST));
        [Some(ctx.unit), ctx.about].into_iter().flatten().find(|&u| !person(u))
    }

    /// `unit + 0x35f8`, -1 for none.
    fn checklist_index(&self, unit: u32) -> i32 {
        self.get(unit).map_or(-1, |u| u.checklist_index)
    }

    /// Whether what `holds` says of challenge `objectId`'s entry is as the comparison wants; a challenge without one
    /// counts as not.
    fn challenge_is(&self, e: &PrerequisiteEntry, holds: impl Fn(&openstar_wire::ChallengeEntry) -> bool) -> bool {
        equality(e.comparison, self.challenges().get(e.object).is_some_and(holds))
    }
}
