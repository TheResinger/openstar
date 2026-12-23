//! What a unit under crowd control may not do, from the `flags` of its active `CCStates.tbl` rows
//! (`spec/rules/spell-effects.md` §5.4).

use std::collections::HashMap;

use openstar_tables::format::Tbl;

use crate::{column, Error};

/// `CCStates.flags`: the unit neither moves nor jumps (`FUN_14045e630`).
pub const CC_NO_MOVE: u32 = 0x02;
/// The player deals with no vendor (`FUN_14045e5e0`).
pub const CC_NO_DEALING: u32 = 0x04;
/// The unit does not turn (`FUN_14045e6d0`).
pub const CC_NO_TURN: u32 = 0x10;

/// `CCStates.flags` by state.
#[derive(Debug, Clone, Default)]
pub struct CcFlags(HashMap<u32, u32>);

impl CcFlags {
    /// From `CCStates.tbl`.
    pub fn from_tbl(states: &Tbl) -> Result<CcFlags, Error> {
        let (id, flags) = (column(states, "ID")?, column(states, "flags")?);
        Ok(CcFlags::from_flags((0..states.row_count).map(|r| (states.u32(r, id), states.u32(r, flags)))))
    }

    /// These flags by state.
    pub fn from_flags(flags: impl IntoIterator<Item = (u32, u32)>) -> CcFlags {
        CcFlags(flags.into_iter().collect())
    }

    /// Whether any of the `active` states has `flag`.
    pub fn any(&self, active: impl IntoIterator<Item = u8>, flag: u32) -> bool {
        active.into_iter().any(|state| self.0.get(&state.into()).is_some_and(|flags| flags & flag != 0))
    }

    /// What the `active` states keep a unit from.
    pub fn hold(&self, active: impl IntoIterator<Item = u8> + Clone) -> CcHold {
        CcHold { no_move: self.any(active.clone(), CC_NO_MOVE), no_turn: self.any(active, CC_NO_TURN) }
    }
}

/// How crowd control holds a unit; the default holds nothing.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct CcHold {
    /// [`CC_NO_MOVE`].
    pub no_move: bool,
    /// [`CC_NO_TURN`].
    pub no_turn: bool,
}

impl CcHold {
    /// The controlled unit's move from what its keys ask, `ahead` and `side` (`FUN_1403a25c0`).
    pub fn direction(self, ahead: i32, side: i32) -> (i32, i32) {
        if self.no_move { (0, 0) } else { (ahead, side) }
    }

    /// Whether the controlled unit is to face where its camera does, `moving` (what [`direction`](Self::direction)
    /// left of the move) and `turning` with the keys or the mouse (`FUN_1403a25c0`: a move turns it as well).
    pub fn faces_camera(self, moving: bool, turning: bool) -> bool {
        moving || (turning && !self.no_turn)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::spell_visual::tests::tbl;

    const STUN: u8 = 0;
    const ROOT: u8 = 2;
    const SILENCE: u8 = 4;
    const KNOCKDOWN: u8 = 8;
    const SNARE: u8 = 21;

    fn flags() -> CcFlags {
        let rows: [&[u32]; 5] = [&[0, 0x1e], &[2, 0xc3], &[4, 0], &[8, 0x1e], &[21, 0x81]];
        CcFlags::from_tbl(&tbl("CCStates", &["ID", "flags"], &rows)).unwrap()
    }

    #[test]
    fn any_active_state_with_the_flag_counts() {
        let f = flags();
        assert!(!f.any([], CC_NO_MOVE));
        assert!(!f.any([SILENCE, SNARE], CC_NO_MOVE));
        assert!(f.any([SNARE, ROOT], CC_NO_MOVE));
        assert!(f.any([STUN], CC_NO_DEALING) && !f.any([ROOT], CC_NO_DEALING));
        assert!(!f.any([27], CC_NO_MOVE), "a state with no row");
    }

    #[test]
    fn a_stun_or_a_knockdown_holds_the_move_and_the_facing() {
        for state in [STUN, KNOCKDOWN] {
            let hold = flags().hold([state]);
            assert_eq!(hold, CcHold { no_move: true, no_turn: true });
            let (ahead, side) = hold.direction(1, -1);
            assert_eq!((ahead, side), (0, 0));
            assert!(!hold.faces_camera(false, true));
        }
    }

    #[test]
    fn a_root_holds_the_move_and_still_turns() {
        let hold = flags().hold([ROOT]);
        assert_eq!(hold, CcHold { no_move: true, no_turn: false });
        assert_eq!(hold.direction(1, 0), (0, 0));
        assert!(hold.faces_camera(false, true) && !hold.faces_camera(false, false));
        // A stun on top of it stops the turn too.
        assert!(!flags().hold([ROOT, STUN]).faces_camera(false, true));
    }

    #[test]
    fn a_snare_or_no_state_holds_nothing() {
        for hold in [flags().hold([SNARE]), flags().hold([]), CcFlags::default().hold([STUN])] {
            assert_eq!(hold, CcHold::default());
            assert_eq!(hold.direction(-1, 1), (-1, 1));
            assert!(hold.faces_camera(true, false) && hold.faces_camera(false, true));
        }
    }
}
