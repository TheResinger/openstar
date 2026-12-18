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
//! **PROVISIONAL**: the combat and stealth sequences, the start sequences of state `0x25`, the other modes (swim,
//! hover, fly) and the mount and hoverboard scale are not applied.

/// `Default_Stand`, `Default_Run`, `Default_Walk`, `Default_WalkBackwards`, `Default_Sprint`.
pub const SEQ_STAND: u16 = 150;
pub const SEQ_RUN: u16 = 152;
pub const SEQ_WALK: u16 = 153;
pub const SEQ_WALK_BACKWARDS: u16 = 154;
pub const SEQ_SPRINT: u16 = 282;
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
}
