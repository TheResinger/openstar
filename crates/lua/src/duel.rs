//! The local player's duel (`world + 0x6ee0` the opponent's unit id, `+ 0x6ee4` the state,
//! `GameLib.CodeEnumDuelState`: 0 none, 1 waiting to accept, 2 pending, 3 dueling) and the duel natives.
//!
//! What the server sends (`spec/protocol/0x0896-DuelRequest.md` and the others):
//! - 0x0896 DuelRequest (`FUN_1403ddec0`): the challenger becomes pending (2) against the target, the target waiting
//!   to accept (1) against the challenger; each fires `DuelStateChanged`. Others only get a chat line.
//! - 0x0893 DuelAccepted (`0x1403ed338`): the target becomes pending and fires `DuelStateChanged`; everyone then
//!   fires `DuelAccepted(fCountdown)`, `GameFormula` row 896's `dataint0` in seconds (5000 ms without the row).
//! - 0x0895 DuelBegin (`0x1403ed37b`): either duelist becomes dueling (3) and fires `DuelStateChanged`.
//! - 0x0894 DuelFinished (`FUN_1403de240`): for reason 5 the duel is cleared and `DuelStateChanged` fires; for the
//!   others only when the player is the winner or the loser (others get a chat line).
//! - 0x0114 DuelLeftArea (`FUN_14042cfb0`): `DuelLeftArea(fTimeRemaining)`, `GameFormula` row 953's `dataint0` in
//!   seconds (0 without the row). 0x00C1 DuelCancelWarning (`0x1403ed2f3`): `DuelCancelWarning()`.
//!
//! `DuelStateChanged` (`FUN_14042cea0`) passes the state, and the opponent's unit when the client knows it (format
//! `"iU"`, else `"i"`).
//!
//! The natives: `GetDuelState()` (`0x1407011e0`); `GetDuelOpponent()` (`FUN_140701210`) the opponent's unit, nil
//! with none or an unknown one; `InitiateDuel()` (`FUN_140701120`) sends 0x00EC; `AcceptDuel()` /
//! `DeclineDuel()` (`FUN_140701150` / `FUN_140701180`) send 0x00E8 / 0x00E9 while waiting to accept; and
//! `ForfeitDuel()` (`FUN_1407011b0`) sends 0x00EA while dueling. The addons pass units to some of them; the
//! natives read no argument.
//!
//! **PROVISIONAL / not modelled**: the chat lines, and `FUN_14055bac0`, which DuelBegin and DuelFinished call when
//! the player's unit `+0x108` names a duelist.

use mlua::{Lua, Table, Value};
use openstar_wire::{DuelAccepted, DuelBegin, DuelFinished, DuelRequest};

use crate::ui_event::EventArg;
use crate::unit::{units, ClientRequest, LuaUnit, Units};

/// `CodeEnumDuelState.WaitingToAccept`.
pub const WAITING_TO_ACCEPT: u32 = 1;
/// `CodeEnumDuelState.Pending`.
pub const PENDING: u32 = 2;
/// `CodeEnumDuelState.Dueling`.
pub const DUELING: u32 = 3;
/// `GameFormula` row of the accepted duel's countdown (`FUN_14042cf30`).
pub const COUNTDOWN_FORMULA: u32 = 896;
/// `GameFormula` row of the left-area warning (`FUN_14042cfb0`).
pub const LEFT_AREA_FORMULA: u32 = 953;
/// DuelFinished's reason that clears the duel for everyone it reaches.
const REASON_CANCELLED: u8 = 5;

/// The local player's duel: the opponent's unit id and the state.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct DuelState {
    pub opponent: u32,
    pub state: u32,
}

impl Units {
    /// The local player's duel.
    pub fn duel(&self) -> DuelState {
        self.duel.get()
    }

    fn player_id(&self) -> u32 {
        self.player().unwrap_or(0)
    }

    /// `FUN_14042cea0`.
    fn fire_duel_state(&self) {
        let d = self.duel.get();
        let mut args = vec![EventArg::Int(i64::from(d.state))];
        if d.opponent != 0 && self.get(d.opponent).is_some() {
            args.push(EventArg::Unit(d.opponent));
        }
        self.fire("DuelStateChanged", args);
    }

    /// A formula's `dataint0` in seconds, as the client's `f32` (`FUN_14042cf30`).
    fn formula_seconds(&self, row: u32, fallback: u32) -> f64 {
        f64::from(self.formulas().int(row, 0, fallback) as i32 as f32 * 0.001)
    }

    pub(crate) fn duel_request(&self, m: &DuelRequest) {
        let me = self.player_id();
        if me == 0 {
            return;
        }
        let state = if me == m.challenger_unit_id {
            DuelState { opponent: m.target_unit_id, state: PENDING }
        } else if me == m.target_unit_id {
            DuelState { opponent: m.challenger_unit_id, state: WAITING_TO_ACCEPT }
        } else {
            return;
        };
        self.duel.set(state);
        self.fire_duel_state();
    }

    pub(crate) fn duel_accepted(&self, m: &DuelAccepted) {
        let me = self.player_id();
        if me != 0 && me == m.target_unit_id {
            self.duel.set(DuelState { state: PENDING, ..self.duel.get() });
            self.fire_duel_state();
        }
        let countdown = self.formula_seconds(COUNTDOWN_FORMULA, 5000);
        self.fire("DuelAccepted", vec![EventArg::Float(countdown)]);
    }

    pub(crate) fn duel_begin(&self, m: &DuelBegin) {
        let me = self.player_id();
        if me != 0 && (me == m.challenger_unit_id || me == m.target_unit_id) {
            self.duel.set(DuelState { state: DUELING, ..self.duel.get() });
            self.fire_duel_state();
        }
    }

    pub(crate) fn duel_finished(&self, m: &DuelFinished) {
        let me = self.player_id();
        let involved = me != 0 && (me == m.winner_unit_id || me == m.loser_unit_id);
        if m.reason == REASON_CANCELLED || involved {
            self.duel.set(DuelState::default());
            self.fire_duel_state();
        }
    }

    pub(crate) fn duel_left_area(&self) {
        let left = self.formula_seconds(LEFT_AREA_FORMULA, 0);
        self.fire("DuelLeftArea", vec![EventArg::Float(left)]);
    }
}

/// Adds the duel natives to `GameLib`.
pub(crate) fn add_duel_natives(lua: &Lua, t: &Table) -> mlua::Result<()> {
    t.set("GetDuelState", lua.create_function(|lua, ()| Ok(units(lua).map_or(0, |u| u.duel().state)))?)?;
    t.set(
        "GetDuelOpponent",
        lua.create_function(|lua, ()| {
            let Some(u) = units(lua) else { return Ok(Value::Nil) };
            let id = u.duel().opponent;
            if id == 0 || u.get(id).is_none() {
                return Ok(Value::Nil);
            }
            mlua::IntoLua::into_lua(LuaUnit(id), lua)
        })?,
    )?;
    t.set(
        "InitiateDuel",
        lua.create_function(|lua, ()| {
            if let Some(u) = units(lua) {
                u.push_request(ClientRequest::DuelInitiate(openstar_wire::DuelInitiate {}));
            }
            Ok(())
        })?,
    )?;
    let gated = |state: u32, request: fn() -> ClientRequest| {
        lua.create_function(move |lua, ()| {
            if let Some(u) = units(lua).filter(|u| u.duel().state == state) {
                u.push_request(request());
            }
            Ok(())
        })
    };
    t.set("AcceptDuel", gated(WAITING_TO_ACCEPT, || ClientRequest::DuelAccept(openstar_wire::DuelAccept {}))?)?;
    t.set("DeclineDuel", gated(WAITING_TO_ACCEPT, || ClientRequest::DuelDecline(openstar_wire::DuelDecline {}))?)?;
    t.set("ForfeitDuel", gated(DUELING, || ClientRequest::DuelForfeit(openstar_wire::DuelForfeit {}))?)?;
    Ok(())
}
