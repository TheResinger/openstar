//! The client's match state (`CMatchingManager`, `DAT_140c65b98`, `spec/rules/group-finder.md` §1.1) and the
//! `MatchingGameLib` getters that read it.
//!
//! Kept here: the current match's `MatchingGameMap` row (`+0x108`), its `MatchType` (`+0x10c`, 16 for none), the
//! role-check match type and flag (`+0x110`, `+0xa4`), and the in-instance and finished flags (`+0x150`, `+0x154`),
//! from 0x05C6 MatchJoined, 0x05BF MatchEntered, 0x05C0 MatchExited, 0x05BE MatchFinished, 0x05DC MatchLeft and
//! 0x05E3 QueueState; and the queue entries (`+0x40`, a map by `MatchType` whose header is `+0x48`) that 0x05E3's
//! queued bits create and remove and 0x05DF QueueJoined fills, with `MatchingJoinQueue` / `MatchingLeaveQueue`, and
//! `MatchMakingLib.IsQueuedForMatching` / `IsQueuedAsGroupForMatching` over them.
//!
//! Not yet: the `Game.MatchMakingEntry` object (`FUN_14073a540`) and the `MatchingGameMap` / `MatchingGameType` rows
//! it is built from, the pending game and ready check, the PvP match state, vote kicks, surrenders, replacements and
//! penalties, and the requests `MatchingGameLib` / `MatchMakingLib` send. 0x05DF's chat line (text 0x57e58,
//! `FUN_140003890`) and its unit check against `GameFormula` 0x346 (`FUN_14039cce0`) are not done.

use std::collections::BTreeMap;

use mlua::{Lua, Table, Value};
use openstar_wire::{MatchEntered, MatchJoined, QueueJoined, QueueState};

use crate::ui_event::EventArg;

use crate::module::ApiModule;
use crate::unit::{units, Units};

/// `MatchType` 16: no match.
pub const NO_MATCH_TYPE: u32 = 16;

/// `QueueEntry::options` bit 2: queued as a group (`FUN_1405bed30`).
pub const QUEUED_AS_GROUP: u32 = 4;

/// One queue entry (`mgr + 0x40`, by `MatchType`).
#[derive(Debug, Clone, Default, PartialEq)]
pub struct QueueEntry {
    /// `+0x28`: the queued `MatchingGameMap.tbl` rows.
    pub game_map_ids: Vec<u32>,
    /// `+0x38`: the `MatchingGameType.tbl` row.
    pub game_type_id: u32,
    /// `+0x3c`: this is the current match's entry, not a queue.
    pub current: bool,
    /// `+0x40`: the option mask; [`QUEUED_AS_GROUP`].
    pub options: u32,
    /// `+0x44`: the client clock when the queue began.
    pub queued_at: u32,
    /// `+0x48`: the average wait in ms.
    pub average_wait_ms: u32,
    /// `+0x4c`: the queued roles (bit 0 Tank, 1 Healer, 2 DPS).
    pub roles: u32,
}

/// The match manager's fields that are kept.
#[derive(Debug, Clone, PartialEq)]
pub struct Matching {
    /// `+0x108`: the current match's `MatchingGameMap.tbl` row, 0 for none.
    pub game_map_id: u32,
    /// `+0x10c`: the current match's `MatchType`.
    pub match_type: u32,
    /// `+0x110`: the role check's `MatchType`.
    pub role_check_type: u32,
    /// `+0xa4`.
    pub role_check_active: bool,
    /// `+0x150`.
    pub in_instance: bool,
    /// `+0x154`.
    pub finished: bool,
    /// `+0x40`: the queue entries by `MatchType`.
    pub queues: BTreeMap<u32, QueueEntry>,
}

impl Default for Matching {
    fn default() -> Matching {
        Matching {
            game_map_id: 0,
            match_type: NO_MATCH_TYPE,
            role_check_type: NO_MATCH_TYPE,
            role_check_active: false,
            in_instance: false,
            finished: false,
            queues: BTreeMap::new(),
        }
    }
}

impl Matching {
    /// `FUN_1405c1850`: forgets the match (`+0x108` .. `+0x154`, keeping the role-check flag at `+0xa4` and the
    /// queue entries).
    fn leave(&mut self) {
        let queues = std::mem::take(&mut self.queues);
        *self = Matching { role_check_active: self.role_check_active, queues, ..Matching::default() };
    }

    /// `FUN_1405bfa40`: an entry that is not the current match's.
    pub fn is_queued(&self) -> bool {
        self.queues.values().any(|e| !e.current)
    }

    /// `FUN_1405bfac0`: such an entry queued as a group.
    pub fn is_queued_as_group(&self) -> bool {
        self.queues.values().any(|e| !e.current && e.options & QUEUED_AS_GROUP != 0)
    }
}

impl Units {
    /// The match state.
    pub fn matching(&self) -> std::cell::Ref<'_, Matching> {
        self.matching.borrow()
    }

    /// 0x05C6 (`FUN_1405c4140`): the match's map; clears the role check and pending game, `MatchJoined`.
    pub(crate) fn match_joined(&self, m: &MatchJoined) {
        {
            let mut s = self.matching.borrow_mut();
            s.game_map_id = m.game_map_id.into();
            s.role_check_active = false;
        }
        self.fire("MatchJoined", Vec::new());
    }

    /// 0x05BF (inline at `0x1403ef8fc`): the map, and the player is in the instance; `MatchEntered`.
    pub(crate) fn match_entered(&self, m: &MatchEntered) {
        {
            let mut s = self.matching.borrow_mut();
            s.game_map_id = m.game_map_id;
            s.in_instance = true;
        }
        self.fire("MatchEntered", Vec::new());
    }

    /// 0x05C0 (inline at `0x1403ef94c`): out of the instance, still in the match; `MatchExited`.
    pub(crate) fn match_exited(&self) {
        self.matching.borrow_mut().in_instance = false;
        self.fire("MatchExited", Vec::new());
    }

    /// 0x05BE (inline at `0x1403ef928`): `MatchFinished`.
    pub(crate) fn match_finished(&self) {
        self.matching.borrow_mut().finished = true;
        self.fire("MatchFinished", Vec::new());
    }

    /// 0x05DC (`FUN_1405c1850`): `MatchLeft`.
    pub(crate) fn match_left(&self) {
        self.matching.borrow_mut().leave();
        self.fire("MatchLeft", Vec::new());
    }

    /// 0x05E3 (`FUN_1405c3e40`, `FUN_1405c0760`): each of the 16 queued bits creates (clock at `+0x44`) or keeps the
    /// entry, marking it current when it is `current_match_type`, or removes it; then the update code's resets (1, 6:
    /// end the role check; 0, 10..15: leave the match, `MatchLeft`, and end the role check), `MatchingRoleCheckCanceled`
    /// when a role check ended, and `MatchingLeaveQueue` with the removed types; then a change away from the current
    /// match leaves it; then the match and role-check types.
    pub(crate) fn queue_state(&self, m: &QueueState) {
        let mut events: Vec<(&'static str, Vec<EventArg>)> = Vec::new();
        let now = self.clock();
        {
            let mut s = self.matching.borrow_mut();
            let current = u32::from(m.current_match_type);
            let mut left = Vec::new();
            for (slot, &queued) in (0u32..).zip(m.queued.iter()) {
                if queued == 0 {
                    if s.queues.remove(&slot).is_some() {
                        left.push(EventArg::Int(slot.into()));
                    }
                } else {
                    let e = s.queues.entry(slot).or_insert_with(|| QueueEntry { queued_at: now, ..Default::default() });
                    e.current = current == slot;
                }
            }
            let mut role_check_ended = false;
            match m.update_code {
                2..=5 | 7..=9 => {}
                1 | 6 => role_check_ended = std::mem::take(&mut s.role_check_active),
                _ => {
                    if s.match_type != NO_MATCH_TYPE {
                        s.leave();
                        events.push(("MatchLeft", Vec::new()));
                    }
                    role_check_ended = std::mem::take(&mut s.role_check_active);
                }
            }
            if role_check_ended {
                events.push(("MatchingRoleCheckCanceled", Vec::new()));
            }
            if !left.is_empty() {
                events.push(("MatchingLeaveQueue", vec![EventArg::List(left)]));
            }
            if s.match_type != NO_MATCH_TYPE && current != s.match_type {
                s.leave();
                events.push(("MatchLeft", Vec::new()));
            }
            s.match_type = current;
            s.role_check_type = m.role_check_type.into();
        }
        for (name, args) in events {
            self.fire(name, args);
        }
    }

    /// 0x05DF (`FUN_1405c0b80`): creates or refreshes the entry for `match_type`; unless it is the current match's,
    /// ends the role check, marks a group queue and fires `MatchingJoinQueue(eMatchType)`.
    pub(crate) fn queue_joined(&self, m: &QueueJoined) {
        let now = self.clock();
        let key = u32::from(m.match_type);
        {
            let mut s = self.matching.borrow_mut();
            let e = s.queues.entry(key).or_insert_with(|| QueueEntry { queued_at: now, ..Default::default() });
            e.game_map_ids = m.game_map_ids.clone();
            e.game_type_id = m.unknown_14.into();
            e.options = m.options;
            e.queued_at = now.wrapping_sub(m.queued_ms_ago);
            e.average_wait_ms = m.unknown_24;
            e.roles = m.unknown_28;
            if e.current {
                return;
            }
            if m.as_group {
                e.options |= QUEUED_AS_GROUP;
            }
            s.role_check_active = false;
        }
        self.fire("MatchingJoinQueue", vec![EventArg::Int(key.into())]);
    }
}

/// `MatchingGameLib` (preloaded, `FUN_140768e00`). Natives not built here raise the catalogue's errors.
#[derive(Default)]
pub struct MatchingGameLib;

fn with_matching<R>(lua: &Lua, f: impl FnOnce(&Matching) -> R) -> R {
    match units(lua) {
        Some(u) => f(&u.matching()),
        None => f(&Matching::default()),
    }
}

/// `GetQueueEntry` / `GetPvpMatchState` with no current match give nil, as the client's row lookup
/// (`FUN_140215240`) fails for row 0; with one they need the `MatchingGameMap` row and the entry object.
fn no_match_or_unbuilt(lua: &Lua, name: &str) -> mlua::Result<Value> {
    if with_matching(lua, |s| s.game_map_id) == 0 {
        Ok(Value::Nil)
    } else {
        Err(mlua::Error::runtime(format!(
            "MatchingGameLib.{name} is not implemented for a current match (Game.MatchMakingEntry)"
        )))
    }
}

impl ApiModule for MatchingGameLib {
    fn name(&self) -> &'static str {
        "MatchingGameLib"
    }

    fn preload(&self) -> bool {
        true
    }

    fn build(&self, lua: &Lua) -> mlua::Result<Table> {
        let t = lua.create_table()?;
        // `FUN_14076a080`: the current match's entry (`FUN_14073a540`), nil without a `MatchingGameMap` row.
        t.set("GetQueueEntry", lua.create_function(|lua, ()| no_match_or_unbuilt(lua, "GetQueueEntry"))?)?;
        // `FUN_140769a00`: the PvP match state table, nil without a row.
        t.set("GetPvpMatchState", lua.create_function(|lua, ()| no_match_or_unbuilt(lua, "GetPvpMatchState"))?)?;
        // 0x14076a800 / 0x14076a7c0: `+0x150` / `+0x154` (false outside a world).
        t.set("IsInGameInstance", lua.create_function(|lua, ()| Ok(with_matching(lua, |s| s.in_instance)))?)?;
        t.set("IsFinished", lua.create_function(|lua, ()| Ok(with_matching(lua, |s| s.finished)))?)?;
        // 0x14076a950: `+0xa4`.
        t.set("IsRoleCheckActive", lua.create_function(|lua, ()| Ok(with_matching(lua, |s| s.role_check_active)))?)?;
        crate::catalog::set_library_constants(lua, &t, "MatchingGameLib")?;
        Ok(t)
    }
}

/// `MatchMakingLib` (preloaded, `FUN_14076acb0`). Natives not built here raise the catalogue's errors.
#[derive(Default)]
pub struct MatchMakingLib;

impl ApiModule for MatchMakingLib {
    fn name(&self) -> &'static str {
        "MatchMakingLib"
    }

    fn preload(&self) -> bool {
        true
    }

    fn build(&self, lua: &Lua) -> mlua::Result<Table> {
        let t = lua.create_table()?;
        // 0x14076c300 / 0x14076c340: `FUN_1405bfa40` / `FUN_1405bfac0` on the manager.
        t.set("IsQueuedForMatching", lua.create_function(|lua, ()| Ok(with_matching(lua, Matching::is_queued)))?)?;
        t.set(
            "IsQueuedAsGroupForMatching",
            lua.create_function(|lua, ()| Ok(with_matching(lua, Matching::is_queued_as_group)))?,
        )?;
        crate::catalog::set_library_constants(lua, &t, "MatchMakingLib")?;
        Ok(t)
    }
}
