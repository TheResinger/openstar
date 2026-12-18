//! `spec/rules/locomotion.md` §4–5: the gear a moving unit's legs are in, from its move, and the sequence it plays.
//!
//! - **Reference speeds** (`FUN_1405b4780`): a unit with a `Creature2DisplayInfo` row walks and runs at its land
//!   speeds (`walkLand`, `runLand`); a player, or a unit with no display, at 3 and 8 m/s on land (`DAT_140b21338`,
//!   `DAT_140b21328`, the walk overwritten by `Race.tbl` `walkLand`, 3 for every race). Gear `g` runs at
//!   `[max(R/2, W), W, 0, W, max(R, W), max(1.5R, W)]`.
//! - **The gear** (`FUN_1405b5070`): only while the state has the moving bit (0x2). From idle (2) it steps forward
//!   (toward 5) while the move's horizontal speed exceeds the next gear's cut-off, `S[g] + w[g+1] · (S[g+1] − S[g])`
//!   with `w = [0.75, 0.10, 0, 0.10, 0.50, 0.75]` (`0x140b6d840`), or backward (toward 0) when the move is mostly
//!   backward (`m_z < 0` and `|m_z| > |m_x|`).
//! - **The sequence** (`FUN_14046ecc0`, sheathed and out of combat, state `0x24`): backward gears `154`
//!   (`Default_WalkBackwards`), walk `153`, run `152`, sprint `282`; idle `150` (`Default_Stand`). A strafing
//!   model (one with `7544` / `7545`) plays `Default_StrafeLeft` / `Right` when the move is mostly sideways.
//!
//! - **The motion and its one-shots** (`FUN_14046cdc0`, unit `+0x1344`): a double jump (state `0x800`) plays
//!   `Default_DoubleJump_Start` (`5472`) then the jump loop (`167`); a jump (`0x40`) `Default_JumpStart` (`166`)
//!   then the loop; falling (`0x8`) the loop alone. Landing from any of them plays `Default_JumpLand` (`159`) into
//!   idle, `Default_JumpLand_Run` (`266`) into a run (gear 4), `Default_JumpLand_Sprint` (`7852`) into a sprint and
//!   `7805` into a backward gear. Moving off from idle plays the gear's start, `Default_Walk_Start` (`7851`),
//!   `Default_Run_Start` (`1589`) or `Default_Sprint_Start` (`5614`), then its loop. The `0x80` mode bit skips the
//!   landing and start one-shots.
//!
//! **PROVISIONAL**: the combat and stealth sequences, the other modes (swim, hover, fly) and the mount and
//! hoverboard scale are not applied; a landing into the walk gear (3) plays no one-shot, the spec naming none;
//! moving off into a strafe plays no start.

/// `Default_Stand`, `Default_Run`, `Default_Walk`, `Default_WalkBackwards`, `Default_Sprint`.
pub const SEQ_STAND: u16 = 150;
pub const SEQ_RUN: u16 = 152;
pub const SEQ_WALK: u16 = 153;
pub const SEQ_WALK_BACKWARDS: u16 = 154;
pub const SEQ_SPRINT: u16 = 282;
/// `Default_JumpStart`, `Default_JumpLoop`, `Default_DoubleJump_Start`.
pub const SEQ_JUMP_START: u16 = 166;
pub const SEQ_JUMP_LOOP: u16 = 167;
pub const SEQ_DOUBLE_JUMP_START: u16 = 5472;
/// The landings into idle, a run, a sprint and a backward gear.
pub const SEQ_JUMP_LAND: u16 = 159;
pub const SEQ_JUMP_LAND_RUN: u16 = 266;
pub const SEQ_JUMP_LAND_SPRINT: u16 = 7852;
pub const SEQ_JUMP_LAND_BACKWARDS: u16 = 7805;
/// The starts from idle into the walk, run and sprint gears.
pub const SEQ_WALK_START: u16 = 7851;
pub const SEQ_RUN_START: u16 = 1589;
pub const SEQ_SPRINT_START: u16 = 5614;
/// `Default_StrafeLeft` / `Default_StrafeRight`.
pub const SEQ_STRAFE_LEFT: u16 = 7544;
pub const SEQ_STRAFE_RIGHT: u16 = 7545;

/// A player's (or display-less unit's) land walk and run speeds (`FUN_1405b4780`).
pub const PLAYER_LAND_SPEEDS: (f32, f32) = (3.0, 8.0);

/// The idle gear.
pub const GEAR_IDLE: u8 = 2;

/// `0x140b6d840`: how far toward the next gear's speed a move must be to shift into it.
const GEAR_WEIGHTS: [f32; 6] = [0.75, 0.10, 0.0, 0.10, 0.50, 0.75];

/// Each gear's reference speed from the walk and run speeds (`FUN_1405b4780`).
pub fn gear_speeds(walk: f32, run: f32) -> [f32; 6] {
    [(0.5 * run).max(walk), walk, 0.0, walk, run.max(walk), (1.5 * run).max(walk)]
}

/// The gear of a moving unit whose move, in its own frame, is `m_x` to its right and `m_z` ahead (`FUN_1405b5070`).
pub fn gear(speeds: &[f32; 6], m_x: f32, m_z: f32) -> u8 {
    let v = (m_x * m_x + m_z * m_z).sqrt();
    let backward = m_z < 0.0 && m_z.abs() > m_x.abs();
    let mut g = GEAR_IDLE as usize;
    if backward {
        while g > 0 && v > speeds[g] + GEAR_WEIGHTS[g - 1] * (speeds[g - 1] - speeds[g]) {
            g -= 1;
        }
    } else {
        while g < 5 && v > speeds[g] + GEAR_WEIGHTS[g + 1] * (speeds[g + 1] - speeds[g]) {
            g += 1;
        }
    }
    g as u8
}

/// The sequence of gear `gear` for a sheathed unit out of combat (`FUN_14046ecc0`).
pub fn gear_sequence(gear: u8) -> u16 {
    match gear {
        0 | 1 => SEQ_WALK_BACKWARDS,
        3 => SEQ_WALK,
        4 => SEQ_RUN,
        5 => SEQ_SPRINT,
        _ => SEQ_STAND,
    }
}

/// What a unit's legs are doing, as `FUN_14046cdc0` tells its animation states apart.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Motion {
    #[default]
    Idle,
    /// On the ground in a gear other than idle; `strafe` is `Some(true)` to the right, `Some(false)` to the left.
    Move { gear: u8, strafe: Option<bool> },
    Jump,
    DoubleJump,
    Fall,
}

impl Motion {
    /// In the air (states 3, 5, 0x14..0x17, 0x29).
    pub fn airborne(self) -> bool {
        matches!(self, Motion::Jump | Motion::DoubleJump | Motion::Fall)
    }

    /// The motion of a unit with state flags `state` whose move, in its frame, is `m_x` right and `m_z` ahead.
    pub fn of(state: u32, speeds: &[f32; 6], m_x: f32, m_z: f32) -> Motion {
        if state & 0x800 != 0 {
            return Motion::DoubleJump;
        }
        if state & 0x40 != 0 {
            return Motion::Jump;
        }
        if state & 0x8 != 0 {
            return Motion::Fall;
        }
        if state & 0x2 == 0 {
            return Motion::Idle;
        }
        match gear(speeds, m_x, m_z) {
            GEAR_IDLE => Motion::Idle,
            g => {
                let strafe = (m_x.abs() > m_z.abs()).then_some(m_x > 0.0);
                Motion::Move { gear: g, strafe }
            }
        }
    }

    /// The sequences it loops, best first (a model without one falls to the next).
    pub fn sequences(self) -> Vec<u16> {
        match self {
            Motion::Idle => vec![SEQ_STAND],
            Motion::Jump | Motion::DoubleJump | Motion::Fall => vec![SEQ_JUMP_LOOP, SEQ_STAND],
            Motion::Move { gear: g, strafe } => {
                let mut out = Vec::new();
                if let Some(right) = strafe {
                    out.push(if right { SEQ_STRAFE_RIGHT } else { SEQ_STRAFE_LEFT });
                }
                let sequence = gear_sequence(g);
                out.push(sequence);
                // A model without the backward walk walks forward (`unit + 0x12fc`).
                if sequence == SEQ_WALK_BACKWARDS {
                    out.push(SEQ_WALK);
                }
                out
            }
        }
    }
}

/// The one-shot played going from `from` to `to`, and whether it plays again over a loop already playing (the
/// double jump's start over the jump loop). `pitch_3d` is the `0x80` state bit.
pub fn one_shot(from: Motion, to: Motion, pitch_3d: bool) -> Option<(u16, bool)> {
    match (from, to) {
        (Motion::Jump, Motion::DoubleJump) => Some((SEQ_DOUBLE_JUMP_START, true)),
        (f, Motion::DoubleJump) if !f.airborne() => Some((SEQ_DOUBLE_JUMP_START, false)),
        (f, Motion::Jump) if !f.airborne() => Some((SEQ_JUMP_START, false)),
        _ if pitch_3d => None,
        (f, Motion::Idle) if f.airborne() => Some((SEQ_JUMP_LAND, false)),
        (f, Motion::Move { gear: g, .. }) if f.airborne() => match g {
            0 | 1 => Some((SEQ_JUMP_LAND_BACKWARDS, false)),
            4 => Some((SEQ_JUMP_LAND_RUN, false)),
            5 => Some((SEQ_JUMP_LAND_SPRINT, false)),
            _ => None,
        },
        (Motion::Idle, Motion::Move { gear: g, strafe: None }) => match g {
            3 => Some((SEQ_WALK_START, false)),
            4 => Some((SEQ_RUN_START, false)),
            5 => Some((SEQ_SPRINT_START, false)),
            _ => None,
        },
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn player_cut_offs_match_the_spec_table() {
        let s = gear_speeds(PLAYER_LAND_SPEEDS.0, PLAYER_LAND_SPEEDS.1);
        assert_eq!(gear(&s, 0.0, 0.2), 2);
        assert_eq!(gear(&s, 0.0, 3.0), 3);
        assert_eq!(gear(&s, 0.0, 5.6), 4);
        assert_eq!(gear(&s, 0.0, 8.0), 4);
        assert_eq!(gear(&s, 0.0, 11.5), 5);
        assert_eq!(gear(&s, 0.0, -3.0), 1);
        assert_eq!(gear(&s, 0.0, -4.0), 0);
        // Sideways counts as forward.
        assert_eq!(gear(&s, 8.0, -1.0), 4);
    }

    #[test]
    fn creature_cut_offs_match_the_spec_table() {
        let s = gear_speeds(3.0, 10.0);
        assert_eq!(gear(&s, 0.0, 6.4), 3);
        assert_eq!(gear(&s, 0.0, 6.6), 4);
        assert_eq!(gear(&s, 0.0, 13.8), 5);
    }

    #[test]
    fn jumps_and_landings_play_their_one_shots() {
        let s = gear_speeds(PLAYER_LAND_SPEEDS.0, PLAYER_LAND_SPEEDS.1);
        let run = Motion::of(0x102, &s, 0.0, 8.0);
        assert_eq!(run, Motion::Move { gear: 4, strafe: None });
        assert_eq!(Motion::of(0x854, &s, 0.0, 8.0), Motion::DoubleJump);
        assert_eq!(Motion::of(0x54, &s, 0.0, 8.0), Motion::Jump);
        assert_eq!(Motion::of(0x100, &s, 0.0, 0.0), Motion::Idle);
        assert_eq!(one_shot(Motion::Idle, run, false), Some((SEQ_RUN_START, false)));
        assert_eq!(one_shot(run, Motion::Jump, false), Some((SEQ_JUMP_START, false)));
        assert_eq!(one_shot(Motion::Jump, Motion::DoubleJump, false), Some((SEQ_DOUBLE_JUMP_START, true)));
        assert_eq!(one_shot(Motion::DoubleJump, run, false), Some((SEQ_JUMP_LAND_RUN, false)));
        assert_eq!(one_shot(Motion::Jump, Motion::Idle, false), Some((SEQ_JUMP_LAND, false)));
        assert_eq!(one_shot(Motion::Jump, Motion::Idle, true), None);
        assert_eq!(one_shot(run, Motion::Idle, false), None);
        assert_eq!(Motion::of(0x102, &s, -8.0, 1.0).sequences(), [SEQ_STRAFE_LEFT, SEQ_RUN]);
    }
}
