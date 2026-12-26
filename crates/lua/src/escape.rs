//! The world's Escape: `InputAction.tbl` 7, which the world's action listener hands to `FUN_1404d8a90`
//! (`spec/rules/key-bindings.md` §6.6). The first step that applies is taken:
//!
//! 1. An edit box with the keyboard focus (`ui + 0xd38`) is offered the key, and loses the focus if it does not use
//!    it (`FUN_1400e9a00`). The host's window tree does this before the key reaches the bindings, so a focused edit
//!    box never lets Escape through to here.
//! 2. Every shown escapable window closes (`FUN_1400ed670`, [`WindowTree::close_escapable`]). If any did, the input
//!    manager's `+0x5c` is cleared and, with a trade open (`world + 0x6718`), 0x018F P2PTradeCancel is sent.
//! 3. The player's cast in progress is cancelled (`FUN_14039cce0(world, cast + 0x5c, 6)`): 0x0801 CancelCast with
//!    `Spell4CastResult` 6 (`SpellCancelled`) and the cast bar stopped.
//! 4. The player's target (`unit + 0x108`) is cleared (`FUN_14055b0e0(world, 0)`, [`Units::target_unit`]).
//! 5. On the press, the Options screen opens (`FUN_140016560`), the input manager having disabled every action but
//!    205 (`vtable + 0xa0` / `+0xa8`) and dropped the held state of the rest (`+0x78`).
//!
//! A scripted cinematic (`world + 0x7198`) takes Escape before all of this; the host asks it first
//! (`spec/rules/cinematics.md` §3).
//!
//! **PROVISIONAL**: these are not modelled: the pending state at
//! `world + 0x6ce8` that Escape clears (`FUN_1403a1510`); the `world + 0x6648 < 11` step, which raises it to 11 and
//! stops; and the `DAT_140c659f8 + 200` step (`FUN_1404b8050`) between the target and the Options screen. The cast
//! test is the bar cast our store keeps for the player, where the client reads `FUN_1404695e0(player) + 0x50`.

use openstar_ui::WindowTree;
use openstar_wire::{CancelCast, P2PTradeCancel};

use crate::unit::{ClientRequest, Units};

/// `Spell4CastResult.tbl` 6, `SpellCancelled`: the reason Escape cancels a cast with.
pub const CAST_RESULT_SPELL_CANCELLED: u16 = 6;

/// Which step Escape took.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Escape {
    ClosedWindows,
    CancelledCast,
    ClearedTarget,
    /// The host opens the Options screen.
    OpenOptions,
    Nothing,
}

impl Units {
    /// The cast the player's cast bar shows, if the store has it.
    pub(crate) fn player_bar_cast(&self) -> Option<u32> {
        let id = self.get(self.player()?)?.casting_id;
        (id != 0 && self.cast(id).is_some()).then_some(id)
    }

    /// `FUN_14039cce0(world, casting_id, 6)`: 0x0801, and the player's cast bar stops (`FUN_1404698a0`).
    pub(crate) fn cancel_player_cast(&self, casting_id: u32) {
        self.push_request(ClientRequest::CancelCast(CancelCast {
            casting_id,
            reason: CAST_RESULT_SPELL_CANCELLED,
            unknown_8: true,
        }));
        if let Some(p) = self.player() {
            self.update(p, |u| u.casting_id = 0);
        }
    }
}

/// Escape going down (`down`) or up, with the in-game windows in `tree`.
pub fn escape(units: &Units, tree: &mut WindowTree, down: bool) -> Escape {
    if tree.close_escapable() {
        if units.trade().is_some() {
            units.push_request(ClientRequest::CancelTrade(P2PTradeCancel {}));
        }
        return Escape::ClosedWindows;
    }
    if let Some(casting_id) = units.player_bar_cast() {
        units.cancel_player_cast(casting_id);
        return Escape::CancelledCast;
    }
    if units.player_target() != 0 {
        units.target_unit(0);
        return Escape::ClearedTarget;
    }
    if down {
        return Escape::OpenOptions;
    }
    Escape::Nothing
}
