//! The level-up unlocks (`LevelUpUnlock.tbl`, kept by the manager at `DAT_140c659d8`), `GameLib.GetLevelUpUnlock`
//! and `GameLib.GetPendingLevelUpUnlocks`.
//!
//! The manager (built by `FUN_1404af8c0`) keeps every unlock by id (`+0x48`) and by level in one map per system
//! (`+0x08` system 0, keyed by character level; `+0x28` system 1, keyed by path level). Its `LevelUpUnlock.tbl`
//! entries (`FUN_1404b36e0`) apply to any path (`+0x24` = 4) and class (`+0x28` = 0x17). After them it builds entries
//! of its own (`spec/rules/prerequisites.md` §4): one per `SpellLevel.tbl` row ([`SpellUnlock`], `FUN_1404b38e0`), and
//! one per path level reward (system 1, ids `1 << (30 - kind) | rewardId`, `FUN_1404b37e0`), which are not built here.
//!
//! `GetLevelUpUnlock(nId)` (`FUN_1407032b0`) looks the id up in the map (`FUN_1404b0e10`), checks that the unlock
//! applies to the player (`FUN_1404af7d0`: its prerequisite through the prerequisite checker `FUN_1404a1ca0`, then
//! its path against `unit + 0x3700` unless it is 4, then its class against `unit + 0xdc` unless it is 0x17) and
//! returns its table (`FUN_1404b39c0`); an unknown or inapplicable id gives no values.
//!
//! `GetPendingLevelUpUnlocks()` (`FUN_1407033e0`) asks `FUN_1404b0e70` for this character's pending set (`+0x88`,
//! keyed by the character id at `unit + 0x1a8`): no player or no set gives no values. Otherwise each unlock at a
//! level from 1 up to the player's (system 0: `unit + 0x38`; system 1: the active path's level, `FUN_140575870`, 0
//! while a `SetPath` is pending) that is not in the viewed set (`+0x60`) and applies to the player joins the set.
//! The native then returns the set's unlocks in id order, sorted by level when there are two or more
//! (`LAB_1404af890`), as a 1-based list of their tables.
//!
//! `GetUnlocksForLevel(nLevel, nSystem, bPeek)` (`FUN_140703900`, `FUN_1404b1290`) gives no values for a system past
//! 1, or, when `bPeek` is falsy (nil or false), without a player. Otherwise it lists the unlocks of that system at
//! `nLevel`, then those at level -1 (`0xffffffff`), that apply to the player (`FUN_1404af7d0`), sorted by level as
//! above. Without `bPeek` it also makes this character's pending set if it has none and adds each listed unlock to
//! it, and adds each level -1 unlock to the viewed set.
//!
//! The pending sets and the viewed set are client-local: `FUN_1404b1bb0` loads them from `LevelUpUnlocks.xml` when the
//! manager is built and `FUN_1404b2680` saves them (after each `GetUnlocksForLevel`); a character's set is otherwise
//! first made by `GetUnlocksForLevel` without `bPeek`. The file is not read or written here, so the sets start empty
//! and there is no pending set, as on a fresh client.
//!
//! **PROVISIONAL**: the sort (`FUN_1404b3f40` with `LAB_1404af890`) is taken as stable; `strDescription` is the
//! description text as it stands (the client runs it through its markup builder, and for type 0x26 passes the
//! player's sex). An unlock whose prerequisite needs a condition the checker (`prerequisite.rs`) does not build raises.
//! `FUN_1404af7d0` also puts the level it is asked about into the checker's context (`+0x2c`), for the prerequisites
//! that ask what a level grants: the player's in `GetLevelUpUnlock`, the unlock's own in the pending set, `nLevel` in
//! `GetUnlocksForLevel` (also for the unlocks at level -1).
//!
//! `IsLevelUpUnlockViewed(nId)` (`FUN_140703a00`): a non-zero id in the viewed set.
//! `MarkLevelUpUnlockViewed(nId, bViewed)` (`FUN_140703aa0` -> `FUN_1404b10f0`), with a player only: a truthy
//! `bViewed` adds the id to the viewed set and takes it out of this character's pending set, otherwise the id leaves
//! the viewed set. The native returns one value without pushing one, so Lua gets its last argument back.
//! `ResetLevelUpUnlocks()` (`FUN_140703b10` -> `FUN_1404b11b0`) empties the viewed set and drops every character's
//! pending set. Both then save (`FUN_1404b2680`), which is not done here.
//!
//! `ReplayLevelUp(nLevel)` (`FUN_140703b30`) does nothing for a level above the player's (`unit + 0x38`, 0 without a
//! player). Otherwise it checks a send limit of its own (statics made on the first call: the window begun 1000 ms
//! before the clock, one send per 1000 ms window, reset after 1000 ms; the same check as `FUN_1400a7fd0`). Over the
//! limit, it raises generic error 2 (`FUN_1403cc530`: `GenericError(2, text 0x12002)`). Within it, it queues
//! `FUN_1403c9df0` (`FUN_1403c9e60`), which sends 0x07A5 PlayerLevelUpBroadcastRequest with the level unless the
//! task was cancelled or ran past its expiry. **PROVISIONAL**: the request is sent at once; the task queue
//! (`DAT_140c65a28`, `FUN_1404cfc10`) and the expiry object from `FUN_140225140(1)` are not modelled.
//!
//! `GetLevelUpUnlockTypes()` (`FUN_140702f30`) walks `LevelUpUnlockType.tbl` in row order and gives
//! `{ [i] = { nTypeId, strHeader } }`: the row's `ID` and its `localizedTextId` as text. Without the table it
//! returns nothing.

use std::collections::{BTreeSet, HashMap};

use mlua::{IntoLuaMulti, Lua, MultiValue, Table};

use openstar_wire::PlayerLevelUpBroadcastRequest;

use crate::reward_rotation::SendLimit;
use crate::ui_event::EventArg;
use crate::unit::{units, ClientRequest, Units};

/// One `LevelUpUnlock.tbl` row, with its texts.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct LevelUpUnlockRow {
    /// `ID`.
    pub id: u32,
    /// `levelUpUnlockSystemEnum`.
    pub system: u32,
    /// `level`.
    pub level: u32,
    /// `levelUpUnlockTypeId`.
    pub type_id: u32,
    /// `LevelUpUnlockType.localizedTextId` of the type (`FUN_14020f900`), as text.
    pub header: String,
    /// `localizedTextIdDescription`, as text.
    pub description: String,
    /// `displayIcon`.
    pub icon: String,
    /// `prerequisiteId`.
    pub prerequisite: u32,
    /// `levelUpUnlockValue`.
    pub value: u32,
    /// The class it is for (`+0x28`), `None` for any (0x17).
    pub class: Option<u32>,
}

/// `LevelUpUnlockType.tbl` "New Class Ability!", the type of the `SpellLevel.tbl` unlocks (`GameLib.LevelUpUnlockType.
/// Class_Ability`).
pub const CLASS_ABILITY_TYPE: u32 = 22;

/// A `SpellLevel.tbl` row as the manager reads it: `ID`, `classId`, `characterLevel`, `prerequisiteId`, `spell4Id`,
/// with its base spell's name (`Spell4Base.localizedTextIdName`) and `icon`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct SpellUnlock {
    pub id: u32,
    pub class: u32,
    pub level: u32,
    pub prerequisite: u32,
    pub spell4: u32,
    pub name: String,
    pub icon: String,
}

impl SpellUnlock {
    /// `FUN_1404b38e0`: the unlock of a class ability, with `header` its type's text. `None` for a class past 0x16 or a
    /// level past 99, which the manager skips.
    pub fn unlock(self, header: &str) -> Option<LevelUpUnlockRow> {
        (self.class < 23 && self.level < 100).then(|| LevelUpUnlockRow {
            id: self.id | 0x8000_0000,
            system: 0,
            level: self.level,
            type_id: CLASS_ABILITY_TYPE,
            header: header.to_string(),
            description: self.name,
            icon: self.icon,
            prerequisite: self.prerequisite,
            value: self.spell4,
            class: Some(self.class),
        })
    }
}

/// The manager's client-local sets.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct LevelUpState {
    /// `+0x60`: the viewed unlocks.
    pub viewed: BTreeSet<u32>,
    /// `+0x88` for this character: its pending unlocks, `None` when it has no set.
    pub pending: Option<BTreeSet<u32>>,
}

impl Units {
    /// The level-up unlocks, by `LevelUpUnlock.tbl` id.
    pub fn with_level_up_unlocks(mut self, rows: HashMap<u32, LevelUpUnlockRow>) -> Units {
        self.level_up_unlocks = rows;
        self
    }

    /// `LevelUpUnlockType.tbl` in row order: (`ID`, `localizedTextId` as text). `None` leaves the table unloaded.
    pub fn with_level_up_unlock_types(mut self, types: Option<Vec<(u32, String)>>) -> Units {
        self.level_up_unlock_types = types;
        self
    }

    /// The manager's viewed set and this character's pending set (as `LevelUpUnlocks.xml` would load them).
    pub fn set_level_up_state(&self, state: LevelUpState) {
        *self.level_up_state.borrow_mut() = state;
    }

    /// The manager's viewed set and this character's pending set.
    pub fn level_up_state(&self) -> LevelUpState {
        self.level_up_state.borrow().clone()
    }

    /// `FUN_1404b0e70`: this character's pending set, first adding each applicable, unviewed unlock at a level from
    /// 1 up to the player's; `None` without a player or a set.
    fn pending_level_up_unlocks(&self) -> mlua::Result<Option<BTreeSet<u32>>> {
        let Some(player) = self.player() else { return Ok(None) };
        if self.level_up_state.borrow().pending.is_none() {
            return Ok(None);
        }
        let level = self.get(player).map_or(0, |u| u.level);
        // FUN_140575870: the active path's level, 0 while a SetPath is pending.
        let path_level = self
            .paths()
            .filter(|p| p.pending == crate::path::NO_PENDING_PATH)
            .and_then(|p| p.level.get(p.active as usize).copied())
            .unwrap_or(0);
        let mut state = self.level_up_state.borrow_mut();
        let mut add = Vec::new();
        for row in self.level_up_unlocks.values() {
            let cap = match row.system {
                0 => level,
                1 => path_level,
                _ => continue,
            };
            if row.level == 0 || row.level > cap || (row.id != 0 && state.viewed.contains(&row.id)) {
                continue;
            }
            if self.unlock_applies(row, row.level)? {
                add.push(row.id);
            }
        }
        let pending = state.pending.as_mut().expect("checked above");
        pending.extend(add);
        Ok(Some(pending.clone()))
    }
}

impl Units {
    /// `FUN_1404b1290`: the unlocks of `system` at `level`, then at level -1, that apply to the player, sorted by
    /// level; without `peek` they join this character's pending set (made if missing) and the level -1 ones the
    /// viewed set. `None` for a system past 1, or without `peek` and a player.
    fn unlocks_for_level(&self, level: u32, system: u32, peek: bool) -> mlua::Result<Option<Vec<u32>>> {
        if system > 1 || (!peek && self.player().is_none()) {
            return Ok(None);
        }
        let mut rows: Vec<&LevelUpUnlockRow> = self.level_up_unlocks.values().filter(|r| r.system == system).collect();
        rows.sort_by_key(|r| r.id);
        let mut listed = Vec::new();
        for at in [level, u32::MAX] {
            for row in rows.iter().filter(|r| r.level == at) {
                if !self.unlock_applies(row, level)? {
                    continue;
                }
                if !peek {
                    let mut state = self.level_up_state.borrow_mut();
                    state.pending.get_or_insert_with(BTreeSet::new).insert(row.id);
                    if at == u32::MAX {
                        state.viewed.insert(row.id);
                    }
                }
                listed.push(*row);
            }
        }
        listed.sort_by_key(|r| r.level);
        Ok(Some(listed.into_iter().map(|r| r.id).collect()))
    }

    /// `FUN_1404af7d0` for an unlock of any path, asked about `level`: with a prerequisite, false without a player,
    /// else the prerequisite checker (`FUN_1404a1ca0`, `DAT_140c659a0`) on the player and `level`; then the player's
    /// class (0x17 without one) must be the unlock's, unless it is for any. A prerequisite that needs a condition not
    /// built here raises.
    fn unlock_applies(&self, row: &LevelUpUnlockRow, level: u32) -> mlua::Result<bool> {
        let player = self.player();
        if row.prerequisite != 0 && !self.unlock_prerequisite(row, player, level)? {
            return Ok(false);
        }
        let class = || player.and_then(|p| self.get(p)).map(|u| u.class_id);
        Ok(row.class.is_none_or(|c| class() == Some(c)))
    }

    fn unlock_prerequisite(&self, row: &LevelUpUnlockRow, player: Option<u32>, level: u32) -> mlua::Result<bool> {
        let Some(player) = player else { return Ok(false) };
        self.check_prerequisite_at(player, level, row.prerequisite).ok_or_else(|| {
            mlua::Error::runtime(format!(
                "level-up unlock {} needs prerequisite {}, which uses a condition not implemented (client FUN_1404a2100)",
                row.id, row.prerequisite
            ))
        })
    }
}

/// `FUN_1404b39c0`: the unlock's table; `bViewed` is whether its id is in the viewed set. The numbers go out as signed
/// 32-bit ones (`FUN_1400f06f0`), so level -1 is -1 and a class ability's id is negative.
fn unlock_table(lua: &Lua, units: &Units, r: &LevelUpUnlockRow) -> mlua::Result<Table> {
    let t = lua.create_table()?;
    t.set("nId", r.id as i32)?;
    t.set("nSystem", r.system as i32)?;
    t.set("nLevel", r.level as i32)?;
    t.set("nType", r.type_id as i32)?;
    t.set("strHeader", r.header.as_str())?;
    t.set("strDescription", r.description.as_str())?;
    t.set("strIcon", r.icon.as_str())?;
    t.set("nExtraData", r.value as i32)?;
    t.set("bViewed", units.level_up_state.borrow().viewed.contains(&r.id))?;
    Ok(t)
}

/// Adds the level-up natives to `GameLib`.
/// `GameFormula` row of the level-up fanfare's length (`FUN_140703c60`).
pub const FANFARE_FORMULA: u32 = 990;

/// The generic error `ReplayLevelUp` raises over its send limit, and its `LocalizedText` id (`FUN_1403cc530` case 2).
pub const REPLAY_LIMITED_ERROR: (i64, u32) = (2, 0x12002);

pub(crate) fn add_level_up_natives(lua: &Lua, t: &Table) -> mlua::Result<()> {
    // FUN_140703c60: the row's `dataint0` (5000 without the row) in seconds, as the client's f32.
    t.set(
        "GetLevelUpFanfareDuration",
        lua.create_function(|lua, ()| {
            let ms = units(lua).map_or(5000, |u| u.formulas().int(FANFARE_FORMULA, 0, 5000));
            Ok(f64::from(ms as i32 as f32 * 0.001))
        })?,
    )?;
    t.set(
        "ReplayLevelUp",
        lua.create_function(|lua, v: mlua::Value| {
            // FUN_140056d60(L, 1): a number as an integer, 0 for anything else.
            let level = match v {
                mlua::Value::Integer(n) => n as u32,
                mlua::Value::Number(n) => n as i64 as u32,
                _ => 0,
            };
            let Some(u) = units(lua) else { return Ok(()) };
            let player_level = u.player().and_then(|p| u.get(p).map(|s| s.level)).unwrap_or(0);
            if level > player_level {
                return Ok(());
            }
            let now = u.clock();
            let mut limit = u.level_up_replay_limit.get().unwrap_or_else(|| SendLimit::with(now, 1000, 1, 1000));
            let allowed = limit.allow(now);
            u.level_up_replay_limit.set(Some(limit));
            if allowed {
                u.push_request(ClientRequest::PlayerLevelUpBroadcast(PlayerLevelUpBroadcastRequest { level }));
            } else {
                let (code, text) = REPLAY_LIMITED_ERROR;
                let text = u.ui_texts.get(&text).cloned().unwrap_or_default();
                u.fire("GenericError", vec![EventArg::Int(code), EventArg::Str(text)]);
            }
            Ok(())
        })?,
    )?;
    t.set(
        "IsLevelUpUnlockViewed",
        lua.create_function(|lua, id: Option<f64>| {
            let id = id.unwrap_or(0.0) as i64 as u32;
            Ok(id != 0 && units(lua).is_some_and(|u| u.level_up_state.borrow().viewed.contains(&id)))
        })?,
    )?;
    t.set(
        "MarkLevelUpUnlockViewed",
        lua.create_function(|lua, args: MultiValue| {
            let id = match args.front() {
                Some(mlua::Value::Integer(n)) => *n as u32,
                Some(mlua::Value::Number(n)) => *n as i64 as u32,
                _ => 0,
            };
            let viewed = !matches!(args.get(1), None | Some(mlua::Value::Nil) | Some(mlua::Value::Boolean(false)));
            if let Some(u) = units(lua).filter(|u| u.player().is_some()) {
                let mut state = u.level_up_state.borrow_mut();
                if viewed {
                    state.viewed.insert(id);
                    if let Some(pending) = state.pending.as_mut() {
                        pending.remove(&id);
                    }
                } else {
                    state.viewed.remove(&id);
                }
            }
            Ok(args.into_iter().last())
        })?,
    )?;
    t.set(
        "GetLevelUpUnlockTypes",
        lua.create_function(|lua, ()| {
            let Some(u) = units(lua) else { return Ok(None) };
            let Some(types) = u.level_up_unlock_types.as_ref() else { return Ok(None) };
            let list = lua.create_table()?;
            for (id, header) in types {
                let e = lua.create_table()?;
                e.set("nTypeId", *id)?;
                e.set("strHeader", header.as_str())?;
                list.push(e)?;
            }
            Ok(Some(list))
        })?,
    )?;
    t.set(
        "ResetLevelUpUnlocks",
        lua.create_function(|lua, ()| {
            if let Some(u) = units(lua) {
                *u.level_up_state.borrow_mut() = LevelUpState::default();
            }
            Ok(())
        })?,
    )?;
    t.set(
        "GetLevelUpUnlock",
        lua.create_function(|lua, id: i64| {
            let id = id as u32;
            let Some(u) = units(lua) else { return Ok(MultiValue::new()) };
            let Some(row) = u.level_up_unlocks.get(&id).cloned() else { return Ok(MultiValue::new()) };
            let level = u.player().and_then(|p| u.get(p).map(|s| s.level)).unwrap_or(0);
            if !u.unlock_applies(&row, level)? {
                return Ok(MultiValue::new());
            }
            unlock_table(lua, &u, &row)?.into_lua_multi(lua)
        })?,
    )?;
    // FUN_140703900: level and system default to 0; the third argument counts unless nil or false.
    t.set(
        "GetUnlocksForLevel",
        lua.create_function(|lua, (level, system, peek): (Option<i64>, Option<i64>, mlua::Value)| {
            let Some(u) = units(lua) else { return Ok(MultiValue::new()) };
            let peek = !matches!(peek, mlua::Value::Nil | mlua::Value::Boolean(false));
            let (level, system) = (level.unwrap_or(0) as u32, system.unwrap_or(0) as u32);
            let Some(ids) = u.unlocks_for_level(level, system, peek)? else { return Ok(MultiValue::new()) };
            let list = lua.create_table()?;
            for (i, id) in ids.iter().enumerate() {
                list.set(i + 1, unlock_table(lua, &u, &u.level_up_unlocks[id])?)?;
            }
            list.into_lua_multi(lua)
        })?,
    )?;
    // FUN_1407033e0.
    t.set(
        "GetPendingLevelUpUnlocks",
        lua.create_function(|lua, ()| {
            let Some(u) = units(lua) else { return Ok(MultiValue::new()) };
            let Some(pending) = u.pending_level_up_unlocks()? else { return Ok(MultiValue::new()) };
            let mut rows: Vec<&LevelUpUnlockRow> = pending.iter().filter_map(|id| u.level_up_unlocks.get(id)).collect();
            rows.sort_by_key(|r| r.level);
            let list = lua.create_table()?;
            for (i, r) in rows.into_iter().enumerate() {
                list.set(i + 1, unlock_table(lua, &u, r)?)?;
            }
            list.into_lua_multi(lua)
        })?,
    )?;
    Ok(())
}
