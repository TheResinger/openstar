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
//! - **The body's turn** (`FUN_1405b5070`, `0x1405b7200..0x1405b7340`, unit `+0x12c8`): moving, the body turns
//!   from the facing toward the move, or away from it when the move is more than 120° from the facing (a
//!   backpedal). A model with both strafes (`+0x12e8`) that is ready to fight (`FUN_140482370`: in combat or
//!   unsheathed) or has its facing held (`+0x1620`) strafes instead when the move is within about 27° of sideways
//!   (`|ahead| < |right| / 2`, judged in the facing's frame, `+0x138c`), its body turned only by the move's
//!   deviation from sideways. Sheathed and out of combat it does not strafe: the body turns a quarter and runs.
//!   The gear is then read from the move in the body's frame, so a diagonal runs forward with the body turned 45°.
//! - **The sequence** (`FUN_14046ecc0`, sheathed and out of combat, state `0x24`): backward gears `154`
//!   (`Default_WalkBackwards`), walk `153`, run `152`, sprint `282`; idle `150` (`Default_Stand`); strafing,
//!   `Default_StrafeLeft` / `Right` (`7544` / `7545`).
//!
//! - **The motion and its one-shots** (`FUN_14046cdc0`, unit `+0x1344`): a double jump (state `0x800`) plays
//!   `Default_DoubleJump_Start` (`5472`) then the jump loop (`167`); a jump (`0x40`) `Default_JumpStart` (`166`)
//!   then the loop; falling (`0x8`) the loop alone. Landing from any of them plays `Default_JumpLand` (`159`) into
//!   idle, `Default_JumpLand_Run` (`266`) into a run (gear 4), `Default_JumpLand_Sprint` (`7852`) into a sprint and
//!   `7805` into a backward gear. Moving off from idle plays the gear's start, `Default_Walk_Start` (`7851`),
//!   `Default_Run_Start` (`1589`) or `Default_Sprint_Start` (`5614`), then its loop. The `0x80` mode bit skips the
//!   landing and start one-shots.
//!
//! - **Dashes and rolls** (states `0x1000`, `0x2000`, `0x8000`, `0x10000`, before all the rest): the evade dash ahead or
//!   sideways plays `Default_Dash2Front_Start` (`7423`), the one back `Default_Dash2Back_Start` (`7427`), a knockdown
//!   break `Default_ProneRoll_Forwards_Start` (`6652`) or `_Backwards_Start` (`6646`), then an end by the gear it comes
//!   out in ([`dash_end`]). None strafes: the body turns toward the move.
//!
//! - **Ready** (`FUN_140482370`, `FUN_14046e720`): in combat, or while a sheath bit an action cleared is still clear
//!   ([`SHEATHE_DELAY_MS`]), the legs play the combat sequences instead ([`ready_sequence`], [`ready_one_shot`]).
//!
//! - **The held turn** ([`BodyTurn`], §5.2): a unit standing still turns its facing over legs that stay where they
//!   are. Past a quarter turn, or after 2 s past 60°, the feet shuffle round; the chest follows the facing meanwhile by
//!   a pose laid over the stand ([`look_pose`]). A ready unit moving on a diagonal has its chest turned back to the
//!   facing by another ([`diagonal_twist`]).
//!
//! **PROVISIONAL**: the stealth sequences, the other modes (swim, hover, fly) and the mount and
//! hoverboard scale are not applied; a landing into the walk gear (3) plays no one-shot, the spec naming none;
//! moving off into a strafe plays no start. The body's turn eases at `exp(−dt · ln 2 · 32)` (8 swimming, not
//! applied). Of the held turn, the landing one-shots do not put off the turn back, and `world + 0x6360`, an emote's
//! stand (`+0x1314`) and the aim at a target (`+0x1354`) are not modelled.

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

/// The dash's and the roll's starts, forwards and backwards, and what each ends in.
pub const SEQ_DASH: u16 = 7423;
pub const SEQ_DASH_BACK: u16 = 7427;
pub const SEQ_ROLL: u16 = 6652;
pub const SEQ_ROLL_BACK: u16 = 6646;
pub const SEQ_DASH_END_STAND: u16 = 7424;
pub const SEQ_DASH_END_STAND_COMBAT: u16 = 7425;
pub const SEQ_DASH_END_RUN: u16 = 7426;
pub const SEQ_DASH_END_RUN_COMBAT: u16 = 7674;
pub const SEQ_DASH_BACK_END_STAND: u16 = 7428;
pub const SEQ_DASH_BACK_END_STAND_COMBAT: u16 = 7429;
pub const SEQ_DASH_BACK_END_BACKWARDS: u16 = 7430;
pub const SEQ_DASH_BACK_END_BACKWARDS_COMBAT: u16 = 7675;
pub const SEQ_ROLL_END: u16 = 6653;
pub const SEQ_ROLL_BACK_END: u16 = 6649;

/// `Default_Ready`, the stand of a unit ready to fight, and its movement and landings.
pub const SEQ_READY: u16 = 151;
pub const SEQ_RUN_COMBAT: u16 = 7669;
pub const SEQ_SPRINT_COMBAT: u16 = 7670;
pub const SEQ_WALK_COMBAT: u16 = 7671;
pub const SEQ_WALK_BACKWARDS_COMBAT: u16 = 7672;
pub const SEQ_JUMP_LAND_COMBAT: u16 = 160;
pub const SEQ_JUMP_LAND_RUN_COMBAT: u16 = 7673;
pub const SEQ_JUMP_LAND_BACKWARDS_COMBAT: u16 = 7833;

/// `Default_ShuffleLeft` / `Default_ShuffleRight`: the feet step round under a body turned past its limit.
pub const SEQ_SHUFFLE_LEFT: u16 = 606;
pub const SEQ_SHUFFLE_RIGHT: u16 = 607;

/// `ModelPose.tbl` `Default_LookLeft` / `Default_LookRight`: the head turned a quarter to that side and the shoulders
/// half as far. Both are of `modelPoseTypeEnum` 2, which a sequence with [`KEEPS_LOOK_OFF`] keeps off.
pub const POSE_LOOK_LEFT: u16 = 2;
pub const POSE_LOOK_RIGHT: u16 = 3;
/// `Default_StrafeLeft` / `Default_StrafeRight` of `ModelPose.tbl`: the whole upper body turned 45° to that side.
pub const POSE_STRAFE_LEFT: u16 = 250;
pub const POSE_STRAFE_RIGHT: u16 = 251;
/// The M3 sequence flag that keeps the poses of type 2 off the bones the sequence holds (`FUN_1402f0c90`). The plain
/// stand is without it; the ready stances have it.
pub const KEEPS_LOOK_OFF: u16 = 0x4;

/// How long after the last action on a channel ends the client sets the sheath bit the action cleared (`0x7d0`, the
/// timers at unit `+0x1398` and `+0x13e0` that `FUN_140472190` and `FUN_14046c8e0` start).
pub const SHEATHE_DELAY_MS: f32 = 2000.0;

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

/// What a unit ready to fight plays for `sequence` (`FUN_14046e720` standing, `FUN_14046ecc0` moving); one with no
/// combat counterpart, such as a strafe, stays as it is.
pub fn ready_sequence(sequence: u16) -> u16 {
    match sequence {
        SEQ_STAND => SEQ_READY,
        SEQ_RUN => SEQ_RUN_COMBAT,
        SEQ_SPRINT => SEQ_SPRINT_COMBAT,
        SEQ_WALK => SEQ_WALK_COMBAT,
        SEQ_WALK_BACKWARDS => SEQ_WALK_BACKWARDS_COMBAT,
        SEQ_JUMP_LAND => SEQ_JUMP_LAND_COMBAT,
        SEQ_JUMP_LAND_RUN | SEQ_JUMP_LAND_SPRINT => SEQ_JUMP_LAND_RUN_COMBAT,
        SEQ_JUMP_LAND_BACKWARDS => SEQ_JUMP_LAND_BACKWARDS_COMBAT,
        SEQ_DASH_END_STAND => SEQ_DASH_END_STAND_COMBAT,
        SEQ_DASH_END_RUN => SEQ_DASH_END_RUN_COMBAT,
        SEQ_DASH_BACK_END_STAND => SEQ_DASH_BACK_END_STAND_COMBAT,
        SEQ_DASH_BACK_END_BACKWARDS => SEQ_DASH_BACK_END_BACKWARDS_COMBAT,
        id => id,
    }
}

/// The one-shot a unit ready to fight plays for `sequence`: the combat landings, and no start into a move
/// (`FUN_14046cdc0`, states `0x1a..0x25`).
pub fn ready_one_shot(sequence: u16) -> Option<u16> {
    (!matches!(sequence, SEQ_WALK_START | SEQ_RUN_START | SEQ_SPRINT_START)).then(|| ready_sequence(sequence))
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
    /// Dashing or rolling: the sequence that plays ([`dash_start`]).
    Dash(u16),
}

/// What a unit with state flags `state` plays while it dashes (`0x3000`) or rolls out of a knockdown (`0x18000`),
/// which comes before anything else its legs do (`FUN_14046cdc0`, states 6, 0xb, 0x10 and 0x12).
pub fn dash_start(state: u32) -> Option<u16> {
    use crate::dash::{STATE_EVADE, STATE_EVADE_BACK, STATE_ROLL, STATE_ROLL_BACK};
    let any = |bits: u32| state & bits != 0;
    if any(STATE_EVADE | STATE_EVADE_BACK) {
        return Some(if any(STATE_EVADE_BACK) { SEQ_DASH_BACK } else { SEQ_DASH });
    }
    any(STATE_ROLL | STATE_ROLL_BACK).then(|| if any(STATE_ROLL_BACK) { SEQ_ROLL_BACK } else { SEQ_ROLL })
}

/// The one-shot after the dash or roll `start` ([`dash_start`]) for a unit that goes on in `gear`: into a stand every
/// one, into a run the dash ahead alone, backwards the dash back alone; none otherwise (`FUN_14046cdc0`, states 7..0xf,
/// 0x11 and 0x13).
pub fn dash_end(start: u16, gear: u8) -> Option<u16> {
    match (start, gear) {
        (SEQ_DASH, GEAR_IDLE) => Some(SEQ_DASH_END_STAND),
        (SEQ_DASH, 4..) => Some(SEQ_DASH_END_RUN),
        (SEQ_DASH_BACK, GEAR_IDLE) => Some(SEQ_DASH_BACK_END_STAND),
        (SEQ_DASH_BACK, 0 | 1) => Some(SEQ_DASH_BACK_END_BACKWARDS),
        (SEQ_ROLL, GEAR_IDLE) => Some(SEQ_ROLL_END),
        (SEQ_ROLL_BACK, GEAR_IDLE) => Some(SEQ_ROLL_BACK_END),
        _ => None,
    }
}

impl Motion {
    /// In the air (states 3, 5, 0x14..0x17, 0x29).
    pub fn airborne(self) -> bool {
        matches!(self, Motion::Jump | Motion::DoubleJump | Motion::Fall)
    }

    /// The motion of a unit with state flags `state` whose move, in its body's frame, is `m_x` right and `m_z`
    /// ahead; `strafe` is [`body_turn`]'s.
    pub fn of(state: u32, speeds: &[f32; 6], m_x: f32, m_z: f32, strafe: Option<bool>) -> Motion {
        if let Some(start) = dash_start(state) {
            return Motion::Dash(start);
        }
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
            g => Motion::Move { gear: g, strafe },
        }
    }

    /// The sequences it loops, best first (a model without one falls to the next).
    pub fn sequences(self) -> Vec<u16> {
        match self {
            Motion::Idle => vec![SEQ_STAND],
            Motion::Dash(start) => vec![start, SEQ_STAND],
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

/// Below this squared speed a move has no direction (`DAT_140c4a548`). PROVISIONAL: the value is not read.
const STILL_SQ: f32 = 1e-6;

/// How far the body turns from the facing (radians, positive to the left) for a move of `m_x` right and `m_z` ahead
/// in the facing's frame, and whether it strafes (`Some(true)` to the right); `can_strafe` is a model with both
/// strafes on a unit ready to fight or with its facing held (`FUN_1405b5070`, `0x1405b7200..0x1405b7340`).
pub fn body_turn(m_x: f32, m_z: f32, can_strafe: bool) -> (f32, Option<bool>) {
    use std::f32::consts::{FRAC_PI_2, PI};
    let len_sq = m_x * m_x + m_z * m_z;
    if len_sq <= STILL_SQ {
        return (0.0, None);
    }
    let wrap = |a: f32| (a + PI).rem_euclid(std::f32::consts::TAU) - PI;
    let mut turn = (-m_x).atan2(m_z);
    // Moving more than 120° from the facing, the body backs along the move.
    if m_z <= -0.5 * len_sq.sqrt() {
        turn = wrap(turn + PI);
    }
    // Ahead by more than half the sideways move: no strafe.
    if !can_strafe || m_z > 0.5 * m_x.abs() {
        return (turn, None);
    }
    if m_x > 1e-5 && m_x > -2.0 * m_z {
        return (wrap(turn + FRAC_PI_2), Some(true));
    }
    if -m_x > 1e-5 && -m_x > -2.0 * m_z {
        return (wrap(turn - FRAC_PI_2), Some(false));
    }
    (turn, None)
}

/// What a unit's figure and casts say of its held turn.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Stance {
    /// `FUN_140482370`: it stands in its ready stance and does not shuffle.
    pub ready: bool,
    /// It has a cast with a bar (`FUN_1404695e0`): the body faces ahead.
    pub casting: bool,
    /// How many sequences its own spells have played on it (`FUN_14046c8e0`, channel 4): one more turns it back.
    pub plays: u32,
    /// How long its model's shuffles last, s, left then right; `None` for a model without both, which holds no turn
    /// (`+0x12e0`).
    pub shuffles: Option<[f32; 2]>,
    /// Whether the model has both strafe poses (`+0x12ec`).
    pub strafe_poses: bool,
}

/// How far a unit's body is turned from its facing (unit `+0x12c8`), and, standing, how long it has been.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct BodyTurn {
    /// Radians, positive to the left of the facing.
    pub offset: f32,
    /// How long it has been more than [`HOLD_ANGLE`] off, s (`+0x12d8`).
    beyond: f32,
    /// What is left of the turn back, s (`+0x12d4`), and whether one is wanted (`+0x1310`).
    back: f32,
    turning: bool,
    /// The shuffle playing (the model's channel 7): `Some(true)` to the right.
    shuffle: Option<bool>,
    /// The last [`Stance::plays`].
    plays: u32,
}

/// 60° (`FUN_1405b5070`): a body turned further than this is turned back after [`HOLD_SECONDS`], one turned further
/// than 90° at once.
const HOLD_ANGLE: f32 = std::f32::consts::FRAC_PI_3;
const HOLD_SECONDS: f32 = 2.0;
/// The turn back of a unit that is ready, off the land or starting an action, with no sequence (`0x3e19999a`).
const QUICK_TURN: f32 = 0.15;
/// A turn smaller than this is none.
const NO_TURN: f32 = 1e-5;

impl BodyTurn {
    /// A frame of `dt` seconds in which the unit does not move with input and its facing turned by `faced`
    /// (`FUN_1405b5070`, then `FUN_14046cdc0`). The body stays where it was in the world until it is turned back.
    /// `idle`: the legs are in an idle state, neither dead, in the air nor landing. `on_land`: `SetMode` 0.
    /// False when the unit does not hold its turn: its body eases back to the facing.
    pub fn stand(&mut self, faced: f32, dt: f32, idle: bool, on_land: bool, stance: &Stance) -> bool {
        let acted = std::mem::replace(&mut self.plays, stance.plays) != stance.plays;
        let Some(shuffles) = stance.shuffles.filter(|_| !stance.casting) else {
            self.release();
            return false;
        };
        if acted && self.back == 0.0 && self.offset.abs() > NO_TURN {
            (self.back, self.turning, self.shuffle) = (QUICK_TURN, true, None);
        }
        if self.back > 0.0 {
            let left = (self.back - dt).max(0.0);
            if left <= NO_TURN {
                (self.offset, self.back) = (0.0, 0.0);
            } else {
                self.offset *= left / self.back;
                self.back = left;
            }
        }
        if self.back == 0.0 {
            self.offset = wrap(self.offset - faced);
        }
        self.beyond = if self.offset.abs() > HOLD_ANGLE { self.beyond + dt } else { 0.0 };

        if self.back == 0.0 {
            self.turning = false;
        }
        if self.offset.abs() > std::f32::consts::FRAC_PI_2 || self.beyond > HOLD_SECONDS {
            self.turning = true;
        }
        if self.offset.abs() < NO_TURN || !idle {
            self.turning = false;
        }
        if !self.turning {
            (self.shuffle, self.back) = (None, 0.0);
        } else if self.back == 0.0 {
            // A body to the left of the facing steps to the right.
            let right = self.offset >= 0.0;
            self.shuffle = (on_land && !stance.ready).then_some(right);
            self.back = self.shuffle.map_or(QUICK_TURN, |right| shuffles[usize::from(right)]);
        }
        true
    }

    /// The unit moves with input: nothing is held, and [`body_turn`] says where the body turns to.
    pub fn moves(&mut self, stance: &Stance) {
        self.plays = stance.plays;
        self.release();
    }

    fn release(&mut self) {
        (self.beyond, self.back, self.turning, self.shuffle) = (0.0, 0.0, false, None);
    }

    /// The shuffle that plays, `Some(true)` to the right.
    pub fn shuffle(&self) -> Option<bool> {
        self.shuffle
    }
}

fn wrap(angle: f32) -> f32 {
    use std::f32::consts::{PI, TAU};
    (angle + PI).rem_euclid(TAU) - PI
}

/// What a figure shows of its body's turn, over its sequences.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct TurnPose {
    /// How far the chest turns from the body, for [`look_pose`].
    pub twist: f32,
    /// [`diagonal_twist`].
    pub diagonal: f32,
    /// [`BodyTurn::shuffle`].
    pub shuffle: Option<bool>,
}

impl TurnPose {
    /// For a body turned by `turn`, with a [`diagonal_twist`] of `diagonal`, on a unit in `SetState` `state`. A player
    /// moving with input (0x2) has no twist, nor has any unit moving so in state 0x80 (`FUN_14046f1c0`).
    pub fn of(turn: &BodyTurn, diagonal: f32, state: u32, player: bool) -> TurnPose {
        let none = state & 0x2 != 0 && (player || state & 0x80 != 0);
        TurnPose { twist: if none { 0.0 } else { turn.offset + diagonal }, diagonal, shuffle: turn.shuffle }
    }
}

/// The pose that turns the chest back to the facing over a body turned `twist` from it, and its weight: a quarter
/// turn is the whole pose (`FUN_14046f1c0`, pose channel 1). A body to the left looks right.
///
/// The client's other pairs, for the seats of vehicles and mounts, are in `spec/rules/locomotion.md` §5.2.
pub fn look_pose(twist: f32) -> Option<(u16, f32)> {
    if twist.abs() <= NO_TURN {
        return None;
    }
    let pose = if twist > 0.0 { POSE_LOOK_RIGHT } else { POSE_LOOK_LEFT };
    Some((pose, (twist.abs() * std::f32::consts::FRAC_2_PI).min(1.0)))
}

/// The turn of the upper body back toward the facing (unit `+0x12f0`, ±45°, positive to the left) for a move of `m_x`
/// right and `m_z` ahead in the facing's frame, on a unit that could strafe: on a diagonal too far from sideways for
/// it, 0 straight ahead, straight back and strafing (`FUN_1405b5070`, `0x1405b7200..0x1405b7340`).
pub fn diagonal_twist(m_x: f32, m_z: f32) -> f32 {
    use std::f32::consts::FRAC_PI_4;
    let side = m_x.abs();
    // Within 26.6° of sideways it strafes, within 26.6° of straight it does not twist.
    let strafes = m_z >= -0.5 * side && m_z < 0.5 * side;
    if side <= 1e-5 || strafes || m_z.abs() >= 2.0 * side {
        return 0.0;
    }
    // Ahead the body turns toward the move and backing away from it: the twist undoes that.
    if (m_x > 0.0) == (m_z > 0.0) { FRAC_PI_4 } else { -FRAC_PI_4 }
}

/// The one-shot played going from `from` to `to`, and whether it plays again over a loop already playing (the
/// double jump's start over the jump loop). `pitch_3d` is the `0x80` state bit.
pub fn one_shot(from: Motion, to: Motion, pitch_3d: bool) -> Option<(u16, bool)> {
    match (from, to) {
        (Motion::Jump, Motion::DoubleJump) => Some((SEQ_DOUBLE_JUMP_START, true)),
        (f, Motion::DoubleJump) if !f.airborne() => Some((SEQ_DOUBLE_JUMP_START, false)),
        (f, Motion::Jump) if !f.airborne() => Some((SEQ_JUMP_START, false)),
        _ if pitch_3d => None,
        (Motion::Dash(_), Motion::Dash(_)) => None,
        (Motion::Dash(start), Motion::Idle) => dash_end(start, GEAR_IDLE).map(|id| (id, false)),
        (Motion::Dash(start), Motion::Move { gear, .. }) => dash_end(start, gear).map(|id| (id, false)),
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

/// The postures of 0x093C and the spawn's stat 12 (unit `+0x1b8`) a prop's model has states for: `AP_State0` to
/// `AP_State3`. A door is closed in the first and open in the second.
pub const POSTURE_STATE0: u32 = 3;
pub const POSTURE_STATE1: u32 = 4;

/// What a unit that stands plays in `posture` (`FUN_14046e720`), `None` for its plain stand: the postures with none of
/// their own (0, 12), an emote's (7), which goes by the emote, and a taxi's flight (13).
pub fn posture_idle(posture: u32) -> Option<u16> {
    Some(match posture {
        1 => 0x5bb,
        2 => 0x271,
        3 => 0x45e,
        4 => 0x460,
        5 => 0x462,
        6 => 0x1d8,
        8 => 0x680,
        9 => 0x4bd,
        10 => 0x336,
        11 => 0x1a0e,
        _ => return None,
    })
}

/// Whether `sequence` is one of the four states a prop rests in (`AP_State0_Idle` to `AP_State3_Idle`), which go round for
/// as long as they last whatever the model says: the only ones with bit 0x4 of `ModelSequence.flag`.
/// **PROVISIONAL**: what reads the bit was not found. The docking bay's screens say so: their pictures come and go within
/// a sequence the model does not loop, and the real client shows them for as long as one looks.
pub fn is_resting_state(sequence: u16) -> bool {
    matches!(sequence, 0x45e | 0x460 | 0x462 | 0x1a0e)
}

/// What it plays first as its posture goes from `from` to `to` while it stands, `None` where it goes over at once.
pub fn posture_change(from: u32, to: u32) -> Option<u16> {
    Some(match (from, to) {
        (1, 0) => 0x5bc,
        (2, 0) => 0x273,
        (6, 0) => 0x1d9,
        (10, 0) => 0x335,
        (0, 1) => 0x5bd,
        (2, 1) => 0x5bf,
        (0, 2) => 0x272,
        (1, 2) => 0x5be,
        (4, 3) => 0x458,
        (5, 3) => 0x45b,
        (11, 3) => 0x1a10,
        (3, 4) => 0x455,
        (5, 4) => 0x45c,
        (11, 4) => 0x1a11,
        (3, 5) => 0x456,
        (4, 5) => 0x459,
        (11, 5) => 0x1a12,
        (0, 6) => 0x1d7,
        (0 | 7, 10) => 0x333,
        (3, 11) => 0x1a0b,
        (4, 11) => 0x1a0c,
        (5, 11) => 0x1a0d,
        _ => return None,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_door_dissolves_and_stays_open() {
        assert_eq!(posture_idle(POSTURE_STATE0), Some(1118));
        assert_eq!(posture_change(POSTURE_STATE0, POSTURE_STATE1), Some(1109));
        assert_eq!(posture_idle(POSTURE_STATE1), Some(1120));
        assert_eq!(posture_change(POSTURE_STATE1, POSTURE_STATE0), Some(1112));
        assert_eq!((posture_idle(0), posture_change(3, 3)), (None, None));
        assert_eq!(posture_change(0, 3), None, "a unit with no state before takes the new one at once");
    }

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
    fn a_ready_unit_plays_the_combat_sequences() {
        let moves = [150, 152, 153, 154, 282, 159, 266, 7852, 7805, 7544, 167].map(ready_sequence);
        assert_eq!(moves, [151, 7669, 7671, 7672, 7670, 160, 7673, 7673, 7833, 7544, 167]);
        assert_eq!([1589, 7851, 5614].map(ready_one_shot), [None; 3]);
        assert_eq!([159, 166].map(ready_one_shot), [Some(160), Some(166)]);
    }

    #[test]
    fn creature_cut_offs_match_the_spec_table() {
        let s = gear_speeds(3.0, 10.0);
        assert_eq!(gear(&s, 0.0, 6.4), 3);
        assert_eq!(gear(&s, 0.0, 6.6), 4);
        assert_eq!(gear(&s, 0.0, 13.8), 5);
    }

    #[test]
    fn a_dash_or_a_roll_comes_before_the_gear_and_ends_by_it() {
        let s = gear_speeds(PLAYER_LAND_SPEEDS.0, PLAYER_LAND_SPEEDS.1);
        let of = |state| Motion::of(state, &s, 0.0, 18.0, None);
        assert_eq!([0x1102, 0x2102, 0x8102, 0x10102].map(of), [7423, 7427, 6652, 6646].map(Motion::Dash));
        // Held by the knockdown it breaks, a unit rolls without the moving bit; the wait after it is no motion.
        assert_eq!((of(0x8100), of(0x20100)), (Motion::Dash(6652), Motion::Idle));
        assert_eq!(Motion::Dash(7423).sequences(), [7423, 150]);
        let run = |gear| Motion::Move { gear, strafe: None };
        let ends = |start| [Motion::Idle, run(4), run(3), run(0)].map(|to| {
            one_shot(Motion::Dash(start), to, false).map_or(0, |(id, _)| id)
        });
        assert_eq!(ends(7423), [7424, 7426, 0, 0]);
        assert_eq!(ends(7427), [7428, 0, 0, 7430]);
        assert_eq!((ends(6652), ends(6646)), ([6653, 0, 0, 0], [6649, 0, 0, 0]));
        assert_eq!([7424, 7426, 7428, 7430, 6653].map(ready_sequence), [7425, 7674, 7429, 7675, 6653]);
        assert_eq!([7423, 7427, 6652, 6646, 7426, 7424].map(crate::spell_visual::locomotion_class), [43, 43, 43, 43, 2, 1]);
    }

    #[test]
    fn jumps_and_landings_play_their_one_shots() {
        let s = gear_speeds(PLAYER_LAND_SPEEDS.0, PLAYER_LAND_SPEEDS.1);
        let run = Motion::of(0x102, &s, 0.0, 8.0, None);
        assert_eq!(run, Motion::Move { gear: 4, strafe: None });
        assert_eq!(Motion::of(0x854, &s, 0.0, 8.0, None), Motion::DoubleJump);
        assert_eq!(Motion::of(0x54, &s, 0.0, 8.0, None), Motion::Jump);
        assert_eq!(Motion::of(0x100, &s, 0.0, 0.0, None), Motion::Idle);
        assert_eq!(one_shot(Motion::Idle, run, false), Some((SEQ_RUN_START, false)));
        assert_eq!(one_shot(run, Motion::Jump, false), Some((SEQ_JUMP_START, false)));
        assert_eq!(one_shot(Motion::Jump, Motion::DoubleJump, false), Some((SEQ_DOUBLE_JUMP_START, true)));
        assert_eq!(one_shot(Motion::DoubleJump, run, false), Some((SEQ_JUMP_LAND_RUN, false)));
        assert_eq!(one_shot(Motion::Jump, Motion::Idle, false), Some((SEQ_JUMP_LAND, false)));
        assert_eq!(one_shot(Motion::Jump, Motion::Idle, true), None);
        assert_eq!(one_shot(run, Motion::Idle, false), None);
        assert_eq!(Motion::of(0x102, &s, 0.0, 8.0, Some(false)).sequences(), [SEQ_STRAFE_LEFT, SEQ_RUN]);
    }

    const HUMAN: Stance =
        Stance { ready: false, casting: false, plays: 0, shuffles: Some([0.5, 0.6]), strafe_poses: true };

    /// Stand for `seconds` at 100 frames a second, turning at `rate` radians a second.
    fn stand(turn: &mut BodyTurn, seconds: f32, rate: f32, stance: &Stance) {
        for _ in 0..(seconds * 100.0).round() as u32 {
            assert!(turn.stand(rate * 0.01, 0.01, true, true, stance));
        }
    }

    #[test]
    fn a_standing_body_stays_where_it_was_as_the_facing_turns() {
        let mut turn = BodyTurn::default();
        // The facing goes 50° to the left: the body is as far to its right, for as long as it likes.
        stand(&mut turn, 1.0, 50.0f32.to_radians(), &HUMAN);
        stand(&mut turn, 10.0, 0.0, &HUMAN);
        assert!((turn.offset + 50.0f32.to_radians()).abs() < 1e-3 && turn.shuffle().is_none(), "{turn:?}");
        // And back.
        stand(&mut turn, 1.0, -50.0f32.to_radians(), &HUMAN);
        assert!(turn.offset.abs() < 1e-3);
        // Across the wrap of the facing's own angle nothing jumps.
        assert!(turn.stand(0.1 - std::f32::consts::TAU, 0.01, true, true, &HUMAN));
        assert!((turn.offset + 0.1).abs() < 1e-3, "{turn:?}");
    }

    #[test]
    fn past_a_quarter_turn_the_feet_shuffle_round() {
        let mut turn = BodyTurn::default();
        stand(&mut turn, 0.89, 100.0f32.to_radians(), &HUMAN);
        assert_eq!(turn.shuffle(), None);
        // The body is left behind to the right of the facing: it steps to the left, over that sequence's length.
        stand(&mut turn, 0.02, 100.0f32.to_radians(), &HUMAN);
        assert_eq!(turn.shuffle(), Some(false));
        let from = turn.offset;
        stand(&mut turn, 0.25, 0.0, &HUMAN);
        assert!((turn.offset / from - 0.5).abs() < 0.05, "{turn:?}");
        stand(&mut turn, 0.26, 0.0, &HUMAN);
        assert_eq!((turn.offset, turn.shuffle()), (0.0, None));
        // The other way it steps to the right.
        stand(&mut turn, 0.92, -100.0f32.to_radians(), &HUMAN);
        assert_eq!(turn.shuffle(), Some(true));
    }

    #[test]
    fn past_sixty_degrees_it_waits_two_seconds() {
        let mut turn = BodyTurn::default();
        stand(&mut turn, 1.0, 70.0f32.to_radians(), &HUMAN);
        stand(&mut turn, 1.8, 0.0, &HUMAN);
        assert_eq!(turn.shuffle(), None);
        stand(&mut turn, 0.2, 0.0, &HUMAN);
        assert_eq!(turn.shuffle(), Some(false));
    }

    #[test]
    fn ready_swimming_or_acting_it_turns_back_at_once_without_a_shuffle() {
        let quarter = |stance: &Stance, on_land| {
            let mut turn = BodyTurn { offset: 1.5, ..Default::default() };
            assert!(turn.stand(-0.1, 0.01, true, on_land, stance));
            assert_eq!((turn.shuffle(), turn.back), (None, QUICK_TURN));
        };
        quarter(&Stance { ready: true, ..HUMAN }, true);
        quarter(&HUMAN, false);
        // An action turns back a body that is off at all.
        let mut turn = BodyTurn { offset: 0.3, ..Default::default() };
        let acted = Stance { plays: 1, ..HUMAN };
        stand(&mut turn, 0.05, 0.0, &acted);
        assert!((turn.offset - 0.2).abs() < 0.01, "{turn:?}");
        stand(&mut turn, 0.11, 0.0, &acted);
        assert_eq!(turn.offset, 0.0);
    }

    #[test]
    fn a_turn_back_ends_with_the_idle_state_and_nothing_is_held_without_shuffles_or_in_a_cast() {
        let mut turn = BodyTurn { offset: 1.6, ..Default::default() };
        assert!(turn.stand(0.0, 0.01, true, true, &HUMAN) && turn.shuffle().is_some());
        // In the air the turn is still held, but not turned back.
        assert!(turn.stand(0.0, 0.01, false, true, &HUMAN) && turn.shuffle().is_none());
        let held = turn.offset;
        assert!(turn.stand(0.0, 0.01, false, true, &HUMAN) && turn.offset == held);
        assert!(!turn.stand(0.0, 0.01, true, true, &Stance { shuffles: None, ..HUMAN }));
        assert!(!turn.stand(0.0, 0.01, true, true, &Stance { casting: true, ..HUMAN }));
        turn.moves(&HUMAN);
        assert_eq!((turn.offset, turn.shuffle()), (held, None));
    }

    #[test]
    fn the_chest_looks_back_to_the_facing() {
        use std::f32::consts::{FRAC_PI_2, FRAC_PI_4};
        assert_eq!(look_pose(0.0), None);
        assert_eq!(look_pose(FRAC_PI_4), Some((POSE_LOOK_RIGHT, 0.5)));
        assert_eq!(look_pose(-FRAC_PI_2), Some((POSE_LOOK_LEFT, 1.0)));
        assert_eq!(look_pose(3.0), Some((POSE_LOOK_RIGHT, 1.0)));
        let turn = BodyTurn { offset: 0.5, ..Default::default() };
        let twist = |state, player| TurnPose::of(&turn, 0.0, state, player).twist;
        assert_eq!([twist(0x101, true), twist(0x102, true), twist(0x102, false), twist(0x182, false)], [0.5, 0.0, 0.5, 0.0]);
    }

    #[test]
    fn a_diagonal_turns_the_chest_back_by_what_the_body_turned() {
        for (x, z) in [(5.0, 5.0), (-5.0, 5.0), (5.0, -5.0), (-5.0, -5.0)] {
            let (turn, strafe) = body_turn(x, z, true);
            assert!(strafe.is_none() && (turn + diagonal_twist(x, z)).abs() < 1e-4, "{x} {z}");
        }
        for (x, z) in [(0.0, 5.0), (0.0, -5.0), (5.0, 1.0), (-5.0, -1.0), (1.0, 5.0)] {
            assert_eq!(diagonal_twist(x, z), 0.0, "{x} {z}");
        }
    }

    #[test]
    fn diagonals_turn_the_body_and_sideways_strafes() {
        use std::f32::consts::{FRAC_PI_4, PI};
        let near = |a: f32, b: f32| (a - b).abs() < 1e-4;
        // Forward and right at 45°: no strafe, the body turned right (negative) by 45°.
        let (turn, strafe) = body_turn(5.0, 5.0, true);
        assert!(near(turn, -FRAC_PI_4) && strafe.is_none(), "{turn} {strafe:?}");
        // Backward and left at 45° (135° from the facing): the body backs along it, turned right by 45°.
        let (turn, strafe) = body_turn(-5.0, -5.0, true);
        assert!(near(turn, -FRAC_PI_4) && strafe.is_none(), "{turn} {strafe:?}");
        // Sideways and a little forward: a strafe, the body turned by the deviation.
        let (turn, strafe) = body_turn(8.0, 2.0, true);
        assert!(near(turn, (2.0f32).atan2(8.0)) && strafe == Some(true), "{turn} {strafe:?}");
        let (turn, strafe) = body_turn(-8.0, 0.0, true);
        assert!(near(turn, 0.0) && strafe == Some(false), "{turn} {strafe:?}");
        // A model with no strafes, or a unit not ready to fight, faces the move.
        assert!(near(body_turn(-8.0, 0.0, false).0, PI / 2.0));
        assert_eq!(body_turn(0.0, 0.0, true), (0.0, None));
    }
}
