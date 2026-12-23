//! What an item's tooltip shows: `Item.GetDetailedInfo` and the other `Game.ItemData` methods the stock ToolTips addon
//! reads (`spec/rules/item-data.md` §7).
//!
//! `GetDetailedInfo(source, [compare])` (`FUN_140417de0` -> `FUN_14066de30` -> `FUN_14066e6d0`) answers
//! `{ tPrimary, [tCompare] }`. The source is an item, an `Item2` id, or a table of an item with what it is to show
//! in place of its own data ([`Side::resolve`]). Each side is built from the item's record, its instance when the
//! player has it, and its levels block:
//! - [`base`] (`FUN_14066e860`): the names, levels, binding, stack, cost and the rest of the plain fields;
//! - [`requirements`] (`FUN_1406701f0`): what the player needs to use it;
//! - [`spells`] (`FUN_140675bb0`), [`properties`] (`FUN_140673160`), [`rune_slots`] (`FUN_140673b80`) and
//!   [`rune_info`] (`FUN_140674210`).
//!
//! **PROVISIONAL / not modelled:** an instance's own quality and level (`nPrimeTier`, `bScalable`), the random and
//! crafted stats an instance picked, disabled runes, `arTradeskillReqs`, `tCatalyst`,
//! `strMaterialCategory` and `arImbuements`. A spell's text is shown without the item level the client formats it with.

use std::collections::BTreeMap;
use std::rc::Rc;

use mlua::{Lua, MultiValue, Table, UserDataMethods, Value};
use openstar_rules::item::{
    item_stats, ItemStatSource, ItemStats, StatSlot, FAMILY_ARMOR, FAMILY_RUNE, FAMILY_WEAPON, STAT_CRAFTED,
    STAT_RANDOM,
};

use crate::buff::LuaSpell;
use crate::item::{
    data, def_of, durability, instance_of, item_id_of, item_of, with_def, ItemData, ItemDef,
    ItemInstance, ItemLevels, LuaItem, RuneLayout, EQUIPPED_LOCATION, SLOT_NAMES,
};
use crate::money::{currency_type, Money};
use crate::runecrafting::{property_bonus, set_info, SetPower};
use crate::unit::{units, Units};

/// `GameFormula` row whose `dataint0` is the level salvaging opens at (`FUN_14066e860`).
const SALVAGE_LEVEL_FORMULA: u32 = 0x40a;
/// The reward property that raises the supply satchel's stacks (`FUN_14041bb20`).
const SATCHEL_STACK_PROPERTY: u32 = 0x19;
/// `Item2Category` 0x8f, whose items take no slot modifier (`FUN_14040c310`).
const CATEGORY_NO_SLOT: u32 = 0x8f;
/// The item slots whose look the Holo-Wardrobe keeps (`FUN_14066e860`): 1..6 and 0x14.
const COSTUME_SLOTS: [u32; 7] = [1, 2, 3, 4, 5, 6, 0x14];
/// The properties listed as innate: health, assault and support power, shield capacity and armour (`FUN_140673160`).
const INNATE_PROPERTIES: [u32; 5] = [7, 0x23, 0x24, 0x29, 0x2a];

/// The race and class the client takes with no player unit.
const NO_RACE: u32 = 0x11;
const NO_CLASS: u32 = 0x17;

/// Where an item's spell comes from, the marker `FUN_140675e20` reads.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum SpellSource {
    /// `spell4IdOnEquip`, also a rune's and a set bonus's.
    OnEquip,
    /// `spell4IdOnActivate`.
    OnActivate,
}

/// `FUN_140675e20`: an item spell's fields, set on `e`. `strFailure` only when the player fails the spell's
/// `prerequisiteIdCasterCast` and that has a text.
pub(crate) fn spell_fields(u: &Units, e: &Table, spell: u32, source: SpellSource) -> mlua::Result<()> {
    let s = u.spell(spell);
    e.set("strName", u.spell_text(s.name_text_id))?;
    if s.description_text_id != 0 {
        e.set("strFlavor", u.spell_text(s.description_text_id))?;
    }
    if let Some(text) = failure(u, s.caster_prerequisite) {
        e.set("strFailure", text)?;
    }
    e.set("bActivate", source == SpellSource::OnActivate)?;
    e.set("bOnEquip", source == SpellSource::OnEquip)?;
    e.set("splData", LuaSpell(spell))
}

/// The failure text of a prerequisite the player does not meet; `None` when it is met, has no text, or needs a
/// condition not built.
fn failure(u: &Units, prerequisite: u32) -> Option<&str> {
    if prerequisite == 0 {
        return None;
    }
    let text = u.prerequisite_failure_text(prerequisite);
    let failed = u.check_prerequisite(u.player().unwrap_or(0), prerequisite) == Some(false);
    (failed && !text.is_empty()).then_some(text)
}

/// The set bits of `mask`, lowest first.
fn bits(mask: u32) -> impl Iterator<Item = u32> {
    (0..32).filter(move |b| mask >> b & 1 != 0)
}

/// What the stat formulas read of `def`.
fn stat_source(d: &ItemData, def: &ItemDef, levels: &ItemLevels) -> ItemStatSource {
    let slot_id = d.types.get(&def.item_type).map_or(0, |t| t.item_slot);
    let slot = d.slots.get(&slot_id).map(|&slot_flags| StatSlot {
        slot_flags,
        modifier: d.slot_weights.get(&slot_id).map_or(1.0, |w| w.armor),
    });
    ItemStatSource {
        family: def.family,
        flags: def.flags,
        slot_flags: def.slot_flags,
        shield: def.kind_flags & 0x400 != 0 && def.slot_flags & 0x8000 != 0,
        level: levels.level,
        scaled: false,
        slot: slot.filter(|_| def.family != FAMILY_RUNE && def.category != CATEGORY_NO_SLOT),
        category_armor: d.categories.get(&def.category).map_or(0.0, |c| c.armor_modifier),
        support_power: def.support_power,
        stat: d.stats.get(&def.stat).copied(),
        budget: d.budgets.get(&def.budget).copied(),
        has_stats: def.stat != 0 || def.budget != 0,
    }
}

fn stats_of(u: &Units, d: &ItemData, def: &ItemDef, levels: &ItemLevels) -> ItemStats {
    item_stats(u.formulas(), &stat_source(d, def, levels), |id| d.stat_properties.get(&id).copied())
}

/// One of the two items a tooltip compares.
struct Side {
    data: Rc<ItemData>,
    id: u32,
    instance: Option<ItemInstance>,
    runes: [u32; 8],
    maker: Option<String>,
    levels: ItemLevels,
    stats: ItemStats,
}

impl Side {
    /// `FUN_14066de30`: an item, an `Item2` id, or a table whose values give the item, a table of up to 8 rune ids to
    /// show in its slots and the maker's name. The values are told apart by type, as the addons leave holes; a number
    /// in the table is the vendor's unique id, which changes nothing here.
    fn resolve(lua: &Lua, u: &Units, v: &Value) -> mlua::Result<Option<Side>> {
        let Value::Table(t) = v else { return Ok(Side::of_item(lua, u, v, None, None)) };
        let (mut item, mut runes, mut maker) = (Value::Nil, None, None);
        for pair in t.pairs::<Value, Value>() {
            match pair?.1 {
                v if item_of(&v).is_some() => item = v,
                Value::Table(ids) => {
                    let mut list = [0; 8];
                    for (slot, id) in list.iter_mut().zip(ids.sequence_values::<Value>()) {
                        *slot = item_id_of(lua, &id?).unwrap_or(0);
                    }
                    runes = Some(list);
                }
                Value::String(s) => maker = Some(s.to_string_lossy()),
                _ => {}
            }
        }
        Ok(Side::of_item(lua, u, &item, runes, maker))
    }

    fn of_item(lua: &Lua, u: &Units, v: &Value, runes: Option<[u32; 8]>, maker: Option<String>) -> Option<Side> {
        let (data, id) = def_of(lua, v)?;
        let instance = instance_of(lua, v);
        let layout = instance.map_or_else(RuneLayout::default, |i| RuneLayout::unpack(i.rune_layout));
        let def = &data.items[&id];
        let levels = data.levels(def, &layout, u.formulas());
        let stats = stats_of(u, &data, def, &levels);
        let runes = runes.or(instance.map(|i| i.runes)).unwrap_or_default();
        Some(Side { id, instance, runes, maker, levels, stats, data })
    }

    fn def(&self) -> &ItemDef {
        &self.data.items[&self.id]
    }

    /// The counts of the item's stat slots an instance fills: (random, crafted).
    fn open_stats(&self) -> (usize, usize) {
        let types = self.data.stats.get(&self.def().stat).map_or([0; 5], |s| s.0);
        let count = |kind| types.iter().filter(|&&t| t == kind).count();
        (count(STAT_RANDOM), count(STAT_CRAFTED))
    }

    /// Levels block flag 2: it takes a power core, which an instance already has.
    fn open_power_core(&self) -> bool {
        self.instance.is_none() && self.open_stats().1 != 0
    }
}

/// `FUN_14066e6d0`: one side's table, with the differences to `other` when there is one.
fn details(lua: &Lua, u: &Units, side: &Side, other: Option<&Side>) -> mlua::Result<Table> {
    let t = lua.create_table()?;
    base(lua, u, &t, side)?;
    requirements(lua, u, &t, side)?;
    if let Some(list) = spells(lua, u, &side.data, side.def(), true)? {
        t.set("arSpells", list)?;
    }
    properties(lua, u, &t, side, other)?;
    if let Some(runes) = rune_slots(lua, u, side)? {
        t.set("tRunes", runes)?;
    }
    rune_info(lua, u, &t, side)?;
    if let Some(sets) = socketed_sets(lua, u, side)? {
        t.set("arSets", sets)?;
    }
    unlocks(lua, u, &t, side)?;
    if let Some(a) = u.tradeskill_tables().additives.get(&side.def().tradeskill_additive) {
        let e = lua.create_table()?;
        e.set("nVectorX", a.vector.0)?;
        e.set("nVectorY", a.vector.1)?;
        t.set("tAdditive", e)?;
    }
    Ok(t)
}

/// `FUN_14066e860`.
fn base(lua: &Lua, u: &Units, t: &Table, side: &Side) -> mlua::Result<()> {
    let (d, def, levels) = (&side.data, side.def(), &side.levels);
    let rune = def.family == FAMILY_RUNE;
    t.set("nId", def.id)?;
    t.set("strName", crate::weasel::plain_name(d.text(def.name_text)))?;
    t.set("eFamily", def.family)?;
    t.set("eCategory", def.category)?;
    t.set("eType", def.item_type)?;
    let flavor = d.text(def.tooltip_text).trim_matches([' ', '\r', '\n']);
    if !flavor.is_empty() {
        t.set("strFlavor", flavor)?;
    }
    t.set("eQuality", levels.quality)?;
    if rune {
        if def.flags & 0x800 != 0 {
            t.set("bPveOnlyRune", true)?;
        }
        t.set("nItemLevel", levels.level)?;
        t.set("nInstalledMinimumItemLevel", def.required_item_level)?;
    } else if side.open_power_core() {
        t.set("nPowerCoreMaximumLevel", def.required_item_level)?;
    } else {
        t.set("nItemLevel", levels.level)?;
        t.set("nEffectiveLevel", levels.level)?;
        t.set("nCraftedMultiplier", side.stats.used_budget)?;
    }
    if def.flags & 0x8000 != 0 || side.stats.pvp {
        t.set(if rune { "bPvpOnlyRune" } else { "bPvpGear" }, true)?;
    }
    if let Some(maker) = side.maker.as_deref().filter(|m| !m.is_empty()) {
        t.set("strMakersMark", maker)?;
    }

    let stack = lua.create_table()?;
    stack.set("nMaxCount", def.max_stack_count())?;
    if let Some(i) = side.instance {
        stack.set("nCount", i.stack_count.max(1))?;
    }
    t.set("tStack", stack)?;
    if def.max_charges != 0 {
        let charge = lua.create_table()?;
        charge.set("nMaxCount", def.max_charges)?;
        if let Some(i) = side.instance {
            charge.set("nCount", i.charges)?;
        }
        t.set("tCharge", charge)?;
    }
    if def.flags & 0x1_0000 != 0 {
        t.set("bCantDelete", true)?;
    }
    if def.kind_flags & 0x100 != 0 {
        t.set("nBagSlots", def.max_stack)?;
    }
    t.set("tBind", binding(lua, side)?)?;

    let (unique, equipped) = (def.bind_flags & 1 != 0, def.bind_flags & 2 != 0);
    if unique || equipped {
        let e = lua.create_table()?;
        if unique {
            e.set("bUnique", true)?;
            e.set("nCount", if def.kind_flags & 0x100 != 0 { 1 } else { def.max_stack })?;
        }
        if equipped {
            e.set("bEquipped", true)?;
        }
        t.set("tUnique", e)?;
    }
    t.set("tCost", cost(lua, u, side)?)?;

    let max = def.max_durability(d.durability_bonus);
    if max != 0 {
        let e = lua.create_table()?;
        e.set("nMax", max)?;
        if let Some(i) = side.instance {
            e.set("nCurrent", durability(max, i.durability))?;
        }
        t.set("tDurability", e)?;
    }
    if salvagable(u, d, def, levels) {
        t.set("bSalvagable", true)?;
        t.set("bAutoSalvage", auto_salvage(u, d, def))?;
    }
    if COSTUME_SLOTS.contains(&def.item_slot) {
        t.set("bCanCostumeUnlock", true)?;
        t.set("bCostumeUnlocked", u.costume_item_unlocked(def.id))?;
    }
    if def.flags & 0x40 != 0 {
        t.set("bDestroyOnLogout", true)?;
    }
    if def.flags & 0x80 != 0 {
        t.set("bDestroyOnZone", true)?;
    }
    if def.expiration_minutes != 0 {
        t.set("nExpirationTimeSeconds", u64::from(def.expiration_minutes) * 60)?;
    }
    Ok(())
}

/// `FUN_14066f750`: always a table. An item that binds at once (`bindFlags & 8`, one that does not last, or one of a
/// kind without flag 0x80) is `bOnPickup`.
fn binding(lua: &Lua, side: &Side) -> mlua::Result<Table> {
    let def = side.def();
    let on_pickup = def.bind_flags & 8 != 0
        || def.flags & 0xc0 != 0
        || def.expiration_minutes != 0
        || def.kind_flags & 0x80 == 0;
    let t = lua.create_table()?;
    if on_pickup {
        t.set("bOnPickup", true)?;
    } else if def.bind_flags & 0x10 != 0 {
        t.set("bOnEquip", true)?;
    }
    if let Some(i) = side.instance {
        t.set("bSoulbound", on_pickup || i.flags & 1 != 0)?;
        t.set("bNoTrade", i.flags & 0x80 != 0)?;
    }
    Ok(t)
}

/// `FUN_14066fb50`: `arMonBuy`, what a vendor asks (the base value in credits when the row names no currency);
/// `arMonSell`, what one pays, less the repairs it needs; an instance's `monRepair`, and while it can go back to the vendor
/// `nRemainingReturnTimeSeconds` and `bHasRestockingFee`.
fn cost(lua: &Lua, u: &Units, side: &Side) -> mlua::Result<Table> {
    let (def, f) = (side.def(), u.formulas());
    let t = lua.create_table()?;
    let buy = lua.create_table()?;
    for price in def.buy_prices(f).into_iter().filter(|p| p.amount != 0) {
        buy.raw_push(price)?;
    }
    if buy.raw_len() != 0 {
        t.set("arMonBuy", buy)?;
    }
    let repair = side.instance.map_or(0, |i| crate::repair::cost(u, &side.data, def, &i) as i64);
    let (currency, amount) = def.sell_price(f);
    if amount != 0 && side.instance.is_none_or(|i| can_sell(def, &i)) {
        let mut amount = amount as i64;
        if currency as i32 == currency_type::CREDITS {
            amount = (amount - repair).max(0);
        }
        let sell = lua.create_table()?;
        sell.raw_push(Money { amount, ..Money::new(currency as i32) })?;
        t.set("arMonSell", sell)?;
    }
    if let Some(i) = side.instance {
        t.set("monRepair", Money::credits(repair))?;
        let left = i.return_left_ms(u.clock());
        if left != 0 {
            t.set("nRemainingReturnTimeSeconds", left as f32 * 0.001)?;
            t.set("bHasRestockingFee", crate::vendor::has_restocking_fee(def, f))?;
        }
    }
    Ok(t)
}

/// `FUN_1403d6a10`: an instance cannot be sold with flag 0x20, from containers 2 and 3, or while it is an equipped bag.
pub(crate) fn can_sell(def: &ItemDef, i: &ItemInstance) -> bool {
    let equipped_bag = def.kind_flags & 0x100 != 0 && i.location == EQUIPPED_LOCATION;
    i.flags & 0x20 == 0 && !matches!(i.location, 2 | 3) && !equipped_bag
}

/// Whether it can be salvaged: not with `flags & 0x100`, and only with a `Salvage` row of its type for its level or a
/// `SalvageException` row, from the player level of `GameFormula` 0x40a on.
fn salvagable(u: &Units, d: &ItemData, def: &ItemDef, levels: &ItemLevels) -> bool {
    let listed = d.salvage.get(&def.item_type).is_some_and(|l| l.iter().any(|&l| l <= levels.level));
    def.flags & 0x100 == 0
        && (listed || d.salvage_exceptions.contains_key(&def.id))
        && u.player_level() >= u.formulas().int(SALVAGE_LEVEL_FORMULA, 0, 0)
}

/// [`salvagable`] for an item, `FUN_1403d67d0` as 0x015E and `CanSalvage` ask it.
pub(crate) fn can_salvage(u: &Units, d: &ItemData, def: &ItemDef) -> bool {
    salvagable(u, d, def, &d.levels(def, &RuneLayout::default(), u.formulas()))
}

/// `FUN_1403ad020`: whether using the item salvages it: not with `flags & 0x100`, and only with a
/// `SalvageException` row of flag 1, which with flag 2 also wants the item's required level.
pub(crate) fn auto_salvage(u: &Units, d: &ItemData, def: &ItemDef) -> bool {
    let flags = d.salvage_exceptions.get(&def.id).copied().unwrap_or(0);
    def.flags & 0x100 == 0 && flags & 1 != 0 && (flags & 2 == 0 || u.player_level() >= def.required_level)
}

/// `FUN_1406701f0`.
fn requirements(lua: &Lua, u: &Units, t: &Table, side: &Side) -> mlua::Result<()> {
    let (d, def) = (&side.data, side.def());
    let player = u.player().and_then(|p| u.get(p).map(|s| (s.race, s.class_id, s.level)));
    let (race, class, level) = player.unwrap_or((NO_RACE, NO_CLASS, 0));
    if !side.open_power_core() && def.flags & 1 == 0 {
        let e = lua.create_table()?;
        e.set("nLevelRequired", side.levels.required_level)?;
        e.set("bRequirementMet", side.levels.required_level <= level)?;
        t.set("tLevelRequirement", e)?;
    }
    for (mask, own, key, list) in [
        (def.class_required, class, "tClassRequirement", "arClasses"),
        (def.race_required, race, "tRaceRequirement", "arRaces"),
    ] {
        if mask != 0 {
            let e = lua.create_table()?;
            e.set(list, bits(mask).map(|b| b + 1).collect::<Vec<_>>())?;
            e.set("bRequirementMet", mask & (1 << (own.wrapping_sub(1) & 0x1f)) != 0)?;
            t.set(key, e)?;
        }
    }
    if def.faction_required != 0 {
        let e = lua.create_table()?;
        e.set("bRequirementMet", u.player_faction_object() == Some(def.faction_required))?;
        e.set("strFactionName", d.text(d.faction_texts.get(&def.faction_required).copied().unwrap_or(0)))?;
        t.set("tFactionRequirement", e)?;
    }
    if let Some(text) = failure(u, def.prerequisite) {
        let e = lua.create_table()?;
        e.set("bRequirementMet", false)?;
        e.set("strFailure", text)?;
        t.set("tUseRequirement", e)?;
    }
    if let Some(&mask) = d.proficiencies.get(&def.proficiency) {
        let e = lua.create_table()?;
        e.set("nId", def.proficiency)?;
        e.set("bRequirementMet", mask == 0 || u.item_proficiencies() & mask != 0)?;
        e.set("strName", d.text(d.proficiency_texts.get(&def.proficiency).copied().unwrap_or(0)))?;
        t.set("tProfRequirement", e)?;
    }
    if def.family == FAMILY_RUNE && def.slot_flags != 0 {
        let slots = lua.create_table()?;
        for slot in bits(def.slot_flags).filter(|&b| b < 31) {
            let e = lua.create_table()?;
            e.set("eEquippedId", slot)?;
            let text = SLOT_NAMES.iter().find(|n| n.0 == slot).map_or(0, |n| n.1);
            e.set("strName", d.text(text))?;
            slots.raw_push(e)?;
        }
        t.set("arAllowedSlots", slots)?;
    }
    if let Some(q) = u.quest_data.quests.get(&def.quest_activation) {
        t.set("nQuestMinLevel", q.min_level)?;
    }
    let special = d.specials.get(&def.special).filter(|s| s.spell_on_activate != 0);
    if let Some(text) = special.and_then(|s| failure(u, s.prerequisite)) {
        t.set("strSpecialFailures", text)?;
    }
    Ok(())
}

/// `FUN_140675bb0`: the spells of the item's `ItemSpecial` row in spell order, `None` without any. A rune in a slot
/// lists only the one it casts on equip.
fn spells(lua: &Lua, u: &Units, d: &ItemData, def: &ItemDef, activate: bool) -> mlua::Result<Option<Table>> {
    let Some(s) = d.specials.get(&def.special) else { return Ok(None) };
    let mut list = BTreeMap::new();
    if s.spell_on_equip != 0 {
        list.insert(s.spell_on_equip, SpellSource::OnEquip);
    }
    if activate && s.spell_on_activate != 0 {
        list.insert(s.spell_on_activate, SpellSource::OnActivate);
    }
    if list.is_empty() {
        return Ok(None);
    }
    let out = lua.create_table()?;
    for (spell, source) in list {
        let e = lua.create_table()?;
        spell_fields(u, &e, spell, source)?;
        out.raw_push(e)?;
    }
    Ok(Some(out))
}

/// `FUN_140673160`: the stats by property id, the five innate ones apart from the others. Compared, a side also lists
/// what only the other one has, as a value of 0 and what it lacks as `nDiff`. Without an instance,
/// `tUndefinedProperties` counts the stats one would pick.
fn properties(lua: &Lua, u: &Units, t: &Table, side: &Side, other: Option<&Side>) -> mlua::Result<()> {
    let own: BTreeMap<u32, f32> = side.stats.properties.iter().copied().collect();
    let theirs: BTreeMap<u32, f32> = other.map(|o| o.stats.properties.iter().copied().collect()).unwrap_or_default();
    let (innate, budget) = (lua.create_table()?, lua.create_table()?);
    let only_theirs = theirs.keys().filter(|p| !own.contains_key(p)).map(|&p| (p, 0.0));
    for (property, value) in own.iter().map(|(&p, &v)| (p, v)).chain(only_theirs) {
        let compared = other.map(|_| theirs.get(&property).copied().unwrap_or(0.0));
        let e = lua.create_table()?;
        property_bonus(u.rune_tables(), &e, property, value, 1.0, compared)?;
        let is_innate = side.def().family != FAMILY_RUNE && INNATE_PROPERTIES.contains(&property);
        if is_innate { &innate } else { &budget }.raw_push(e)?;
    }
    if innate.raw_len() != 0 {
        t.set("arInnateProperties", innate)?;
    }
    if budget.raw_len() != 0 {
        t.set("arBudgetBasedProperties", budget)?;
    }
    let (random, crafted) = side.open_stats();
    if side.instance.is_none() && random + crafted != 0 {
        let e = lua.create_table()?;
        if random != 0 {
            e.set("nRandomProperties", random)?;
        }
        if crafted != 0 {
            e.set("nCraftableProperties", crafted)?;
        }
        t.set("tUndefinedProperties", e)?;
    }
    Ok(())
}

/// `FUN_140514660`: a layout's socket type as an `Item.CodeEnumRuneType`.
fn socket_element(socket_type: u8) -> u32 {
    if (1..=7).contains(&socket_type) { u32::from(socket_type) + 6 } else { 0 }
}

/// `FUN_140673b80` (`GetRuneSlots`, and `tRunes`): an armour piece's or weapon's rune slots. One the player has lists
/// its own slots and runes; a data item its least count and the slots its `ItemRuneInstance` row defines. `None` for
/// an item without any.
fn rune_slots(lua: &Lua, u: &Units, side: &Side) -> mlua::Result<Option<Table>> {
    let def = side.def();
    if !matches!(def.family, FAMILY_ARMOR | FAMILY_WEAPON) {
        return Ok(None);
    }
    let (base, max, absolute) = side.data.rune_slot_limits(def, &side.levels, u.formulas());
    let t = lua.create_table()?;
    if max != 0 {
        t.set("nMaximum", max)?;
        if max < absolute {
            t.set("nAbsoluteMax", absolute)?;
        }
    }
    let slots = lua.create_table()?;
    if let Some(i) = side.instance.filter(|_| side.levels.rune_slots != 0) {
        let layout = RuneLayout::unpack(i.rune_layout);
        for (&kind, &rune) in layout.types.iter().zip(&side.runes).take(side.levels.rune_slots as usize) {
            slots.raw_push(rune_slot(lua, u, side, socket_element(kind), rune)?)?;
        }
        t.set("arRuneSlots", slots)?;
        return Ok(Some(t));
    }
    if max == 0 {
        return Ok(None);
    }
    t.set("nMinimum", base)?;
    if let Some(row) = side.data.rune_instances.get(&def.rune_instance).filter(|r| r.defined_socket_count != 0) {
        for &element in row.defined_socket_types.iter().take(row.defined_socket_count as usize) {
            slots.raw_push(rune_slot(lua, u, side, element, 0)?)?;
        }
        t.set("arRuneSlots", slots)?;
    }
    Ok(Some(t))
}

/// `FUN_140677950`: a slot, with the rune in it.
fn rune_slot(lua: &Lua, u: &Units, side: &Side, element: u32, rune: u32) -> mlua::Result<Table> {
    let t = lua.create_table()?;
    t.set("eElement", element)?;
    let d = &side.data;
    let Some(def) = d.items.get(&rune) else { return Ok(t) };
    let levels = d.levels(def, &RuneLayout::default(), u.formulas());
    t.set("nItemLevel", levels.level)?;
    t.set("nEffectiveLevel", levels.level)?;
    t.set("itemRune", LuaItem::Data(rune))?;
    let list = lua.create_table()?;
    let by_id: BTreeMap<u32, f32> = stats_of(u, d, def, &levels).properties.into_iter().collect();
    for (property, value) in by_id {
        let e = lua.create_table()?;
        property_bonus(u.rune_tables(), &e, property, value, 1.0, None)?;
        list.raw_push(e)?;
    }
    if list.raw_len() != 0 {
        t.set("arProperties", list)?;
    }
    if let Some(list) = spells(lua, u, d, def, false)? {
        t.set("arSpells", list)?;
    }
    if let Some((set, power)) = rune_set(u, rune) {
        if let Some(row) = u.rune_tables().item_sets.get(&set) {
            let e = lua.create_table()?;
            e.set("strName", row.name.as_str())?;
            e.set("nRunePower", power)?;
            e.set("nPower", set_powers(u, &side.runes).get(&set).copied().unwrap_or(0))?;
            e.set("nMaxPower", u.rune_tables().set_max_power(row))?;
            t.set("arSets", vec![e])?;
        }
    }
    Ok(t)
}

/// A rune's set and the power it adds to it.
fn rune_set(u: &Units, rune: u32) -> Option<(u32, u32)> {
    u.rune_tables().runes.get(&rune).filter(|r| r.set != 0 && r.set_power != 0).map(|r| (r.set, r.set_power))
}

/// The power of each set among `runes`.
fn set_powers(u: &Units, runes: &[u32]) -> BTreeMap<u32, u32> {
    let mut powers = BTreeMap::new();
    for (set, power) in runes.iter().filter_map(|&r| rune_set(u, r)) {
        *powers.entry(set).or_default() += power;
    }
    powers
}

/// The sets of the runes in the item, each bonus saying whether their power reaches it.
fn socketed_sets(lua: &Lua, u: &Units, side: &Side) -> mlua::Result<Option<Table>> {
    let list = lua.create_table()?;
    let slots = side.levels.rune_slots.min(8) as usize;
    for (set, power) in set_powers(u, &side.runes[..slots]) {
        if let Some(t) = set_info(lua, u, set, Some(SetPower { power, active: true }))? {
            list.raw_push(t)?;
        }
    }
    Ok((list.raw_len() != 0).then_some(list))
}

/// `FUN_140674210`: a rune's elements, the bits 0..5 of its mask as `Item.CodeEnumRuneType` 7..12, and its set.
fn rune_info(lua: &Lua, u: &Units, t: &Table, side: &Side) -> mlua::Result<()> {
    if side.def().family != FAMILY_RUNE {
        return Ok(());
    }
    if let Some(rune) = u.rune_tables().runes.get(&side.id) {
        t.set("arRuneTypes", bits(rune.element_mask & 0x3f).map(|b| b + 7).collect::<Vec<_>>())?;
    }
    if let Some((set, power)) = rune_set(u, side.id) {
        t.set("tRuneSet", set_info(lua, u, set, Some(SetPower { power, active: false }))?)?;
    }
    Ok(())
}

/// What using the item unlocks: `bGrantsGenericUnlock`, `bAccountUnlock` and `arUnlocks` (`FUN_140452ad0`).
fn unlocks(lua: &Lua, u: &Units, t: &Table, side: &Side) -> mlua::Result<()> {
    let g = u.generic_unlocks.borrow();
    let Some(set) = g.item_sets.get(&side.id) else { return Ok(()) };
    t.set("bGrantsGenericUnlock", true)?;
    let Some(row) = g.sets.get(set) else { return Ok(()) };
    t.set("bAccountUnlock", row.scope == 0)?;
    let list = lua.create_table()?;
    for flags in row.entries.iter().filter_map(|&e| g.flags_of(e)) {
        list.raw_push(crate::generic_unlock::unlock_table(lua, &g, &flags)?)?;
    }
    t.set("arUnlocks", list)
}

/// The `Game.ItemData` methods; they take self as a plain value, as the `Item` library has them too.
pub(crate) fn add_methods<M: UserDataMethods<LuaItem>>(m: &mut M) {
    // FUN_140419c20 and FUN_140419d40, false for no item.
    m.add_function("CanSalvage", |lua, this: Value| {
        let (Some(u), Some((d, id))) = (units(lua), def_of(lua, &this)) else { return Ok(false) };
        Ok(can_salvage(&u, &d, &d.items[&id]))
    });
    m.add_function("CanAutoSalvage", |lua, this: Value| {
        let (Some(u), Some((d, id))) = (units(lua), def_of(lua, &this)) else { return Ok(false) };
        Ok(auto_salvage(&u, &d, &d.items[&id]))
    });
    // FUN_140417de0 -> FUN_14066dd50: always a table, empty when the source names no item.
    m.add_function("GetDetailedInfo", |lua, args: MultiValue| {
        let t = lua.create_table()?;
        let Some(u) = units(lua) else { return Ok(t) };
        let side = |i: usize| Side::resolve(lua, &u, args.get(i).unwrap_or(&Value::Nil));
        let Some(primary) = side(0)? else { return Ok(t) };
        let compare = side(1)?;
        t.set("tPrimary", details(lua, &u, &primary, compare.as_ref())?)?;
        if let Some(c) = &compare {
            t.set("tCompare", details(lua, &u, c, Some(&primary))?)?;
        }
        Ok(t)
    });
    m.add_function("GetRuneSlots", |lua, this: Value| {
        let Some(u) = units(lua) else { return Ok(None) };
        match Side::resolve(lua, &u, &this)? {
            Some(side) => rune_slots(lua, &u, &side),
            None => Ok(None),
        }
    });
    // 0x140417ed0: what the player wears in the lowest of the item's slots.
    m.add_function("GetEquippedItemForItemType", |lua, this: Value| {
        let slot = with_def(lua, &this, None, |_, i| bits(i.slot_flags).next());
        let item = slot.and_then(|slot| units(lua)?.item_at(EQUIPPED_LOCATION, slot));
        Ok(item.map(|i| LuaItem::Instance(i.guid)))
    });
    // 0x14041bb20: 0 for anything that is not a crafting material.
    m.add_function("GetMaxSupplySatchelStackCount", |lua, this: Value| {
        let Some((u, id)) = units(lua).zip(item_id_of(lua, &this)) else { return Ok(0) };
        Ok(if u.material_of(id) == 0 { 0 } else { u.reward_property_int(SATCHEL_STACK_PROPERTY, 0) })
    });
    // 0x140419fb0, PROVISIONAL (not read): a crafting material the satchel holds some of.
    m.add_function("CanTakeFromSupplySatchel", |lua, this: Value| {
        let Some((u, id)) = units(lua).zip(item_id_of(lua, &this)) else { return Ok(false) };
        let material = u.material_of(id);
        Ok(material != 0 && u.satchel_count(material) > 0)
    });
    // 0x140419ac0, PROVISIONAL (not read): the quest the item begins (`Item2.quest2IdActivation`), if there is one.
    m.add_function("GetGivenQuest", |lua, this: Value| {
        let quest = with_def(lua, &this, 0, |_, i| i.quest_activation);
        let known = quest != 0 && units(lua).is_some_and(|u| u.quest_known(quest));
        Ok(known.then_some(crate::quest::LuaQuest(quest)))
    });
    // 0x14041d060, PROVISIONAL (not read): the link's name in brackets, as the chat log shows a link's segment. The
    // client's string is a link the chat turns back into the item; ours is only text.
    m.add_function("GetChatLinkString", |lua, this: Value| {
        Ok(with_def(lua, &this, String::new(), |d, i| {
            format!("[{}]", crate::weasel::plain_name(d.text(i.name_text)))
        }))
    });
    // 0x14041cad0: nil for anything but one of the player's items. PROVISIONAL: the trade checks it makes were not
    // traced; an item is taken to be tradeable while it is neither bound nor marked as not for trade.
    m.add_function("IsAlwaysTradeable", |lua, this: Value| {
        Ok(instance_of(lua, &this).map(|i| i.flags & 0x81 == 0))
    });
    // 0x140419cb0.
    m.add_function("IsAccountTradeable", |lua, this: Value| {
        let Some(i) = instance_of(lua, &this) else { return Ok(false) };
        Ok(i.flags & 0x40 != 0 || with_def(lua, &this, false, |_, d| d.flags & 0x4_0000 != 0))
    });
    // 0x1404181e0.
    m.add_function("IsSalvagedLootSoulbound", |lua, this: Value| {
        Ok(with_def(lua, &this, None, |_, i| Some(i.flags & 0x2000 != 0)))
    });
    // 0x140418350.
    m.add_function("DoesSalvageRequireKey", |lua, this: Value| {
        let d = data(lua);
        let flags = item_id_of(lua, &this).and_then(|id| d.salvage_exceptions.get(&id).copied());
        Ok(flags.is_some_and(|f| f & 4 != 0))
    });
}
