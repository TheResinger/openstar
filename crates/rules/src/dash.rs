//! The player's evade dash and the dash that breaks a knockdown (`spec/rules/forced-movement.md` §3.4): which way a key
//! dashes, how fast and how long, and the `SetState` bits it moves under (`FUN_14039eff0`, `FUN_14039f600`,
//! `FUN_1403a25c0`).
//!
//! **PROVISIONAL**: a spaceship's dashes (`GameFormula` 419..422 `dataint01`, sideways only) are not modelled, nor the
//! 1.12 of `GameFormula` 1072, whose condition (unit `+0x1778` bit 0) nothing read sets.

use std::collections::HashMap;

use openstar_tables::format::Tbl;

use crate::{column, Error, Formulas};

/// `CCStates.tbl` `Knockdown`, the one state a dash breaks.
pub const CC_KNOCKDOWN: u8 = 8;

/// `SetState` bits (`spec/rules/locomotion.md` §3.1): an evade dash ahead or sideways, and one back.
pub const STATE_EVADE: u32 = 0x1000;
pub const STATE_EVADE_BACK: u32 = 0x2000;
/// The wait after an evade dash; the shipped `GameFormula` 283 leaves none.
pub const STATE_EVADE_RECOVERY: u32 = 0x4000;
/// A knockdown break ahead or sideways, one back, and the wait after either.
pub const STATE_ROLL: u32 = 0x8000;
pub const STATE_ROLL_BACK: u32 = 0x1_0000;
pub const STATE_ROLL_RECOVERY: u32 = 0x2_0000;

/// A dash's direction in the facing's frame; the number is what 0x00DE and 0x015C carry.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Direction {
    Forward = 1,
    Backward = 2,
    Left = 3,
    Right = 4,
}

impl Direction {
    /// How far ahead (1 forward, −1 back) and to the right it points.
    fn axes(self) -> (i32, i32) {
        match self {
            Direction::Forward => (1, 0),
            Direction::Backward => (-1, 0),
            Direction::Left => (0, -1),
            Direction::Right => (0, 1),
        }
    }
}

/// The input actions that dash: `DashForward`, `DashBackward`, `DashLeft`, `DashRight` and `DirectionalDash`
/// (`FUN_1404d7a10`, cases `0xa2..0xa5` and `0xbd`).
pub const ACTION_DASH_FORWARD: u32 = 162;
pub const ACTION_DASH_RIGHT: u32 = 165;
pub const ACTION_DIRECTIONAL_DASH: u32 = 189;
/// `MoveForward`, `MoveBackward`, `StrafeLeft` and `StrafeRight`, which dash when tapped twice (`FUN_1404d97a0`,
/// `FUN_1404d9870`, `FUN_1404d9940`, `FUN_1404d9a10`). The turn keys do not.
const ACTION_MOVE_FORWARD: u32 = 24;
const ACTION_STRAFE_RIGHT: u32 = 27;

/// The move keys as `FUN_14039eff0` reads them for the Directional Dash.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct MoveKeys {
    /// MoveForward, autorun, or both mouse buttons.
    pub forward: bool,
    pub backward: bool,
    pub left: bool,
    pub right: bool,
}

/// What a dash key asks for.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Asked {
    /// The direction the server is told and the spell is looked up by, and the one a knockdown break goes.
    pub direction: Direction,
    /// Where an evade dash goes: ahead (1, −1 back) and to the right (−1 left), both on a diagonal.
    pub ahead: i32,
    pub side: i32,
}

impl Asked {
    /// Straight that way.
    pub fn straight(direction: Direction) -> Asked {
        let (ahead, side) = direction.axes();
        Asked { direction, ahead, side }
    }

    /// The Directional Dash: where the move keys held point, `back` (`player.directionalDashBackward`) or forward
    /// with none or with only opposite ones. A diagonal is told to the server as its forward or backward part.
    pub fn directional(keys: MoveKeys, back: bool) -> Asked {
        let ahead = i32::from(keys.forward) - i32::from(keys.backward);
        let side = i32::from(keys.right) - i32::from(keys.left);
        let direction = match (ahead, side) {
            (1, _) => Direction::Forward,
            (-1, _) => Direction::Backward,
            (_, -1) => Direction::Left,
            (_, 1) => Direction::Right,
            _ => return Asked::straight(if back { Direction::Backward } else { Direction::Forward }),
        };
        Asked { direction, ahead, side }
    }

    /// The dash input action `action` going down asks for, if any. `double` is a move key's second press within
    /// `input.doubleClickTime`, which dashes with `player.doubleTapToDash` on (`double_tap`).
    pub fn by_action(action: u32, double: bool, double_tap: bool, keys: MoveKeys, back: bool) -> Option<Asked> {
        const ORDER: [Direction; 4] = [Direction::Forward, Direction::Backward, Direction::Left, Direction::Right];
        match action {
            ACTION_DASH_FORWARD..=ACTION_DASH_RIGHT => {
                Some(Asked::straight(ORDER[(action - ACTION_DASH_FORWARD) as usize]))
            }
            ACTION_DIRECTIONAL_DASH => Some(Asked::directional(keys, back)),
            ACTION_MOVE_FORWARD..=ACTION_STRAFE_RIGHT if double && double_tap => {
                Some(Asked::straight(ORDER[(action - ACTION_MOVE_FORWARD) as usize]))
            }
            _ => None,
        }
    }
}

/// Which of the two dashes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    /// 0x00DE (`FUN_14039eff0`).
    Evade,
    /// 0x015C, out of a knockdown (`FUN_14039f600`).
    KnockdownBreak,
}

/// How a kind of dash runs, from `GameFormula.tbl`.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Rates {
    /// The speed it starts at, m/s.
    pub speed: f32,
    /// How long it moves, and how long the unit then waits before its keys move it again, ms.
    pub run_ms: f32,
    pub recovery_ms: f32,
}

impl Kind {
    /// The `Spell4` it casts (`FUN_14039ef50`, `FUN_14039f590`), 0 without its row.
    pub fn spell(self, direction: Direction, formulas: &Formulas) -> u32 {
        let row = match self {
            Kind::Evade => [421, 422, 419, 420],
            Kind::KnockdownBreak => [479, 480, 477, 478],
        };
        formulas.int(row[direction as usize - 1], 0, 0)
    }

    pub fn rates(self, formulas: &Formulas) -> Rates {
        match self {
            Kind::Evade => Rates {
                speed: formulas.float(267, 1, 30.0),
                run_ms: formulas.int(268, 1, 267) as f32,
                recovery_ms: formulas.int(283, 1, 900) as f32,
            },
            Kind::KnockdownBreak => Rates {
                speed: formulas.float(481, 0, 12.0),
                run_ms: formulas.int(482, 0, 333) as f32,
                recovery_ms: formulas.int(483, 0, 400) as f32,
            },
        }
    }
}

/// A dash under way (world `+0x78d8..0x78e8`, `+0x78ec..0x78f8`).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Dash {
    pub kind: Kind,
    rates: Rates,
    ahead: i32,
    side: i32,
    /// Since it started, ms; `None` before its first frame.
    elapsed: Option<f32>,
}

/// One frame of a dash: the move that replaces the keys'.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Frame {
    /// The direction in the facing's frame, 0 and 0 while recovering.
    pub ahead: i32,
    pub side: i32,
    /// The move's speed, m/s.
    pub speed: f32,
    /// The first frame, on which the unit takes the move's velocity at once.
    pub starts: bool,
    /// The unit's velocity is the move's on this frame: every frame of an evade dash's run, and a knockdown break's
    /// first. **PROVISIONAL** for the evade dash past its first frame: `FUN_1403a25c0` (`0x1403a4b2a`) is read as
    /// setting it on the first frame only, but the real client's unit keeps to the move frame by frame (18.4, 17.3,
    /// 16.0, 11.2 and 6.7 m/s at 17, 203, 304, 404 and 471 ms, the move one frame earlier each time), where a
    /// velocity the ground steers would be at 10 m/s as the dash ends (`spec/rules/forced-movement.md` §3.4.2).
    pub takes: bool,
    /// The `SetState` bits to add.
    pub state: u32,
}

impl Dash {
    pub fn new(kind: Kind, asked: Asked, formulas: &Formulas) -> Dash {
        // A break goes one way only, by the direction the server is told.
        let Asked { ahead, side, .. } = match kind {
            Kind::Evade => asked,
            Kind::KnockdownBreak => Asked::straight(asked.direction),
        };
        Dash { kind, rates: kind.rates(formulas), ahead, side, elapsed: None }
    }

    /// `dt_ms` on to its next frame; `None` once it is over. The first frame is at its start, whatever `dt_ms`. The
    /// speed falls as `1 − u⁴` over the run.
    pub fn frame(&mut self, dt_ms: f32) -> Option<Frame> {
        let starts = self.elapsed.is_none();
        let at = self.elapsed.map_or(0.0, |ms| ms + dt_ms);
        self.elapsed = Some(at);
        let Rates { speed, run_ms, recovery_ms } = self.rates;
        if at < run_ms {
            let state = match (self.kind, self.ahead < 0) {
                (Kind::Evade, false) => STATE_EVADE,
                (Kind::Evade, true) => STATE_EVADE_BACK,
                (Kind::KnockdownBreak, false) => STATE_ROLL,
                (Kind::KnockdownBreak, true) => STATE_ROLL_BACK,
            };
            let speed = speed * (1.0 - (at / run_ms).powi(4));
            let takes = starts || self.kind == Kind::Evade;
            return Some(Frame { ahead: self.ahead, side: self.side, speed, starts, takes, state });
        }
        let state = match self.kind {
            Kind::Evade => STATE_EVADE_RECOVERY,
            Kind::KnockdownBreak => STATE_ROLL_RECOVERY,
        };
        (at < run_ms + recovery_ms).then_some(Frame { ahead: 0, side: 0, speed: 0.0, starts, takes: starts, state })
    }
}

/// How long after a knockdown lands the break is refused (`FUN_14045de60`, the timer at unit `+0x4b8`).
#[derive(Debug, Clone, Default)]
pub struct KnockdownLockouts {
    /// `CCStateAdditionalData.dataInt00` of the row `Spell4Effects.dataBits07` names, by effect id.
    by_effect: HashMap<u32, u32>,
}

impl KnockdownLockouts {
    /// From `Spell4Effects.tbl` and `CCStateAdditionalData.tbl`.
    pub fn from_tbls(effects: &Tbl, additional: &Tbl) -> Result<KnockdownLockouts, Error> {
        const EFFECT_CC_STATE_SET: u32 = 4;
        let (a, e) = (additional, effects);
        let (id, ms) = (column(a, "ID")?, column(a, "dataInt00")?);
        let rows: HashMap<u32, u32> = (0..a.row_count).map(|r| (a.u32(r, id), a.u32(r, ms))).collect();
        let (id, kind) = (column(e, "ID")?, column(e, "effectType")?);
        let (state, row) = (column(e, "dataBits00")?, column(e, "dataBits07")?);
        let by_effect = (0..e.row_count)
            .filter(|&r| e.u32(r, kind) == EFFECT_CC_STATE_SET && e.u32(r, state) == u32::from(CC_KNOCKDOWN))
            .filter_map(|r| Some((e.u32(r, id), *rows.get(&e.u32(r, row))?)))
            .collect();
        Ok(KnockdownLockouts { by_effect })
    }

    /// For a knockdown by `Spell4Effects` row `effect`: its own time, 0 for none, else `GameFormula` 614's (900 ms).
    pub fn ms(&self, effect: u32, formulas: &Formulas) -> u32 {
        self.by_effect.get(&effect).copied().unwrap_or_else(|| formulas.int(614, 0, 250))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::spell_visual::tests::tbl;
    use crate::FormulaRow;

    /// The shipped rows.
    fn formulas() -> Formulas {
        let int = |id, ints: [u32; 2]| (id, FormulaRow { ints: [ints[0], ints[1], 0, 0, 0], ..Default::default() });
        let float =
            |id, f: [f32; 2]| (id, FormulaRow { floats: [f[0], f[1], 0.0, 0.0, 0.0], ..Default::default() });
        Formulas::from_rows([
            float(267, [20.0, 18.0]),
            int(268, [500, 500]),
            int(283, [500, 0]),
            int(419, [25293, 45648]),
            int(420, [25294, 45649]),
            int(421, [25295, 45650]),
            int(422, [25296, 45651]),
            int(477, [28770, 0]),
            int(478, [28771, 0]),
            int(479, [28772, 0]),
            int(480, [28773, 0]),
            float(481, [11.6, 0.0]),
            int(482, [600, 0]),
            int(483, [500, 0]),
            int(614, [900, 0]),
        ])
    }

    fn keys(which: &str) -> MoveKeys {
        let on = |c| which.contains(c);
        MoveKeys { forward: on('w'), backward: on('s'), left: on('q'), right: on('e') }
    }

    #[test]
    fn the_directional_dash_follows_the_keys_held() {
        let of = |held, back| {
            let a = Asked::directional(keys(held), back);
            (a.direction as u8, a.ahead, a.side)
        };
        assert_eq!((of("", false), of("", true)), ((1, 1, 0), (2, -1, 0)));
        assert_eq!([of("w", true), of("s", false), of("q", true), of("e", false)], [
            (1, 1, 0),
            (2, -1, 0),
            (3, 0, -1),
            (4, 0, 1),
        ]);
        // A diagonal is told as its forward or backward part.
        assert_eq!((of("wq", false), of("se", false)), ((1, 1, -1), (2, -1, 1)));
        // Opposite keys cancel, and all but cancelled ones ask for the default.
        assert_eq!((of("wsq", false), of("qe", true), of("wsqe", false)), ((3, 0, -1), (2, -1, 0), (1, 1, 0)));
    }

    #[test]
    fn the_dash_keys_and_a_double_tap_ask_for_a_dash() {
        let of = |action, double, on| {
            Asked::by_action(action, double, on, keys("e"), false).map(|a| a.direction as u8)
        };
        assert_eq!([162, 163, 164, 165, 189].map(|a| of(a, false, false)), [1, 2, 3, 4, 4].map(Some));
        assert_eq!([24, 25, 26, 27].map(|a| of(a, true, true)), [1, 2, 3, 4].map(Some));
        // One tap, the setting off, a turn key, a target marker's key (154..161).
        assert_eq!([of(24, false, true), of(24, true, false), of(28, true, true), of(154, true, true)], [None; 4]);
    }

    #[test]
    fn each_direction_has_its_spell() {
        use Direction::*;
        let f = formulas();
        let of = |kind: Kind| [Forward, Backward, Left, Right].map(|d| kind.spell(d, &f));
        assert_eq!(of(Kind::Evade), [25295, 25296, 25293, 25294]);
        assert_eq!(of(Kind::KnockdownBreak), [28772, 28773, 28770, 28771]);
    }

    /// The metres the move adds up to in frames of `dt_ms`, and how long it lasts with its wait.
    fn run(kind: Kind, dt_ms: f32) -> (f32, f32) {
        let mut dash = Dash::new(kind, Asked::straight(Direction::Forward), &formulas());
        let (mut metres, mut frames) = (0.0, 0);
        while let Some(f) = dash.frame(dt_ms) {
            metres += f.speed * dt_ms * 1e-3;
            frames += 1;
        }
        (metres, frames as f32 * dt_ms)
    }

    #[test]
    fn a_dash_covers_four_fifths_of_its_first_speed() {
        // 18 m/s for 0.5 s and 11.6 m/s for 0.6 s, each times 4/5.
        let (metres, ms) = run(Kind::Evade, 1.0);
        assert!((metres - 7.2).abs() < 0.02 && ms == 500.0, "{metres} {ms}");
        let (metres, ms) = run(Kind::KnockdownBreak, 1.0);
        assert!((metres - 5.568).abs() < 0.02 && ms == 1100.0, "{metres} {ms}");
        // A slower frame rate goes a little further, as the first frame is at the full speed.
        assert!((run(Kind::Evade, 1000.0 / 60.0).0 - 7.35).abs() < 0.02);
    }

    #[test]
    fn the_state_bits_tell_the_dash_and_its_wait() {
        let f = formulas();
        let at = |kind, asked, ms: [f32; 3]| {
            let mut dash = Dash::new(kind, asked, &f);
            ms.map(|dt| dash.frame(dt).map(|f| (f.ahead, f.side, f.starts, f.state)))
        };
        let back = Asked::straight(Direction::Backward);
        let diagonal = Asked::directional(keys("wq"), false);
        assert_eq!(at(Kind::Evade, diagonal, [16.0, 499.0, 1.0]), [
            Some((1, -1, true, 0x1000)),
            Some((1, -1, false, 0x1000)),
            None,
        ]);
        assert_eq!(at(Kind::Evade, back, [0.0, 1.0, 1.0])[0], Some((-1, 0, true, 0x2000)));
        // A break has no diagonal, and the keys wait half a second after it.
        assert_eq!(at(Kind::KnockdownBreak, diagonal, [0.0, 599.0, 1.0]), [
            Some((1, 0, true, 0x8000)),
            Some((1, 0, false, 0x8000)),
            Some((0, 0, false, 0x20000)),
        ]);
        assert_eq!(at(Kind::KnockdownBreak, back, [0.0, 1099.0, 1.0]), [
            Some((-1, 0, true, 0x10000)),
            Some((0, 0, false, 0x20000)),
            None,
        ]);
    }

    #[test]
    fn a_knockdown_may_have_its_own_wait_before_the_break() {
        let effects = tbl(
            "Spell4Effects",
            &["ID", "effectType", "dataBits00", "dataBits07"],
            &[&[1, 4, 8, 90], &[2, 4, 8, 0], &[3, 4, 8, 91], &[4, 4, 0, 90], &[5, 3, 8, 90]],
        );
        let additional = tbl("CCStateAdditionalData", &["ID", "dataInt00"], &[&[90, 2000], &[91, 0]]);
        let lockouts = KnockdownLockouts::from_tbls(&effects, &additional).unwrap();
        assert_eq!([1, 2, 3, 4, 5, 99].map(|e| lockouts.ms(e, &formulas())), [2000, 900, 0, 900, 900, 900]);
        assert_eq!(lockouts.ms(2, &Formulas::default()), 250);
    }
}
