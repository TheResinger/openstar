//! `Item` (preloaded, `FUN_140413a20`) and the `Game.ItemData` userdata, and the local player's items they read.
//!
//! A `Game.ItemData` is a pointer to a 0x4c0 reference (`FUN_140415d60`): the item instance (`+0x00`, when it is
//! one of the player's items) and the item's data (`+0x08`, the 0x1f0 record `FUN_1404445d0` builds from
//! `Item2.tbl` and its type, category and family rows). Every getter also takes an item id in place of the
//! userdata (`FUN_140417bf0`, `FUN_140417c90`). Here a [`LuaItem`] names either an instance by its guid or an
//! `Item2` row by id; what the data getters read is [`ItemDef`], built by [`ItemDef::build`] as `FUN_1404445d0`
//! builds the record.
//!
//! The instances are kept in [`Units`] from 0x025E CharacterInitialize and 0x0111 ItemAdd (location 4, the
//! ability list, is not an item), 0x0148 ItemRemove, 0x017F ItemStackCount, 0x00CA ItemCharges, 0x01A7
//! ItemDurability and 0x0569 ItemMove, with each item's rune layout and socketed runes from 0x056B ItemInstanceData
//! and 0x056D ItemSlotValues ([`RuneLayout`], [`ItemLevels`]; read by `runecrafting`).
//!
//! Not here: item power (`GetItemPower`, curve `FUN_14040f660`), the rune
//! getters of `Game.ItemData`, imbuements and the other ~40 methods, and template items (`Item2.flags & 0x4000`, whose
//! data comes from a per-character row picked through `GameFormula` 0x4be): those use their own row (PROVISIONAL).
//! `GetDetailedInfo`, `GetRuneSlots` and the other getters item tooltips use are in [`crate::item_tooltip`].

use std::collections::HashMap;
use std::rc::Rc;

use mlua::{Lua, MetaMethod, Table, UserData, UserDataMethods, Value};
use openstar_wire::{AnyMessage, ItemRecord};

use openstar_rules::item::StatProperty;

use crate::module::ApiModule;
use crate::money::{currency_type, Money};
use crate::ui_event::EventArg;
use crate::ui_throttle::Throttled;
use crate::unit::{units, Units};

/// The location of the ability list in an item record (not an item).
pub const ABILITY_LOCATION: u16 = 4;

/// Location 0, the equipped items: the container at world `+0xa0`.
pub const EQUIPPED_LOCATION: u16 = 0;

/// Location 1, the inventory: the container at world `+0xb8` (`spec/protocol/_BANK.md`).
pub const INVENTORY_LOCATION: u16 = 1;

/// The containers `GetItemFromInventoryLoc` looks in (`FUN_140416080`).
pub(crate) const LOOKUP_LOCATIONS: [u16; 7] = [0, 1, 2, 10, 5, 8, 9];

/// The `Item.CodeEnumItemUpdateReason` that fires no item event.
const SILENT_REASON: u8 = 49;
/// `Item.CodeEnumItemUpdateReason.HousingCrate`.
const HOUSING_CRATE_REASON: u8 = 24;
/// `GameFormula` row whose `dataint01` is added to an item's level for its maximum durability (`FUN_1403b5400`).
pub const DURABILITY_FORMULA: u32 = 559;

/// `GetSlotName` (`FUN_140418b40`): the `LocalizedText` id of each slot `GetSlot` returns (table `0x140af8b80`);
/// 0 for the others.
pub const SLOT_NAMES: [(u32, u32); 11] = [
    (0, 0x3ba5),
    (1, 0x3ba6),
    (2, 0x3ba7),
    (3, 0x3ba8),
    (4, 0x3ba9),
    (5, 0x3baa),
    (6, 0x3055f),
    (10, 0x2c4d2),
    (11, 0x2c4d3),
    (15, 0x2c4d1),
    (16, 0x3bb3),
];

/// What `FUN_1404445d0` reads of an `Item2.tbl` row.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Item2Row {
    pub id: u32,
    /// `itemQualityId`.
    pub quality: u32,
    /// `item2FamilyId`.
    pub family: u32,
    /// `item2CategoryId`.
    pub category: u32,
    /// `item2TypeId`.
    pub item_type: u32,
    /// `powerLevel`.
    pub power_level: u32,
    /// `requiredLevel`.
    pub required_level: u32,
    /// `requiredItemLevel`.
    pub required_item_level: u32,
    /// `equippedSlotFlags`.
    pub equipped_slot_flags: u32,
    /// `maxStackCount`.
    pub max_stack: u32,
    /// `maxCharges`.
    pub max_charges: u32,
    /// `flags`.
    pub flags: u32,
    /// `bindFlags`.
    pub bind_flags: u32,
    /// `localizedTextIdName`.
    pub name_text: u32,
    /// `buttonIcon`.
    pub icon: String,
    /// `quest2IdActivation`.
    pub quest_activation: u32,
    /// `classRequired`: a mask, bit `class - 1`; 0 for any.
    pub class_required: u32,
    /// `raceRequired`: a mask, bit `race - 1`; 0 for any.
    pub race_required: u32,
    /// `faction2IdRequired`.
    pub faction_required: u32,
    /// `prerequisiteId`.
    pub prerequisite: u32,
    /// `itemDisplayId`, or when that is 0 the display of the item's `itemSourceId` entry (`FUN_1404445d0`,
    /// `FUN_140444130`); the host resolves it. **PROVISIONAL**: an item with `flags` 0x4000 and no display of its
    /// own, which the client can take from its template item, keeps 0.
    pub item_display: u32,
    /// `itemColorSetId`: the `ItemColorSet.tbl` row of its colours (record `+0x188`).
    pub color_set: u32,
    /// `itemRuneInstanceId`: the `ItemRuneInstance.tbl` row (record `+0x170`).
    pub rune_instance: u32,
    /// `itemSpecialId00`: the `ItemSpecial.tbl` row (record `+0x1bc`).
    pub special: u32,
    /// `expirationTimeMinutes` (row `+0x58`, record `+0x1a8`).
    pub expiration_minutes: u32,
    /// `currencyTypeId0SellToVendor` / `currencyTypeId1SellToVendor` (row `+0x98` / `+0x9c`).
    pub sell_currency: [u32; 2],
    /// `currencyAmount0SellToVendor` / `currencyAmount1SellToVendor` (row `+0xa0` / `+0xa4`).
    pub sell_amount: [u32; 2],
    /// `tradeskillAdditiveId` (record `+0x1c0`, `FUN_1404445d0`).
    pub tradeskill_additive: u32,
    /// `tradeskillCatalystId` (record `+0x1c4`).
    pub tradeskill_catalyst: u32,
    /// `housingDecorInfoId` (record `+0x1d0`): the `HousingDecorInfo.tbl` row the item places.
    pub housing_decor: u32,
    /// `itemStatId` / `itemBudgetId`: the rows its stats come from.
    pub stat: u32,
    pub budget: u32,
    /// `supportPowerPercentage`: -1 all assault power, 1 all support power.
    pub support_power: f32,
    /// `localizedTextIdTooltip`.
    pub tooltip_text: u32,
    /// `currencyTypeId0` / `currencyTypeId1`, what a vendor asks for it.
    pub buy_currency: [u32; 2],
    /// `currencyAmount0` / `currencyAmount1`.
    pub buy_amount: [u32; 2],
    /// `buyFromVendorStackCount`: how many a vendor sells at a time.
    pub buy_stack: u32,
}

/// An `Item2Type.tbl`, `Item2Category.tbl` or `Item2Family.tbl` row: its name and flags, for a type its
/// `itemSlotId`, for a category its `itemProficiencyId`, and its `vendorMultiplier`.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct ItemKindRow {
    /// `localizedTextId`.
    pub text_id: u32,
    /// `flags`.
    pub flags: u32,
    /// `Item2Type.itemSlotId` (0 for the others).
    pub item_slot: u32,
    /// `Item2Category.itemProficiencyId` (0 for the others).
    pub proficiency: u32,
    /// `vendorMultiplier`.
    pub vendor_multiplier: f32,
    /// The kind above: `Item2Type.Item2CategoryId` (row `+0x20`), `Item2Category.item2FamilyId` (row `+0x30`);
    /// 0 for a family.
    pub parent: u32,
    /// `Item2Category.armorModifier` (`+0x20`); 0 for the others.
    pub armor_modifier: f32,
}

/// An item's data, as the record `FUN_1404445d0` builds (offsets in it).
#[derive(Debug, Clone, Default, PartialEq)]
pub struct ItemDef {
    /// `+0x00`.
    pub id: u32,
    /// `+0x140`.
    pub family: u32,
    /// `+0x144`.
    pub item_type: u32,
    /// `+0x148`.
    pub category: u32,
    /// `+0x14c`: `Item2.flags`.
    pub flags: u32,
    /// `+0x150`: `Item2.bindFlags`.
    pub bind_flags: u32,
    /// `+0x154`: the type's, category's and family's flags together.
    pub kind_flags: u32,
    /// `+0x158`.
    pub quality: u32,
    /// `+0x15c`: 1 when the row has none or `flags & 1`.
    pub required_level: u32,
    /// `+0x160`.
    pub power_level: u32,
    /// `+0x164`: `Item2.requiredItemLevel` (for a crafted item, the highest power core level it takes,
    /// `FUN_14059c630`).
    pub required_item_level: u32,
    /// `+0x17c`: the type's `ItemSlot` when `kind_flags & 0x400`, else 0.
    pub item_slot: u32,
    /// `+0x180`: the `ItemSlot`'s `equippedSlotFlags` and the item's own.
    pub slot_flags: u32,
    /// `+0x1a0`.
    pub max_stack: u32,
    /// `+0x1a4`.
    pub max_charges: u32,
    /// `+0x1dc`.
    pub name_text: u32,
    /// `+0x1e8`.
    pub icon: String,
    /// `+0x1b0`: the quest the item begins (`quest2IdActivation`), 0 unless the kinds have flag 0x200.
    pub quest_activation: u32,
    /// `+0x18c`: `classRequired`.
    pub class_required: u32,
    /// `+0x190`: `raceRequired`.
    pub race_required: u32,
    /// `+0x194`: `faction2IdRequired`.
    pub faction_required: u32,
    /// `+0x198`: `prerequisiteId`.
    pub prerequisite: u32,
    /// `+0x19c`: the category's `itemProficiencyId`.
    pub proficiency: u32,
    /// `+0x184`: the `ItemDisplay` row `Costume:GetCostOfChanges` (`FUN_14073faf0`) and `GetAvailableDyeChannel`
    /// read the dye channels of. [`Item2Row::item_display`].
    pub item_display: u32,
    /// `+0x188`: [`Item2Row::color_set`].
    pub color_set: u32,
    /// The levels block's `+0x90` (`FUN_14040d160`): the category's, family's and type's `vendorMultiplier`
    /// multiplied (1 for a missing row).
    pub vendor_multiplier: f32,
    /// `+0x170`: `Item2.itemRuneInstanceId`.
    pub rune_instance: u32,
    /// `+0x1bc`: `Item2.itemSpecialId00`.
    pub special: u32,
    /// `+0x1a8`: `Item2.expirationTimeMinutes`.
    pub expiration_minutes: u32,
    /// `Item2.currencyTypeId0SellToVendor` / `1`, read from the row by `FUN_14040d160`.
    pub sell_currency: [u32; 2],
    /// `Item2.currencyAmount0SellToVendor` / `1`.
    pub sell_amount: [u32; 2],
    /// `+0x1c0`: `Item2.tradeskillAdditiveId`.
    pub tradeskill_additive: u32,
    /// `+0x1c4`: `Item2.tradeskillCatalystId`.
    pub tradeskill_catalyst: u32,
    /// `+0x1d0`: `Item2.housingDecorInfoId`.
    pub housing_decor: u32,
    /// `+0x16c`: `Item2.itemStatId`.
    pub stat: u32,
    /// `+0x168`: `Item2.itemBudgetId`.
    pub budget: u32,
    /// `+0x178`: `Item2.supportPowerPercentage`.
    pub support_power: f32,
    /// `+0x1e0`: `Item2.localizedTextIdTooltip`.
    pub tooltip_text: u32,
    /// `Item2.currencyTypeId0` / `1`, read from the row by `FUN_14040d160`.
    pub buy_currency: [u32; 2],
    /// `Item2.currencyAmount0` / `1`.
    pub buy_amount: [u32; 2],
    /// `+0x1ac`: `Item2.buyFromVendorStackCount`.
    pub buy_stack: u32,
}

impl ItemDef {
    /// The record for `row` (`FUN_1404445d0`). `slots` gives an `ItemSlot.tbl` row's `equippedSlotFlags`.
    pub fn build(
        row: &Item2Row,
        item_type: Option<&ItemKindRow>,
        category: Option<&ItemKindRow>,
        family: Option<&ItemKindRow>,
        slots: &HashMap<u32, u32>,
    ) -> ItemDef {
        let flags_of = |r: Option<&ItemKindRow>| r.map_or(0, |r| r.flags);
        let kind_flags = flags_of(item_type) | flags_of(category) | flags_of(family);
        let slot_id = item_type.map_or(0, |t| t.item_slot);
        let (item_slot, mut slot_flags) = match slots.get(&slot_id) {
            Some(&f) => (if kind_flags & 0x400 != 0 { slot_id } else { 0 }, f),
            None => (0, 0),
        };
        slot_flags |= row.equipped_slot_flags;
        let required_level = if row.flags & 1 == 0 && row.required_level != 0 { row.required_level } else { 1 };
        let mut max_stack = row.max_stack;
        if max_stack > 1 && row.max_charges > 1 {
            max_stack = 1;
        }
        if kind_flags & 4 == 0 && kind_flags & 0x100 == 0 && max_stack > 1 && row.flags & 0x4000 == 0 {
            max_stack = 1;
        }
        ItemDef {
            id: row.id,
            family: row.family,
            item_type: row.item_type,
            category: row.category,
            flags: row.flags,
            bind_flags: row.bind_flags,
            kind_flags,
            quality: row.quality,
            required_level,
            power_level: row.power_level,
            required_item_level: row.required_item_level,
            item_slot,
            slot_flags,
            max_stack,
            max_charges: row.max_charges,
            name_text: row.name_text,
            icon: row.icon.clone(),
            quest_activation: if kind_flags & 0x200 != 0 { row.quest_activation } else { 0 },
            class_required: row.class_required,
            race_required: row.race_required,
            faction_required: row.faction_required,
            prerequisite: row.prerequisite,
            proficiency: category.map_or(0, |c| c.proficiency),
            item_display: row.item_display,
            color_set: row.color_set,
            vendor_multiplier: [category, family, item_type]
                .iter()
                .map(|r| r.map_or(1.0, |r| r.vendor_multiplier))
                .product(),
            rune_instance: row.rune_instance,
            special: row.special,
            expiration_minutes: row.expiration_minutes,
            sell_currency: row.sell_currency,
            sell_amount: row.sell_amount,
            tradeskill_additive: row.tradeskill_additive,
            tradeskill_catalyst: row.tradeskill_catalyst,
            housing_decor: row.housing_decor,
            stat: row.stat,
            budget: row.budget,
            support_power: row.support_power,
            tooltip_text: row.tooltip_text,
            buy_currency: row.buy_currency,
            buy_amount: row.buy_amount,
            buy_stack: row.buy_stack,
        }
    }

    /// `IsEquippable` (`FUN_140417f60`).
    pub fn is_equippable(&self) -> bool {
        self.kind_flags & 0x400 != 0 && self.slot_flags != 0
    }

    /// `GetMaxStackCount` (`FUN_14041bab0`): 1 unless the kinds allow stacking (`kind_flags & 4`).
    pub fn max_stack_count(&self) -> u32 {
        if self.kind_flags & 4 != 0 { self.max_stack } else { 1 }
    }

    /// `IsUnique` (`FUN_1404199c0`).
    pub fn is_unique(&self) -> bool {
        self.bind_flags & 1 != 0 && (self.kind_flags & 0x100 != 0 || self.max_stack != 0)
    }

    /// `GetSlot` (`FUN_140418a50`): the lowest of the item's slot flags when it is equippable gear, else the
    /// lowest of its `ItemSlot`'s; `None` when there is none.
    pub fn slot(&self, slots: &HashMap<u32, u32>) -> Option<u32> {
        let lowest = |f: u32| (0..31).find(|b| f >> b & 1 != 0);
        if self.kind_flags & 0x400 != 0 {
            if let Some(b) = lowest(self.slot_flags) {
                return Some(b);
            }
        }
        slots.get(&self.item_slot).and_then(|&f| lowest(f))
    }

    /// `GetMaxDurability` (`FUN_14041afd0` -> `FUN_1403b5400`): armour and weapons (families 1 and 2) last their
    /// item level plus `bonus` (`GameFormula` 559 `dataint01`); everything else has none.
    pub fn max_durability(&self, bonus: i32) -> i32 {
        match self.family {
            1 | 2 => self.power_level as i32 + bonus,
            _ => 0,
        }
    }
}

/// `FUN_1403b5360`: the durability left, `durability` being the fraction the server sends. A fraction within 0x54
/// float steps of zero, or an item with no maximum, is 0; otherwise it rounds and is never below 1.
pub fn durability(max: i32, fraction: f32) -> i32 {
    if fraction.to_bits() & 0x7fff_ffff <= 0x54 || max == 0 {
        return 0;
    }
    match (max as f32 * fraction + 0.5) as i64 as i32 {
        0 => 1,
        n => n,
    }
}

/// `GameFormula` row of the vendor price curve (`0x436`, `FUN_14041d200`).
pub const PRICE_CURVE_FORMULA: u32 = 1078;
/// `GameFormula` row whose `dataint0..02` are the armour weights a need roll is limited to (`0x40c`,
/// `FUN_14070cce0`): the `ItemProficiency` bits of Heavy, Medium and Light Armor, heaviest first.
pub const NEED_ROLL_FORMULA: u32 = 1036;

/// `FUN_140569f10`: whether an item with `max` durability and `fraction` of it left needs a repair. A fraction
/// within 0x54 float steps of 1.0 does not; otherwise one whose durability ([`durability`]) is below its maximum.
pub fn needs_repair(max: i32, fraction: f32) -> bool {
    let bits = fraction.to_bits() as i32;
    let one: i32 = if bits ^ 0x3f80_0000 < 0 { 0x4080_0000 } else { 0x3f80_0000 };
    if one.wrapping_sub(bits).wrapping_abs() < 0x55 || max == 0 {
        return false;
    }
    (durability(max, fraction) as u32) < max as u32
}

/// `FUN_14041d200`, the price curve at `level`: with `x = level - dataint0` (unsigned),
/// `datafloat0 * e^(x * datafloat01) + datafloat02 * x^datafloat03` of `GameFormula` 1078.
fn price_curve(f: &openstar_rules::Formulas, level: u32) -> f32 {
    let x = level.wrapping_sub(f.int(PRICE_CURVE_FORMULA, 0, 0)) as f32;
    let fl = |c| f.float(PRICE_CURVE_FORMULA, c, 0.0);
    std::f32::consts::E.powf(x * fl(1)) * fl(0) + x.powf(fl(3)) * fl(2)
}

impl ItemDef {
    /// The levels block's `+0x88` (`FUN_14040d160` -> `FUN_14040bee0`): the item's base value, the price curve at
    /// its level times its quality (1 for none) and its kinds' vendor multipliers, truncated to 32 bits, and
    /// never 0. **PROVISIONAL**: the level and quality are the `Item2` row's; the client takes them from the
    /// instance when `Item2.flags` bit 20 is set.
    pub fn base_value(&self, f: &openstar_rules::Formulas) -> u32 {
        let quality = if self.quality == 0 { 1.0 } else { self.quality as f32 };
        match (price_curve(f, self.power_level) * quality * self.vendor_multiplier) as u64 as u32 {
            0 => 1,
            n => n,
        }
    }

    /// The levels block's first sell price (`+0x58` amount, `+0x60` currency type; `FUN_14040d160`), as
    /// `(currency type, amount)`. A row with no sell currencies sells for credits (type 1): its base value times
    /// `GameFormula` 1026 `datafloat0` (`FUN_14040bfb0`), truncated, never 0. Otherwise the row's first sell
    /// currency and amount. Either is dropped (amount 0, type 15) when the item cannot be sold (`kind_flags & 0x20`
    /// clear, or family 24) and the price is a nonzero amount of a currency type below 15.
    ///
    /// **PROVISIONAL**: `FUN_14040bfb0`'s arguments are taken as the base value's (Ghidra shows none); the
    /// type-15 exceptions (`+0x64..+0x6c`) and the second sell price are not modelled.
    pub fn sell_price(&self, f: &openstar_rules::Formulas) -> (u32, u64) {
        let (currency, amount) = if self.sell_currency == [0, 0] {
            let price = (self.base_value(f) as f32 * f.float(SELL_PRICE_FORMULA, 0, 0.0)) as i64 as i32;
            (1, if price == 0 { 1 } else { price as u32 as u64 })
        } else {
            (self.sell_currency[0], u64::from(self.sell_amount[0]))
        };
        let unsellable = self.kind_flags & 0x20 == 0 || self.family == UNSELLABLE_FAMILY;
        if unsellable && amount != 0 && currency < 15 { (15, 0) } else { (currency, amount) }
    }

    /// What a vendor asks for one of it, before the vendor's multiplier: the base value in credits when the row names
    /// no currency, else the row's two amounts, in group currencies with `flags & 0x200`. An amount of 0 is no price
    /// (money type 0).
    pub fn buy_prices(&self, f: &openstar_rules::Formulas) -> [Money; 2] {
        if self.buy_currency == [0, 0] {
            return [Money::credits(i64::from(self.base_value(f))), Money::new(0)];
        }
        [0, 1].map(|i| {
            let (currency, amount) = (self.buy_currency[i] as i32, i64::from(self.buy_amount[i]));
            if amount == 0 {
                Money::new(0)
            } else if self.flags & 0x200 != 0 {
                Money { amount, alt_type: currency, ..Money::new(currency_type::GROUP_CURRENCY) }
            } else {
                Money { amount, ..Money::new(currency) }
            }
        })
    }
}

/// `GameFormula` row whose `datafloat0` scales an item's base value to its default sell price (`FUN_14040bfb0`).
pub const SELL_PRICE_FORMULA: u32 = 1026;
/// The family whose items never sell to a vendor (`FUN_14040d160`).
const UNSELLABLE_FAMILY: u32 = 24;

/// `GameFormula` row whose `dataint0` is the Holo-Wardrobe's unlock price per item level (`FUN_14041c210`).
const COSTUME_UNLOCK_COST_FORMULA: u32 = 1204;

/// `FUN_1403b54a0`: the cost to repair an item with `max` durability and `fraction` of it left, `GameFormula` 559
/// `datafloat03` (`factor`) of its base value for each part of the maximum lost; 0 when it lacks none.
pub fn repair_cost(max: i32, fraction: f32, base_value: u32, factor: f32) -> u64 {
    if max == 0 {
        return 0;
    }
    let left = durability(max, fraction);
    if left == max {
        return 0;
    }
    let lost = (max as u32).wrapping_sub(left as u32) as f32 / max as u32 as f32;
    (factor * lost * base_value as f32 + 0.5) as u64
}

/// `FUN_1403b4710(world, item, levels)` for the local player: 0 when it may use the item, else the error. 0x27 its
/// race is not in `raceRequired`, 0x28 its class not in `classRequired`, 0x90 it fails the item's prerequisite,
/// 0x29 it lacks the item category's proficiency (`FUN_1403ca2b0`), 0x2a its level is below the required one.
/// With no player unit the race and class are taken as 0x11 and 0x17, as the client does.
///
/// **PROVISIONAL**: the required faction (`+0x194`, against `world + 0x1bf0`'s vtable `+0x18`, error 0x84) and the
/// levels block's second prerequisite (`+0x110`) pass; a prerequisite needing a condition not built passes; the
/// required level is the `Item2` row's (the client reads the instance's levels block when there is one).
pub(crate) fn use_error(u: &Units, data: &ItemData, def: &ItemDef) -> u32 {
    let player = u.player();
    let unit = player.and_then(|p| u.get(p).map(|s| (s.race, s.class_id, s.level)));
    let (race, class, level) = unit.unwrap_or((0x11, 0x17, 0));
    let lacks = |mask: u32, id: u32| mask != 0 && mask & (1u32 << (id.wrapping_sub(1) & 0x1f)) == 0;
    if lacks(def.race_required, race) {
        return 0x27;
    }
    if lacks(def.class_required, class) {
        return 0x28;
    }
    if def.prerequisite != 0 && u.check_prerequisite(player.unwrap_or(0), def.prerequisite) == Some(false) {
        return 0x90;
    }
    let mask = data.proficiencies.get(&def.proficiency).copied().unwrap_or(0);
    if mask != 0 && u.item_proficiencies() & mask == 0 {
        return 0x29;
    }
    if level < def.required_level { 0x2a } else { 0 }
}

/// `FUN_14070cce0`: whether the local player may roll need on `def`. It must be usable now or at a higher level
/// ([`use_error`] 0 or 0x2a). Equippable gear (`kind_flags & 0x400` and slot flags) whose proficiency is one of
/// the armour weights of `GameFormula` 1036 must also be the heaviest of those weights the player has: the weights
/// are tried heaviest first, and one the player has that the item is not ends the search.
pub(crate) fn can_need(u: &Units, data: &ItemData, def: &ItemDef) -> bool {
    let code = use_error(u, data, def);
    if code != 0 && code != 0x2a {
        return false;
    }
    if def.kind_flags & 0x400 == 0 || def.slot_flags == 0 {
        return true;
    }
    let f = u.formulas();
    let weights = [0, 1, 2].map(|c| f.int(NEED_ROLL_FORMULA, c, 0));
    let item = data.proficiencies.get(&def.proficiency).copied().unwrap_or(0);
    if item & (weights[0] | weights[1] | weights[2]) == 0 {
        return true;
    }
    let player = u.item_proficiencies();
    for w in weights {
        if item & w != 0 {
            return true;
        }
        if player & w != 0 {
            break;
        }
    }
    false
}

/// What the item getters read of the game data.
#[derive(Debug, Clone, Default)]
pub struct ItemData {
    /// Every `Item2.tbl` row's record.
    pub items: HashMap<u32, ItemDef>,
    /// `Item2Type.tbl`, `Item2Category.tbl`, `Item2Family.tbl` by id.
    pub types: HashMap<u32, ItemKindRow>,
    pub categories: HashMap<u32, ItemKindRow>,
    pub families: HashMap<u32, ItemKindRow>,
    /// `ItemSlot.tbl` `equippedSlotFlags` by id.
    pub slots: HashMap<u32, u32>,
    /// `ItemSlot.tbl` weights for the average item level by id.
    pub slot_weights: HashMap<u32, openstar_rules::creature::ItemSlotWeight>,
    /// `UnitProperty2.tbl` `localizedTextId` by id (`GetPropertyName`).
    pub properties: HashMap<u32, u32>,
    /// `GameFormula` 559 `dataint01`.
    pub durability_bonus: i32,
    /// The `LocalizedText` strings the rows name.
    pub texts: HashMap<u32, String>,
    /// `VirtualItem.tbl` rows by ID.
    pub virtual_items: HashMap<u32, VirtualItemRow>,
    /// `ItemProficiency.tbl` `bitMask` by `ID`.
    pub proficiencies: HashMap<u32, u32>,
    /// `ItemQuality.tbl` rows by `ID` (`FUN_14020ce20`).
    pub qualities: HashMap<u32, QualityRow>,
    /// `ItemRuneInstance.tbl` rows by `ID` (`FUN_14020df20`).
    pub rune_instances: HashMap<u32, RuneInstanceRow>,
    /// `ItemSpecial.tbl` rows by `ID`.
    pub specials: HashMap<u32, ItemSpecialRow>,
    /// `ItemStat.tbl` rows by `ID`: `itemStatTypeEnum00..04`, `itemStatData00..04`.
    pub stats: HashMap<u32, ([u32; 5], [u32; 5])>,
    /// `ItemBudget.tbl` rows by `ID`: `budget00..04`.
    pub budgets: HashMap<u32, [f32; 5]>,
    /// What the stat formulas read of `UnitProperty2.tbl`, by `ID`.
    pub stat_properties: HashMap<u32, StatProperty>,
    /// `ItemProficiency.tbl` `localizedTextIdString` by `ID`.
    pub proficiency_texts: HashMap<u32, u32>,
    /// `Faction2.tbl` `localizedTextIdName` by `ID`.
    pub faction_texts: HashMap<u32, u32>,
    /// `Salvage.tbl` `level`s by `item2TypeId`.
    pub salvage: HashMap<u32, Vec<u32>>,
    /// `SalvageException.tbl` `flags` by `item2Id`.
    pub salvage_exceptions: HashMap<u32, u32>,
}

/// What the rune slot and runecrafting cost helpers read of an `ItemQuality.tbl` row.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct QualityRow {
    /// `runeCostMultiplier` (`+0x0c`).
    pub rune_cost_multiplier: f32,
    /// `defaultRunes` (`+0x24`).
    pub default_runes: u32,
    /// `maxRunes` (`+0x28`).
    pub max_runes: u32,
}

/// What the rune slot count reads of an `ItemRuneInstance.tbl` row.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct RuneInstanceRow {
    /// `definedSocketCount` (`+0x04`).
    pub defined_socket_count: u32,
    /// `socketCountMax` (`+0x30`).
    pub socket_count_max: u32,
    /// `definedSocketType00..07` (`+0x08`): `Item.CodeEnumRuneType`s.
    pub defined_socket_types: [u32; 8],
}

/// An `ItemSpecial.tbl` row's spells, which go to the levels block's `+0x114` / `+0x118` (`FUN_14040c310`).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct ItemSpecialRow {
    /// `spell4IdOnActivate` (`+0x10`, levels block `+0x114`).
    pub spell_on_activate: u32,
    /// `spell4IdOnEquip` (`+0x0c`, levels block `+0x118`).
    pub spell_on_equip: u32,
    /// `prerequisiteIdGeneric00` (`+0x04`, levels block `+0x110` when there is an activate spell).
    pub prerequisite: u32,
}

/// A `VirtualItem.tbl` row: a quest token shown in the inventory's virtual list.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct VirtualItemRow {
    /// `buttonIcon` (`+0x08`).
    pub icon: String,
    /// `item2TypeId` (`+0x10`).
    pub item_type: u32,
    /// `localizedTextIdName` (`+0x14`).
    pub name_text: u32,
    /// `localizedTextIdFlavor` (`+0x18`).
    pub flavor_text: u32,
}

impl ItemData {
    /// The records for these rows, each from its type, category and family.
    pub fn from_rows(
        rows: &[Item2Row],
        types: HashMap<u32, ItemKindRow>,
        categories: HashMap<u32, ItemKindRow>,
        families: HashMap<u32, ItemKindRow>,
        slots: HashMap<u32, u32>,
    ) -> ItemData {
        let items = rows
            .iter()
            .map(|r| {
                let def = ItemDef::build(
                    r,
                    types.get(&r.item_type),
                    categories.get(&r.category),
                    families.get(&r.family),
                    &slots,
                );
                (r.id, def)
            })
            .collect();
        ItemData { items, types, categories, families, slots, ..ItemData::default() }
    }

    /// The text ids the host should fill [`ItemData::texts`] with.
    pub fn text_ids(&self) -> Vec<u32> {
        let kinds = self.types.values().chain(self.categories.values()).chain(self.families.values());
        self.items
            .values()
            .flat_map(|d| [d.name_text, d.tooltip_text])
            .chain(self.proficiency_texts.values().copied())
            .chain(self.faction_texts.values().copied())
            .chain(kinds.map(|k| k.text_id))
            .chain(self.properties.values().copied())
            .chain(SLOT_NAMES.iter().map(|&(_, t)| t))
            .chain(self.virtual_items.values().flat_map(|v| [v.name_text, v.flavor_text]))
            .filter(|&t| t != 0)
            .collect()
    }

    /// A string, "" when unknown.
    pub fn text(&self, id: u32) -> &str {
        self.texts.get(&id).map_or("", String::as_str)
    }
}

/// `GameFormula` row whose `dataint01` is the item level below which gear has no rune slots (`0x400`,
/// `FUN_14040efb0`).
pub const RUNE_SLOT_LEVEL_FORMULA: u32 = 0x400;
/// `GameFormula` row whose `dataint03` is the rune slot maximum of an item with `Item2.flags` bit 20 and an
/// instance quality (`0x94e`, `FUN_14040efb0`; 3 without the row).
pub const RUNE_SLOT_OVERRIDE_FORMULA: u32 = 0x94e;

/// An item's rune layout: the 16-byte block `FUN_14056a430` unpacks from the layout word (`item+0xDC`) into the
/// instance's `+0x60`.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct RuneLayout {
    /// Bytes 0..7: each slot's socket type (3 bits each from bit 7 up), [`socket_type_bit`] gives its element.
    pub types: [u8; 8],
    /// Byte 8: bits 3..5, slots added to the item's base count.
    pub added: u8,
    /// Byte 9: bits 0..2, slots added past that, up to the maximum.
    pub bonus: u8,
    /// `+0x0c`: bit 6. Not read by the natives built here.
    pub flag: bool,
}

impl RuneLayout {
    /// `FUN_14056a430`'s unpacking of the layout word.
    pub fn unpack(w: u32) -> RuneLayout {
        let types = std::array::from_fn(|i| (w >> (7 + 3 * i) & 7) as u8);
        RuneLayout { types, added: (w >> 3 & 7) as u8, bonus: (w & 7) as u8, flag: w >> 6 & 1 != 0 }
    }
}

/// `FUN_14040f2b0`: a socket type's element bit; 7 gives 0x40, which any rune fits.
pub fn socket_type_bit(socket_type: u8) -> u32 {
    match socket_type {
        1..=7 => 1 << (socket_type - 1),
        _ => 0,
    }
}

/// The parts of an item's levels block (the 0x138 bytes `FUN_14040c610` fills; the static one at item record
/// `+0x08`, an instance's at `+0x48`) the rune natives read.
///
/// **PROVISIONAL**: the quality and level are the `Item2` row's. The client takes both from the instance's
/// `ItemRecord.unknown_a0` data (`FUN_140445320`) when `Item2.flags` bit 20 is set, and then sets `flags` bit 3;
/// that data, and level scaling (which empties the layout), are not modelled.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct ItemLevels {
    /// `+0x00`: the quality (`ItemQuality.tbl` row).
    pub quality: u32,
    /// `+0x04`: the item level.
    pub level: u32,
    /// `+0x08`: the required level.
    pub required_level: u32,
    /// `+0x20`: bit 0 `Item2.flags & 0x8000`, bit 3 an instance quality.
    pub flags: u32,
    /// `+0x12c`: `Item2.flags` bit 12, a bonus rune slot.
    pub bonus_slot: u32,
    /// `+0x130`: the rune slot count (`FUN_14040cf90`).
    pub rune_slots: u32,
}

impl ItemData {
    /// `FUN_14040efb0(item2, levels)`: the item's base, maximum and second maximum rune slot counts. Only armour
    /// and weapons (families 1 and 2) of at least `GameFormula` 0x400 `dataint01`'s level have any. The base is
    /// the `ItemRuneInstance` row's `definedSocketCount` (the quality's `defaultRunes` without one) plus the bonus
    /// slot; the maximum the row's `socketCountMax` when not 0, else the quality's `maxRunes` plus the bonus slot
    /// (`GameFormula` 0x94e `dataint03` for an instance quality on an `Item2.flags` bit 20 item), at most 8. A
    /// missing quality row gives none.
    pub fn rune_slot_limits(&self, def: &ItemDef, levels: &ItemLevels, f: &openstar_rules::Formulas) -> (u32, u32, u32) {
        if !(1..=2).contains(&def.family) || levels.level < f.int(RUNE_SLOT_LEVEL_FORMULA, 1, 0) {
            return (0, 0, 0);
        }
        let Some(quality) = self.qualities.get(&levels.quality) else { return (0, 0, 0) };
        let instance = self.rune_instances.get(&def.rune_instance);
        let base = instance.map_or(quality.default_runes, |r| r.defined_socket_count).wrapping_add(levels.bonus_slot);
        let max = if def.flags & 0x10_0000 != 0 && levels.flags & 8 != 0 {
            f.int(RUNE_SLOT_OVERRIDE_FORMULA, 3, 3)
        } else {
            match instance.map_or(0, |r| r.socket_count_max) {
                0 => quality.max_runes.wrapping_add(levels.bonus_slot),
                n => n,
            }
        };
        let max = max.min(8);
        (base.min(max), max, max)
    }

    /// The levels block of `def` with rune layout `layout` (`FUN_14040c610` -> `FUN_14040d060` -> `FUN_14040cf90`):
    /// the slot count is the base plus the layout's added slots, at most the maximum, plus its bonus slots, at most
    /// the second maximum. An item with no layout word has the base.
    pub fn levels(&self, def: &ItemDef, layout: &RuneLayout, f: &openstar_rules::Formulas) -> ItemLevels {
        let mut levels = ItemLevels {
            quality: def.quality,
            level: def.power_level,
            required_level: def.required_level,
            flags: u32::from(def.flags & 0x8000 != 0),
            bonus_slot: def.flags >> 12 & 1,
            rune_slots: 0,
        };
        let (base, max, max2) = self.rune_slot_limits(def, &levels, f);
        let count = base.wrapping_add(u32::from(layout.added)).min(max);
        levels.rune_slots = count.wrapping_add(u32::from(layout.bonus)).min(max2);
        levels
    }

    /// Whether `def` has an `ItemSpecial` row with a spell (its levels block's `+0x114` or `+0x118` is set,
    /// `FUN_14040c310`). **PROVISIONAL**: the row is looked up through a cache keyed by `itemSpecialId00`
    /// (`FUN_14040fa40`), taken to be `ItemSpecial.tbl`'s.
    pub fn has_special_spell(&self, def: &ItemDef) -> bool {
        def.special != 0
            && self.specials.get(&def.special).is_some_and(|s| s.spell_on_activate != 0 || s.spell_on_equip != 0)
    }
}

/// One of the local player's items (`ItemRecord`).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ItemInstance {
    pub guid: u64,
    pub item_id: u32,
    pub location: u16,
    pub slot: u32,
    pub stack_count: u32,
    pub charges: u32,
    /// A fraction of the maximum.
    pub durability: f32,
    /// Bit 0: soulbound; bit 3: no return window (0x0567 rewrites them).
    pub flags: u8,
    /// `item+0xEC`: the clock its return window ends at, 0 without one.
    pub return_end: u32,
    /// `item+0x88`: the packed dye word (`ItemRecord.unknown_44`). With bit 31 set, bits 0-9, 10-19 and 20-29 are
    /// the three channels' `DyeColorRamp.rampIndex` (`FUN_14073f5c0` reads it for `Game.Costume`).
    pub dyes: u32,
    /// `item+0xDC`: the packed rune layout word (`ItemRecord.unknown_30`, 0x056B, 0x056D), unpacked by
    /// [`RuneLayout::unpack`].
    pub rune_layout: u32,
    /// `item+0xBC..`: the socketed runes' `Item2` ids in slot order (`ItemRecord.unknown_88`, 0x056D), 0 for an
    /// empty slot.
    pub runes: [u32; 8],
}

/// The runes of a record's list, the slots past it empty.
fn rune_list(values: &[u32]) -> [u32; 8] {
    let mut runes = [0; 8];
    for (slot, &id) in runes.iter_mut().zip(values) {
        *slot = id;
    }
    runes
}

/// The location and slot in a message's inventory id.
fn place(inventory_id: u64) -> (u16, u32) {
    ((inventory_id >> 8 & 0xff) as u16, (inventory_id & 0xff) as u32)
}

impl ItemInstance {
    fn from_record(r: &ItemRecord, clock: u32) -> ItemInstance {
        ItemInstance {
            rune_layout: r.unknown_30,
            runes: rune_list(&r.unknown_88),
            guid: r.item_guid,
            item_id: r.item_id,
            location: r.location.location,
            slot: r.location.slot,
            stack_count: r.stack_count,
            charges: r.charges,
            durability: r.durability,
            flags: r.flags,
            return_end: if r.return_time_ms == 0 { 0 } else { clock.wrapping_add(r.return_time_ms) },
            dyes: r.unknown_44,
        }
    }

    /// `FUN_1403d8bc0`: what is left at `clock` of the time it can go back to the vendor for its price, in ms. None with
    /// flag 8.
    pub fn return_left_ms(&self, clock: u32) -> u32 {
        if self.flags & 8 != 0 || self.return_end == 0 {
            return 0;
        }
        (self.return_end.wrapping_sub(clock) as i32).max(0) as u32
    }

    /// `FUN_14056a3f0`: whether it is bound to its owner. `bindFlags & 8` binds from the start, and what expires, has
    /// `Item2.flags & 0xc0` or is of kinds without flag 0x80 counts as bound; else flag 1.
    pub(crate) fn is_bound(&self, def: &ItemDef) -> bool {
        def.bind_flags & 8 != 0
            || def.flags & 0xc0 != 0
            || def.expiration_minutes != 0
            || def.kind_flags & 0x80 == 0
            || self.flags & 1 != 0
    }

    /// `GetInventoryId` (`FUN_14041a1d0`): location and slot packed in 16 bits, or -1 when nowhere.
    pub fn inventory_id(&self) -> i32 {
        if self.location < 300 {
            i32::from(self.location << 8 | (self.slot & 0xff) as u16)
        } else {
            -1
        }
    }
}

/// The scan mask bits of `FUN_1403ac840(world + 0xa0, mask, item)` and the container each counts: the world's
/// containers are 0x18 bytes apart from `+0xa0` in the order of [`LOOKUP_LOCATIONS`] (locations 0, 1, 2, 10, 5, 8,
/// 9; the inventory at `+0xb8` and the realm bank at `+0xe8` agree).
const SCAN_MASK_LOCATIONS: [(u32, u16); 7] =
    [(0x1, 0), (0x2, 1), (0x4, 2), (0x400, 10), (0x20, 5), (0x100, 8), (0x200, 9)];
/// The mask bits that also add the supply satchel's count of the item's material.
const SCAN_MASK_SATCHEL: u32 = 0x42;

/// `Item2.flags`: an item that cannot be deleted (`FUN_1403c1360`, `FUN_140419dd0`).
pub(crate) const NOT_DELETABLE: u32 = 0x1_0000;

/// The type and id of [`Units::lock_moves`]' cooldown entry.
const MOVE_LOCK_KIND: u8 = 3;
const MOVE_LOCK: u32 = 0x309;

impl Units {
    /// `FUN_1403ac840`: the count of item `item_id` in the containers `mask` names ([`SCAN_MASK_LOCATIONS`]), an
    /// item counting its stack (1 when that is 0), plus, for any of the bits 0x42, the supply satchel's count of
    /// the item's tradeskill material (its record's `+0x1c8`, [`Units::material_of`]; none adds 0).
    pub fn item_count(&self, mask: u32, item_id: u32) -> u32 {
        let locations: Vec<u16> =
            SCAN_MASK_LOCATIONS.iter().filter(|&&(bit, _)| mask & bit != 0).map(|&(_, l)| l).collect();
        let held: u32 = self
            .inventory
            .borrow()
            .values()
            .filter(|i| i.item_id == item_id && locations.contains(&i.location))
            .map(|i| i.stack_count.max(1))
            .sum();
        let satchel = if mask & SCAN_MASK_SATCHEL != 0 {
            match self.material_of(item_id) {
                0 => 0,
                material => self.satchel_count(material),
            }
        } else {
            0
        };
        held.wrapping_add(satchel)
    }

    /// The local player's items, by guid order.
    pub fn items(&self) -> Vec<ItemInstance> {
        let mut v: Vec<ItemInstance> = self.inventory.borrow().values().copied().collect();
        v.sort_by_key(|i| (i.location, i.slot, i.guid));
        v
    }

    /// The item `guid`.
    pub fn item(&self, guid: u64) -> Option<ItemInstance> {
        self.inventory.borrow().get(&guid).copied()
    }

    /// The item at `location` / `slot`.
    pub fn item_at(&self, location: u16, slot: u32) -> Option<ItemInstance> {
        self.inventory.borrow().values().find(|i| i.location == location && i.slot == slot).copied()
    }

    /// An item record of 0x025E or 0x0111: a new item, in place of whatever held its location before. Location 4
    /// is the ability list, not an item.
    pub(crate) fn add_item_record(&self, r: &ItemRecord) {
        if r.location.location == ABILITY_LOCATION {
            return;
        }
        let mut inv = self.inventory.borrow_mut();
        inv.retain(|_, i| !(i.location == r.location.location && i.slot == r.location.slot));
        inv.insert(r.item_guid, ItemInstance::from_record(r, self.clock()));
    }

    /// `FUN_14056b030`: whether `i` can go to another player: the vtable `+0x68` test (`FUN_14056a2b0`) for nobody in
    /// particular. The account needs the `Trading` property, and `TradeskillMatTrading` for a crafting material
    /// (`FUN_1403a69b0`).
    pub(crate) fn is_tradeable(&self, def: &ItemDef, i: &ItemInstance) -> bool {
        use crate::reward_property::{TRADESKILL_MAT_TRADING, TRADING};
        let equipped_bag = i.location == EQUIPPED_LOCATION && (17..=20).contains(&i.slot);
        self.reward_property_int(TRADING, 0) != 0
            && !equipped_bag
            && i.flags & 0x80 == 0
            && !i.is_bound(def)
            && (self.material_of(i.item_id) == 0 || self.reward_property_int(TRADESKILL_MAT_TRADING, 0) != 0)
    }

    /// The cooldown entry the client starts with each 0x0182 (`FUN_1403c17d0`): until the server answers, or for 10
    /// seconds, no other item moves.
    pub(crate) fn lock_moves(&self) {
        self.set_cooldown(MOVE_LOCK_KIND, 0, MOVE_LOCK, 10_000);
    }

    /// `FUN_1407a0390` on that entry: 0x0568, 0x0569, 0x056A and 0x017F end it.
    fn unlock_moves(&self) {
        self.set_cooldown(MOVE_LOCK_KIND, 0, MOVE_LOCK, 0);
    }

    /// Whether the server still owes an answer to a move.
    pub(crate) fn moves_locked(&self) -> bool {
        self.cooldowns().iter().any(|c| c.kind == MOVE_LOCK_KIND && c.cooldown_id == MOVE_LOCK)
    }

    /// 0x056A (`FUN_1403b7770`): how a move or another item request went.
    pub(crate) fn item_operation_done(&self, error: u32) {
        if error != 0 {
            self.item_error(error);
        }
        self.unlock_moves();
    }

    /// What 0x0568 and 0x0569 ask for besides `PlayerEquippedItemChanged`.
    fn items_moved(&self) {
        self.request_event(Throttled::UpdateInventory);
        self.request_event(Throttled::PersonaUpdateCharacterStats);
    }

    /// `PlayerEquippedItemChanged(eSlot, itemNew, itemOld)`, nil for no item.
    fn fire_equipped_changed(&self, slot: u32, new: Option<u64>, old: Option<u64>) {
        let item = |guid: Option<u64>| guid.map_or(EventArg::Nil, EventArg::ItemInstance);
        self.fire("PlayerEquippedItemChanged", vec![EventArg::Int(i64::from(slot)), item(new), item(old)]);
    }

    /// 0x0111 (`FUN_1403b8380`): the new item, then `ItemAdded(itemData, nCount, eReason, itemInstance)`
    /// (`FUN_1403b8060`, `"oiiO"`) unless the reason is [`SILENT_REASON`], and `UpdateInventory`. An ability record
    /// is not an item and fires `AbilityBookChange` instead. What the new item replaces goes without an event.
    /// **PROVISIONAL**: the fourth argument is taken to be the instance (no stock handler reads it). Some
    /// reasons add `ChannelUpdate_Loot` or `ChannelUpdate_Crafting` ([`crate::loot`]).
    pub(crate) fn item_added(&self, r: &ItemRecord, reason: u8) {
        self.add_item_record(r);
        if r.location.location == ABILITY_LOCATION {
            if reason != SILENT_REASON {
                self.fire("AbilityBookChange", Vec::new());
            }
            return;
        }
        // It is added as new, 0x025E's are not (PROVISIONAL, the client's flag argument is not traced).
        self.new_items.borrow_mut().insert(r.item_guid);
        self.fire_item_gained(r.item_id, r.stack_count, reason, r.item_guid);
        self.request_event(Throttled::UpdateInventory);
    }

    fn fire_item_gained(&self, item_id: u32, count: u32, reason: u8, guid: u64) {
        if reason != SILENT_REASON {
            let args = vec![
                EventArg::Item(item_id),
                EventArg::Int(count.into()),
                EventArg::Int(reason.into()),
                EventArg::ItemInstance(guid),
            ];
            self.fire("ItemAdded", args);
            self.tell_item_gained(EventArg::ItemInstance(guid), count, reason);
        }
    }

    /// `FUN_1403b8250`: `ItemRemoved(itemData, nCount, eReason)`, or `ItemSentToCrate` for the housing crate.
    /// **PROVISIONAL**: silent for [`SILENT_REASON`], as the occupant an added item replaces goes with that reason.
    fn fire_item_lost(&self, item_id: u32, count: u32, reason: u8) {
        if reason != SILENT_REASON {
            let name = if reason == HOUSING_CRATE_REASON { "ItemSentToCrate" } else { "ItemRemoved" };
            self.fire(name, vec![EventArg::Item(item_id), EventArg::Int(count.into()), EventArg::Int(reason.into())]);
        }
    }

    /// Applies `msg` if it is an item message; returns whether it was one. Unknown guids are ignored.
    pub(crate) fn apply_items(&self, msg: &AnyMessage) -> bool {
        let mut inv = self.inventory.borrow_mut();
        match msg {
            AnyMessage::ItemRemove(m) => {
                self.new_items.borrow_mut().remove(&m.item_guid);
                if let Some(i) = inv.remove(&m.item_guid) {
                    self.fire_item_lost(i.item_id, i.stack_count, m.reason);
                    self.request_event(Throttled::UpdateInventory);
                }
            }
            AnyMessage::ItemStackCount(m) => {
                if let Some(i) = inv.get_mut(&m.item_guid) {
                    self.unlock_moves();
                    let old = std::mem::replace(&mut i.stack_count, m.stack_count);
                    if m.stack_count > old {
                        self.fire_item_gained(i.item_id, m.stack_count - old, m.reason, m.item_guid);
                    } else {
                        self.fire_item_lost(i.item_id, old - m.stack_count, m.reason);
                    }
                    self.request_event(Throttled::UpdateInventory);
                }
            }
            // 0x0567 (inline at 0x1403eeeac).
            AnyMessage::ItemFlags(m) => {
                if let Some(i) = inv.get_mut(&m.item_guid) {
                    i.flags = m.flags;
                }
            }
            AnyMessage::ItemOperationError(m) => self.item_operation_done(m.error),
            AnyMessage::ItemCharges(m) => {
                if let Some(i) = inv.get_mut(&m.item_guid) {
                    i.charges = m.charges;
                }
            }
            AnyMessage::ItemDurability(m) => {
                if let Some(i) = inv.get_mut(&m.item_guid) {
                    // FUN_1403b9690: `ItemDurabilityUpdate(item, nPreviousDurability)`, in points.
                    let previous = std::mem::replace(&mut i.durability, m.durability);
                    let args = vec![EventArg::ItemInstance(m.item_guid), EventArg::ItemDurability(i.item_id, previous)];
                    self.fire("ItemDurabilityUpdate", args);
                }
            }
            // The buyback entries (`world + 0x6330`, `crate::vendor`); an unknown id in 0x00BD fires nothing.
            // PROVISIONAL: an entry whose item `Item2.tbl` lacks is kept, and left out when they are listed.
            AnyMessage::BuybackItemList(m) => {
                self.vending.borrow_mut().buyback = m.items.clone();
                self.fire("BuybackItemsUpdated", Vec::new());
            }
            AnyMessage::BuybackItemAdded(m) => {
                self.vending.borrow_mut().buyback.push(m.item.clone());
                self.fire("BuybackItemsUpdated", Vec::new());
            }
            AnyMessage::BuybackItemRemoved(m) => {
                let mut vending = self.vending.borrow_mut();
                if let Some(at) = vending.buyback.iter().position(|i| i.buyback_id == m.buyback_id) {
                    vending.buyback.remove(at);
                    self.fire("BuybackItemsUpdated", Vec::new());
                }
            }
            // The handler splits the inventory id with >> 8 and & 0xff.
            AnyMessage::ItemMove(m) => {
                let to = place(m.inventory_id);
                let previous = inv.values().find(|i| (i.location, i.slot) == to).map(|i| i.guid);
                let Some(i) = inv.get_mut(&m.item_guid) else { return true };
                let from = (i.location, i.slot);
                (i.location, i.slot) = to;
                drop(inv);
                self.unlock_moves();
                self.items_moved();
                // FUN_1403b7300: `PlayerEquippedItemChanged(eSlot, itemNew, itemOld)` for each equipped slot.
                if to.0 == EQUIPPED_LOCATION {
                    self.fire_equipped_changed(to.1, Some(m.item_guid), previous.filter(|&p| p != m.item_guid));
                }
                if from.0 == EQUIPPED_LOCATION && from != to {
                    self.fire_equipped_changed(from.1, None, Some(m.item_guid));
                }
            }
            // 0x0568 (FUN_1403b74e0): two items take their new places, ignored unless one of them goes where the
            // other is.
            AnyMessage::ItemSwap(m) => {
                let [a, b] = &m.placements;
                let at = |guid: u64| inv.get(&guid).map(|i| (i.location, i.slot));
                let (Some(was_a), Some(was_b)) = (at(a.item_guid), at(b.item_guid)) else { return true };
                let (to_a, to_b) = (place(a.inventory_id), place(b.inventory_id));
                if to_b != was_a && to_a != was_b {
                    return true;
                }
                for (guid, to) in [(a.item_guid, to_a), (b.item_guid, to_b)] {
                    if let Some(i) = inv.get_mut(&guid) {
                        (i.location, i.slot) = to;
                    }
                }
                drop(inv);
                self.unlock_moves();
                self.items_moved();
                for (to, new, old) in [(to_a, a.item_guid, b.item_guid), (to_b, b.item_guid, a.item_guid)] {
                    if to.0 == EQUIPPED_LOCATION {
                        self.fire_equipped_changed(to.1, Some(new), Some(old));
                    }
                }
            }
            // 0x056B (FUN_1403b85a0): the three per-instance words, of which the rune layout (`item+0xDC`) is
            // kept; the item is rebuilt (FUN_14056a430) and `ItemModified(item)` fires.
            AnyMessage::ItemInstanceData(m) => {
                let Some(i) = inv.get_mut(&m.item_guid) else { return true };
                i.rune_layout = m.unknown_10;
                drop(inv);
                self.fire("ItemModified", vec![EventArg::ItemInstance(m.item_guid)]);
            }
            // 0x056D (FUN_14056aba0): the rune layout and the socketed runes, then the same rebuild and event.
            // PROVISIONAL: the slots past the list are taken to be emptied; the handler copies `value_count`
            // entries to `item+0xBC` and whether it clears the rest is not traced.
            AnyMessage::ItemSlotValues(m) => {
                let Some(i) = inv.get_mut(&m.item_guid) else { return true };
                i.rune_layout = m.unknown_8;
                i.runes = rune_list(&m.values);
                drop(inv);
                self.fire("ItemModified", vec![EventArg::ItemInstance(m.item_guid)]);
            }
            other => {
                drop(inv);
                return self.apply_xp(other);
            }
        }
        true
    }
}

/// A `Game.ItemData`: one of the player's items, or an `Item2` row.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LuaItem {
    Instance(u64),
    Data(u32),
    /// An `Item2` row with a stack count, as `FUN_140415e70` builds one (the supply satchel's entries).
    Stack(u32, u32),
}

/// `FUN_1403a7c50`: the local player's average item level from its equipped items
/// ([`openstar_rules::creature::average_item_level`]). PROVISIONAL: an item's level is its `powerLevel`, as in
/// `GetEffectiveLevel`; the client reads the instance's levels block, which level scaling and `Item2.flags & 8`
/// can change.
pub(crate) fn average_item_level(lua: &Lua, u: &Units, level: u32) -> f32 {
    use openstar_rules::creature::{average_item_level, AVERAGED_EQUIP_SLOTS};
    let d = data(lua);
    let equipped = AVERAGED_EQUIP_SLOTS.iter().filter_map(|&slot| {
        let item = u.item_at(EQUIPPED_LOCATION, slot)?;
        d.items.get(&item.item_id).map(|def| (def.item_slot, def.power_level))
    });
    average_item_level(equipped.collect::<Vec<_>>(), &d.slot_weights, level)
}

/// The attached item data; empty when none is.
pub(crate) fn data(lua: &Lua) -> Rc<ItemData> {
    lua.app_data_ref::<Rc<ItemData>>().map(|d| Rc::clone(&d)).unwrap_or_default()
}

pub(crate) fn item_of(v: &Value) -> Option<LuaItem> {
    let Value::UserData(ud) = v else { return None };
    ud.borrow::<LuaItem>().ok().map(|i| *i)
}

/// The instance a value names, if it still exists.
pub(crate) fn instance_of(lua: &Lua, v: &Value) -> Option<ItemInstance> {
    match item_of(v)? {
        LuaItem::Instance(guid) => units(lua)?.item(guid),
        LuaItem::Data(_) | LuaItem::Stack(..) => None,
    }
}

/// The item id a value names: a `Game.ItemData`, or a number (`FUN_140417bf0`).
pub(crate) fn item_id_of(lua: &Lua, v: &Value) -> Option<u32> {
    match v {
        Value::Integer(i) => u32::try_from(*i).ok(),
        Value::Number(n) => Some(*n as i64 as u32),
        _ => match item_of(v)? {
            LuaItem::Instance(_) => instance_of(lua, v).map(|i| i.item_id),
            LuaItem::Data(id) | LuaItem::Stack(id, _) => Some(id),
        },
    }
}

/// The item id of a `Game.ItemData` (not a number), if it names one.
pub(crate) fn data_id(lua: &Lua, v: &Value) -> Option<u32> {
    item_of(v)?;
    item_id_of(lua, v)
}

/// The data a value names.
pub(crate) fn def_of(lua: &Lua, v: &Value) -> Option<(Rc<ItemData>, u32)> {
    let id = item_id_of(lua, v)?;
    let d = data(lua);
    d.items.contains_key(&id).then_some((d, id))
}

/// Runs `f` on the data a value names, or answers `none`.
pub(crate) fn with_def<R>(lua: &Lua, v: &Value, none: R, f: impl FnOnce(&ItemData, &ItemDef) -> R) -> R {
    match def_of(lua, v) {
        Some((d, id)) => f(&d, &d.items[&id]),
        None => none,
    }
}

/// A kind's name ("" when the kind or its string is unknown).
fn kind_name(d: &ItemData, rows: &HashMap<u32, ItemKindRow>, id: u32) -> String {
    rows.get(&id).map_or("", |r| d.text(r.text_id)).to_owned()
}

impl UserData for LuaItem {
    fn add_methods<M: UserDataMethods<Self>>(m: &mut M) {
        // FUN_1404177b0: instances by instance, data by id; an instance never equals a data reference.
        m.add_meta_function(MetaMethod::Eq, |_, (a, b): (Value, Value)| {
            Ok(match (item_of(&a), item_of(&b)) {
                (Some(a), Some(b)) => a == b,
                (None, None) => true,
                _ => false,
            })
        });

        // FUN_14041a190.
        m.add_function("GetItemId", |lua, this: Value| Ok(item_id_of(lua, &this)));
        // FUN_14041c7a0: "$1n" of an argument named by the item's name, so without its `{p:...}` plural.
        m.add_function("GetName", |lua, this: Value| {
            Ok(with_def(lua, &this, String::new(), |d, i| crate::weasel::plain_name(d.text(i.name_text))))
        });
        // 0x14041cc50, PROVISIONAL (not read): the auction browse tree's filter, whatever the item is bound to.
        m.add_function("IsAuctionable", |lua, this: Value| {
            Ok(with_def(lua, &this, false, |_, i| crate::marketplace::auctionable(i)))
        });
        m.add_function("GetIcon", |lua, this: Value| Ok(with_def(lua, &this, String::new(), |_, i| i.icon.clone())));
        m.add_function("GetItemType", |lua, this: Value| Ok(with_def(lua, &this, None, |_, i| Some(i.item_type))));
        m.add_function("GetItemTypeName", |lua, this: Value| {
            Ok(with_def(lua, &this, String::new(), |d, i| kind_name(d, &d.types, i.item_type)))
        });
        m.add_function("GetItemCategory", |lua, this: Value| Ok(with_def(lua, &this, None, |_, i| Some(i.category))));
        m.add_function("GetItemCategoryName", |lua, this: Value| {
            Ok(with_def(lua, &this, String::new(), |d, i| kind_name(d, &d.categories, i.category)))
        });
        m.add_function("GetItemFamily", |lua, this: Value| Ok(with_def(lua, &this, None, |_, i| Some(i.family))));
        m.add_function("GetItemFamilyName", |lua, this: Value| {
            Ok(with_def(lua, &this, String::new(), |d, i| kind_name(d, &d.families, i.family)))
        });
        // The levels block (`FUN_140417c90`, built by `FUN_14040c610`). PROVISIONAL: the effective level is the
        // item level; with `Item2.flags & 8` the client uses a level from context, not modelled.
        m.add_function("GetItemQuality", |lua, this: Value| Ok(with_def(lua, &this, None, |_, i| Some(i.quality))));
        m.add_function("GetRequiredLevel", |lua, this: Value| {
            Ok(with_def(lua, &this, 0, |_, i| i.required_level))
        });
        m.add_function("GetPowerLevel", |lua, this: Value| Ok(with_def(lua, &this, None, |_, i| Some(i.power_level))));
        m.add_function("GetEffectiveLevel", |lua, this: Value| {
            Ok(with_def(lua, &this, None, |_, i| Some(i.power_level)))
        });
        crate::item_tooltip::add_methods(m);
        crate::vendor::add_item_methods(m);
        // FUN_14041c210: what the Holo-Wardrobe makes of the item; nil for no item. `bCanUnlock` is a costume slot
        // (1..6 and 20), `bCanUseInCostume` `FUN_14041f750` ([`crate::costume::wardrobe_error`]), with the
        // prerequisite's failure text when that fails it. Only an instance has `monUnlockCost`: its effective level
        // (PROVISIONAL, the item level, as in `GetEffectiveLevel`) times `GameFormula` 1204 `dataint0`.
        m.add_function("GetCostumeUnlockInfo", |lua, this: Value| {
            let Some(u) = units(lua) else { return Ok(None) };
            let Some((d, id)) = def_of(lua, &this) else { return Ok(None) };
            let def = &d.items[&id];
            let error = crate::costume::wardrobe_error(&u, &d, def);
            let t = lua.create_table()?;
            t.set("bCanUnlock", matches!(def.item_slot, 1..=6 | 20))?;
            t.set("bUnlocked", u.costume_item_unlocked(id))?;
            t.set("bCanUseInCostume", error == 0)?;
            if error == 0x90 {
                t.set("strCanUseFailReason", u.prerequisite_failure_text(def.prerequisite))?;
            }
            if instance_of(lua, &this).is_some() {
                let per_level = u.formulas().int(COSTUME_UNLOCK_COST_FORMULA, 0, 75);
                let cost = i64::from(def.power_level) * i64::from(per_level);
                t.set("monUnlockCost", crate::money::Money::credits(cost))?;
            }
            Ok(Some(t))
        });
        // FUN_140418d80: the dye channels the item's `ItemDisplay` row (record `+0x184`) has, its
        // `dyeChannelFlags` bits 0..2; nil for no item or no row.
        m.add_function("GetAvailableDyeChannel", |lua, this: Value| {
            let Some(u) = units(lua) else { return Ok(None) };
            let channels = &u.costume_tables.display_dye_channels;
            let Some(flags) = with_def(lua, &this, None, |_, i| channels.get(&i.item_display).copied()) else {
                return Ok(None);
            };
            let t = lua.create_table()?;
            for (bit, name) in ["bDyeChannel1", "bDyeChannel2", "bDyeChannel3"].into_iter().enumerate() {
                t.set(name, flags >> bit & 1 != 0)?;
            }
            Ok(Some(t))
        });
        // FUN_14041a130 plays the record's `soundEventIdEquip` (`+0x1e4`). PROVISIONAL: these sounds are not played.
        m.add_function("PlayEquipSound", |_, _: Value| Ok(()));
        m.add_function("GetMaxStackCount", |lua, this: Value| Ok(with_def(lua, &this, 0, |_, i| i.max_stack_count())));
        // FUN_140419dd0: only one of the player's items, but for a protected one or an equipped bag.
        m.add_function("CanDelete", |lua, this: Value| {
            let Some(i) = instance_of(lua, &this) else { return Ok(false) };
            Ok(with_def(lua, &this, false, |_, def| {
                let equipped_bag = def.kind_flags & 0x100 != 0 && i.location == EQUIPPED_LOCATION;
                def.flags & NOT_DELETABLE == 0 && !equipped_bag
            }))
        });
        m.add_function("GetBagSlots", |lua, this: Value| Ok(with_def(lua, &this, 0, |_, i| bag_slots(i))));
        m.add_function("GetMaxCharges", |lua, this: Value| Ok(with_def(lua, &this, 0, |_, i| i.max_charges)));
        m.add_function("IsEquippable", |lua, this: Value| Ok(with_def(lua, &this, false, |_, i| i.is_equippable())));
        // FUN_140417fc0: false for no item; error 0x1f unless equippable, else `FUN_1403b4710` for the player
        // ([`use_error`], with its PROVISIONAL parts).
        m.add_function("CanEquip", |lua, this: Value| {
            Ok(with_def(lua, &this, false, |d, i| {
                if !i.is_equippable() {
                    return false;
                }
                let Some(u) = units(lua) else { return true };
                use_error(&u, d, i) == 0
            }))
        });
        m.add_function("IsUnique", |lua, this: Value| Ok(with_def(lua, &this, None, |_, i| Some(i.is_unique()))));
        m.add_function("GetSlot", |lua, this: Value| Ok(with_def(lua, &this, None, |d, i| i.slot(&d.slots))));
        m.add_function("GetSlotName", |lua, this: Value| {
            Ok(with_def(lua, &this, String::new(), |d, i| {
                let text = i.slot(&d.slots).and_then(|s| SLOT_NAMES.iter().find(|&&(n, _)| n == s)).map_or(0, |e| e.1);
                d.text(text).to_owned()
            }))
        });
        m.add_function("GetMaxDurability", |lua, this: Value| {
            Ok(with_def(lua, &this, 0, |d, i| i.max_durability(d.durability_bonus)))
        });

        // Instance getters (`FUN_140417660`).
        m.add_function("GetDurability", |lua, this: Value| {
            let Some(inst) = instance_of(lua, &this) else { return Ok(0) };
            Ok(with_def(lua, &this, 0, |d, i| durability(i.max_durability(d.durability_bonus), inst.durability)))
        });
        // FUN_14041bbb0: a count of 0 is shown as 1.
        m.add_function("GetStackCount", |lua, this: Value| {
            if let Some(LuaItem::Stack(_, count)) = item_of(&this) {
                return Ok(count);
            }
            Ok(instance_of(lua, &this).map_or(0, |i| i.stack_count.max(1)))
        });
        m.add_function("GetCharges", |lua, this: Value| Ok(instance_of(lua, &this).map_or(0, |i| i.charges)));
        m.add_function("GetInventoryId", |lua, this: Value| {
            Ok(instance_of(lua, &this).map_or(0, |i| i.inventory_id()))
        });
    }
}

/// `Item`. The getters read the item data attached with `LuaRuntime::attach_items`, and the items of the attached
/// [`Units`].
#[derive(Default)]
pub struct ItemLib;

impl ApiModule for ItemLib {
    fn name(&self) -> &'static str {
        "Item"
    }

    /// `Item` is among the libraries `FUN_14050b520` puts in `package.preload`.
    fn preload(&self) -> bool {
        true
    }

    fn build(&self, lua: &Lua) -> mlua::Result<Table> {
        // The methods are also the library's fields (the methods table `0x140c58c00` is its `__index`).
        let t = lua.create_table()?;
        let probe = lua.create_userdata(LuaItem::Data(0))?;
        if let Value::Table(methods) = probe.metatable()?.get::<Value>("__index")? {
            for pair in methods.pairs::<String, Value>() {
                let (k, v) = pair?;
                t.set(k, v)?;
            }
        }
        // FUN_1404175f0.
        t.set(
            "isInstance",
            lua.create_function(|_, v: Value| Ok(matches!(item_of(&v), Some(LuaItem::Instance(_)))))?,
        )?;
        // FUN_140417470 / FUN_1404174f0. PROVISIONAL: an instance always has data.
        t.set("isData", lua.create_function(|_, v: Value| Ok(item_of(&v).is_some()))?)?;
        t.set("GetVirtualItems", lua.create_function(get_virtual_items)?)?;
        t.set("isModdableData", lua.create_function(|_, v: Value| Ok(item_of(&v).is_some()))?)?;
        // FUN_140417570: rune data is not modelled.
        t.set("isRuneData", lua.create_function(|_, _: Value| Ok(false))?)?;
        // FUN_140416000: nil for an unknown id.
        t.set(
            "GetDataFromId",
            lua.create_function(|lua, id: Value| {
                let Some(id) = item_id_of(lua, &id).filter(|_| matches!(id, Value::Integer(_) | Value::Number(_)))
                else {
                    return Ok(None);
                };
                Ok(data(lua).items.contains_key(&id).then_some(LuaItem::Data(id)))
            })?,
        )?;
        // FUN_140416080: the location is `id >> 8 & 0xff`, the slot `id & 0xff`.
        t.set(
            "GetItemFromInventoryLoc",
            lua.create_function(|lua, id: i64| {
                let (location, slot) = ((id >> 8 & 0xff) as u16, (id & 0xff) as u32);
                if !LOOKUP_LOCATIONS.contains(&location) {
                    return Ok(None);
                }
                Ok(units(lua).and_then(|u| u.item_at(location, slot)).map(|i| LuaItem::Instance(i.guid)))
            })?,
        )?;
        // FUN_1404190f0: a `UnitProperty2` row's name.
        t.set(
            "GetPropertyName",
            lua.create_function(|lua, id: i64| {
                let d = data(lua);
                let text = u32::try_from(id).ok().and_then(|id| d.properties.get(&id).copied());
                Ok(text.map(|t| d.text(t).to_owned()))
            })?,
        )?;
        crate::catalog::set_library_constants(lua, &t, "Item")?;
        Ok(t)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn durability_rounds_and_floors_at_one() {
        assert_eq!(durability(100, 1.0), 100);
        assert_eq!(durability(100, 0.333), 33);
        assert_eq!(durability(100, 0.001), 1);
        assert_eq!(durability(100, 0.0), 0);
        assert_eq!(durability(0, 1.0), 0);
    }

    #[test]
    fn builds_stack_and_level_rules() {
        let row = Item2Row { id: 7, max_stack: 20, required_level: 0, ..Item2Row::default() };
        let stackable = ItemKindRow { flags: 4, ..ItemKindRow::default() };
        let d = ItemDef::build(&row, Some(&stackable), None, None, &HashMap::new());
        assert_eq!((d.max_stack_count(), d.required_level), (20, 1));
        let d = ItemDef::build(&row, None, None, None, &HashMap::new());
        assert_eq!(d.max_stack_count(), 1);
        let charged = Item2Row { max_charges: 5, ..row };
        assert_eq!(ItemDef::build(&charged, Some(&stackable), None, None, &HashMap::new()).max_stack, 1);
    }
}

/// `FUN_1406d2cb0` for the inventory: whether an item in it (`FUN_1403d6710`) begins a quest (`item2 + 0x154` flag
/// 0x200, quest `item2 + 0x1b0`) that the client knows (`FUN_1405a8a40`) and the player does not have active
/// (`FUN_140552f50`, the active tree only: a completed quest still counts).
pub(crate) fn any_item_begins_quest(lua: &Lua, location: u16) -> bool {
    let d = data(lua);
    let Some(u) = units(lua) else { return false };
    u.items().iter().filter(|i| i.location == location).any(|i| {
        let quest = d.items.get(&i.item_id).map_or(0, |def| def.quest_activation);
        quest != 0 && u.quest_known(quest) && !u.quest_log.borrow().active.contains_key(&quest)
    })
}

/// A bag's slots (`Item:GetBagSlots`, `FUN_14041af50`): `item2 + 0x1a0` when the kinds have flag 0x100, else 0.
pub(crate) fn bag_slots(def: &ItemDef) -> u32 {
    if def.kind_flags & 0x100 != 0 { def.max_stack } else { 0 }
}

/// The active slots of the container for `location` (its descriptor's `+0x0c`, `spec/protocol/_BANK.md` §3.1):
/// 31 equipped; the inventory 16 and the bank 32, each plus the bag slots of the bags equipped in slots 17..20 /
/// 21..30 (`FUN_1403d2e10`). **PROVISIONAL:** the shared realm bank (10) gives 0, as the entitlements it is
/// sized by (74, 75) are not kept; other locations give 0.
pub(crate) fn active_slots(lua: &Lua, location: u16) -> u32 {
    let bags = |base: u32, slots: std::ops::RangeInclusive<u32>| {
        let d = data(lua);
        let Some(u) = units(lua) else { return base };
        base + slots.filter_map(|s| u.item_at(EQUIPPED_LOCATION, s)).filter_map(|i| d.items.get(&i.item_id)).map(bag_slots).sum::<u32>()
    };
    match location {
        EQUIPPED_LOCATION => 31,
        INVENTORY_LOCATION => bags(16, 17..=20),
        2 => bags(32, 21..=30),
        _ => 0,
    }
}

/// The active slots of `location`'s container that hold no item (`FUN_1406d6a40`).
pub(crate) fn empty_slots(lua: &Lua, location: u16) -> u32 {
    let active = active_slots(lua, location);
    let Some(u) = units(lua) else { return active };
    let mut used: Vec<u32> =
        u.items().iter().filter(|i| i.location == location && i.slot < active).map(|i| i.slot).collect();
    used.dedup();
    active - used.len() as u32
}

/// `Item.GetVirtualItems` (`FUN_1404165e0`): one table per virtual item the managers hold with a count, as
/// `FUN_140416130` fills it from its `VirtualItem` row (an unknown row is left out): `strName`, `strFlavor`,
/// `nCount`, `strIcon`, and `eType` (the name of its `Item2Type`, when that has a row), with its owner.
///
/// Only the quest manager's are built ([`Units::quest_virtual_items`], owner `queOwner`, the `Game.Quest`).
/// PROVISIONAL: the path missions' (`FUN_140570660`, `pmOwner`), challenges' (`FUN_14048d3d0`, `clgOwner`) and
/// public events' (`FUN_1405f6560`, `peoOwner`) are not kept, so none are listed.
fn get_virtual_items(lua: &Lua, _: mlua::MultiValue) -> mlua::Result<Table> {
    let out = lua.create_table()?;
    let Some(units) = units(lua) else { return Ok(out) };
    let data = data(lua);
    for (id, count, quest) in units.quest_virtual_items() {
        if count == 0 {
            continue;
        }
        let Some(t) = virtual_item_table(lua, &data, id, count)? else { continue };
        if units.quest_data.quests.contains_key(&quest) {
            t.set("queOwner", crate::quest::LuaQuest(quest))?;
        }
        out.raw_push(t)?;
    }
    Ok(out)
}

/// `FUN_140416130`: a virtual item's fields with its count, `None` without its `VirtualItem.tbl` row.
pub(crate) fn virtual_item_table(lua: &Lua, data: &ItemData, id: u32, count: u32) -> mlua::Result<Option<Table>> {
    let Some(row) = data.virtual_items.get(&id) else { return Ok(None) };
    let t = lua.create_table()?;
    t.set("strName", data.text(row.name_text))?;
    t.set("strFlavor", data.text(row.flavor_text))?;
    t.set("nCount", count)?;
    t.set("strIcon", row.icon.as_str())?;
    if let Some(kind) = data.types.get(&row.item_type) {
        t.set("eType", data.text(kind.text_id))?;
    }
    Ok(Some(t))
}

/// `Unit:GetInventoryItems` (`FUN_14065ccd0`): for the local player, `{ { itemInBag = <Game.ItemData> }, ... }` with
/// one entry per occupied slot of the inventory container (world `+0xb8`, `FUN_1403d6710`) in slot order; an empty
/// table for any other unit or one the client does not know. `Unit:GetEquippedItems` (`FUN_14065c780`) is the same
/// over the equipped container (world `+0xa0`), with the `Game.ItemData`s straight in the list.
pub(crate) fn add_inventory_methods<M: UserDataMethods<crate::unit::LuaUnit>>(m: &mut M) {
    m.add_method("GetEquippedItems", |lua, this, ()| {
        let list = lua.create_table()?;
        let Some(u) = units(lua) else { return Ok(list) };
        if u.player() != Some(this.0) || u.get(this.0).is_none() {
            return Ok(list);
        }
        for i in u.items().into_iter().filter(|i| i.location == EQUIPPED_LOCATION) {
            list.raw_push(LuaItem::Instance(i.guid))?;
        }
        Ok(list)
    });
    m.add_method("GetInventoryItems", |lua, this, ()| {
        let list = lua.create_table()?;
        let Some(u) = units(lua) else { return Ok(list) };
        if u.player() != Some(this.0) || u.get(this.0).is_none() {
            return Ok(list);
        }
        for i in u.items().into_iter().filter(|i| i.location == INVENTORY_LOCATION) {
            let e = lua.create_table()?;
            e.set("itemInBag", LuaItem::Instance(i.guid))?;
            list.raw_push(e)?;
        }
        Ok(list)
    });
    // PROVISIONAL (not read): the local player's inventory items the auction house takes.
    m.add_method("GetAuctionableItems", |lua, this, ()| {
        let list = lua.create_table()?;
        let Some(u) = units(lua) else { return Ok(list) };
        if u.player() != Some(this.0) || u.get(this.0).is_none() {
            return Ok(list);
        }
        let data = data(lua);
        for i in u.items().into_iter().filter(|i| i.location == INVENTORY_LOCATION) {
            if data.items.get(&i.item_id).is_some_and(crate::marketplace::auctionable) {
                list.raw_push(LuaItem::Instance(i.guid))?;
            }
        }
        Ok(list)
    });
}
