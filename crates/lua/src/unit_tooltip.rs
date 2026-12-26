//! The `Unit` methods the stock ToolTips addon's world tooltip reads and no other module has
//! (`spec/rules/item-data.md` §7.4).
//!
//! **PROVISIONAL / not modelled:** the unit flags (`unit + 0x28`: the lockboxes), settler
//! improvements, warplot structures (unit type 0x11), how long an instance portal stays open, and the challenges,
//! public events and path missions a unit counts for, so `GetRewardInfo` lists the quests alone.
//!
//! `GetRewardInfo` (`FUN_140655100`) gives an entry for each open objective of the active quests that is after the unit
//! ([`Units::quests_after`]): `{ strType = "Quest", eType, idQuest, strTitle, bShowCount, nCompleted, nNeeded, splAbility,
//! splObjective }`, `eType` being Contract (11) for a contract and Quest (0) for any other. The counts are the ones
//! `GetVisibleObjectiveData` has, with `bShowCount` false for a percentage; the two spells are the quest's and the
//! objective's from 0x0176, left out without one. The nameplates' and the target frame's reward icons read it (the yellow
//! "!" beside a unit a quest is after), and the world tooltip.

use std::collections::HashMap;

use mlua::{Lua, Table, UserDataMethods, Value};

use crate::item::{virtual_item_table, LuaItem};
use crate::money::Money;
use crate::unit::{units, LuaUnit, Units, UI_FLAG_HIDE_FACTION};

/// Unit types (`unit + 0x80`).
const KIND_HARVEST: u32 = 5;
const KIND_MOUNT: u32 = 7;
const KIND_INSTANCE_PORTAL: u32 = 14;

/// `Creature2.uiFlags` bit 5, `HideNameplate`.
const UI_FLAG_HIDE_NAMEPLATE: u32 = 0x20;

/// `Quest2.flags` 0x80000: a contract; and `Unit.CodeEnumRewardInfoType`'s quest and contract.
const QUEST_CONTRACT: u32 = 0x8_0000;
const REWARD_QUEST: u32 = 0;
const REWARD_CONTRACT: u32 = 11;

/// `CharacterFriendshipType`: a friend, a rival and both (`FUN_140661000`, `FUN_140660ed0`).
const FRIEND: u32 = 0;
const RIVAL: u32 = 3;
const FRIEND_AND_RIVAL: u32 = 4;

/// An `InstancePortal.tbl` row.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct InstancePortalRow {
    /// `minLevel`.
    pub min_level: u32,
    /// `maxLevel`.
    pub max_level: u32,
    /// `expectedCompletionTime`.
    pub completion_time: u32,
}

/// What harvesting a creature takes: its `TradeskillTier` row through `TradeskillHarvestingInfo`.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct HarvestRequirement {
    /// The tradeskill's `localizedTextIdName` as text.
    pub tradeskill: String,
    /// `TradeskillTier.tier`.
    pub tier: u32,
}

/// What the unit tooltips read of the tables, by `Creature2` id.
#[derive(Debug, Clone, Default)]
pub struct UnitTooltipTables {
    /// `Creature2.instancePortalId`'s rows.
    pub portals: HashMap<u32, InstancePortalRow>,
    /// `Creature2.tradeskillHarvestingInfoId`'s.
    pub harvests: HashMap<u32, HarvestRequirement>,
}

impl Units {
    pub fn with_unit_tooltip_tables(mut self, tables: UnitTooltipTables) -> Units {
        self.unit_tooltips = tables;
        self
    }

    /// The portal row of an instance portal.
    fn instance_portal(&self, unit: u32) -> Option<InstancePortalRow> {
        let creature = self.get(unit).filter(|s| s.kind == KIND_INSTANCE_PORTAL)?.creature_id;
        self.unit_tooltips.portals.get(&creature).copied()
    }

    /// What a harvestable takes.
    fn harvest(&self, unit: u32) -> Option<&HarvestRequirement> {
        let creature = self.get(unit).filter(|s| s.kind == KIND_HARVEST)?.creature_id;
        self.unit_tooltips.harvests.get(&creature)
    }

    /// The `CharacterFriendshipType` the local player has the player `unit` listed under.
    fn friendship_with(&self, unit: u32) -> Option<u32> {
        let who = self.get(unit)?.character?;
        let list = self.friendships.borrow();
        list.friends.iter().find(|f| (f.character.realm_id, f.character.character_id) == who).map(|f| f.kind)
    }

    /// `FUN_140649c40`: a mount hides its name plate while someone has its first seat, and a creature with
    /// `HideNameplate` in its flags (`unit + 0x28`, spec/protocol/0x0889) always: the torches and crates of a world.
    fn shows_name_plate(&self, unit: u32) -> bool {
        self.get(unit).is_some_and(|s| {
            if s.creature_id != 0 && s.ui_flags & UI_FLAG_HIDE_NAMEPLATE != 0 {
                return false;
            }
            let taken = s.seats.iter().find(|seat| (seat.0, seat.1) == (0, 0)).is_some_and(|seat| seat.2 != 0);
            s.kind != KIND_MOUNT || !taken
        })
    }
}

/// `FUN_140659190`: the drop a loot unit stands for (its unit id is the drop's), nil for any other unit and for a
/// drop of a type with nothing to show. **PROVISIONAL**: an adventure spell (type 7, `tAbility`)
/// and the drop's owner (its field's name was not read) are left out.
fn loot(lua: &Lua, u: &Units, unit: u32) -> mlua::Result<Option<Table>> {
    if u.get(unit).is_none() {
        return Ok(None);
    }
    let Some(drop) = u.loot.borrow().drops.get(&unit).copied() else { return Ok(None) };
    let t = lua.create_table()?;
    let amount = i64::from(drop.count);
    match drop.kind {
        0 if crate::item::data(lua).items.contains_key(&drop.static_id) => {
            t.set("nCount", drop.count)?;
            t.set("itemLoot", LuaItem::Data(drop.static_id))?;
        }
        2 if amount != 0 && (1..=14).contains(&drop.static_id) => {
            t.set("monCurrency", Money { amount, ..Money::new(drop.static_id as i32) })?;
        }
        6 => {
            let Some(item) = virtual_item_table(lua, &crate::item::data(lua), drop.static_id, drop.count)? else {
                return Ok(None);
            };
            t.set("tVirtualItem", item)?;
        }
        8 => {
            let item = lua.create_table()?;
            let Some(row) = u.account_item_tables.items.get(&drop.static_id) else { return Ok(None) };
            crate::account_inventory::account_item_fields(lua, u, &item, row)?;
            t.set("tAccountItem", item)?;
        }
        9 if amount != 0 && (1..=18).contains(&drop.static_id) => {
            t.set("monCurrency", Money::account(drop.static_id as i32, amount))?;
        }
        _ => return Ok(None),
    }
    t.set("eLootItemType", drop.kind)?;
    t.set("bCanLoot", drop.can_loot)?;
    t.set("nTimeLeft", drop.deadline.wrapping_sub(u.clock()))?;
    Ok(Some(t))
}

/// Runs `f` on the units, or answers the default when there are none.
fn with<R: Default>(lua: &Lua, f: impl FnOnce(&Units) -> R) -> R {
    units(lua).map(|u| f(&u)).unwrap_or_default()
}

/// `GetRewardInfo`'s list (module docs).
fn reward_info(lua: &Lua, u: &Units, unit: u32) -> mlua::Result<Table> {
    let out = lua.create_table()?;
    for (quest, index) in u.quests_after(unit) {
        let Some((_, o)) = u.quest_objective(quest, index) else { continue };
        let row = lua.create_table()?;
        row.set("strType", "Quest")?;
        row.set("eType", if u.quest_flags(quest) & QUEST_CONTRACT != 0 { REWARD_CONTRACT } else { REWARD_QUEST })?;
        row.set("idQuest", quest)?;
        row.set("strTitle", u.quest_data.texts.get(&quest).map_or("", |t| t.title.as_str()))?;
        row.set("bShowCount", !o.as_percentage())?;
        if let Some(v) = u.quest_visible_objectives(quest).iter().find(|v| v.index == index) {
            row.set("nCompleted", v.completed)?;
            row.set("nNeeded", v.needed)?;
        }
        for (key, objective) in [("splAbility", None), ("splObjective", Some(index))] {
            let spell = u.quest_spell(quest, objective);
            if spell != 0 {
                row.set(key, crate::ui_event::EventArg::Spell(spell).into_value(lua)?)?;
            }
        }
        out.raw_push(row)?;
    }
    Ok(out)
}

pub(crate) fn add_methods<M: UserDataMethods<LuaUnit>>(m: &mut M) {
    // 0x1406533d0: the faction it was registered with, nil for a unit with `uiFlags` 0x8.
    m.add_method("GetFaction", |lua, this, ()| {
        let shown = |s: &crate::UnitState| (s.ui_flags & UI_FLAG_HIDE_FACTION == 0).then_some(s.initial_faction);
        Ok(with(lua, |u| u.get(this.0).and_then(|s| shown(&s))))
    });
    m.add_method("ShouldShowNamePlate", |lua, this, ()| Ok(with(lua, |u| u.shows_name_plate(this.0))));
    // 0x140654ff0: 1 to 3 by the creature's rank.
    m.add_method("GetCreatureRisk", |lua, this, ()| {
        Ok(with(lua, |u| {
            let creature = u.get(this.0)?.creature_id;
            let rank = u.creatures.as_ref().filter(|_| creature != 0).and_then(|c| c.rank(creature)).unwrap_or(1);
            match rank {
                0 | 1 => Some(1),
                2 | 3 => Some(2),
                4 | 5 => Some(3),
                _ => None,
            }
        }))
    });

    m.add_method("GetInstancePortalLevelRange", |lua, this, ()| {
        let Some(row) = with(lua, |u| u.instance_portal(this.0)) else { return Ok(None) };
        let t = lua.create_table()?;
        t.set("nMinLevel", row.min_level)?;
        t.set("nMaxLevel", row.max_level)?;
        Ok(Some(t))
    });
    m.add_method("GetInstancePortalCompletionTime", |lua, this, ()| {
        Ok(with(lua, |u| u.instance_portal(this.0)).map(|row| row.completion_time))
    });
    // PROVISIONAL: the portal's end time is not kept.
    m.add_method("GetInstancePortalRemainingTime", |_, _, ()| Ok(Value::Nil));
    m.add_method("GetHarvestRequiredTradeskillName", |lua, this, ()| {
        Ok(with(lua, |u| u.harvest(this.0).map(|h| h.tradeskill.clone())))
    });
    m.add_method("GetHarvestRequiredTradeskillTier", |lua, this, ()| {
        Ok(with(lua, |u| u.harvest(this.0).map(|h| h.tier)))
    });

    // 0x140661000 / 0x140660ed0: by the player's identity in the friends list.
    m.add_method("IsFriend", |lua, this, ()| {
        Ok(with(lua, |u| u.friendship_with(this.0)).is_some_and(|k| k == FRIEND || k == FRIEND_AND_RIVAL))
    });
    m.add_method("IsRival", |lua, this, ()| {
        Ok(with(lua, |u| u.friendship_with(this.0)).is_some_and(|k| k == RIVAL || k == FRIEND_AND_RIVAL))
    });

    // 0x140659190.
    m.add_method("GetLoot", |lua, this, ()| match units(lua) {
        Some(u) => loot(lua, &u, this.0),
        None => Ok(None),
    });
    // 0x140660290: nil without the unit or a `Prerequisite` row. PROVISIONAL: the text the client makes for a
    // prerequisite of type 5 with none of its own is left out, and a condition not built counts as met.
    m.add_method("GetPrereqInfo", |lua, this, id: f64| {
        let Some(u) = units(lua) else { return Ok(None) };
        let id = id.floor() as i64 as u32;
        if u.get(this.0).is_none() || !u.prerequisites.contains_key(&id) {
            return Ok(None);
        }
        let t = lua.create_table()?;
        t.set("bIsMet", u.check_prerequisite(this.0, id) != Some(false))?;
        let text = u.prerequisite_failure_text(id);
        if !text.is_empty() {
            t.set("strText", text)?;
        }
        Ok(Some(t))
    });
    // 0x140655100: nil for a unit without a creature record.
    m.add_method("GetRewardInfo", |lua, this, ()| match units(lua) {
        Some(u) if u.get(this.0).is_some_and(|s| s.creature_id != 0) => reward_info(lua, &u, this.0).map(Some),
        _ => Ok(None),
    });

    // What the client answers for a unit that is none of these (module docs).
    for name in [
        "IsInstanceLockbox",          // FUN_140662030: `unit + 0x28` bit 20
        "IsWorldLockbox",             // FUN_1406620a0: bit 21
        "IsSettlerImprovement",
        "IsSettlerReward",
        "IsFriendlyWarplotStructure", // FUN_140658400
        "CanUpgradeWarplotStructure", // FUN_140658550
    ] {
        m.add_method(name, |_, _, ()| Ok(false));
    }
    for name in [
        "GetSettlerRewardName",
        "GetSettlerImprovementInfo",    // FUN_140657e40
        "GetCurrentWarplotTier",        // FUN_1406584a0
        "GetCurrentWarplotUpgradeCost", // FUN_140658610
    ] {
        m.add_method(name, |_, _, ()| Ok(Value::Nil));
    }
}
