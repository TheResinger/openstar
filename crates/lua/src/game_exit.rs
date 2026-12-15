//! The exit manager (vtable `0x140b6c620`) and `GameLib.GetGameExitInfo` (`FUN_140701bd0`), which the
//! `WelcomeWindow` addon's exit window reads.
//!
//! The manager keeps the locally requested exit (`+0x08`: 1 camp, 2 quit), the pending event (`+0x0c`,
//! `GameLib.CodeEnumExitEvent`), the confirmed flag (`+0x10`), the countdown's end on the client clock (`+0x14`) and
//! 0x0092's `LogoutInfo` (`+0x20`). 0x0092 LogoutUpdate (`FUN_14054ef90`, `spec/protocol/0x0092-LogoutUpdate.md`)
//! with no time left, and either no local request or its `cancel` bit, clears the manager and fires
//! `PlayerCampCancel`; otherwise it sets the end to now + the time, the pending event to the request (1 when there
//! is none), clears the confirmed flag, keeps the info and fires `PlayerCampStart`.
//!
//! `GetGameExitInfo` gives `{ fTimeRemaining, ePendingEvent, bConfirmed, tSignatureBonuses = { nXp, nElderPoints,
//! tCurrencies, tAccountCurrencies } }`: the seconds left (`0x14054f0d0`, 0 once passed), and from the info the
//! signature bonuses: `nXp` its first word, a `Game.Money` of currency type `i` for each non-zero amount of the 15
//! at `+0x08` under `tCurrencies[i]`, and an account-currency `Game.Money` for each of the 19 at `+0x80` under
//! `tAccountCurrencies[i]`.
//!
//! **PROVISIONAL:** `nElderPoints` is taken from the info's second word (`unknown_4`); the call that stores it lost
//! its arguments in the decompilation. `Camp`, `ExitGame`, `CancelExit` and the 0x00C0 confirmation are not built,
//! so the local request and the confirmed flag stay 0.

use std::cell::RefCell;

use mlua::{Lua, Table};
use openstar_wire::{AnyMessage, LogoutInfo, LogoutUpdate};

use crate::money::Money;
use crate::unit::{units, Units};

/// The exit manager's state.
#[derive(Debug, Clone, Default)]
pub struct ExitState {
    /// `+0x08`: 1 camp, 2 quit, 0 none.
    pub requested: u32,
    /// `+0x0c`: `GameLib.CodeEnumExitEvent`.
    pub pending: u32,
    /// `+0x10`.
    pub confirmed: bool,
    /// `+0x14`: the client clock (ms) the countdown ends at, 0 for none.
    pub end: u32,
    /// `+0x20`.
    pub info: Option<LogoutInfo>,
}

/// The exit manager, kept in [`Units`].
pub type ExitManager = RefCell<ExitState>;

fn words<const N: usize>(bytes: &[u8]) -> [u64; N] {
    std::array::from_fn(|i| bytes.get(i * 8..i * 8 + 8).map_or(0, |b| u64::from_le_bytes(b.try_into().unwrap())))
}

impl Units {
    /// 0x0092 (`FUN_14054ef90`).
    fn logout_update(&self, m: &LogoutUpdate) {
        let mut e = self.game_exit.borrow_mut();
        if m.time_remaining_ms == 0 && (e.requested == 0 || m.cancel) {
            e.requested = 0;
            e.pending = 0;
            e.confirmed = false;
            e.end = 0;
            drop(e);
            self.fire("PlayerCampCancel", vec![]);
        } else {
            e.end = self.clock().wrapping_add(m.time_remaining_ms);
            e.pending = if e.requested == 0 { 1 } else { e.requested };
            e.confirmed = false;
            e.info = Some(m.info.clone());
            drop(e);
            self.fire("PlayerCampStart", vec![]);
        }
    }

    /// `0x14054f0d0`: the seconds until the countdown ends, 0 with none or once passed.
    pub fn exit_time_remaining(&self) -> f32 {
        let end = self.game_exit.borrow().end;
        let now = self.clock();
        if end == 0 || now >= end {
            0.0
        } else {
            (end - now) as f32 * 0.001
        }
    }

    /// Applies `msg` if it is 0x0092; returns whether it was.
    pub(crate) fn apply_game_exit(&self, msg: &AnyMessage) -> bool {
        match msg {
            AnyMessage::LogoutUpdate(m) => self.logout_update(m),
            other => return self.apply_daily_login(other),
        }
        true
    }
}

fn money_table(lua: &Lua, amounts: &[u64], money: impl Fn(i32, i64) -> Money) -> mlua::Result<Table> {
    let t = lua.create_table()?;
    for (i, &amount) in amounts.iter().enumerate().filter(|(_, a)| **a != 0) {
        t.set(i, money(i as i32, amount as i64))?;
    }
    Ok(t)
}

/// Adds `GetGameExitInfo` to `GameLib`.
pub(crate) fn add_game_exit_natives(lua: &Lua, t: &Table) -> mlua::Result<()> {
    t.set(
        "GetGameExitInfo",
        lua.create_function(|lua, ()| {
            let (time, state) = match units(lua) {
                Some(u) => (u.exit_time_remaining(), u.game_exit.borrow().clone()),
                None => (0.0, ExitState::default()),
            };
            let info = state.info.unwrap_or_default();
            let out = lua.create_table()?;
            out.set("fTimeRemaining", time)?;
            out.set("ePendingEvent", state.pending)?;
            out.set("bConfirmed", state.confirmed)?;
            let bonuses = lua.create_table()?;
            bonuses.set("nXp", info.unknown_0)?;
            bonuses.set("nElderPoints", info.unknown_4)?;
            let currencies: [u64; 15] = words(&info.unknown_8);
            bonuses.set(
                "tCurrencies",
                money_table(lua, &currencies, |ty, amount| Money { amount, ..Money::new(ty) })?,
            )?;
            let account: [u64; 19] = words(&info.unknown_80);
            bonuses.set("tAccountCurrencies", money_table(lua, &account, Money::account)?)?;
            out.set("tSignatureBonuses", bonuses)?;
            Ok(out)
        })?,
    )?;
    Ok(())
}
