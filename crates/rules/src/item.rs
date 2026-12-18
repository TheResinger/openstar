//! An item's stats, as the client works them out for its levels block (`spec/rules/item-data.md` §6,
//! `spec/rules/money-and-loot.md` §2.1–2.2).
//!
//! `FUN_14040c310` fills the levels block's properties (`+0x94` ids, `+0xd0` values, at most 15) from the item's
//! `ItemStat.tbl` and `ItemBudget.tbl` rows, then adds what the item has by its slot: weapon and support power, armour
//! and health, or a shield's capacity, reboot and regeneration.
//!
//! Every level curve has the form `f0 * e^(x * f1) + f2 * x^f3` with `x = level - i0`, over a `GameFormula` row's
//! `datafloat0..03` and `dataint0`; a curve of several pieces goes to the next piece at that row's `dataint0`.

use crate::Formulas;

/// The most properties an item has (`levels + 0x94`).
pub const MAX_PROPERTIES: usize = 15;
/// `Item2Family` of armour, weapons and runes.
pub const FAMILY_ARMOR: u32 = 1;
pub const FAMILY_WEAPON: u32 = 2;
pub const FAMILY_RUNE: u32 = 0x21;

/// `UnitProperty2` ids the item formulas name.
pub mod property {
    pub const BASE_HEALTH: u32 = 7;
    pub const ASSAULT_RATING: u32 = 0x23;
    pub const SUPPORT_RATING: u32 = 0x24;
    pub const SHIELD_CAPACITY: u32 = 0x29;
    pub const ARMOR: u32 = 0x2a;
    pub const PVP_OFFENSE: u32 = 0x30;
    pub const PVP_DEFENSE: u32 = 0x31;
    pub const SHIELD_MITIGATION_MAX: u32 = 0xaf;
    pub const SHIELD_REGEN_PCT: u32 = 0xb0;
    pub const SHIELD_REBOOT_TIME: u32 = 0xb2;
}

/// The budget curve of gear (`FUN_14041e670`), of gear with a quality of its own (`FUN_14041ec10`) and of runes
/// (`FUN_14041f1b0`).
const GEAR_BUDGET: [u32; 3] = [1028, 1027, 1255];
const SCALED_GEAR_BUDGET: [u32; 3] = [2387, 2388, 2390];
const RUNE_BUDGET: [u32; 3] = [991, 65, 253];
/// `FUN_14041deb0`: the armour curve.
const ARMOR_CURVE: [u32; 3] = [547, 1286, 1287];
/// `FUN_14041e450`: armour's health.
const HEALTH_CURVE: [u32; 1] = [67];
/// `FUN_14041d850`: shield capacity.
const SHIELD_CURVE: [u32; 1] = [548];
/// `FUN_14041dc90`: a weapon's power; `FUN_14041da70`: that of armour and the other slots with power.
const WEAPON_POWER_CURVE: [u32; 1] = [0x508];
const OTHER_POWER_CURVE: [u32; 1] = [0x225];
/// `FUN_14041d420` / `FUN_14041d540`, and `FUN_14041d660` / `FUN_14041d780`: the ranges a shield's budget picks from.
const SHIELD_RANGE: u32 = 0x4ec;
const SHIELD_TIME_RANGE: u32 = 0x4ed;
/// `FUN_14040df10`: how power splits between assault, support and PvP.
const POWER_SPLIT: u32 = 0x4f1;

/// Whether `f` is within 0x54 units in the last place of zero, as the client tests it.
fn is_zero(f: f32) -> bool {
    f.to_bits() & 0x7fff_ffff <= 0x54
}

/// One piece of a curve, `GameFormula` row `row`.
fn piece(f: &Formulas, row: u32, level: u32) -> f32 {
    let x = level.wrapping_sub(f.int(row, 0, 0)) as f32;
    let c = |i| f.float(row, i, 0.0);
    std::f32::consts::E.powf(x * c(1)) * c(0) + x.powf(c(3)) * c(2)
}

/// A curve of pieces: the last one whose `dataint0` is not above `level`, else the first.
fn curve(f: &Formulas, rows: &[u32], level: u32) -> f32 {
    let row = rows[1..].iter().zip(rows).find(|&(&next, _)| level < f.int(next, 0, 0)).map(|(_, &row)| row);
    piece(f, row.unwrap_or(rows[rows.len() - 1]), level)
}

/// `FUN_14040f660(level, rune, scaled)`: the stat budget points of an item level. Runes have their own curve; `scaled`
/// is the levels block's flag 8, an instance with its own quality.
pub fn budget_points(f: &Formulas, level: u32, rune: bool, scaled: bool) -> f32 {
    let rows = match (rune, scaled) {
        (true, _) => &RUNE_BUDGET,
        (false, true) => &SCALED_GEAR_BUDGET,
        (false, false) => &GEAR_BUDGET,
    };
    curve(f, rows, level)
}

/// What the formulas read of a `UnitProperty2.tbl` row.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct StatProperty {
    /// `valuePerPoint` (`+0x20`).
    pub value_per_point: f32,
    /// `flags` (`+0x24`): 4, an item may have it.
    pub flags: u32,
    /// `equippedSlotFlags` (`+0x34`): the slots it may be on, 0 for any.
    pub slot_flags: u32,
}

/// An `ItemSlot.tbl` row as the formulas read it.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct StatSlot {
    /// `equippedSlotFlags` (`+0x10`).
    pub slot_flags: u32,
    /// `armorModifier` (`+0x14`).
    pub modifier: f32,
}

/// What an item's stats come from.
#[derive(Debug, Clone, Copy, Default)]
pub struct ItemStatSource {
    pub family: u32,
    /// `Item2.flags`: 0x8000, PvP gear.
    pub flags: u32,
    /// The item record's slot flags (`+0x180`).
    pub slot_flags: u32,
    /// Whether it is a shield: equippable (`kind flags & 0x400`) in the shield slot (`slot_flags & 0x8000`).
    pub shield: bool,
    /// The level its stats are for (levels block `+0x0c`).
    pub level: u32,
    /// Levels block flag 8: the instance has a quality of its own.
    pub scaled: bool,
    /// The type's `ItemSlot` row; `None` for runes and category 0x8f.
    pub slot: Option<StatSlot>,
    /// `Item2Category.armorModifier`.
    pub category_armor: f32,
    /// `Item2.supportPowerPercentage`: -1 all assault, 1 all support.
    pub support_power: f32,
    /// The `ItemStat.tbl` row: `itemStatTypeEnum00..04` and `itemStatData00..04`.
    pub stat: Option<([u32; 5], [u32; 5])>,
    /// The `ItemBudget.tbl` row: `budget00..04`.
    pub budget: Option<[f32; 5]>,
    /// Whether the item names a stat or a budget row at all.
    pub has_stats: bool,
}

/// `ItemStat.itemStatTypeEnum`: a property, a random property, and one a power core picks.
pub const STAT_PROPERTY: u32 = 1;
pub const STAT_RANDOM: u32 = 2;
pub const STAT_CRAFTED: u32 = 4;

/// The stats part of a levels block.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct ItemStats {
    /// `+0x94` / `+0xd0`: (property, value) in the order they were added.
    pub properties: Vec<(u32, f32)>,
    /// `+0x14`: the item's power, its budget points times its slot's modifier.
    pub power: f32,
    /// `+0x1c`: the part of the budget its known properties use.
    pub used_budget: f32,
    /// Flag 1: it has PvP offense or defense.
    pub pvp: bool,
}

impl ItemStats {
    /// `FUN_14040e610`: adds `value` to `property`; nothing for a value of 0, and `None` when all 15 are taken.
    fn add(&mut self, property: u32, value: f32) -> Option<()> {
        if is_zero(value) {
            return Some(());
        }
        match self.properties.iter().position(|&(p, _)| p == property) {
            Some(i) => self.properties[i].1 += value,
            None if self.properties.len() < MAX_PROPERTIES => self.properties.push((property, value)),
            None => return None,
        }
        if matches!(property, property::PVP_OFFENSE | property::PVP_DEFENSE) {
            self.pvp = true;
        }
        Some(())
    }
}

/// The stats of `item` (`FUN_14040c310`), `property(id)` giving a `UnitProperty2.tbl` row. Random and crafted slots
/// are left out: an instance picks theirs.
///
/// **PROVISIONAL**: the client gives up (0x95) on a property the item cannot have; what it has added up to then is
/// kept here.
pub fn item_stats(f: &Formulas, item: &ItemStatSource, property: impl Fn(u32) -> Option<StatProperty>) -> ItemStats {
    let modifier = item.slot.map_or(1.0, |s| s.modifier);
    let rune = item.family == FAMILY_RUNE;
    let mut out = ItemStats {
        power: budget_points(f, item.level, rune, item.scaled) * modifier,
        // The block is cleared first; `FUN_14040d3d0` sets it for an item with a stat and a budget row.
        used_budget: 0.0,
        ..ItemStats::default()
    };
    let _ = add_all(&mut out, f, item, modifier, property);
    out
}

fn add_all(
    out: &mut ItemStats,
    f: &Formulas,
    item: &ItemStatSource,
    modifier: f32,
    property: impl Fn(u32) -> Option<StatProperty>,
) -> Option<()> {
    if item.has_stats {
        let ((types, data), budget) = item.stat.zip(item.budget)?;
        // FUN_14040d3d0.
        let total: f32 = budget.iter().map(|b| b * out.power).sum();
        let used: f32 = (0..5).filter(|&i| types[i] == STAT_PROPERTY).map(|i| budget[i] * out.power).sum();
        out.used_budget = if is_zero(total) { 1.0 } else { used / total };
        for i in (0..5).filter(|&i| types[i] == STAT_PROPERTY) {
            // FUN_14040db30.
            if matches!(data[i], 0x29 | 0xaf | 0xb0 | 0xb2) {
                if !item.shield {
                    return None;
                }
                continue;
            }
            let p = property(data[i]).filter(|p| p.flags & 4 != 0)?;
            if item.slot.is_some_and(|s| p.slot_flags != 0 && s.slot_flags & p.slot_flags == 0) {
                return None;
            }
            out.add(data[i], budget[i] * out.power * p.value_per_point)?;
        }
    }
    if item.slot.is_none() || item.level == 0 {
        return Some(());
    }
    if item.shield {
        return add_shield(out, f, item);
    }
    add_power(out, f, item, modifier)?;
    if item.family == FAMILY_ARMOR {
        // FUN_14040e340 / FUN_14040e3d0.
        out.add(property::ARMOR, curve(f, &ARMOR_CURVE, item.level) * modifier * item.category_armor)?;
        out.add(property::BASE_HEALTH, curve(f, &HEALTH_CURVE, item.level) * modifier)?;
    }
    Some(())
}

/// `FUN_14040dbf0`: a shield's capacity, regeneration, reboot time and mitigation. Each lies in a range of
/// `GameFormula` 0x4ec / 0x4ed at the budget weight of the stat slot that names it, the middle without one.
fn add_shield(out: &mut ItemStats, f: &Formulas, item: &ItemStatSource) -> Option<()> {
    let weight = |property: u32| match (item.stat, item.budget) {
        (Some((types, data)), Some(budget)) => {
            // The last such slot wins.
            (0..5).rev().find(|&i| types[i] == STAT_PROPERTY && data[i] == property).map_or(0.5, |i| budget[i])
        }
        _ => 0.5,
    };
    let range = |row, lo, hi, t: f32| {
        let (lo, hi) = (f.float(row, lo, 0.0), f.float(row, hi, 0.0));
        ((hi - lo) * t + lo).max(0.0)
    };
    let capacity = range(SHIELD_RANGE, 0, 1, weight(property::SHIELD_CAPACITY));
    let regen = range(SHIELD_RANGE, 2, 3, weight(property::SHIELD_REGEN_PCT));
    let mitigation = range(SHIELD_TIME_RANGE, 0, 1, weight(property::SHIELD_MITIGATION_MAX));
    let (slow, fast) = (f.int(SHIELD_TIME_RANGE, 0, 0) as f32, f.int(SHIELD_TIME_RANGE, 1, 0) as f32);
    let reboot = ((fast - slow) * weight(property::SHIELD_REBOOT_TIME) + slow + 1e-5).max(0.0) as u32 as f32;
    out.add(property::SHIELD_CAPACITY, curve(f, &SHIELD_CURVE, item.level) * capacity)?;
    out.add(property::SHIELD_REGEN_PCT, regen)?;
    out.add(property::SHIELD_REBOOT_TIME, reboot)?;
    out.add(property::SHIELD_MITIGATION_MAX, mitigation)
}

/// `FUN_14040df10`: the assault and support rating of armour and of items for the slots 0x10580, less the part PvP
/// gear turns into PvP offense and defense.
fn add_power(out: &mut ItemStats, f: &Formulas, item: &ItemStatSource, modifier: f32) -> Option<()> {
    if item.family == 0x1a || (item.family != FAMILY_ARMOR && item.slot_flags & 0x1_0580 == 0) {
        return Some(());
    }
    let rows = if item.family == FAMILY_WEAPON { &WEAPON_POWER_CURVE } else { &OTHER_POWER_CURVE };
    let split = |c| f.float(POWER_SPLIT, c, 0.0);
    // An item with both ratings has more of them together.
    let hybrid = (1.0 - item.support_power.abs()) * split(0) + 1.0;
    let mut power = modifier * curve(f, rows, item.level) * hybrid;
    if item.flags & 0x8000 != 0 {
        let pvp = split(1) * power;
        power -= pvp;
        out.add(property::PVP_OFFENSE, split(2) * pvp)?;
        out.add(property::PVP_DEFENSE, split(3) * pvp)?;
    }
    let support = (item.support_power + 1.0) * 0.5;
    out.add(property::ASSAULT_RATING, (1.0 - support) * power)?;
    out.add(property::SUPPORT_RATING, support * power)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::FormulaRow;

    fn row(i0: u32, floats: [f32; 4]) -> FormulaRow {
        let [a, b, c, d] = floats;
        FormulaRow { ints: [i0, 0, 0, 0, 0], floats: [a, b, c, d, 0.0] }
    }

    fn formulas() -> Formulas {
        Formulas::from_rows([
            (1028, row(0, [7.5, 0.0, 0.35, 1.0])),
            (1027, row(50, [25.0, 0.012, 0.0, 1.0])),
            (1255, row(130, [125.35, 0.006, 0.0, 1.0])),
            (547, row(0, [0.0, 0.0, 20.0, 1.0])),
            (1286, row(50, [1000.0, 0.0, 6.8, 1.0])),
            (1287, row(120, [1476.0, 0.0, 4.0, 1.0])),
            (67, row(0, [0.0, 0.0, 60.0, 1.0])),
            (0x225, row(0, [0.0, 0.0, 3.6, 1.0])),
            (0x508, row(0, [0.0, 0.0, 132.0, 1.0])),
            (548, row(0, [0.0, 0.0, 225.0, 1.0])),
            (0x4ec, row(0, [0.75, 1.25, 0.05, 0.25])),
            (0x4ed, FormulaRow { ints: [10_000, 250, 0, 0, 0], floats: [0.25, 1.0, 0.0, 0.0, 0.0] }),
            (0x4f1, row(0, [0.25, 0.01, 25.0, 25.0])),
        ])
    }

    fn rating(id: u32) -> Option<StatProperty> {
        Some(StatProperty { value_per_point: 10.0, flags: if id == 99 { 0 } else { 4 }, slot_flags: 0 })
    }

    #[test]
    fn budget_pieces_meet_at_the_next_rows_level() {
        let f = formulas();
        assert_eq!(budget_points(&f, 10, false, false), 11.0);
        assert_eq!(budget_points(&f, 50, false, false), 25.0);
        assert!((budget_points(&f, 100, false, false) - 45.55).abs() < 0.01);
        assert_eq!(budget_points(&f, 130, false, false), 125.35);
    }

    #[test]
    fn heavy_chest_has_power_armour_health_and_its_stats() {
        let item = ItemStatSource {
            family: FAMILY_ARMOR,
            level: 50,
            slot: Some(StatSlot { slot_flags: 1, modifier: 1.25 }),
            category_armor: 1.25,
            support_power: -1.0,
            stat: Some(([1, 1, 2, 0, 0], [8, 9, 0, 0, 0])),
            budget: Some([0.5, 0.25, 0.25, 0.0, 0.0]),
            has_stats: true,
            ..Default::default()
        };
        let s = item_stats(&formulas(), &item, rating);
        assert_eq!(s.power, 31.25);
        assert_eq!(s.used_budget, 0.75);
        assert!(!s.pvp);
        let want = [(8, 156.25), (9, 78.125), (0x23, 225.0), (0x2a, 1562.5), (7, 3750.0)];
        assert_eq!(s.properties.len(), want.len());
        for (got, want) in s.properties.iter().zip(want) {
            assert_eq!(got.0, want.0);
            assert!((got.1 - want.1).abs() < 0.01, "{got:?} {want:?}");
        }
    }

    #[test]
    fn hybrid_pvp_weapon_splits_its_power() {
        let item = ItemStatSource {
            family: FAMILY_WEAPON,
            flags: 0x8000,
            slot_flags: 0x1_0000,
            level: 50,
            slot: Some(StatSlot { slot_flags: 0x1_0000, modifier: 0.75 }),
            category_armor: 1.0,
            ..Default::default()
        };
        let s = item_stats(&formulas(), &item, rating);
        // 0.75 * 6600 * 1.25 = 6187.5, of which 1 % goes to PvP.
        let want = [(0x30, 1546.875), (0x31, 1546.875), (0x23, 3062.8125), (0x24, 3062.8125)];
        assert!(s.pvp);
        for (got, want) in s.properties.iter().zip(want) {
            assert_eq!(got.0, want.0);
            assert!((got.1 - want.1).abs() < 0.01, "{got:?} {want:?}");
        }
    }

    #[test]
    fn shield_weights_pick_from_the_ranges() {
        let item = ItemStatSource {
            family: FAMILY_ARMOR,
            shield: true,
            level: 50,
            slot: Some(StatSlot { slot_flags: 0x8000, modifier: 1.0 }),
            category_armor: 1.0,
            stat: Some(([1, 0, 0, 0, 0], [0x29, 0, 0, 0, 0])),
            budget: Some([1.0, 0.0, 0.0, 0.0, 0.0]),
            has_stats: true,
            ..Default::default()
        };
        let s = item_stats(&formulas(), &item, rating);
        let want = [(0x29, 14062.5), (0xb0, 0.15), (0xb2, 5125.0), (0xaf, 0.625)];
        assert_eq!(s.properties.len(), 4);
        for (got, want) in s.properties.iter().zip(want) {
            assert_eq!(got.0, want.0);
            assert!((got.1 - want.1).abs() < 0.01, "{got:?} {want:?}");
        }
    }

    #[test]
    fn a_property_items_cannot_have_stops_the_rest() {
        let item = ItemStatSource {
            family: FAMILY_RUNE,
            level: 50,
            stat: Some(([1, 1, 0, 0, 0], [99, 8, 0, 0, 0])),
            budget: Some([0.5, 0.5, 0.0, 0.0, 0.0]),
            has_stats: true,
            ..Default::default()
        };
        assert!(item_stats(&formulas(), &item, rating).properties.is_empty());
    }
}
