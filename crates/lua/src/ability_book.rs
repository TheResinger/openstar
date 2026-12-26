//! `AbilityBook` (preloaded, opener `0x140749690`): the local player's Ability Book as the ability windows read it.
//!
//! So far `GetAbilitiesList` (`FUN_1407478d0` -> `FUN_1403bb990`): nil with no player (world `+0x78`), else one
//! entry per Ability Book ability (`world + 0xAA8`, in `Spell4Base` id order) that the tag filter keeps. Tags 3, 4,
//! 5 and 10 (`Path`, `Misc`, `Mount`, `VanityPet`) build their entries with `FUN_1403bc9a0`, the others with
//! `FUN_1403bbb90`; the two differ in a few keys (see [`entry`]). `GetAbilityInfo` (`FUN_140747990`) builds the
//! same entry for one ability, from any of its Spell4 ids.
//!
//! **PROVISIONAL**, not modelled yet:
//! - For path abilities, the path levels (`FUN_140491e90`) `bCanPurchase` needs are taken as met.
//! - The player's override spells (`FUN_1403acd90` -> `FUN_1405a5b90`) are not applied.
//!
//! `GetEldanAugmentationData(eSpec)` (`FUN_1407490e0` -> `FUN_1403ce4a0`): nil with no player or `eSpec` outside
//! 1..4, else `{tCategories, tAugments}` for that spec ([`Units::eldan_augmentation_data`]):
//! - `tAugments`, the player class's `EldanAugmentation` rows in id order (0x17 with no player unit): `nId`,
//!   `eEldanAvailability`, `bIsCached` (staged, `world + 0x6EB0`, and not committed in the spec), `nPowerCost`,
//!   `nItemIdUnlock`, `bUnlocked` (no `item2IdUnlock`, or among 0x025E's unlocked AMPs), `nEldanAugmentationIdRequired`,
//!   `bRequiredOkay` (none, or the required AMP in the spec), `nDisplayRow`, `nDisplayColumn`, `nCategoryId`,
//!   `nCategoryTier` (`categoryTier` + 1), `nSpellIdAugment`, `strTitle`, `strDescription`. An AMP in the spec
//!   (committed in it, or staged when it is the current spec) is `Activated` (3), else an unlocked one is
//!   `Inactivated` (2) when its tier is open in its category and `Inaccessible` (1) when not, a locked one
//!   `Unavailable` (0).
//! - `tCategories`, the categories 4, 2, 6, 1, 5, 3 in that order: `nId`, `strName`, `fPowerInCategory` (the
//!   `powerCost` of the spec's AMPs in it; a hybrid category's AMPs put `GameFormula` 942 `datafloat01` of it in each
//!   of its two), `nHighestTierUnlocked` (1 to 3: 3 when the tier-3 power of each of its tier-2 categories reaches
//!   its `tier3CostAmount`, 2 when the tier-2 power reaches `tier2CostAmount`, else 1), `nCategoriesToUnlock` (1, 2
//!   for a hybrid) and `tUnlockedCategories` (`nUnlockCategoryId`, `nTier2Amount`, `nTier3Amount` each). A plain
//!   category's AMPs of every tier count toward both gates; a hybrid one's from their tier on.
//!
//! An AMP whose title or tooltip text is empty has the name or description of its `spell4IdAugment` spell: in build
//! 16042 every row names a text of each, and nearly all of those texts are empty.
//!
//! The AMP respec natives (state and cost in `crate::ability`):
//! - `GetEldanAugmentationRespecCost(eType, nId)` (`FUN_140749450`): `false` with no player or `eType >= 3`, else
//!   the cost `FUN_1403d16c0` (`GameFormula` 1118 and 1190 over the current spec's committed AMPs).
//! - `RespecEldanAugmentations(eType, nId)` (`FUN_140749330`): `false` with no player, the player in combat (unit
//!   `+0x2ac`), `FUN_1403bb8d0` true, `eType > 2`, or an unknown category (`Section`) or AMP (`Single`); else
//!   `FUN_1403d1610` (a free respec undoes the pending AMPs locally and fires `CharacterEldanAugmentationsUpdated`,
//!   a paid one sends 0x0151 RespecAmps) and `true`.
//! - `ClearCachedEldanAugmentationSpec()` (`0x140749550`): `false` with no player or in combat, else empties the
//!   pending AMPs (`world + 0x6EB8 = 0`) and `true`.
//!
//! The Limited Action Set staging (state in `crate::ability`):
//! - `UpdateSpellTier(nBaseId, nTier)` (`FUN_140748390`): `false` failing the LAS guard (a player, the controlled
//!   unit `world + 0x6490` out of combat, `FUN_1403bb8d0` false), for an ability with no tier-1 spell, whose spell
//!   has none of the tags 1, 2, 7 (`FUN_1404823c0`), or that is not active in the current spec (`FUN_1403bb170`).
//!   The current tier is the staged one when staged and non-zero, else the record's. The same tier is `false`; a
//!   lower one is staged; a higher one needs the tier's spell and available points (the staged count, else the
//!   unspent points; none is `false`) and is staged as far up as the points pay for. Staging returns nothing and
//!   fires no event. `GameLib.GetAbilityPoints` then answers the staged count, and the entries' `nCurrentTier` and
//!   tiers' `bIsActive` the staged tier (`0x1403bbfc0`).
//! - `ClearCachedLASUpdates()` (`FUN_140748630`): `false` with no player or the controlled unit in combat, else
//!   drops the staged tiers and points and returns nothing.
//! - `UpdateEldanAugmentationSpec(nAmpId)` (`FUN_1407495c0`): `false` failing the LAS guard or for an unknown
//!   `EldanAugmentation` id, else stages the AMP and returns the AMP spec validation's
//!   `CodeEnumLimitedActionSetResult` (`FUN_1403d1b10` / `FUN_1403d02a0`): `Ok` (1) keeps it and fires
//!   `CharacterEldanAugmentationsUpdated`, anything else unstages it.
//!
//! Turning abilities on and off:
//! - `ActivateSpell(nBaseId, bActive)` (`FUN_140748190`): `false` with no player or the controlled unit (`world +
//!   0x6490`) in combat (none passes); then [`activate_spell`]: the tier-1 spell must have one of the tags 1, 2, 7.
//!   Off (`bActive` nil or false) needs the ability active in the current spec, on needs it not active there, the
//!   tier's level requirement and the training cost within the credits; either sends 0x017A ActivateToggledSpell
//!   and returns nothing. Anything else is `false`.
//! - `CheckSpellActivateRequirements(nBaseId, nTier)` (`FUN_140747a80`): see [`activate_requirements`]. The class
//!   spell level is `SpellLevel.tbl` (`characterLevel`, `prerequisiteId`), its prerequisite goes through
//!   [`Units::check_prerequisite`] (a condition not built there fails) and its failure text is
//!   `Prerequisite.localizedTextIdFailure`'s.
//!
//! **PROVISIONAL**: `FUN_1403bb8d0` (`GameFormula` 1054 `dataint0` non-zero and found among the player's
//! `+0x15C0` entries, likely an active spell or buff) is taken as false. In `UpdateSpellTier` and `ActivateSpell`,
//! the player's override spells (`FUN_1403acd90`) are not applied. The path level a tier needs (`FUN_140491e90`) is
//! not modelled and taken as 0, and the Prerequisite row's `+0x38` is taken to be `localizedTextIdFailure`.

use mlua::{IntoLuaMulti, Lua, MultiValue, Table, Value};

use crate::ability::SPECS;
use crate::buff::LuaSpell;
use crate::module::ApiModule;
use crate::costume::int_arg;
use crate::unit::{units, Units};

/// `Spell.CodeEnumSpellTag.DoesNotUseSpecIndex`: such an ability has one spec record, not four (`FUN_1403ba550`).
const TAG_NO_SPEC: u32 = 6;
/// `FUN_1403bacc0`: the tier (`+0x08`) of the Ability Book's record of `base_id` for the current spec (`world +
/// 0x6dec`, at most the last record), if the book has the ability. An ability with tag 6 on its first tier has one
/// record.
pub(crate) fn record_tier(u: &Units, base_id: u32) -> Option<u8> {
    let (_, tiers) = u.ability_book().into_iter().find(|(id, _)| *id == base_id)?;
    let first = u.spells.tiers_of(base_id).first().and_then(|&id| u.spells.get(id));
    let records = if first.is_some_and(|s| s.tags.contains(&TAG_NO_SPEC)) { 1 } else { crate::ability::SPECS };
    Some(tiers[usize::from(u.current_spec()).min(records - 1)])
}

/// `FUN_1403bb170`: whether the Ability Book's record of `base_id` for the current spec has a non-zero tier.
pub(crate) fn known_in_current_spec(u: &Units, base_id: u32) -> bool {
    base_id != 0 && record_tier(u, base_id).is_some_and(|t| t != 0)
}

/// Whether a spell may sit on the secondary bars: the spell descriptor's bit `0x40000000` (`desc + 0x108`) clear,
/// which `FUN_140568540` copies from bit 0 of `Spell4.uiFlags` (row `+0x164`).
pub(crate) fn on_secondary_bars(s: &openstar_rules::cast::SpellCast) -> bool {
    s.ui_flags & 1 == 0
}

/// Whether `FUN_1403bc9a0` builds the entry (`Path`, `Misc`, `Mount`, `VanityPet`).
fn non_combat(tag: i64) -> bool {
    (3..=5).contains(&tag) || tag == 10
}

/// `AbilityBook`. Natives not built here raise the catalogue's errors.
#[derive(Default)]
pub struct AbilityBookLib;

impl ApiModule for AbilityBookLib {
    fn name(&self) -> &'static str {
        "AbilityBook"
    }

    fn preload(&self) -> bool {
        true
    }

    fn build(&self, lua: &Lua) -> mlua::Result<Table> {
        let t = lua.create_table()?;
        // FUN_1407478d0: the tag is read as an integer (`FUN_1400f26a0`), 0 when absent, and 0 keeps every ability.
        t.set(
            "GetAbilitiesList",
            lua.create_function(|lua, tag: Option<f64>| {
                let Some(u) = units(lua).filter(|u| u.player().is_some()) else {
                    return Ok(Value::Nil);
                };
                let tag = tag.map_or(0, |t| t.floor() as i64);
                let list = lua.create_table()?;
                for (base_id, tiers) in u.ability_book() {
                    if let Some(e) = entry(lua, &u, base_id, &tiers, tag)? {
                        list.raw_push(e)?;
                    }
                }
                Ok(Value::Table(list))
            })?,
        )?;
        // FUN_140747990: the Spell4 row of the id (`FUN_1403acd90`, none for 0), then `FUN_1403bbb90` on its base
        // id (`row + 0x70`, `+4`) and the tag: the same entry `GetAbilitiesList` lists, nil when the ability is not
        // in the book or the tag drops it. Both arguments are read as integers, so a non-number counts as 0.
        t.set(
            "GetAbilityInfo",
            lua.create_function(|lua, (id, tag): (Value, Value)| {
                let Some(u) = units(lua).filter(|u| u.player().is_some()) else {
                    return Ok(Value::Nil);
                };
                let int = |v: &Value| match *v {
                    Value::Integer(n) => n,
                    Value::Number(n) => n.floor() as i64,
                    _ => 0,
                };
                let spell = u32::try_from(int(&id)).ok().filter(|&id| id != 0).and_then(|id| u.spells.get(id));
                let Some(base_id) = spell.map(|s| s.base_id) else {
                    return Ok(Value::Nil);
                };
                let Some((_, tiers)) = u.ability_book().into_iter().find(|&(b, _)| b == base_id) else {
                    return Ok(Value::Nil);
                };
                Ok(entry(lua, &u, base_id, &tiers, int(&tag))?.map_or(Value::Nil, Value::Table))
            })?,
        )?;
        // FUN_1407490e0: nil with no player or a spec outside 1..4, else FUN_1403ce4a0's tables for it.
        t.set(
            "GetEldanAugmentationData",
            lua.create_function(|lua, spec: Value| {
                let Some(u) = units(lua).filter(|u| u.player().is_some()) else { return Ok(Value::Nil) };
                let spec = int_arg(lua, spec, 0, "GetEldanAugmentationData")?;
                if !(1..=SPECS as i32).contains(&spec) {
                    return Ok(Value::Nil);
                }
                Ok(Value::Table(eldan_augmentation_data(lua, &u, (spec - 1) as u8)?))
            })?,
        )?;
        // `0x140748e60`: the current spec (`world + 0x6DEC`, from 0x025E and 0x0175) plus one.
        t.set("GetCurrentSpec", lua.create_function(|lua, ()| Ok(units(lua).map_or(1, |u| u32::from(u.spec()) + 1)))?)?;
        // `0x140748f00`: world `+0x6E60` (i16).
        t.set("GetTotalPower", lua.create_function(|lua, ()| Ok(units(lua).map_or(0, |u| u.total_amp_power())))?)?;
        // FUN_140748f40 / FUN_140748f80: FUN_1403cdd00 with and without the pending AMPs.
        t.set(
            "GetAvailablePower",
            lua.create_function(|lua, ()| Ok(units(lua).map_or(0, |u| u.available_amp_power(false))))?,
        )?;
        t.set(
            "GetAvailableLockedInPower",
            lua.create_function(|lua, ()| Ok(units(lua).map_or(0, |u| u.available_amp_power(true))))?,
        )?;
        // FUN_140748c40: with a player and `FUN_1403bb8d0` false (PROVISIONAL, see the module docs), the 1-based spec
        // (0 stays 0) read as an integer; an unlocked one of the four goes to `FUN_1403cd800` and nothing is
        // returned, else `false`.
        t.set(
            "SetCurrentSpec",
            lua.create_function(|lua, n: Value| {
                let Some(u) = units(lua).filter(|u| u.player().is_some()) else { return false.into_lua_multi(lua) };
                let n = int_arg(lua, n, 0, "SetCurrentSpec")? as u32;
                let spec = n.saturating_sub(1) as u8;
                if spec < 4 && u.spec_unlocked(spec) {
                    u.request_spec(spec);
                    return Ok(MultiValue::new());
                }
                false.into_lua_multi(lua)
            })?,
        )?;
        // FUN_140748d40 / FUN_140748dd0: with a player (and `FUN_1403bb8d0` false), the next / previous unlocked spec
        // goes to `FUN_1403cd800` and nothing is returned; else `false`.
        for (name, forward) in [("NextSpec", true), ("PrevSpec", false)] {
            t.set(
                name,
                lua.create_function(move |lua, ()| {
                    let Some(u) = units(lua).filter(|u| u.player().is_some()) else {
                        return false.into_lua_multi(lua);
                    };
                    u.request_spec(u.step_spec(forward));
                    Ok(MultiValue::new())
                })?,
            )?;
        }
        // FUN_1407486a0: `FUN_1403bb8d0` (PROVISIONAL, see the module docs: taken as false).
        t.set("IsLASChangeActive", lua.create_function(|_, ()| Ok(false))?)?;
        // FUN_1407492b0: with a player, the controlled unit (`world + 0x6490`) out of combat (none passes) and
        // `FUN_1403bb8d0` false, commits the staged AMPs (`FUN_1403d19a0`, 0x01A2 when any are staged) and returns
        // true; else false.
        t.set(
            "CommitEldanAugmentationSpec",
            lua.create_function(|lua, ()| {
                let Some(u) = units(lua).filter(|u| u.player().is_some()) else { return Ok(false) };
                if u.controlled_unit().and_then(|c| u.get(c)).is_some_and(|c| c.in_combat) {
                    return Ok(false);
                }
                u.commit_amps();
                Ok(true)
            })?,
        )?;
        // `0x140748ea0`: how many of the four action sets have bit 0 of their 0x019D flags (`world + 0x1448`).
        t.set("GetNumUnlockedSpecs", lua.create_function(|lua, ()| Ok(units(lua).map_or(0, |u| u.unlocked_specs())))?)?;
        // FUN_140749450: both arguments read as integers (`FUN_1400f26a0`).
        t.set(
            "GetEldanAugmentationRespecCost",
            lua.create_function(|lua, (kind, id): (Value, Value)| {
                let kind = int_arg(lua, kind, 0, "GetEldanAugmentationRespecCost")?;
                let id = int_arg(lua, id, 0, "GetEldanAugmentationRespecCost")?;
                let Some(u) = units(lua).filter(|u| u.player().is_some()) else { return Ok(Value::Boolean(false)) };
                if kind as u32 >= 3 {
                    return Ok(Value::Boolean(false));
                }
                Ok(Value::Number(f64::from(u.amp_respec_cost(kind as u32, id as u32) as i32)))
            })?,
        )?;
        // FUN_140749330.
        t.set(
            "RespecEldanAugmentations",
            lua.create_function(|lua, (kind, id): (Value, Value)| {
                let kind = int_arg(lua, kind, 0, "RespecEldanAugmentations")? as u32;
                let id = int_arg(lua, id, 0, "RespecEldanAugmentations")? as u32;
                let Some(u) = units(lua).filter(|u| player_may_respec(u)) else { return Ok(false) };
                if !u.amp_respec_target_known(kind, id) {
                    return Ok(false);
                }
                u.respec_amps(kind, id);
                Ok(true)
            })?,
        )?;
        // 0x140749550.
        t.set(
            "ClearCachedEldanAugmentationSpec",
            lua.create_function(|lua, ()| {
                let Some(u) = units(lua).filter(|u| player_may_respec(u)) else { return Ok(false) };
                u.set_pending_amps(Vec::new());
                Ok(true)
            })?,
        )?;
        // FUN_140748390: the LAS guard, then the staging (`Units::update_spell_tier`). The tier is read as a byte.
        t.set(
            "UpdateSpellTier",
            lua.create_function(|lua, (base, tier): (Value, Value)| {
                let base = int_arg(lua, base, 0, "UpdateSpellTier")? as u32;
                let tier = (int_arg(lua, tier, 0, "UpdateSpellTier")? & 0xff) as u8;
                let Some(u) = units(lua).filter(|u| las_guard(u)) else { return false.into_lua_multi(lua) };
                match u.update_spell_tier(base, tier) {
                    Some(b) => b.into_lua_multi(lua),
                    None => Ok(MultiValue::new()),
                }
            })?,
        )?;
        // FUN_140748630: no `FUN_1403bb8d0` check here.
        t.set(
            "ClearCachedLASUpdates",
            lua.create_function(|lua, ()| {
                let Some(u) = units(lua).filter(|u| u.player().is_some() && !controlled_in_combat(u)) else {
                    return false.into_lua_multi(lua);
                };
                u.clear_staged_tiers();
                Ok(MultiValue::new())
            })?,
        )?;
        // FUN_1407495c0: the LAS guard and a known `EldanAugmentation` row, then `FUN_1403d1b10`'s result.
        t.set(
            "UpdateEldanAugmentationSpec",
            lua.create_function(|lua, id: Value| {
                let id = int_arg(lua, id, 0, "UpdateEldanAugmentationSpec")? as u32;
                let Some(u) = units(lua).filter(|u| las_guard(u)) else { return Ok(Value::Boolean(false)) };
                let Some(id) = u16::try_from(id).ok().filter(|&id| u.has_amp(u32::from(id))) else {
                    return Ok(Value::Boolean(false));
                };
                Ok(Value::Integer(i64::from(u.update_amp_spec(id))))
            })?,
        )?;
        // FUN_140748190: the guard first (no controlled unit passes), then the arguments; see [`activate_spell`].
        t.set(
            "ActivateSpell",
            lua.create_function(|lua, (base, active): (Value, Value)| {
                let Some(u) = units(lua).filter(|u| u.player().is_some()) else { return false.into_lua_multi(lua) };
                if u.controlled_unit().and_then(|c| u.get(c)).is_some_and(|c| c.in_combat) {
                    return false.into_lua_multi(lua);
                }
                let base = int_arg(lua, base, 0, "ActivateSpell")? as u32;
                let active = !matches!(active, Value::Nil | Value::Boolean(false));
                if activate_spell(&u, base, active) { Ok(MultiValue::new()) } else { false.into_lua_multi(lua) }
            })?,
        )?;
        // FUN_140747a80: both arguments read as integers; see [`activate_requirements`].
        t.set(
            "CheckSpellActivateRequirements",
            lua.create_function(|lua, (base, tier): (Value, Value)| {
                let base = int_arg(lua, base, 0, "CheckSpellActivateRequirements")? as u32;
                let tier = int_arg(lua, tier, 0, "CheckSpellActivateRequirements")?;
                let Some(u) = units(lua) else { return Ok(Value::Nil) };
                activate_requirements(lua, &u, base, tier)
            })?,
        )?;
        crate::catalog::set_library_constants(lua, &t, "AbilityBook")?;
        Ok(t)
    }
}

/// `Spell.CodeEnumSpellTag.Path`: a path ability, which `CheckSpellActivateRequirements` checks the path level of.
const TAG_PATH: u32 = 3;

/// `ActivateSpell`'s body after its guard (`FUN_140748190`): whether it sent 0x017A. The tier-1 spell
/// (`FUN_1407a1440(base, 1)`, then `FUN_1403acd90`) must have one of the tags 1, 2, 7 (`FUN_1404823c0`). Turning an
/// ability off needs it active in the current spec (`FUN_1403bb170`); turning it on needs it not active there, the
/// tier's level requirement ([`level_met`], of the ability at tier 1) and the
/// spell's training cost (descriptor `+0x190`, `Spell4.trainingCost`) within the credits (`world + 0x15F8`).
fn activate_spell(u: &Units, base: u32, active: bool) -> bool {
    let Some(spell) = u.spells.spell4_for(base, 1).and_then(|id| u.spells.get(id)) else { return false };
    if !spell.cooldown_reducible() {
        return false;
    }
    let in_spec = known_in_current_spec(u, base);
    let send = if active {
        !in_spec && u.spells.spell4_for(base, 1).is_some_and(|s| level_met(u, s)) && u64::from(spell.training_cost) <= u.wallet().currency(1)
    } else {
        in_spec
    };
    if send {
        u.push_request(crate::unit::ClientRequest::ActivateToggledSpell(openstar_wire::ActivateToggledSpell {
            spell_or_slot_id: base,
            activate: active,
        }));
    }
    send
}

/// `FUN_1403bb040`: whether the player may have the spell `spell4`: the class's `SpellLevel` row for it, if there is
/// one, has a level the player has reached and a prerequisite they pass, and so for the level its tier index needs
/// (`Spell4TierRequirements.tbl`, spell manager `+0x4f0`). **PROVISIONAL**: a path ability needs a path level instead
/// of the tier's, taken as 0 ([`path_level_required`]).
pub(crate) fn level_met(u: &Units, spell4: u32) -> bool {
    let Some((player, unit)) = u.player().and_then(|p| u.get(p).map(|unit| (p, unit))) else { return false };
    let Some(spell) = u.spells.get(spell4) else { return false };
    if let Some((level, prerequisite)) = class_spell_level(u, unit.class_id, spell4) {
        if level > unit.level || prerequisite != 0 && u.check_prerequisite(player, prerequisite) != Some(true) {
            return false;
        }
    }
    if spell.tags.contains(&TAG_PATH) {
        return path_level_required(spell4, i32::from(spell.tier)) <= u.unit_path_level(player);
    }
    u.spells.tier_level(spell.tier) <= unit.level
}

/// `FUN_1407a1630`: class `class_id`'s `SpellLevel` row for the spell, as (level, prerequisite); classes below 0x17.
fn class_spell_level(u: &Units, class_id: u32, spell4: u32) -> Option<(u32, u32)> {
    (class_id < 23).then(|| u.spells.spell_level(class_id, spell4)).flatten()
}

/// `CheckSpellActivateRequirements(nBaseId, nTier)` (`FUN_140747a80`): nil for base 0, with no player unit, or when
/// the ability has no spell at the tier (`FUN_1407a1440`, `FUN_1403acd90`); else a table of `strPrereqFailure` (only
/// when the prerequisite fails), `bPrereq`, `bLevelReq`, `bTierLevelReq` and `bPathLevelReq`.
fn activate_requirements(lua: &Lua, u: &Units, base: u32, tier: i32) -> mlua::Result<Value> {
    let Some((player, unit)) = u.player().and_then(|p| u.get(p).map(|unit| (p, unit))).filter(|_| base != 0) else {
        return Ok(Value::Nil);
    };
    let Some(spell4) = u8::try_from(tier).ok().and_then(|t| u.spells.spell4_for(base, t)) else {
        return Ok(Value::Nil);
    };
    let Some(spell) = u.spells.get(spell4) else { return Ok(Value::Nil) };
    let level = unit.level;
    let entry = class_spell_level(u, unit.class_id, spell4);
    let t = lua.create_table()?;
    let prereq = entry.map_or(0, |(_, p)| p);
    // The prerequisite checker (`DAT_140c659a0` vtable `+0x18`, [`Units::check_prerequisite`]); a condition not
    // built here fails.
    let prereq_ok = prereq == 0 || u.check_prerequisite(player, prereq) == Some(true);
    if !prereq_ok {
        t.set("strPrereqFailure", u.prerequisite_failure_text(prereq))?;
    }
    t.set("bPrereq", prereq_ok)?;
    t.set("bLevelReq", entry.is_none_or(|(l, _)| l <= level))?;
    t.set("bTierLevelReq", u.spells.tier_level(spell.tier) <= level)?;
    // A path ability: the path level the tier needs against the player's path level (`FUN_14047c450`).
    let path_ok = !spell.tags.contains(&TAG_PATH) || path_level_required(spell4, tier) <= u.unit_path_level(player);
    t.set("bPathLevelReq", path_ok)?;
    Ok(Value::Table(t))
}

/// `FUN_140491e90(desc, tier)`: the path level a path ability's tier needs, from a map at `DAT_140c65968 + 0x170`
/// (the entry's `+0x24`, 0 when absent). **PROVISIONAL**: the map is not modelled, so every tier needs 0.
fn path_level_required(_spell4: u32, _tier: i32) -> u32 {
    0
}

/// A player unit (world `+0x78`) out of combat (unit `+0x2ac`), and `FUN_1403bb8d0` false (**PROVISIONAL**, see
/// the module docs).
fn player_may_respec(u: &Units) -> bool {
    u.player().and_then(|p| u.get(p).map(|p| !p.in_combat)).unwrap_or(false)
}

/// Whether the controlled unit (`world + 0x6490`) is in combat; with none, it counts as in combat.
fn controlled_in_combat(u: &Units) -> bool {
    u.controlled_unit().and_then(|c| u.get(c).map(|c| c.in_combat)).unwrap_or(true)
}

/// `FUN_1403ce4a0`'s table: `tCategories` and `tAugments`, both arrays.
fn eldan_augmentation_data(lua: &Lua, u: &Units, spec: u8) -> mlua::Result<Table> {
    let (categories, amps) = u.eldan_augmentation_data(spec);
    let out = lua.create_table()?;
    let list = lua.create_table()?;
    for c in categories {
        let e = lua.create_table()?;
        e.set("nId", c.id)?;
        e.set("strName", c.name)?;
        e.set("fPowerInCategory", f64::from(c.power))?;
        e.set("nHighestTierUnlocked", c.highest_tier)?;
        e.set("nCategoriesToUnlock", c.unlocks.len())?;
        let unlocks = lua.create_table()?;
        for (category, tier2, tier3) in c.unlocks {
            let x = lua.create_table()?;
            x.set("nUnlockCategoryId", category)?;
            x.set("nTier2Amount", tier2)?;
            x.set("nTier3Amount", tier3)?;
            unlocks.raw_push(x)?;
        }
        e.set("tUnlockedCategories", unlocks)?;
        list.raw_push(e)?;
    }
    out.set("tCategories", list)?;
    let list = lua.create_table()?;
    for a in amps {
        let e = lua.create_table()?;
        e.set("nId", a.id)?;
        e.set("eEldanAvailability", a.availability)?;
        e.set("bIsCached", a.cached)?;
        e.set("nPowerCost", a.power_cost)?;
        e.set("nItemIdUnlock", a.item_id_unlock)?;
        e.set("bUnlocked", a.unlocked)?;
        e.set("nEldanAugmentationIdRequired", a.required_id)?;
        e.set("bRequiredOkay", a.required_ok)?;
        e.set("nDisplayRow", a.display_row)?;
        e.set("nDisplayColumn", a.display_column)?;
        e.set("nCategoryId", a.category_id)?;
        e.set("nCategoryTier", a.category_tier)?;
        e.set("nSpellIdAugment", a.spell4_id)?;
        e.set("strTitle", a.title)?;
        e.set("strDescription", a.description)?;
        list.raw_push(e)?;
    }
    out.set("tAugments", list)?;
    Ok(out)
}

/// The LAS guard of `UpdateSpellTier` / `UpdateEldanAugmentationSpec`: a player unit (world `+0x78`), the controlled
/// unit (`+0x6490`) out of combat, and `FUN_1403bb8d0` false (**PROVISIONAL**, see the module docs).
fn las_guard(u: &Units) -> bool {
    u.player().is_some() && !controlled_in_combat(u)
}

/// `GameLib.GetAbilityPoints` (`0x1406feb50`) and `GetTotalAbilityPoints` (`0x1406feb90`), from 0x0169.
/// `GetAbilityPoints` answers the staged count (`world + 0x6DDC`) when an edit is staged (`UpdateSpellTier`), else
/// the unspent points (`+0x6DD8`). Both read the world unconditionally; with no store they answer 0.
pub(crate) fn add_ability_point_natives(lua: &Lua, t: &Table) -> mlua::Result<()> {
    t.set("GetAbilityPoints", lua.create_function(|lua, ()| Ok(units(lua).map_or(0, |u| u.shown_ability_points())))?)?;
    t.set(
        "GetTotalAbilityPoints",
        lua.create_function(|lua, ()| Ok(units(lua).map_or(0, |u| u.ability_points().1)))?,
    )?;
    Ok(())
}

/// One ability's entry, or `None` when the filter drops it (`FUN_1403bbb90` / `FUN_1403bc9a0`).
fn entry(lua: &Lua, u: &Units, base_id: u32, tiers: &[u8; SPECS], tag: i64) -> mlua::Result<Option<Table>> {
    let spells = &u.spells;
    // FUN_1407a1500: the ability's Spell4 rows by tier; FUN_1407a1440(base, 1) is the first.
    let tier_ids = spells.tiers_of(base_id);
    let Some(spl1) = tier_ids.first().and_then(|&id| spells.get(id)) else {
        return Ok(None);
    };
    let has_tag = |t: i64| t != 0 && spl1.tags.iter().any(|&x| i64::from(x) == t);
    let other = non_combat(tag);
    if other {
        // FUN_1403b5000 is false for tag 0, so the caller only tests a non-zero tag.
        if tag != 0 && !has_tag(tag) {
            return Ok(None);
        }
    } else if !on_secondary_bars(spl1) || (tag != 0 && !has_tag(tag)) {
        return Ok(None);
    }
    // The record of the current spec: `min(spec, records - 1)`.
    let records = if spl1.tags.contains(&TAG_NO_SPEC) { 1 } else { SPECS };
    let spec = usize::from(u.current_spec()).min(records - 1);
    let tier = tiers[spec];
    let max_tier = tier_ids.len() as f64;
    // The staged tier (`world + 0x1458`), else the record's. Whether the ability is active is the record's alone.
    let current = u.staged_tier(base_id).unwrap_or(tier);
    let class_id = u.player().and_then(|p| u.get(p).map(|p| p.class_id)).unwrap_or(23);
    // The prerequisite of the class's row for the ability's first tier: having one locks it, passed or not.
    let prerequisite = class_spell_level(u, class_id, tier_ids[0]).map_or(0, |(_, p)| p);

    let e = lua.create_table()?;
    e.set("nId", base_id)?;
    e.set("strName", u.spell_text(spl1.name_text_id))?;
    if other {
        e.set("nMaxTiers", max_tier)?;
        e.set("bIsActive", tier > 0)?;
        e.set("bCanUseOnSecondaryBars", on_secondary_bars(spl1))?;
        e.set("nCurrentTier", current.max(1))?;
    } else {
        e.set("nMaxTiers", max_tier)?;
        e.set("bIsActive", tier > 0)?;
        e.set("bCanUseOnSecondaryBars", false)?;
        e.set("nCurrentTier", current)?;
    }
    // The client means the LAS texts for the per-point and the tier bonus descriptions, but puts all three through one
    // formatter object (`0x1403bc0c7`, `0x1403bc167`, `0x1403bc847`), which keeps its first result: the capture of
    // 2026-12-25 has the description in all of them.
    let description = u.spell_text_formatted(spl1.description_text_id);
    e.set("strAbilityDescription", &*description)?;
    e.set("strAbilityPerTierPointDescription", &*description)?;

    let list = lua.create_table()?;
    for &spell4_id in &tier_ids {
        let Some(s) = spells.get(spell4_id) else { continue };
        let t = lua.create_table()?;
        t.set("strName", u.spell_text(s.name_text_id))?;
        t.set("nId", base_id)?;
        if other {
            t.set("nTierSpellId", spell4_id)?;
        }
        t.set("nTier", s.tier)?;
        t.set("nTrainingCost", s.training_cost)?;
        // The record's cost per tier, copied from each tier's `abilityPointCost` (`FUN_1403ba550`).
        t.set("nTierPointCost", s.ability_point_cost)?;
        t.set("bCanPurchase", level_met(u, spell4_id))?;
        if !other {
            t.set("bPrereqLocked", prerequisite != 0)?;
            t.set("strPrereqFailure", u.prerequisite_failure_text(prerequisite))?;
        }
        // The first tier's is the class's level for the ability, if it has one.
        let level = class_spell_level(u, class_id, spell4_id).filter(|_| s.tier == 1).map(|(l, _)| l);
        t.set("nLevelReq", match level {
            // The path level instead, when the path's abilities are asked for (`0x1403bd0cf`).
            _ if tag == i64::from(TAG_PATH) => path_level_required(spell4_id, i32::from(s.tier)),
            Some(level) => level,
            None => u.spells.tier_level(s.tier),
        })?;
        t.set("bIsActive", s.tier <= current)?;
        t.set("strTierBonusDescription", &*description)?;
        t.set("splObject", LuaSpell(spell4_id))?;
        list.raw_push(t)?;
    }
    e.set("tTiers", list)?;
    Ok(Some(e))
}
