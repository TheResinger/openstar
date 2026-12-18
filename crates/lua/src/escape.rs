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
//! 4. The player's target (`unit + 0x108`) is cleared (`FUN_14055b0e0(world, 0)`, 0x0185 TargetUnitChanged 0).
//! 5. On the press, the Options screen opens (`FUN_140016560`), the input manager having disabled every action but
//!    205 (`vtable + 0xa0` / `+0xa8`) and dropped the held state of the rest (`+0x78`).
//!
//! **PROVISIONAL**: these are not modelled: the modal state of `world + 0x7198`, which takes Escape first
//! (`FUN_14062cf20` / `FUN_1405ce500`) and, through `FUN_1405ccde0`, blocks the rest; the pending state at
//! `world + 0x6ce8` that Escape clears (`FUN_1403a1510`); the `world + 0x6648 < 11` step, which raises it to 11 and
//! stops; and the `DAT_140c659f8 + 200` step (`FUN_1404b8050`) between the target and the Options screen. The cast
//! test is the bar cast our store keeps for the player, where the client reads `FUN_1404695e0(player) + 0x50`.

use openstar_ui::WindowTree;
use openstar_wire::{CancelCast, P2PTradeCancel, TargetUnitChanged};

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

/// Escape going down (`down`) or up, with the in-game windows in `tree`.
pub fn escape(units: &Units, tree: &mut WindowTree, down: bool) -> Escape {
    if tree.close_escapable() {
        if units.trade().is_some() {
            units.push_request(ClientRequest::CancelTrade(P2PTradeCancel {}));
        }
        return Escape::ClosedWindows;
    }
    let player = units.player();
    let casting_id = player.and_then(|p| units.get(p).map(|u| u.casting_id)).filter(|&id| id != 0);
    if let Some(casting_id) = casting_id.filter(|&id| units.cast(id).is_some()) {
        units.push_request(ClientRequest::CancelCast(CancelCast {
            casting_id,
            reason: CAST_RESULT_SPELL_CANCELLED,
            unknown_8: true,
        }));
        // FUN_1404698a0: the player's cast bar stops.
        if let Some(p) = player {
            units.update(p, |u| u.casting_id = 0);
        }
        return Escape::CancelledCast;
    }
    if player.and_then(|p| units.get(p).map(|u| u.target)).is_some_and(|t| t != 0) {
        units.set_player_target(0);
        units.push_request(ClientRequest::Target(TargetUnitChanged { target_unit_id: 0 }));
        return Escape::ClearedTarget;
    }
    if down {
        return Escape::OpenOptions;
    }
    Escape::Nothing
}
