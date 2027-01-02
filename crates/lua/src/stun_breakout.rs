//! Breaking out of a stun by tapping a key: `ActivateCCStateStun`, `StunVGPressed`, `UpdateCCStateStun` and
//! `RemoveCCStateStun`, which the CrowdControlGameplay addon shows the prompt and its bar by.
//!
//! 0x00C4 StunBreakoutDirection names the key: it resets the state at `world + 0x6388..0x63ab` and keeps the direction
//! (1 forward, 2 backward, 4 left, 8 right; 0 for no breakout). When the stun begins (`FUN_1403a81e0`) its length gives
//! how many taps it takes, one for each step of `GameFormula` 0x454 `dataint0` ms in the `datafloat0` part of it, and
//! `ActivateCCStateStun(eDirection)` fires. From then on each step (`FUN_1403a84d0`) looks at the four Stun Breakout keys
//! (input actions 200 to 203): the right one held or let go since the last step counts a tap, any other key or none a
//! miss, which takes from what is needed as the time left does. Either way `StunVGPressed(bPushed)` and
//! `UpdateCCStateStun(fProgress)` fire, and the server is told with 0x00C3 when the held keys changed or one was let go.
//! The end of the stun (`FUN_1403a8360`) fires a last `UpdateCCStateStun` while the steps still run and then
//! `RemoveCCStateStun`.
//!
//! Each cause of crowd-control state 0 (Stun) that comes on the unit the player controls starts it with its effect's whole
//! time (`FUN_14045de60`).
//!
//! **PROVISIONAL**: what calls `FUN_1403a8360` was not found; it is taken to run as the last cause goes, where the state's
//! other effects on the unit end (`FUN_14045e1d0`). A key counts as held from its press here, where the client waits
//! `DAT_140c65904` ms first (`FUN_1404d9ca0`), whose value and callback (`0x1404d9d30`) were not read.

use openstar_wire::StunBreakoutInput;

use crate::ui_event::EventArg;
use crate::unit::{ClientRequest, Units};

/// `CCStates.tbl` 0, Stun.
const CC_STUN: u8 = 0;
/// `InputAction.tbl` 200 to 203: StunBreakoutUp, Down, Left and Right, whose bits are 1, 2, 4 and 8.
const FIRST_ACTION: u32 = 200;
/// `GameFormula` 0x454: `dataint0` the ms of a step, `datafloat0` the part of the stun the taps are counted over.
const BREAKOUT_FORMULA: u32 = 0x454;
const DEFAULT_STEP_MS: u32 = 100;
const DEFAULT_PART: f32 = 0.8;

/// `world + 0x6388..0x63c8`.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub(crate) struct Breakout {
    /// `+0x6388`: the bit of the key to tap, 0 without a breakout.
    direction: u32,
    /// `+0x6390`: the steps in the whole stun.
    steps: u32,
    /// `+0x6394`: the taps it takes without a miss.
    taps: u32,
    /// `+0x6398` and `+0x639c`.
    misses: u32,
    hits: u32,
    /// `+0x63a0`: the taps it takes now.
    needed: u32,
    /// `+0x63a4`: let go since the last step; `+0x63a5` and `+0x63a6`: held at the last two.
    released: u8,
    held: u8,
    held_before: u8,
    /// `+0x63a8`: the clock of the last step.
    stepped_at: u32,
    /// `+0x63c0`: the clock of the next, `None` while none is due.
    next: Option<u32>,
    /// `world + 0x75f4..0x7600`: the keys that are down.
    down: u8,
}

impl Units {
    fn breakout_step_ms(&self) -> u32 {
        self.formulas().int(BREAKOUT_FORMULA, 0, DEFAULT_STEP_MS).max(1)
    }

    /// 0x00C4 (`0x1403f0fbf`): the state is reset and the direction kept.
    pub(crate) fn stun_breakout_direction(&self, direction: u8) {
        let mut b = self.extras.breakout.borrow_mut();
        *b = Breakout { direction: direction.into(), down: b.down, ..Breakout::default() };
    }

    pub(crate) fn reset_breakout(&self) {
        *self.extras.breakout.borrow_mut() = Breakout::default();
    }

    /// `FUN_1403a81e0`: a stun of `ms` begins.
    fn start_breakout(&self, ms: u32) {
        let step = self.breakout_step_ms();
        let part = self.formulas().float(BREAKOUT_FORMULA, 0, DEFAULT_PART);
        let direction = {
            let mut b = self.extras.breakout.borrow_mut();
            if b.direction == 0 {
                return;
            }
            let tapped = ms.wrapping_sub(((1.0 - part) * ms as f32) as i64 as u32);
            b.steps = ms / step;
            b.taps = tapped / step;
            b.needed = b.taps;
            b.stepped_at = self.clock();
            b.next = Some(self.clock().wrapping_add(step));
            b.direction
        };
        self.fire("ActivateCCStateStun", vec![EventArg::Int(direction.into())]);
    }

    /// `FUN_1403a8360`: the stun is over.
    fn end_breakout(&self) {
        let was = {
            let mut b = self.extras.breakout.borrow_mut();
            let down = b.down;
            std::mem::replace(&mut *b, Breakout { down, ..Breakout::default() })
        };
        if was.next.is_some() {
            let progress = (was.hits + 1) as f32 / was.needed as f32;
            self.fire("UpdateCCStateStun", vec![EventArg::Float(if progress >= 1.0 { 1.0 } else { progress.into() })]);
        }
        self.fire("RemoveCCStateStun", Vec::new());
    }

    /// The effect of crowd-control state `state` with this whole time came on `unit` (`FUN_14045de60`, case 0).
    pub(crate) fn note_stun(&self, unit: u32, state: u8, time_ms: u32) {
        if state == CC_STUN && Some(unit) == self.controlled_unit() {
            self.start_breakout(time_ms);
        }
    }

    /// The last cause of `state` left `unit`.
    pub(crate) fn note_stun_end(&self, unit: u32, state: u8) {
        if state == CC_STUN && Some(unit) == self.controlled_unit() {
            self.end_breakout();
        }
    }

    /// Whether a stun is on the player that a key breaks.
    pub fn stun_breakout_asked(&self) -> bool {
        self.extras.breakout.borrow().steps != 0
    }

    /// Input action `action` went down or up; nothing but for the Stun Breakout ones.
    pub fn stun_breakout_key(&self, action: u32, down: bool) {
        let Some(bit) = action.checked_sub(FIRST_ACTION).filter(|&i| i < 4).map(|i| 1u8 << i) else { return };
        let mut b = self.extras.breakout.borrow_mut();
        if down {
            b.down |= bit;
        } else {
            b.down &= !bit;
            // Let go before 0x00C4 says which: nothing.
            if b.direction != 0 {
                b.released |= bit;
            }
        }
    }

    /// The step that is due (`FUN_1403a84d0`).
    pub(crate) fn step_breakout(&self) {
        let clock = self.clock();
        if !self.extras.breakout.borrow().next.is_some_and(|at| clock.wrapping_sub(at) as i32 >= 0) {
            return;
        }
        let step = self.breakout_step_ms();
        let mut b = self.extras.breakout.borrow_mut();
        b.next = None;
        if b.direction == 0 || b.needed <= b.hits {
            return;
        }
        (b.held_before, b.held) = (b.held, b.down);
        let keys = u32::from(b.held | b.released);
        let pushed = keys != 0 && keys & !b.direction == 0;
        if pushed {
            b.hits += 1;
        } else {
            b.misses += 1;
            if b.steps <= b.misses {
                return;
            }
            b.needed = (b.taps as f32 / (b.steps as f32 / (b.steps - b.misses) as f32)) as u32;
            if b.needed == 0 {
                return;
            }
        }
        let progress = b.hits as f32 / b.needed as f32;
        let told = (b.held_before != b.held || b.released != 0)
            .then_some(StunBreakoutInput { released_mask: b.released, held_mask: b.held });
        b.released = 0;
        if b.hits < b.needed {
            // Late by as much as the last step was early, and the other way round.
            let wait = step.wrapping_mul(2).wrapping_sub(clock).wrapping_add(b.stepped_at) as i32;
            b.next = Some(clock.wrapping_add(wait.max(0) as u32));
            b.stepped_at = clock;
        }
        drop(b);
        self.fire("StunVGPressed", vec![EventArg::Bool(pushed)]);
        self.fire("UpdateCCStateStun", vec![EventArg::Float(progress.into())]);
        if let Some(m) = told {
            self.push_request(ClientRequest::StunBreakoutInput(m));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ui_event::UiEvent;
    use crate::unit::UnitState;
    use openstar_rules::Formulas;

    const ME: u32 = 7;

    /// A 2000 ms stun (steps of 100 ms, 0.8 of it) whose key is `direction`.
    fn stunned(direction: u8) -> Units {
        let u = Units::new(Formulas::from_rows([]));
        u.insert(ME, UnitState { kind: 20, ..UnitState::default() });
        u.set_player(Some(ME));
        u.stun_breakout_direction(direction);
        assert!(!u.stun_breakout_asked());
        u.drain_ui_events();
        u.start_breakout(2000);
        assert_eq!(u.stun_breakout_asked(), direction != 0);
        u
    }

    fn names(e: &[UiEvent]) -> Vec<&'static str> {
        e.iter().map(|e| e.name).collect()
    }

    #[test]
    fn a_stun_without_a_direction_asks_for_nothing() {
        let u = stunned(0);
        assert!(u.drain_ui_events().is_empty());
        u.set_clock(100);
        assert!(u.drain_ui_events().is_empty() && u.drain_requests().is_empty());
    }

    #[test]
    fn taps_fill_the_bar_and_are_told() {
        let u = stunned(4);
        assert_eq!(u.drain_ui_events(), [UiEvent::new("ActivateCCStateStun", vec![EventArg::Int(4)])]);
        u.stun_breakout_key(202, true);
        u.set_clock(100);
        let sixteenth = EventArg::Float(1.0 / 16.0);
        assert_eq!(u.drain_ui_events(), [
            UiEvent::new("StunVGPressed", vec![EventArg::Bool(true)]),
            UiEvent::new("UpdateCCStateStun", vec![sixteenth]),
        ]);
        let told = |released_mask, held_mask| {
            ClientRequest::StunBreakoutInput(StunBreakoutInput { released_mask, held_mask })
        };
        assert_eq!(u.drain_requests(), [told(0, 4)]);
        // Let go: that still counts, and is told once.
        u.stun_breakout_key(202, false);
        u.set_clock(200);
        assert_eq!(names(&u.drain_ui_events()), ["StunVGPressed", "UpdateCCStateStun"]);
        assert_eq!(u.drain_requests(), [told(4, 0)]);
        // Nothing pressed: a miss, with nothing to tell, and the 16 taps shrink with the time left.
        u.set_clock(300);
        let e = u.drain_ui_events();
        assert_eq!(e[0].args, [EventArg::Bool(false)]);
        assert_eq!(e[1].args, [EventArg::Float((2.0f32 / 15.0).into())]);
        assert!(u.drain_requests().is_empty());
    }

    #[test]
    fn the_wrong_key_is_a_miss() {
        let u = stunned(1);
        u.drain_ui_events();
        u.stun_breakout_key(200, true);
        u.stun_breakout_key(201, true);
        u.set_clock(100);
        assert_eq!(u.drain_ui_events()[0].args, [EventArg::Bool(false)]);
    }

    #[test]
    fn enough_taps_end_the_steps_and_the_stun_the_prompt() {
        let u = stunned(1);
        u.stun_breakout_key(200, true);
        for t in 1..=40 {
            u.set_clock(t * 100);
        }
        let e = u.drain_ui_events();
        let updates: Vec<_> = e.iter().filter(|e| e.name == "UpdateCCStateStun").collect();
        assert_eq!(updates.len(), 16);
        assert_eq!(updates[15].args, [EventArg::Float(1.0)]);
        u.note_stun_end(ME, 0);
        assert_eq!(names(&u.drain_ui_events()), ["RemoveCCStateStun"]);
    }

    #[test]
    fn a_stun_cut_short_fills_one_more_tap() {
        let u = stunned(1);
        u.drain_ui_events();
        u.note_stun_end(ME, 0);
        let e = u.drain_ui_events();
        assert_eq!(names(&e), ["UpdateCCStateStun", "RemoveCCStateStun"]);
        assert_eq!(e[0].args, [EventArg::Float((1.0f32 / 16.0).into())]);
    }
}
