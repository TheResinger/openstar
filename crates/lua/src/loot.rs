//! The loot manager (`world + 0x7d90`, `spec/protocol/_LOOT-ROLLS.md`) as far as `GameLib.GetLootRolls`
//! (`FUN_1406ff290`) and `GameLib.GetMasterLoot` (`FUN_1406ff970`) need it: the drops map (`+0x20`), the roll set
//! (`+0x40`) and the master-loot map (`+0x60`).
//!
//! 0x07F2 LootList (`FUN_1405fe2f0`) upserts each drop with a non-zero `loot_id`: the entry keeps the owner, the
//! drop's type and static id, whether the receiver is its master looter (`entry + 0x50`, the wire's
//! `unknown_18`) and its roll deadline (`entry + 0x54` = receive time + `time_left_ms`); a type-0 drop resolves
//! its `Item2` row (`entry + 0x10`). The drop's `needs_roll` bit (`LootItem + 0x14`, the wire's `unknown_14`) adds
//! it to the roll set, or removes it; a non-empty `eligible` list puts it in the master-loot map with that list of
//! looters (replacing any earlier one), an empty one removes it. When the message changed the roll set it fires
//! `LootRollUpdate`, when it changed the master-loot map `MasterLootUpdate` (both with no arguments).
//!
//! The roll set and the master-loot map lose a drop on 0x08A3 LootRollResult, and on 0x08A2 LootRollChoiceNotice
//! when the roller is the local player (`FUN_1403db510`: the player unit's `+0x1a0` / `+0x1a8`, then
//! `FUN_1405ff370`, which fires the same events for the map it changed). 0x08A1 LootOwnerCleared removes an
//! owner's drops from all three; 0x08A5 UnitDestroyedByEvent removes the drop from the drops map.
//!
//! **PROVISIONAL**: the client throttles both events (a timer in `world + 0x7340`, `FUN_140195960`), so a burst of
//! changes raises one; here each message that changes a map raises them at once.
//!
//! `RollOnLoot(nLootId, bNeed)` (`FUN_1406ff680`) and `PassOnLoot(nLootId)` (`FUN_1406ff820`) send 0x015D
//! LootRollChoice for a drop in the roll set that the drops map still has: the drop's owner, the id and the choice
//! (0 need for a truthy `bNeed`, 1 greed otherwise, 2 pass). The set is left as it is; the server's 0x08A2 /
//! 0x08A3 take the drop out.
//!
//! `AssignMasterLoot(nLootId, unitLooter)` (`FUN_140700b30`) sends 0x00B5 LootMasterAssign for a drop the drops
//! map has, to a unit the client knows: the drop's owner, the id and the unit's character (`unit + 0x1a0` /
//! `+0x1a8`). `IsNeedRollAllowed(nLootId)` (`FUN_1406ff510`) checks a drop in the roll set whose `Item2` row the
//! client has with `FUN_14070cce0` ([`crate::item::can_need`]).
//!
//! **Not modelled:** the loot units and their vacuum checks (so `CanVacuum` is false), the drops' item instance
//! data (the `itemDrop` here is the `Item2` row), the client's character name cache (so `GetMasterLoot` lists no
//! `tLootersOutOfRange`) and the roll and result events of 0x08A2 / 0x08A3.

use std::collections::{BTreeMap, BTreeSet};

use mlua::{Lua, Table};
use openstar_wire::{AnyMessage, LootList};

use crate::item::LuaItem;
use crate::unit::{units, LuaUnit, Units};

/// `Item.CodeEnumLootItemType.StaticItem`: the drop is an `Item2` row.
const STATIC_ITEM: u32 = 0;
/// `Item.CodeEnumLootItemType.Cash`: an amount of money.
const CASH: u32 = 2;

/// One drop (the manager entry `FUN_1405fe2f0` builds).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LootDrop {
    /// `entry + 0x04`.
    pub owner: u32,
    /// `entry + 0x08`, `Item.CodeEnumLootItemType`.
    pub kind: u32,
    /// `entry + 0x0c`.
    pub static_id: u32,
    /// `entry + 0x54`: the client clock (ms) the roll window ends at.
    pub deadline: u32,
    /// `entry + 0x50`: `GetMasterLoot`'s `bIsMaster`.
    pub is_master: bool,
    /// `entry + 0x44`: the stack size, or an amount of money.
    pub count: u32,
    /// `entry + 0x4c`: `bCanLoot`.
    pub can_loot: bool,
}

/// A character identity (`realm`, `character id`).
pub type Looter = (u16, u64);

/// The drops, the roll set and the master-loot map.
#[derive(Debug, Default)]
pub struct LootManager {
    pub drops: BTreeMap<u32, LootDrop>,
    pub rolls: BTreeSet<u32>,
    /// `+0x60`: the looters each drop may be assigned to.
    pub master: BTreeMap<u32, Vec<Looter>>,
}

impl LootManager {
    fn clear_owner(&mut self, owner: u32) {
        let gone: Vec<u32> = self.drops.iter().filter(|(_, d)| d.owner == owner).map(|(&id, _)| id).collect();
        for id in gone {
            self.drops.remove(&id);
            self.rolls.remove(&id);
            self.master.remove(&id);
        }
    }
}

impl Units {
    /// 0x07F2 (`FUN_1405fe2f0`).
    fn loot_list(&self, m: &LootList) {
        let now = self.clock();
        let (mut rolls_changed, mut master_changed) = (false, false);
        {
            let mut loot = self.loot.borrow_mut();
            for item in m.items.iter().filter(|i| i.loot_id != 0) {
                loot.drops.insert(
                    item.loot_id,
                    LootDrop {
                        owner: m.owner_unit_id,
                        kind: item.r#type,
                        static_id: item.static_id,
                        deadline: now.wrapping_add(item.time_left_ms),
                        is_master: item.unknown_18,
                        count: item.count,
                        can_loot: item.can_loot,
                    },
                );
                if item.unknown_14 {
                    loot.rolls.insert(item.loot_id);
                    rolls_changed = true;
                } else {
                    rolls_changed |= loot.rolls.remove(&item.loot_id);
                }
                if item.eligible.is_empty() {
                    master_changed |= loot.master.remove(&item.loot_id).is_some();
                } else {
                    let looters = item.eligible.iter().map(|e| (e.realm_id, e.character_id)).collect();
                    loot.master.insert(item.loot_id, looters);
                    master_changed = true;
                }
            }
        }
        self.loot_updates(rolls_changed, master_changed);
    }

    /// The events a change to the roll set or the master-loot map raises.
    fn loot_updates(&self, rolls: bool, master: bool) {
        if rolls {
            self.fire("LootRollUpdate", Vec::new());
        }
        if master {
            self.fire("MasterLootUpdate", Vec::new());
        }
    }

    /// `FUN_1405ff370`: takes `loot_id` out of the master-loot map and the roll set.
    fn settle(&self, loot_id: u32) {
        let (master, rolls) = {
            let mut loot = self.loot.borrow_mut();
            (loot.master.remove(&loot_id).is_some(), loot.rolls.remove(&loot_id))
        };
        self.loot_updates(rolls, master);
    }

    /// Whether the loot unit `unit` is a drop the player may take: `can_loot`, no money (which the vacuum takes) and
    /// not being rolled for (row 64 of [`crate::activation`]).
    pub(crate) fn loot_takeable(&self, unit: u32) -> bool {
        let loot = self.loot.borrow();
        loot.drops.get(&unit).is_some_and(|d| d.can_loot && d.kind != CASH) && !loot.rolls.contains(&unit)
    }

    /// The unit that dropped `unit` (`FUN_14039cff0`), if it is a known drop.
    pub(crate) fn loot_owner(&self, unit: u32) -> Option<u32> {
        self.loot.borrow().drops.get(&unit).map(|d| d.owner)
    }

    /// Whether a drop of `unit` is being rolled for (`FUN_140396750`, PROVISIONAL: read only as "the loot manager
    /// holds the unit back").
    pub(crate) fn loot_is_rolled(&self, unit: u32) -> bool {
        let loot = self.loot.borrow();
        loot.rolls.iter().any(|id| *id == unit || loot.drops.get(id).is_some_and(|d| d.owner == unit))
    }

    /// The local player's character identity (`unit + 0x1a0`, `+0x1a8`).
    pub(crate) fn player_character(&self) -> Option<(u16, u64)> {
        self.get(self.player()?)?.character
    }

    /// Applies `msg` if it is one of the loot messages above; returns whether it was.
    pub(crate) fn apply_loot(&self, msg: &AnyMessage) -> bool {
        match msg {
            AnyMessage::LootList(m) => self.loot_list(m),
            AnyMessage::LootRollChoiceNotice(m) => {
                if self.player_character() == Some((m.roller.realm_id, m.roller.character_id)) {
                    self.settle(m.loot_id);
                }
            }
            AnyMessage::LootRollResult(m) => self.settle(m.loot_id),
            AnyMessage::LootOwnerCleared(m) => self.loot.borrow_mut().clear_owner(m.owner_unit_id),
            AnyMessage::UnitDestroyedByEvent(m) => {
                let unit = m.info.removed_unit_id;
                self.loot.borrow_mut().drops.remove(&unit);
                // The handler (`FUN_1403db050`) fires `UnitDestroyed` and then removes the unit, which fires it again.
                self.unit_destroyed(unit);
                self.remove(unit);
            }
            other => return self.apply_game_exit(other),
        }
        true
    }

    /// The drops `GetMasterLoot` lists, in `loot_id` order: `(loot_id, Item2 id, bIsMaster, the looters' units)`
    /// for each drop in the master-loot map that is still known and is an `Item2` row the client has
    /// (`FUN_1406fed70` skips the rest). A looter whose unit the client does not know is left out.
    pub fn master_loot(&self, has_item: impl Fn(u32) -> bool) -> Vec<(u32, u32, bool, Vec<u32>)> {
        let loot = self.loot.borrow();
        loot.master
            .iter()
            .filter_map(|(&id, looters)| {
                let d = loot.drops.get(&id)?;
                (d.kind == STATIC_ITEM && has_item(d.static_id)).then(|| {
                    let units = looters.iter().filter_map(|&l| self.unit_of_character(l)).collect();
                    (id, d.static_id, d.is_master, units)
                })
            })
            .collect()
    }

    /// The rolls `GetLootRolls` lists, in `loot_id` order: `(loot_id, time left in ms, Item2 id)` for each roll
    /// whose drop is still known and is an `Item2` row the client has (`FUN_1406fed70` skips the rest).
    pub fn loot_rolls(&self, has_item: impl Fn(u32) -> bool) -> Vec<(u32, i32, u32)> {
        let now = self.clock();
        let loot = self.loot.borrow();
        loot.rolls
            .iter()
            .filter_map(|id| {
                let d = loot.drops.get(id)?;
                (d.kind == STATIC_ITEM && has_item(d.static_id))
                    .then(|| (*id, d.deadline.wrapping_sub(now) as i32, d.static_id))
            })
            .collect()
    }
}

/// `LootRollChoice.choice` of a pass.
const CHOICE_PASS: u8 = 2;

/// 0x015D for `loot_id` with `choice`, if it is an open roll.
fn roll_choice(lua: &Lua, loot_id: u32, choice: u8) {
    let Some(u) = units(lua) else { return };
    let owner = {
        let loot = u.loot.borrow();
        if !loot.rolls.contains(&loot_id) {
            return;
        }
        let Some(drop) = loot.drops.get(&loot_id) else { return };
        drop.owner
    };
    let m = openstar_wire::LootRollChoice { owner_unit_id: owner, loot_id, choice };
    u.push_request(crate::unit::ClientRequest::LootRollChoice(m));
}

/// Adds the loot natives to `GameLib`.
pub(crate) fn add_loot_natives(lua: &Lua, t: &Table) -> mlua::Result<()> {
    t.set(
        "RollOnLoot",
        lua.create_function(|lua, (id, need): (Option<f64>, mlua::Value)| {
            let need = !matches!(need, mlua::Value::Nil | mlua::Value::Boolean(false));
            roll_choice(lua, id.unwrap_or(0.0) as i64 as u32, u8::from(!need));
            Ok(())
        })?,
    )?;
    // FUN_1406ff510: false unless the drop is in the roll set and the drops map has it with an `Item2` row
    // (`entry + 0x10`, a type-0 drop the client has), then FUN_14070cce0 on that row.
    t.set(
        "IsNeedRollAllowed",
        lua.create_function(|lua, id: Option<f64>| {
            let loot_id = id.unwrap_or(0.0) as i64 as u32;
            let Some(u) = units(lua) else { return Ok(false) };
            let item = {
                let loot = u.loot.borrow();
                let drop = loot.drops.get(&loot_id).filter(|_| loot.rolls.contains(&loot_id));
                drop.filter(|d| d.kind == STATIC_ITEM).map(|d| d.static_id)
            };
            let data = crate::item::data(lua);
            Ok(item.and_then(|i| data.items.get(&i)).is_some_and(|def| crate::item::can_need(&u, &data, def)))
        })?,
    )?;
    // FUN_140700b30: for a drop the drops map has and a `Unit` the client knows, 0x00B5 with the drop's owner
    // (`entry + 0x04`), the id and the unit's character (`unit + 0x1a0` / `+0x1a8`; 0 for a unit with none).
    // Returns nothing.
    t.set(
        "AssignMasterLoot",
        lua.create_function(|lua, (id, looter): (Option<f64>, mlua::Value)| {
            let loot_id = id.unwrap_or(0.0) as i64 as u32;
            let Some(u) = units(lua) else { return Ok(()) };
            let Some(owner) = u.loot.borrow().drops.get(&loot_id).map(|d| d.owner) else { return Ok(()) };
            let mlua::Value::UserData(ud) = looter else { return Ok(()) };
            let Ok(unit) = ud.borrow::<LuaUnit>().map(|l| l.0) else { return Ok(()) };
            let Some((realm_id, character_id)) = u.get(unit).map(|s| s.character.unwrap_or((0, 0))) else {
                return Ok(());
            };
            let target = openstar_wire::ItemCharacterIdentity { realm_id, character_id };
            let m = openstar_wire::LootMasterAssign { owner_unit_id: owner, loot_id, target };
            u.push_request(crate::unit::ClientRequest::LootMasterAssign(m));
            Ok(())
        })?,
    )?;
    // FUN_1406ff970: always a table, `{ { nLootId, itemDrop, bIsMaster, tLooters } }` in `loot_id` order
    // (FUN_1406fed70 without the time); `tLooters` lists the looters' units in the order the server sent them. A
    // looter with no unit goes, by name, to `tLootersOutOfRange` when the client's name cache has it (kind 0x21,
    // FUN_1403f82f0), which is not kept here.
    t.set(
        "GetMasterLoot",
        lua.create_function(|lua, ()| {
            let out = lua.create_table()?;
            let Some(u) = units(lua) else { return Ok(out) };
            let items = crate::item::data(lua);
            for (id, item, is_master, looters) in u.master_loot(|i| items.items.contains_key(&i)) {
                let row = lua.create_table()?;
                row.set("nLootId", id)?;
                row.set("itemDrop", lua.create_userdata(LuaItem::Data(item))?)?;
                row.set("bIsMaster", is_master)?;
                let units = lua.create_table()?;
                for unit in looters {
                    units.push(LuaUnit(unit))?;
                }
                row.set("tLooters", units)?;
                out.push(row)?;
            }
            Ok(out)
        })?,
    )?;
    t.set(
        "PassOnLoot",
        lua.create_function(|lua, id: Option<f64>| {
            roll_choice(lua, id.unwrap_or(0.0) as i64 as u32, CHOICE_PASS);
            Ok(())
        })?,
    )?;
    // FUN_1406f8850: whether `world + 0x66e0` is not 0. The world update (FUN_1403e85d0) recomputes that flag every
    // frame: it starts as FUN_1405fdfd0 over the loot manager's drops (a drop whose owner unit passes the
    // `GameFormula` 0x453 check, gated by `world + 0x7258`, and whose `entry + 0x30` lacks flag bit 0), then each
    // unit's update (FUN_140459330) sets it when FUN_1403a64f0 finds a vacuumable loot unit (type 0x12) in range
    // (FUN_14039d230); a change fires `CanVacuumChange`. 0x01AD LootVacuumRequest (FUN_140398400) is only sent
    // while it is set. **PROVISIONAL:** the loot units, their range check and the `+0x7258` gate are not modelled,
    // so the flag stays 0 and the event never fires.
    t.set("CanVacuum", lua.create_function(|_, ()| Ok(false))?)?;
    // FUN_1406ff290: always a table, `{ { nLootId, nTimeLeft, itemDrop } }` (FUN_1406fed70 with its time flag set).
    t.set(
        "GetLootRolls",
        lua.create_function(|lua, ()| {
            let out = lua.create_table()?;
            let Some(u) = units(lua) else { return Ok(out) };
            let items = crate::item::data(lua);
            for (id, left, item) in u.loot_rolls(|i| items.items.contains_key(&i)) {
                let row = lua.create_table()?;
                row.set("nLootId", id)?;
                row.set("nTimeLeft", left)?;
                row.set("itemDrop", lua.create_userdata(LuaItem::Data(item))?)?;
                out.push(row)?;
            }
            Ok(out)
        })?,
    )?;
    Ok(())
}
