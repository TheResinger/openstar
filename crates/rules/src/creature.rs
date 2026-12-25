//! A creature's base unit properties, synthesized from the game data when the unit registers
//! (`spec/rules/creature-stats.md` §1).
//!
//! The client fills all 197 property slots of a new unit in `FUN_1404584b0`, called once from the 0x0262 handler
//! (`FUN_140456960`, after the unit's stats, so its level is known); a later level change does not run it again.
//! Units without a `Creature2` row, and pets (`unit_kind` 24), start from `UnitProperty2.defaultValue`; every other
//! unit takes each property from `FUN_1404585c0`, in order:
//!
//! 1. a `Creature2OverrideProperties` row for `(creature2Id, unitPropertyIndex)` (`FUN_1404825a0`), unscaled;
//! 2. `UnitProperty2.defaultValue` when the property has `flags & 1`, or when `CreatureLevel` has no row for the level;
//! 3. else `CreatureLevel[level].unitPropertyValue{id}` (ids 0..99) or `CreatureLevel[last row]
//!    .unitPropertyValue{id - 100}` (ids 100..196), times the `unitPropertyMultiplier{id:03}` of the creature's
//!    `Creature2ArcheType`, `Creature2Difficulty` and `Creature2Tier` rows, each 1.0 when the creature has none.
//!
//! The level is the scaled level when set, else the level (`unit + 0x3c`, `+ 0x38`). It is not clamped: a level
//! with no `CreatureLevel` row (0, or past the table) gives the defaults of step 2. What the server sends with the
//! unit (0x0262 property list, 0x093A) is applied on top by the caller.

use std::collections::HashMap;

use openstar_tables::format::Tbl;

use crate::formula::Formulas;
use crate::unit::{UnitProperties, PROPERTY_COUNT};
use crate::{column, Error};

/// `unit_kind` 24 (`Pet`): registered with a `Creature2` row but given the defaults (`FUN_1404584b0`).
const PET: u32 = 24;

/// `CreatureLevel.tbl` holds 100 value columns per row.
const LEVEL_COLUMNS: u32 = 100;

/// One `UnitProperty2` row as `FUN_1404585c0` reads it (`+0x18` `defaultValue`, `+0x24` `flags`).
#[derive(Debug, Clone, Copy, Default)]
struct PropertyRow {
    default: f32,
    /// `flags & 1`: the property does not scale with the creature.
    fixed: bool,
}

/// What `FUN_1404585c0` reads of a `Creature2` row (`+0x10` archetype, `+0x14` difficulty, `+0x18` tier).
#[derive(Debug, Clone, Copy, Default)]
struct CreatureRow {
    archetype: u32,
    difficulty: u32,
    tier: u32,
    /// `Creature2.uiFlags` (the record's `+0x94`, `FUN_1404852b0`).
    ui_flags: u32,
    /// `Creature2.flags` (`+0x90`).
    flags: u32,
    /// `Creature2.CreationTypeEnum` (`+0x04`).
    creation_type: u32,
    /// `Creature2.minLevel` / `maxLevel`, each capped at 0xffff (`+0xb0` / `+0xb2`, u16).
    min_level: u32,
    max_level: u32,
}

type Multipliers = Box<[f32]>;

/// The tables a creature's properties come from.
#[derive(Debug, Default)]
pub struct CreatureStats {
    properties: HashMap<u32, PropertyRow>,
    creatures: HashMap<u32, CreatureRow>,
    /// `CreatureLevel` rows by `ID`, `LEVEL_COLUMNS` values each.
    levels: HashMap<u32, Multipliers>,
    /// The row ids 100..196 read: the table's last row (`FUN_1401f9bd0`, row 101 in build 16042).
    invariant_level: u32,
    archetypes: HashMap<u32, Multipliers>,
    difficulties: HashMap<u32, Multipliers>,
    tiers: HashMap<u32, Multipliers>,
    /// `Creature2Difficulty` `rankValue` (`+0x10`, a signed number: -3 to -1 for the three weakest) and `groupValue`
    /// (`+0x14`) by `ID` (empty without the columns).
    difficulty_values: HashMap<u32, (i32, u32)>,
    /// `Creature2ArcheType.icon` by `ID` (empty without the column).
    archetype_icons: HashMap<u32, String>,
    /// `Creature2OverrideProperties` by `(creature2Id, unitPropertyIndex)`; the client keys its hash by
    /// `creature2Id * 1024 + unitPropertyIndex` (`FUN_140482ea0`).
    overrides: HashMap<(u32, u32), f32>,
}

/// The tables [`CreatureStats::from_tbls`] reads, all from `DB/`.
pub struct CreatureTables<'a> {
    pub unit_property: &'a Tbl,
    pub creature: &'a Tbl,
    pub creature_level: &'a Tbl,
    pub archetype: &'a Tbl,
    pub difficulty: &'a Tbl,
    pub tier: &'a Tbl,
    pub overrides: &'a Tbl,
}

/// `unitPropertyMultiplier000..196` of every row, by `ID`. A missing column reads as 1.0.
fn multipliers(tbl: &Tbl) -> Result<HashMap<u32, Multipliers>, Error> {
    let id = column(tbl, "ID")?;
    let cols: Vec<Option<usize>> =
        (0..PROPERTY_COUNT).map(|p| tbl.column_index(&format!("unitPropertyMultiplier{p:03}"))).collect();
    Ok((0..tbl.row_count)
        .map(|r| (tbl.u32(r, id), cols.iter().map(|c| c.map_or(1.0, |c| tbl.f32(r, c))).collect()))
        .collect())
}

impl CreatureStats {
    pub fn from_tbls(t: CreatureTables<'_>) -> Result<CreatureStats, Error> {
        let p = t.unit_property;
        let (id, default, flags) = (column(p, "ID")?, column(p, "defaultValue")?, column(p, "flags")?);
        let properties = (0..p.row_count)
            .map(|r| (p.u32(r, id), PropertyRow { default: p.f32(r, default), fixed: p.u32(r, flags) & 1 != 0 }))
            .collect();

        let c = t.creature;
        let (id, arch, diff, tier) = (
            column(c, "ID")?,
            column(c, "creature2ArcheTypeId")?,
            column(c, "creature2DifficultyId")?,
            column(c, "creature2TierId")?,
        );
        let ui_flags = c.column_index("uiFlags");
        let optional = |name: &str| c.column_index(name);
        let (flags, creation, min_level, max_level) =
            (optional("flags"), optional("CreationTypeEnum"), optional("minLevel"), optional("maxLevel"));
        let creatures = (0..c.row_count)
            .map(|r| {
                let row = CreatureRow {
                    archetype: c.u32(r, arch),
                    difficulty: c.u32(r, diff),
                    tier: c.u32(r, tier),
                    ui_flags: ui_flags.map_or(0, |f| c.u32(r, f)),
                    flags: flags.map_or(0, |f| c.u32(r, f)),
                    creation_type: creation.map_or(0, |f| c.u32(r, f)),
                    min_level: min_level.map_or(0, |f| c.u32(r, f).min(0xffff)),
                    max_level: max_level.map_or(0, |f| c.u32(r, f).min(0xffff)),
                };
                (c.u32(r, id), row)
            })
            .collect();

        let l = t.creature_level;
        let id = column(l, "ID")?;
        let cols: Vec<Option<usize>> =
            (0..LEVEL_COLUMNS).map(|i| l.column_index(&format!("unitPropertyValue{i:02}"))).collect();
        let levels: HashMap<u32, Multipliers> = (0..l.row_count)
            .map(|r| (l.u32(r, id), cols.iter().map(|c| c.map_or(0.0, |c| l.f32(r, c))).collect()))
            .collect();
        let invariant_level = levels.keys().copied().max().unwrap_or(0);

        let o = t.overrides;
        let (cid, prop, value) =
            (column(o, "creature2Id")?, column(o, "unitPropertyIndex")?, column(o, "unitPropertyValue")?);
        let overrides = (0..o.row_count).map(|r| ((o.u32(r, cid), o.u32(r, prop)), o.f32(r, value))).collect();

        let a = t.archetype;
        let aid = column(a, "ID")?;
        let archetype_icons = match a.column_index("icon") {
            Some(icon) => (0..a.row_count).map(|r| (a.u32(r, aid), a.str(r, icon))).collect(),
            None => HashMap::new(),
        };

        let d = t.difficulty;
        let did = column(d, "ID")?;
        let difficulty_values = match (d.column_index("rankValue"), d.column_index("groupValue")) {
            (Some(rank), Some(group)) => {
                (0..d.row_count).map(|r| (d.u32(r, did), (d.u32(r, rank) as i32, d.u32(r, group)))).collect()
            }
            _ => HashMap::new(),
        };

        Ok(CreatureStats {
            archetype_icons,
            difficulty_values,
            properties,
            creatures,
            levels,
            invariant_level,
            archetypes: multipliers(t.archetype)?,
            difficulties: multipliers(t.difficulty)?,
            tiers: multipliers(t.tier)?,
            overrides,
        })
    }

    /// Whether the tables hold `Creature2` row `creature_id`.
    pub fn has_creature(&self, creature_id: u32) -> bool {
        self.creatures.contains_key(&creature_id)
    }

    /// `Creature2.uiFlags` of row `creature_id` (`Unit:IsRare` reads bit 0x10 of the record's copy, `FUN_1406568b0`).
    pub fn ui_flags(&self, creature_id: u32) -> Option<u32> {
        self.creatures.get(&creature_id).map(|c| c.ui_flags)
    }

    /// The `Creature2ArcheType` row of creature `creature_id` (the record's `+0x10`): its `ID` and `icon`, `None`
    /// without the creature or the archetype row (`Unit:GetArchetype`, `FUN_14064a260`).
    pub fn archetype(&self, creature_id: u32) -> Option<(u32, &str)> {
        let id = self.creatures.get(&creature_id)?.archetype;
        self.archetypes.contains_key(&id).then(|| (id, self.archetype_icons.get(&id).map_or("", String::as_str)))
    }

    /// The creature record's `creature2DifficultyId` (`+0x14`): 25 for a row with none, 0 without the row.
    pub fn difficulty(&self, creature_id: u32) -> u32 {
        self.creatures.get(&creature_id).map_or(0, |c| if c.difficulty == 0 { 25 } else { c.difficulty })
    }

    /// `Unit:GetRank` of a creature (`FUN_14045ba60`), `None` without its `Creature2` row (the client then has no
    /// creature record and ranks the unit 1). The record (`CCreatureDef`, `FUN_1404852b0`) keeps the row's
    /// `creature2DifficultyId` at `+0x14`, or 25 when it is 0 (the `FUN_140482720` default). With a
    /// `Creature2Difficulty` row for it the rank is `(id - 1) % 6`, 0 below 1 and 5 past 24; without one it is the
    /// record's `+0x158` byte, 6 as `FUN_140482720` sets it (`FUN_140483d20` replaces it only when the row exists).
    pub fn rank(&self, creature_id: u32) -> Option<u32> {
        let d = match self.creatures.get(&creature_id)?.difficulty {
            0 => 25,
            d => d,
        };
        Some(match d {
            _ if !self.difficulties.contains_key(&d) => 6,
            0 => 0,
            1..=24 => (d - 1) % 6,
            _ => 5,
        })
    }

    /// The record's difficulty id: `creature2DifficultyId`, or 25 when 0 (`FUN_140482720`).
    fn difficulty_id(&self, creature_id: u32) -> Option<u32> {
        Some(match self.creatures.get(&creature_id)?.difficulty {
            0 => 25,
            d => d,
        })
    }

    /// `FUN_140460250` (`Unit:IsScaled`): the creature has `Creature2.flags & 8` and the player's effective
    /// `player_level` is within its `minLevel..=maxLevel`; false without a record.
    pub fn is_scaled(&self, creature_id: u32, player_level: u32) -> bool {
        self.creatures
            .get(&creature_id)
            .is_some_and(|c| c.flags & 8 != 0 && c.min_level <= player_level && player_level <= c.max_level)
    }

    /// `FUN_14045bd30` (`Unit:IsSoftKill` is its negation): false without a record; true with `Creature2.flags &
    /// 0x400`; else, for a difficulty id (25 when 0) past 24 or at most `GameFormula` 957 `dataint0` (6 without the
    /// row), whether `CreationTypeEnum` is 5; true for the difficulties between.
    pub fn is_hard_kill(&self, creature_id: u32, formulas: &Formulas) -> bool {
        let Some(c) = self.creatures.get(&creature_id) else { return false };
        if c.flags & 0x400 != 0 {
            return true;
        }
        let d = if c.difficulty == 0 { 25 } else { c.difficulty } as i32;
        if d > 24 || d <= formulas.int(HARD_KILL_DIFFICULTY, 0, 6) as i32 {
            return c.creation_type == 5;
        }
        true
    }

    /// The `groupValue` `Unit:IsCertainDeath` (`FUN_140654c00`) weighs: the unit's `Creature2Difficulty` row's
    /// (`unit + 0x100`, `+0x14`), else the record's `+0x159` byte, which `FUN_140483d20` copies from that same row
    /// and is 0 without it; 0 without a record.
    pub fn group_value(&self, creature_id: u32) -> u32 {
        let d = self.difficulty_id(creature_id);
        d.and_then(|d| self.difficulty_values.get(&d)).map_or(0, |&(_, group)| group)
    }

    /// `FUN_14045b550`: how dangerous a creature at `level` (the effective level) is, for `Unit:IsCertainDeath`:
    /// `(rankValue + level) * tier * m`. `rankValue` is the record's `Creature2Difficulty` row's (vtable `+0x10`,
    /// 0 without one), converted as a signed number (`cvtdq2ps`); `tier` the `unitPropertyMultiplier000` of its `Creature2Tier` row (`+0x18`, 1 without a
    /// record), 1.0 without that row; `m` `GameFormula` 1317 `datafloat01` for archetype 30, else 1.0.
    /// `creature_id` 0 is a unit with no record.
    pub fn danger(&self, creature_id: u32, level: u32, formulas: &Formulas) -> f32 {
        let c = self.creatures.get(&creature_id);
        let rank = self.difficulty_id(creature_id).and_then(|d| self.difficulty_values.get(&d)).map_or(0, |v| v.0);
        let tier = self.tiers.get(&c.map_or(1, |c| c.tier)).and_then(|m| m.first().copied()).unwrap_or(1.0);
        // The client caches the row's value the first time; a missing row reads 0.
        let m = if c.is_some_and(|c| c.archetype == 30) { formulas.float(CERTAIN_DEATH, 1, 0.0) } else { 1.0 };
        (rank as f32 + level as f32) * tier * m
    }

    fn default_value(&self, prop: u32) -> f32 {
        self.properties.get(&prop).map_or(0.0, |p| p.default)
    }

    /// `FUN_1404585c0`: property `prop` of creature `creature_id` at `level` (the effective level). `None` when the
    /// tables have no such creature.
    pub fn property(&self, creature_id: u32, level: u32, prop: u32) -> Option<f32> {
        let c = self.creatures.get(&creature_id)?;
        if let Some(&v) = self.overrides.get(&(creature_id, prop)) {
            return Some(v);
        }
        // No UnitProperty2 row: 0.
        let Some(row) = self.properties.get(&prop) else { return Some(0.0) };
        if row.fixed {
            return Some(row.default);
        }
        let (level_row, col) =
            if prop < LEVEL_COLUMNS { (level, prop) } else { (self.invariant_level, prop - LEVEL_COLUMNS) };
        let Some(values) = self.levels.get(&level_row) else { return Some(row.default) };
        let mult = |table: &HashMap<u32, Multipliers>, id: u32| {
            table.get(&id).and_then(|m| m.get(prop as usize).copied()).unwrap_or(1.0)
        };
        let base = values.get(col as usize).copied().unwrap_or(0.0);
        Some(base * mult(&self.archetypes, c.archetype) * mult(&self.difficulties, c.difficulty) * mult(&self.tiers, c.tier))
    }

    /// `FUN_1404584b0`: the properties a unit of `unit_kind` registered with `creature_id` starts from, at the
    /// effective `level`. Units with no known creature, and pets, get the defaults.
    pub fn base_properties(&self, creature_id: u32, unit_kind: u32, level: u32) -> UnitProperties {
        let mut p = UnitProperties::zeroed();
        let synthesize = unit_kind != PET && self.has_creature(creature_id);
        for id in 0..PROPERTY_COUNT {
            let v = if synthesize { self.property(creature_id, level, id) } else { None };
            p.set(id, v.unwrap_or_else(|| self.default_value(id)));
        }
        p
    }
}

/// The `GameFormula` row whose `dataint0` is the highest difficulty id a creature is a soft kill at
/// (`FUN_14045bd30`).
pub const HARD_KILL_DIFFICULTY: u32 = 957;

/// The `GameFormula` row `Unit:IsCertainDeath` reads (`FUN_140654c00`, `FUN_14045b550`).
pub const CERTAIN_DEATH: u32 = 1317;

/// `FUN_140654c00`'s measure of the local player: its average item level ([`average_item_level`]), pulled toward
/// its effective `level` by `GameFormula` 1317 `datafloat0` when below it, plus `datafloat02` per member of its
/// primary group (`group + 0x60`, 0 without one).
pub fn player_power(item_level: f32, level: u32, group_members: usize, formulas: &Formulas) -> f32 {
    let mut p = item_level;
    if p < level as f32 {
        let pull = formulas.float(CERTAIN_DEATH, 0, 0.0);
        p = p * (1.0 - pull) + pull * level as f32;
    }
    p + group_members as f32 * formulas.float(CERTAIN_DEATH, 2, 0.0)
}

/// `FUN_140654c00`: whether a creature of `danger` ([`CreatureStats::danger`]) and `group_value` is certain death
/// to a player of `power` ([`player_power`]): `dataint0 + power <= danger + group_value * datafloat03` of
/// `GameFormula` 1317.
pub fn is_certain_death(power: f32, danger: f32, group_value: u32, formulas: &Formulas) -> bool {
    let margin = formulas.int(CERTAIN_DEATH, 0, 0) as f32;
    margin + power <= danger + group_value as f32 * formulas.float(CERTAIN_DEATH, 3, 0.0)
}

/// One `ItemSlot.tbl` row as `FUN_1403a7c50` reads it.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct ItemSlotWeight {
    /// `armorModifier` (`+0x14`).
    pub armor: f32,
    /// `itemLevelModifier` (`+0x18`).
    pub item_level: f32,
    /// `minLevel` (`+0x24`).
    pub min_level: u32,
}

/// The `ItemSlot` ids `FUN_1403a7c50` averages over (`DAT_140af5a28`).
pub const AVERAGED_ITEM_SLOTS: [u32; 12] = [20, 43, 3, 4, 1, 6, 2, 5, 57, 58, 60, 46];

/// The equipped-container slots it reads (`DAT_140af5268`), in that order.
pub const AVERAGED_EQUIP_SLOTS: [u32; 12] = [16, 15, 0, 3, 5, 1, 2, 4, 7, 8, 10, 11];

/// `FUN_1403a7c50`: the local player's average item level (`Unit:GetEffectiveItemLevel`, cached at
/// `unit + 0xd4c`). `equipped` holds, for each item in the [`AVERAGED_EQUIP_SLOTS`], its record's `ItemSlot`
/// (`+0x17c`) and item level. Each item whose `ItemSlot` has a row adds its level times the row's weight
/// (`armorModifier * itemLevelModifier`); each of the [`AVERAGED_ITEM_SLOTS`] no such item filled adds its weight
/// alone (an empty slot counts as level 0) once the player's effective `level` reaches its `minLevel`. The result
/// is the weighted mean, 0 when the total weight is within 84 ULPs of zero (the client compares the float's bits).
pub fn average_item_level(
    equipped: impl IntoIterator<Item = (u32, u32)>,
    slots: &HashMap<u32, ItemSlotWeight>,
    level: u32,
) -> f32 {
    let mut open: Vec<u32> = AVERAGED_ITEM_SLOTS.to_vec();
    let (mut weight, mut sum) = (0.0f32, 0.0f32);
    for (slot, item_level) in equipped {
        let Some(row) = slots.get(&slot) else { continue };
        open.retain(|&s| s != slot);
        let w = row.item_level * row.armor;
        weight += w;
        sum += item_level as f32 * w;
    }
    open.sort_unstable();
    for s in open {
        if let Some(row) = slots.get(&s).filter(|r| r.min_level <= level) {
            weight += row.item_level * row.armor;
        }
    }
    if weight.to_bits() & 0x7fff_ffff > 84 { sum / weight } else { 0.0 }
}

/// The effective level `FUN_1404585c0` reads: the scaled level when set, else the level.
pub fn effective_level(level: u32, scaled_level: u32) -> u32 {
    if scaled_level != 0 { scaled_level } else { level }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::formula::FormulaRow;

    fn stats() -> CreatureStats {
        let mut s = CreatureStats::default();
        for id in 0..PROPERTY_COUNT {
            s.properties.insert(id, PropertyRow { default: 1.0, fixed: id == 181 });
        }
        s.creatures.insert(
            52367,
            CreatureRow { archetype: 25, difficulty: 3, tier: 1, ui_flags: 0x10, ..CreatureRow::default() },
        );
        s.creatures.insert(9, CreatureRow::default());
        let mut l20 = vec![0.0; 100];
        l20[0] = 240.468_6;
        l20[7] = 10_341.635;
        l20[40] = 133.786;
        s.levels.insert(20, l20.into());
        let mut inv = vec![0.0; 100];
        inv[1] = 0.05;
        inv[27] = 1.5;
        s.levels.insert(101, inv.into());
        s.invariant_level = 101;
        let mut arch = vec![1.0; 197];
        arch[7] = 0.96;
        arch[40] = 0.96;
        arch[0] = 1.06;
        s.archetypes.insert(25, arch.into());
        let mut diff = vec![1.0; 197];
        diff[7] = 0.7717;
        diff[40] = 0.7717;
        diff[0] = 1.66;
        diff[101] = 0.75;
        s.difficulties.insert(3, diff.into());
        let mut tier = vec![1.0; 197];
        tier[127] = 0.85;
        s.tiers.insert(1, tier.into());
        s.overrides.insert((52367, 3), 2000.0);
        s
    }

    fn close(a: f32, b: f32) -> bool {
        (a - b).abs() <= b.abs() * 1e-4
    }

    #[test]
    fn average_item_level_weighs_filled_and_reachable_slots() {
        let w = |armor, item_level, min_level| ItemSlotWeight { armor, item_level, min_level };
        let mut slots: HashMap<u32, ItemSlotWeight> = AVERAGED_ITEM_SLOTS.iter().map(|&s| (s, w(1.0, 1.0, 0))).collect();
        slots.insert(20, w(1.0, 3.0, 0));
        slots.insert(43, w(1.0, 1.0, 50));
        // Weapon (slot 20, weight 3) at 30 and chest (slot 1) at 20; nine more reachable empty slots weigh 1 each,
        // the shield slot (43) needs level 50.
        let got = average_item_level([(20, 30), (1, 20)], &slots, 10);
        assert_eq!(got, (30.0 * 3.0 + 20.0) / 13.0);
        // At level 50 the shield slot counts too.
        assert_eq!(average_item_level([(20, 30), (1, 20)], &slots, 50), 110.0 / 14.0);
        // An item in a slot with no row is skipped; no weight at all gives 0.
        assert_eq!(average_item_level([(999, 50)], &HashMap::new(), 50), 0.0);
    }

    #[test]
    fn certain_death_compares_the_player_to_the_creature() {
        let mut s = stats();
        s.difficulty_values.insert(3, (2, 5));
        s.tiers.insert(1, vec![2.0; 197].into());
        let f = Formulas::from_rows([(
            CERTAIN_DEATH,
            FormulaRow { ints: [5, 0, 0, 0, 0], floats: [0.5, 0.25, 1.0, 2.0, 0.0] },
        )]);
        // Creature 52367: difficulty 3 (rankValue 2, groupValue 5), tier 1 (2.0), archetype 25.
        assert_eq!(s.danger(52367, 10, &f), (2.0 + 10.0) * 2.0);
        assert_eq!(s.group_value(52367), 5);
        // No record: tier 1's multiplier, no rank value, no group value.
        assert_eq!(s.danger(0, 10, &f), 20.0);
        assert_eq!(s.group_value(0), 0);
        // The weakest creatures' rank value is below 0: one of the player's level is no danger.
        s.difficulty_values.insert(3, (-3, 0));
        assert_eq!(s.danger(52367, 1, &f), (-3.0 + 1.0) * 2.0);
        assert!(!is_certain_death(1.0, s.danger(52367, 1, &f), 0, &f));
        // Below its level the player's item level is pulled halfway up; two group members add 1 each.
        assert_eq!(player_power(6.0, 10, 2, &f), 8.0 + 2.0);
        // 5 + 10 <= 24 + 5 * 2.
        assert!(is_certain_death(10.0, 24.0, 5, &f));
        assert!(!is_certain_death(30.0, 24.0, 5, &f));
    }

    #[test]
    fn scaled_and_hard_kill() {
        let mut s = stats();
        let row = |flags, difficulty, creation_type| CreatureRow {
            flags,
            difficulty,
            creation_type,
            min_level: 10,
            max_level: 20,
            ..CreatureRow::default()
        };
        s.creatures.insert(1, row(8, 3, 0));
        assert!(s.is_scaled(1, 10) && s.is_scaled(1, 20));
        assert!(!s.is_scaled(1, 9) && !s.is_scaled(1, 21) && !s.is_scaled(2, 15));
        let f = Formulas::from_rows([]);
        // Difficulty 3 is at most 6 (no GameFormula 957): hard only for creation type 5.
        assert!(!s.is_hard_kill(1, &f));
        s.creatures.insert(2, row(0, 3, 5));
        assert!(s.is_hard_kill(2, &f));
        // Difficulty 12 is between: hard. Difficulty 0 reads 25: past 24, creation type decides.
        s.creatures.insert(3, row(0, 12, 0));
        s.creatures.insert(4, row(0, 0, 0));
        s.creatures.insert(5, row(0x400, 0, 0));
        assert!(s.is_hard_kill(3, &f) && !s.is_hard_kill(4, &f) && s.is_hard_kill(5, &f));
        assert!(!s.is_hard_kill(99, &f));
    }

    #[test]
    fn ui_flags_and_archetype() {
        let mut s = stats();
        s.archetype_icons.insert(25, "icon_archetype_tank".into());
        assert_eq!(s.ui_flags(52367), Some(0x10));
        assert_eq!(s.ui_flags(1), None);
        assert_eq!(s.archetype(52367), Some((25, "icon_archetype_tank")));
        // Archetype 0 has no row.
        assert_eq!(s.archetype(9), None);
    }

    #[test]
    fn rank_from_the_difficulty_row() {
        let mut s = stats();
        s.difficulties.insert(25, vec![1.0; 197].into());
        s.creatures.insert(7, CreatureRow { difficulty: 30, ..Default::default() });
        s.difficulties.insert(30, vec![1.0; 197].into());
        assert_eq!(s.rank(52367), Some(2)); // difficulty 3
        assert_eq!(s.rank(9), Some(5)); // difficulty 0 reads row 25
        assert_eq!(s.rank(7), Some(5));
        assert_eq!(s.rank(1), None);
        s.difficulties.remove(&25);
        assert_eq!(s.rank(9), Some(6)); // no row: the record's default
    }

    // The worked example of spec/rules/creature-stats.md §5.1 (level 20, archetype 10's multipliers).
    #[test]
    fn level_times_archetype_difficulty_tier() {
        let s = stats();
        assert!(close(s.property(52367, 20, 7).unwrap(), 7661.4));
        assert!(close(s.property(52367, 20, 40).unwrap(), 99.12));
        assert!(close(s.property(52367, 20, 0).unwrap(), 423.13));
        // Ids 100..196 come from the last CreatureLevel row whatever the level.
        assert!(close(s.property(52367, 20, 101).unwrap(), 0.0375));
        assert!(close(s.property(52367, 1, 127).unwrap(), 1.275));
    }

    #[test]
    fn overrides_fixed_flags_and_missing_levels() {
        let s = stats();
        assert_eq!(s.property(52367, 20, 3), Some(2000.0));
        assert_eq!(s.property(52367, 20, 181), Some(1.0));
        // No CreatureLevel row for level 0: the default.
        assert_eq!(s.property(52367, 0, 7), Some(1.0));
        // A creature with no archetype, difficulty or tier rows: the level value alone.
        assert!(close(s.property(9, 20, 7).unwrap(), 10_341.635));
        assert_eq!(s.property(404, 20, 7), None);
    }

    #[test]
    fn pets_and_unknown_creatures_get_defaults() {
        let s = stats();
        assert_eq!(s.base_properties(52367, PET, 20).get(7), 1.0);
        assert_eq!(s.base_properties(404, 0, 20).get(7), 1.0);
        assert!(close(s.base_properties(52367, 0, 20).get(7), 7661.4));
    }
}

#[cfg(test)]
mod tbl_tests {
    use openstar_tables::format::{Cell, ColType, Model, Tbl};

    use super::*;

    /// A table of `columns` (`ID` first) with `rows` of raw values: u32 for `U32` columns, f32 bits for `F32`.
    fn tbl(name: &str, columns: &[(&str, ColType)], rows: &[Vec<f32>]) -> Tbl {
        let cells = rows
            .iter()
            .flat_map(|r| {
                r.iter().zip(columns).map(|(&v, (_, ty))| match ty {
                    ColType::F32 => Cell::W(v.to_bits()),
                    _ => Cell::W(v as u32),
                })
            })
            .collect();
        let model = Model {
            name: name.into(),
            columns: columns.iter().map(|(n, t)| (n.to_string(), *t, 0)).collect(),
            record_size: columns.len() * 4,
            cells,
        };
        Tbl::parse(model.to_bytes()).unwrap()
    }

    fn multiplier_table(name: &str, rows: &[(u32, u32, f32)]) -> Tbl {
        let names: Vec<String> = (0..PROPERTY_COUNT).map(|p| format!("unitPropertyMultiplier{p:03}")).collect();
        let mut cols = vec![("ID", ColType::U32)];
        cols.extend(names.iter().map(|n| (n.as_str(), ColType::F32)));
        let rows: Vec<Vec<f32>> = rows
            .iter()
            .map(|&(id, prop, m)| {
                let mut r = vec![1.0; PROPERTY_COUNT as usize + 1];
                r[0] = id as f32;
                r[prop as usize + 1] = m;
                r
            })
            .collect();
        tbl(name, &cols, &rows)
    }

    #[test]
    fn reads_the_tables() {
        use ColType::{F32, U32};
        let unit_property = tbl(
            "UnitProperty2",
            &[("ID", U32), ("defaultValue", F32), ("flags", U32)],
            &[vec![7.0, 1.0, 52.0], vec![101.0, 0.0, 0.0], vec![181.0, 1.0, 5.0]],
        );
        let creature = tbl(
            "Creature2",
            &[("ID", U32), ("creature2ArcheTypeId", U32), ("creature2DifficultyId", U32), ("creature2TierId", U32)],
            &[vec![500.0, 2.0, 4.0, 0.0]],
        );
        let names: Vec<String> = (0..LEVEL_COLUMNS).map(|i| format!("unitPropertyValue{i:02}")).collect();
        let mut cols = vec![("ID", U32)];
        cols.extend(names.iter().map(|n| (n.as_str(), F32)));
        let mut l3 = vec![0.0; 101];
        l3[0] = 3.0;
        l3[8] = 342.0;
        let mut inv = vec![0.0; 101];
        inv[0] = 101.0;
        inv[2] = 0.05;
        let creature_level = tbl("CreatureLevel", &cols, &[l3, inv]);
        let archetype = multiplier_table("Creature2ArcheType", &[(2, 7, 0.75)]);
        let difficulty = multiplier_table("Creature2Difficulty", &[(4, 101, 0.75)]);
        let tier = multiplier_table("Creature2Tier", &[(1, 7, 2.0)]);
        let overrides = tbl(
            "Creature2OverrideProperties",
            &[("ID", U32), ("creature2Id", U32), ("unitPropertyIndex", U32), ("unitPropertyValue", F32)],
            &[vec![1.0, 500.0, 181.0, 3.0]],
        );
        let s = CreatureStats::from_tbls(CreatureTables {
            unit_property: &unit_property,
            creature: &creature,
            creature_level: &creature_level,
            archetype: &archetype,
            difficulty: &difficulty,
            tier: &tier,
            overrides: &overrides,
        })
        .unwrap();
        // Level 3, archetype 2 (0.75 health); tier 0 is no row.
        assert_eq!(s.property(500, 3, 7), Some(342.0 * 0.75));
        // From the last row (101), times difficulty 4.
        assert_eq!(s.property(500, 3, 101), Some(0.05 * 0.75));
        // The override beats the fixed flag.
        assert_eq!(s.property(500, 3, 181), Some(3.0));
        assert_eq!(s.base_properties(500, 0, 3).get(7), 342.0 * 0.75);
    }
}
