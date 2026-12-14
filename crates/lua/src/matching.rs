//! The client's match state (`CMatchingManager`, `DAT_140c65b98`, `spec/rules/group-finder.md` §1.1) and the
//! `MatchingGameLib` getters that read it.
//!
//! Kept here: the current match's `MatchingGameMap` row (`+0x108`), its `MatchType` (`+0x10c`, 16 for none), the
//! role-check match type and flag (`+0x110`, `+0xa4`), and the in-instance and finished flags (`+0x150`, `+0x154`),
//! from 0x05C6 MatchJoined, 0x05BF MatchEntered, 0x05C0 MatchExited, 0x05BE MatchFinished, 0x05DC MatchLeft and
//! 0x05E3 QueueState.
//!
//! Not yet: the queue entries (`mgr + 0x40`, 0x05DF and 0x05E3's queued bits, `MatchingJoinQueue` /
//! `MatchingLeaveQueue`), the `Game.MatchMakingEntry` object (`FUN_14073a540`) and the `MatchingGameMap` /
//! `MatchingGameType` rows it is built from, the pending game and ready check, the PvP match state, vote kicks,
//! surrenders, replacements and penalties, and the requests `MatchingGameLib` sends.

use mlua::{Lua, Table, Value};
use openstar_wire::{MatchEntered, MatchJoined, QueueState};

use crate::module::ApiModule;
use crate::unit::{units, Units};

/// `MatchType` 16: no match.
pub const NO_MATCH_TYPE: u32 = 16;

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
        }
    }
}

impl Matching {
    /// `FUN_1405c1850`: forgets the match (`+0x108` .. `+0x154`, keeping the role-check flag at `+0xa4`).
    fn leave(&mut self) {
        *self = Matching { role_check_active: self.role_check_active, ..Matching::default() };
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

    /// 0x05E3 (`FUN_1405c3e40`, `FUN_1405c0760`): the update code's resets (`spec/protocol/0x05E3-QueueState.md`),
    /// then a change away from the current match leaves it; then the match and role-check types. PROVISIONAL: from
    /// the spec's reading of `FUN_1405c0760`, not decompiled here; `MatchingRoleCheckCanceled` fires for codes 1 and
    /// 6 whether or not a role check was active.
    pub(crate) fn queue_state(&self, m: &QueueState) {
        let mut events = Vec::new();
        {
            let mut s = self.matching.borrow_mut();
            match m.update_code {
                1 | 6 => {
                    s.role_check_active = false;
                    events.push("MatchingRoleCheckCanceled");
                }
                0 | 10..=15 => {
                    if s.match_type != NO_MATCH_TYPE {
                        s.leave();
                        events.push("MatchLeft");
                    }
                    s.role_check_active = false;
                }
                _ => {}
            }
            let new_type = u32::from(m.current_match_type);
            if s.match_type != NO_MATCH_TYPE && new_type != s.match_type {
                s.leave();
                events.push("MatchLeft");
            }
            s.match_type = new_type;
            s.role_check_type = m.role_check_type.into();
        }
        for e in events {
            self.fire(e, Vec::new());
        }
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
