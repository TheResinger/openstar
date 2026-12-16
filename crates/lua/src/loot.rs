//! The loot manager (`world + 0x7d90`, `spec/protocol/_LOOT-ROLLS.md`) as far as `GameLib.GetLootRolls`
//! (`FUN_1406ff290`) needs it: the drops map (`+0x20`) and the roll set (`+0x40`).
//!
//! 0x07F2 LootList (`FUN_1405fe2f0`) upserts each drop with a non-zero `loot_id`: the entry keeps the owner, the
//! drop's type and static id, and its roll deadline (`entry + 0x54` = receive time + `time_left_ms`); a type-0 drop
//! resolves its `Item2` row (`entry + 0x10`). The drop's `needs_roll` bit (`LootItem + 0x14`, the wire's
//! `unknown_14`) adds it to the roll set, or removes it.
//!
//! The roll set loses a drop on 0x08A3 LootRollResult, and on 0x08A2 LootRollChoiceNotice when the roller is the
//! local player (`FUN_1403db510`: the player unit's `+0x1a0` / `+0x1a8`, then `FUN_1405ff370`). 0x08A1
//! LootOwnerCleared removes an owner's drops from both; 0x08A5 UnitDestroyedByEvent removes the drop.
//!
//! `RollOnLoot(nLootId, bNeed)` (`FUN_1406ff680`) and `PassOnLoot(nLootId)` (`FUN_1406ff820`) send 0x015D
//! LootRollChoice for a drop in the roll set that the drops map still has: the drop's owner, the id and the choice
//! (0 need for a truthy `bNeed`, 1 greed otherwise, 2 pass). The set is left as it is; the server's 0x08A2 /
//! 0x08A3 take the drop out.
//!
//! **Not modelled:** the master-loot map (`+0x60`), the loot units and their vacuum checks (so `CanVacuum` is false), the drops' item
//! instance data (the `itemDrop` here is the `Item2` row), the `LootRollUpdate` / `MasterLootUpdate` events and
//! the roll and result events of 0x08A2 / 0x08A3.

use std::collections::{BTreeMap, BTreeSet};

use mlua::{Lua, Table};
use openstar_wire::{AnyMessage, LootList};

use crate::item::LuaItem;
use crate::unit::{units, Units};

/// `Item.CodeEnumLootItemType.StaticItem`: the drop is an `Item2` row.
const STATIC_ITEM: u32 = 0;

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
}

/// The drops and the roll set.
#[derive(Debug, Default)]
pub struct LootManager {
    pub drops: BTreeMap<u32, LootDrop>,
    pub rolls: BTreeSet<u32>,
}

impl LootManager {
    fn clear_owner(&mut self, owner: u32) {
        let gone: Vec<u32> = self.drops.iter().filter(|(_, d)| d.owner == owner).map(|(&id, _)| id).collect();
        for id in gone {
            self.drops.remove(&id);
            self.rolls.remove(&id);
        }
    }
}

impl Units {
    /// 0x07F2 (`FUN_1405fe2f0`).
    fn loot_list(&self, m: &LootList) {
        let now = self.clock();
        let mut loot = self.loot.borrow_mut();
        for item in m.items.iter().filter(|i| i.loot_id != 0) {
            loot.drops.insert(
                item.loot_id,
                LootDrop {
                    owner: m.owner_unit_id,
                    kind: item.r#type,
                    static_id: item.static_id,
                    deadline: now.wrapping_add(item.time_left_ms),
                },
            );
            if item.unknown_14 {
                loot.rolls.insert(item.loot_id);
            } else {
                loot.rolls.remove(&item.loot_id);
            }
        }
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
                    self.loot.borrow_mut().rolls.remove(&m.loot_id);
                }
            }
            AnyMessage::LootRollResult(m) => {
                self.loot.borrow_mut().rolls.remove(&m.loot_id);
            }
            AnyMessage::LootOwnerCleared(m) => self.loot.borrow_mut().clear_owner(m.owner_unit_id),
            AnyMessage::UnitDestroyedByEvent(m) => {
                self.loot.borrow_mut().drops.remove(&m.info.removed_unit_id);
            }
            other => return self.apply_game_exit(other),
        }
        true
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
