//! When a unit's weapon is drawn (`spec/rules/spell-animation.md` §4.1 and §4.2).
//!
//! The unit has six reasons to keep its weapon sheathed, a bit each, and the weapon is sheathed while all six hold. A
//! change moves each of the two models, and that hand's pose with it, some time later. Here are the bits, the timers
//! and the moves; [`super::actions`] plays the sequences and the hands, and the scene hangs the models.

use openstar_lua::openstar_rules::locomotion::SHEATHE_DELAY_MS;
use openstar_lua::openstar_rules::spell_visual::LEGS_CLASSES;

use super::actions::ActionClip;
use super::{Animator, BonePriorities};

/// All six bits: sheathed.
const SHEATHED: u8 = 0x3f;
/// The server's word (stat 15), and what puts the weapon away at once.
const SERVER: u8 = 0x1;
const COMBAT: u8 = 0x2;
/// The action channels', the unit's own (4) and the one others' spells use (5).
pub(super) const CHANNELS: [u8; 2] = [0x4, 0x10];
/// Clear while the unit is in stealth or going into it: its weapon is drawn (`FUN_14047dcf0`).
const STEALTH: u8 = 0x20;
// 0x8, the stand state's, is not fed: it holds what the server's word or the start left there.

/// How long after a unit begins to draw the models move, without a sequence that says (`0x96`).
const DRAW_DELAY_MS: f32 = 150.0;

/// `Default_Sheath`, `Default_Unsheath` and `Default_Unsheath_Combat`, each played as the weapon has it
/// (`ModelSequenceByWeapon.tbl`).
pub const SEQUENCES: [u16; 3] = [6708, 6709, 6710];

/// [`SEQUENCES`] for one weapon class, each and the other weapon's it falls back to (0 for none).
pub type WeaponSequences = [[u16; 2]; 3];

/// The `ModelBonePriority` classes of a hand's pose, left then right, and of those sequences: params `[4]` of the
/// client's plays (5 and 6 in `FUN_140471ef0`, `0x21` in `FUN_140470650`).
pub(super) const HAND_CLASSES: [u32; 2] = [5, 6];
pub(super) const SHEATH_CLASS: u32 = 33;

/// The model events at which a sheathing sequence puts a model away: `Sheath_Lf`, `Sheath_Rt`, `Sheath_Shield`.
const EVENT_LEFT: u32 = 55;
const EVENT_RIGHT: u32 = 56;
const EVENT_SHIELD: u32 = 57;

/// What decides whether a unit's weapon is drawn, as its state is now.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct WeaponUse {
    /// [`crate::costume::weapon_class`].
    pub class: u32,
    /// [`SEQUENCES`] as that weapon has them.
    pub sequences: WeaponSequences,
    /// What the server last said of it (stat 15), and how many times it did.
    pub sheathed: Option<bool>,
    pub told: u32,
    pub in_combat: bool,
    pub stealthed: bool,
    /// The unit's stand state (`+0x1b8`), 0 standing.
    pub posture: u32,
}

/// The sequence a hand holds while the weapon of `class` is drawn, left then right (`FUN_140471ef0`), 0 for none.
fn hand_sequences(class: u32) -> [u16; 2] {
    match class {
        1..=3 => [0, 164],      // Default_HandsClosed
        4 => [0, 1125],         // Default_Hands2HGun
        5 => [1124, 1124],      // Default_HandsPistols
        7 => [7524, 7524],      // Default_HandsShockPaddles
        _ => [0, 0],
    }
}

/// Whether a weapon of `class` is never drawn: none (0), 8 and the Psyblade (9).
fn never_drawn(class: u32) -> bool {
    matches!(class, 0 | 8 | 9)
}

/// The mask applied for the one the reasons make.
fn applied(class: u32, wanted: u8) -> u8 {
    if never_drawn(class) { SHEATHED } else { wanted }
}

/// A sequence that draws or sheathes, and when in it the left and the right model move, ms.
#[derive(Debug, Clone, Copy)]
struct SheathClip {
    clip: ActionClip,
    moves: [f32; 2],
}

/// When a sheathing sequence of `length` ms moves the left and the right model, from the times of its events
/// `Sheath_Lf`, `Sheath_Rt` and `Sheath_Shield`: a missing right one is half its length, a missing left one the right.
fn sheathe_moves(length: f32, [left, right, shield]: [Option<f32>; 3]) -> [f32; 2] {
    let right = right.unwrap_or((length / 2.0).floor());
    let left = left.into_iter().chain(shield).reduce(f32::min).unwrap_or(right);
    [left.min(length), right.min(length)]
}

/// A unit's weapon: which of its models are sheathed, and what may change that.
#[derive(Debug, Clone)]
pub(super) struct Weapon {
    /// The reasons to keep it sheathed (unit `+0x142c`), and the ones applied (`+0x1428`).
    wanted: u8,
    applied: u8,
    /// When each action channel's bit is set again (`+0x1398`, `+0x13e0`).
    timers: [Option<f32>; 2],
    /// When the left and the right model move, and whether to their sheathed points (`+0x1430`, `+0x1478`).
    moves: [Option<(f32, bool)>; 2],
    /// Whether the left and the right model are at their sheathed points (the costume's `+0xc44`).
    sheathed: [bool; 2],
    /// The state last told, `None` before the first.
    last: Option<WeaponUse>,
    /// What its model plays to sheathe, to draw and to draw in combat, and in each hand while drawn.
    clips: [Option<SheathClip>; 3],
    hands: [Option<ActionClip>; 2],
    fitted: bool,
}

impl Default for Weapon {
    /// Sheathed, until the unit's state is told.
    fn default() -> Weapon {
        Weapon {
            wanted: SHEATHED,
            applied: SHEATHED,
            timers: [None; 2],
            moves: [None; 2],
            sheathed: [true; 2],
            last: None,
            clips: [None; 3],
            hands: [None; 2],
            fitted: false,
        }
    }
}

impl Weapon {
    /// Whether the left and the right model are at their sheathed points.
    pub(super) fn sheathed(&self) -> [bool; 2] {
        self.sheathed
    }

    /// Put both models at their sheathed or their drawn points at once, whatever the unit does (the costume's vtable
    /// `+0xa8` with mask 3, as `FUN_14004b2b0` calls it).
    pub(super) fn put(&mut self, sheathed: bool) {
        (self.sheathed, self.moves) = ([sheathed; 2], [None; 2]);
    }

    /// What each hand holds, left then right.
    pub(super) fn hands(&self) -> [Option<ActionClip>; 2] {
        [0, 1].map(|side| self.hands[side].filter(|_| !self.sheathed[side]))
    }

    /// Whether an action channel's bit is clear: an action holds the unit ready to fight, or did until
    /// [`SHEATHE_DELAY_MS`] ago.
    pub(super) fn ready(&self, now_ms: f32) -> bool {
        (0..2).any(|c| self.wanted & CHANNELS[c] == 0 && self.timers[c].is_none_or(|until| now_ms < until))
    }

    /// What the key that draws and sheathes (`ToggleWeapons`) asks for now: to sheathe, or to draw, which is all a weapon
    /// never drawn gets; `None` while an action, or stealth, holds the weapon out (`FUN_1404da9d0`). An action over that
    /// only waits for its hold to end does not.
    ///
    /// **PROVISIONAL**: an emote (bit 8, not fed) does not hold it.
    pub(super) fn toggled(&self) -> Option<bool> {
        let held = (0..2).any(|c| self.wanted & CHANNELS[c] == 0 && self.timers[c].is_none());
        let sheathe = self.applied != SHEATHED;
        (!sheathe || !held && self.wanted & STEALTH != 0).then_some(sheathe)
    }

    /// An action channel takes a sequence that draws the weapon, or (`draws` false) leaves it: then the bit is set
    /// after [`SHEATHE_DELAY_MS`], or at once with `now` (`FUN_140470b80`, `FUN_140471230`). The sequence this makes the unit
    /// play, as [`Weapon::advance`] and [`Weapon::tell`] give theirs.
    pub(super) fn action(&mut self, channel: usize, draws: bool, now: bool, now_ms: f32) -> Option<ActionClip> {
        let bit = CHANNELS[channel];
        if draws || now {
            self.timers[channel] = None;
            let (set, clear) = if draws { (0, bit) } else { (bit | SERVER, 0) };
            return self.change(set, clear, now, now_ms);
        }
        self.empty(channel, now_ms);
        None
    }

    /// The channel is empty: its bit is set in a while.
    pub(super) fn empty(&mut self, channel: usize, now_ms: f32) {
        if self.wanted & CHANNELS[channel] == 0 {
            self.timers[channel] = Some(now_ms + SHEATHE_DELAY_MS);
        }
    }

    /// Set and clear reasons, and move the models if that sheathes or draws the weapon. With `now` no sequence
    /// plays: sheathed, the models are put away at once.
    fn change(&mut self, set: u8, clear: u8, now: bool, now_ms: f32) -> Option<ActionClip> {
        let state = self.last.unwrap_or_default();
        self.wanted = self.wanted & !clear | set;
        let to = applied(state.class, self.wanted);
        let from = std::mem::replace(&mut self.applied, to);
        if from == to {
            return None;
        }
        for (timer, bit) in self.timers.iter_mut().zip(CHANNELS) {
            if self.wanted & bit != 0 {
                *timer = None;
            }
        }
        let plays = !now && !never_drawn(state.class) && state.posture == 0;
        if to == SHEATHED {
            let sequence = self.clips[0].filter(|_| plays);
            match sequence {
                Some(s) => self.moves = s.moves.map(|at| Some((now_ms + at, true))),
                None => (self.moves, self.sheathed) = ([None; 2], [true; 2]),
            }
            return sequence.map(|s| s.clip);
        }
        if from == SHEATHED {
            let sequence = self.clips[1 + usize::from(state.in_combat)].filter(|_| plays);
            let moves = sequence.map_or([DRAW_DELAY_MS; 2], |s| s.moves);
            self.moves = moves.map(|at| Some((now_ms + at, false)));
            return sequence.map(|s| s.clip);
        }
        None
    }

    /// Hang the models of a new costume at once where the mask has them (`FUN_1404718e0` with `now` and `force`).
    fn hang(&mut self) {
        self.applied = applied(self.last.unwrap_or_default().class, self.wanted);
        (self.moves, self.sheathed) = ([None; 2], [self.applied == SHEATHED; 2]);
    }

    /// The unit's state is `now`.
    pub(super) fn tell(&mut self, now: &WeaponUse, now_ms: f32) -> Option<ActionClip> {
        let Some(was) = self.last.replace(*now) else {
            // Registered: the constructor's masks (`FUN_140454380`: `+0x142c` 0) or what stat 15 made of them
            // (`FUN_140458140`), less what an action already cleared. The models are hung at once (`FUN_1404718e0`).
            let start = match now.sheathed {
                Some(true) => SHEATHED,
                Some(false) => SHEATHED & !SERVER,
                None => 0,
            };
            self.wanted &= start;
            if now.in_combat {
                self.wanted &= !COMBAT;
            }
            if now.stealthed {
                self.wanted &= !STEALTH;
            }
            self.hang();
            return None;
        };
        let mut plays = None;
        if now.class != was.class {
            self.hang();
        }
        if now.told != was.told {
            let (set, clear) = if now.sheathed == Some(true) { (SHEATHED, 0) } else { (0, SERVER) };
            plays = self.change(set, clear, false, now_ms).or(plays);
        }
        if now.stealthed != was.stealthed {
            let (set, clear) = if now.stealthed { (0, STEALTH) } else { (STEALTH, 0) };
            plays = self.change(set, clear, false, now_ms).or(plays);
        }
        if now.in_combat != was.in_combat {
            // `FUN_14045c500`: entering combat draws without a sequence.
            let (set, clear) = if now.in_combat { (0, COMBAT) } else { (COMBAT, 0) };
            plays = self.change(set, clear, now.in_combat, now_ms).or(plays);
        }
        plays
    }

    /// Set the bits whose time has come, and move the models whose time has.
    pub(super) fn advance(&mut self, now_ms: f32) -> Option<ActionClip> {
        let mut plays = None;
        for channel in 0..2 {
            if self.timers[channel].is_some_and(|until| now_ms >= until) {
                self.timers[channel] = None;
                plays = self.change(CHANNELS[channel], 0, false, now_ms).or(plays);
            }
        }
        for side in 0..2 {
            if let Some((_, sheathed)) = self.moves[side].filter(|&(at, _)| now_ms >= at) {
                self.sheathed[side] = sheathed;
                self.moves[side] = None;
                log::debug!("{} weapon {}", ["left", "right"][side], if sheathed { "sheathed" } else { "drawn" });
            }
        }
        plays
    }

    /// For the unit in another figure: the same reasons, to be fitted to the new model.
    pub(super) fn refit(&self) -> Weapon {
        let mut weapon = Weapon { clips: [None; 3], hands: [None; 2], fitted: false, ..self.clone() };
        weapon.hang();
        weapon
    }
}

impl Animator {
    /// Tell the unit's weapon its state, once a frame.
    pub(super) fn tell_weapon(&mut self, state: &WeaponUse, now_ms: f32, table: &BonePriorities) {
        let weapon = &self.actions.weapon;
        let same = weapon.last.is_some_and(|l| (l.class, l.sequences) == (state.class, state.sequences));
        if !(same && weapon.fitted && self.priorities.contains_key(&SHEATH_CLASS)) {
            self.prioritise(LEGS_CLASSES.into_iter().chain([SHEATH_CLASS]).chain(HAND_CLASSES), table);
            self.fit_weapon(state);
        }
        self.actions.tell_weapon(state, now_ms);
    }

    /// Find what the model plays for `state`'s weapon. What it lacks is not played (vtable `+0x198`).
    fn fit_weapon(&mut self, state: &WeaponUse) {
        let find = |id: u16, class| {
            let animation = *self.variant(id, 0).filter(|_| id != 0)?;
            Some(ActionClip { animation, class, flags: 0 })
        };
        let hands = hand_sequences(state.class);
        let hands = [0, 1].map(|side| find(hands[side], HAND_CLASSES[side]));
        let [sheathe, draw, draw_combat] = state.sequences.map(|ids| {
            let clip = ids.into_iter().find_map(|id| find(id, SHEATH_CLASS))?;
            let a = clip.animation;
            Some((clip, a.end_ms.saturating_sub(a.start_ms) as f32))
        });
        let sheathe = sheathe.map(|(clip, length)| {
            let event = |event| self.event_time(&[clip.animation.sequence_id], event, 0);
            SheathClip { clip, moves: sheathe_moves(length, [EVENT_LEFT, EVENT_RIGHT, EVENT_SHIELD].map(event)) }
        });
        let draws = [draw, draw_combat].map(|found| {
            found.map(|(clip, length)| SheathClip { clip, moves: [(clip.animation.blend_ms as f32).min(length); 2] })
        });
        let weapon = &mut self.actions.weapon;
        weapon.clips = [sheathe, draws[0], draws[1]];
        weapon.hands = hands;
        weapon.fitted = true;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use openstar_vfs::m3::Animation;

    const SWORD: WeaponUse = WeaponUse {
        class: 2, sequences: [[645, 0], [651, 0], [650, 0]], sheathed: Some(true), told: 1, in_combat: false, stealthed: false,
        posture: 0,
    };

    /// A weapon told `state`, whose model has a sheathing sequence (left at 500 ms, right at 800) and one to draw
    /// (33 ms), if `sequences`.
    fn weapon(state: WeaponUse, sequences: bool) -> Weapon {
        let clip = |sequence_id| ActionClip {
            animation: Animation { sequence_id, end_ms: 1300, ..Default::default() }, class: SHEATH_CLASS, flags: 0,
        };
        let mut w = Weapon::default();
        if sequences {
            w.clips = [
                Some(SheathClip { clip: clip(645), moves: [500.0, 800.0] }),
                Some(SheathClip { clip: clip(651), moves: [33.0; 2] }),
                None,
            ];
        }
        assert!(w.tell(&state, 0.0).is_none());
        w
    }

    fn id(clip: Option<ActionClip>) -> u16 {
        clip.map_or(0, |c| c.animation.sequence_id)
    }

    #[test]
    fn some_weapons_are_never_drawn() {
        for class in 0..=10 {
            let never = [0, 8, 9].contains(&class);
            assert_eq!([0, 0x3d, 0x3f].map(|m| applied(class, m)), if never { [0x3f; 3] } else { [0, 0x3d, 0x3f] });
        }
        // An Esper in combat, and casting: ready to fight, the Psyblade on the back.
        let mut w = weapon(WeaponUse { class: 9, ..SWORD }, true);
        assert!(w.tell(&WeaponUse { class: 9, in_combat: true, ..SWORD }, 10.0).is_none());
        assert!(w.action(0, true, false, 20.0).is_none());
        w.advance(5000.0);
        assert_eq!((w.sheathed(), w.ready(5000.0)), ([true; 2], true));
        // The time after the action still runs.
        w.empty(0, 5000.0);
        w.advance(7000.0);
        assert!(!w.ready(7000.0) && w.timers == [None; 2]);
    }

    #[test]
    fn combat_draws_after_a_moment_and_its_end_sheathes() {
        let mut w = weapon(SWORD, false);
        assert_eq!(w.sheathed(), [true; 2]);
        let fight = WeaponUse { in_combat: true, ..SWORD };
        w.tell(&fight, 1000.0);
        w.advance(1149.0);
        assert_eq!(w.sheathed(), [true; 2]);
        w.advance(1150.0);
        assert_eq!(w.sheathed(), [false; 2]);
        // Without a sequence it goes at once.
        w.tell(&SWORD, 2000.0);
        assert_eq!(w.sheathed(), [true; 2]);
        // Out of combat again before the models moved, they never do.
        w.tell(&fight, 3000.0);
        w.tell(&SWORD, 3100.0);
        w.advance(3200.0);
        assert_eq!(w.sheathed(), [true; 2]);
    }

    #[test]
    fn an_action_draws_until_two_seconds_after_it() {
        let mut w = weapon(SWORD, true);
        assert_eq!(id(w.action(0, true, false, 0.0)), 651);
        w.advance(32.0);
        assert_eq!(w.sheathed(), [true; 2]);
        w.advance(33.0);
        assert_eq!(w.sheathed(), [false; 2]);
        w.empty(0, 1000.0);
        assert!(w.advance(2999.0).is_none());
        // The sheathing sequence puts each model away at its own time.
        assert_eq!(id(w.advance(3000.0)), 645);
        assert_eq!(w.sheathed(), [false; 2]);
        w.advance(3500.0);
        assert_eq!(w.sheathed(), [true, false]);
        w.advance(3800.0);
        assert_eq!(w.sheathed(), [true; 2]);
        // Drawn again before that, they stay in the hands.
        w.action(0, true, false, 4000.0);
        w.empty(0, 4100.0);
        w.advance(4100.0);
        w.advance(6100.0);
        assert_eq!(id(w.action(1, true, false, 6200.0)), 651);
        w.advance(9000.0);
        assert_eq!(w.sheathed(), [false; 2]);
    }

    #[test]
    fn every_reason_must_hold() {
        let mut w = weapon(SWORD, false);
        let fight = WeaponUse { in_combat: true, ..SWORD };
        w.tell(&fight, 0.0);
        w.action(0, true, false, 100.0);
        w.action(1, true, false, 100.0);
        w.advance(200.0);
        // Out of combat, one channel after the other empties.
        w.tell(&SWORD, 300.0);
        w.empty(0, 300.0);
        w.empty(1, 800.0);
        w.advance(2300.0);
        assert_eq!((w.sheathed(), w.wanted), ([false; 2], 0x2f));
        w.advance(2800.0);
        assert_eq!((w.sheathed(), w.wanted), ([true; 2], 0x3f));
        // Stealth draws it, and leaving stealth sheathes it.
        w.tell(&WeaponUse { stealthed: true, ..SWORD }, 3000.0);
        w.advance(3150.0);
        assert_eq!((w.sheathed(), w.wanted), ([false; 2], 0x1f));
        w.tell(&SWORD, 4000.0);
        assert_eq!(w.sheathed(), [true; 2]);
    }

    #[test]
    fn a_sequence_may_put_it_away_at_once() {
        let mut w = weapon(SWORD, true);
        w.action(0, true, false, 0.0);
        w.advance(100.0);
        assert!(w.action(0, false, true, 200.0).is_none());
        assert_eq!((w.sheathed(), w.ready(200.0)), ([true; 2], false));
    }

    #[test]
    fn the_server_sheathes_and_draws_it() {
        // Never told, the client's masks start clear: drawn, and ready.
        let w = weapon(WeaponUse { sheathed: None, told: 0, ..SWORD }, false);
        assert_eq!((w.sheathed(), w.ready(0.0)), ([false; 2], true));
        let mut w = weapon(SWORD, false);
        let told = |told, sheathed| WeaponUse { told, sheathed: Some(sheathed), ..SWORD };
        w.tell(&told(2, false), 100.0);
        w.advance(250.0);
        assert_eq!((w.sheathed(), w.wanted), ([false; 2], 0x3e));
        // A unit registered with 0 has that bit clear alone, and is not ready.
        let w = weapon(told(1, false), false);
        assert_eq!((w.sheathed(), w.wanted, w.ready(0.0)), ([false; 2], 0x3e, false));
        let mut w = weapon(SWORD, false);
        w.tell(&told(2, false), 100.0);
        w.advance(250.0);
        // It sheathes even in combat; the next fight draws it.
        w.tell(&WeaponUse { in_combat: true, ..told(2, false) }, 300.0);
        w.tell(&WeaponUse { in_combat: true, ..told(3, true) }, 400.0);
        assert_eq!((w.sheathed(), w.wanted), ([true; 2], 0x3f));
        w.tell(&told(3, true), 500.0);
        w.tell(&WeaponUse { in_combat: true, ..told(3, true) }, 600.0);
        w.advance(750.0);
        assert_eq!(w.sheathed(), [false; 2]);
    }

    #[test]
    fn another_weapon_is_hung_at_once() {
        let mut w = weapon(SWORD, true);
        let fight = WeaponUse { in_combat: true, ..SWORD };
        w.tell(&fight, 0.0);
        w.advance(150.0);
        // A Psyblade in its place goes on the back, a sword again in the hand, and so in another figure.
        assert!(w.tell(&WeaponUse { class: 9, ..fight }, 200.0).is_none());
        assert_eq!(w.sheathed(), [true; 2]);
        assert!(w.tell(&fight, 300.0).is_none());
        assert_eq!(w.sheathed(), [false; 2]);
        assert_eq!(w.refit().sheathed(), [false; 2]);
    }

    #[test]
    fn a_unit_not_standing_plays_no_sequence() {
        let mut w = weapon(WeaponUse { posture: 1, ..SWORD }, true);
        assert!(w.action(0, true, false, 0.0).is_none());
        w.advance(149.0);
        assert_eq!(w.sheathed(), [true; 2]);
        w.advance(150.0);
        assert_eq!(w.sheathed(), [false; 2]);
        w.empty(0, 200.0);
        assert!(w.advance(2200.0).is_none());
        assert_eq!(w.sheathed(), [true; 2]);
    }

    #[test]
    fn the_models_go_at_the_sheathing_sequences_events() {
        // Pistols (1130 on the human male), and a sword's (645), which has the right one only.
        assert_eq!(sheathe_moves(2000.0, [Some(1433.0), Some(1400.0), None]), [1433.0, 1400.0]);
        assert_eq!(sheathe_moves(1300.0, [None, Some(800.0), None]), [800.0, 800.0]);
        // The left one goes with the shield if that comes first; none at all is half way.
        assert_eq!(sheathe_moves(1000.0, [Some(600.0), Some(700.0), Some(400.0)]), [400.0, 700.0]);
        assert_eq!(sheathe_moves(1001.0, [None; 3]), [500.0, 500.0]);
    }

    #[test]
    fn hands_close_on_the_weapon_drawn() {
        assert_eq!([1, 2, 3, 4].map(hand_sequences), [[0, 164], [0, 164], [0, 164], [0, 1125]]);
        assert_eq!([5, 7].map(hand_sequences), [[1124; 2], [7524; 2]]);
        assert_eq!([0, 6, 8, 9, 10].map(hand_sequences), [[0; 2]; 5]);
    }

    #[test]
    fn the_key_sheathes_and_draws_but_not_during_an_action() {
        let mut w = weapon(SWORD, false);
        w.tell(&SWORD, 0.0);
        assert_eq!(w.toggled(), Some(false));
        // What the key does itself, before the server says so too.
        w.tell(&WeaponUse { sheathed: Some(false), told: 2, ..SWORD }, 10.0);
        assert_eq!(w.toggled(), Some(true));
        w.action(0, true, false, 20.0);
        assert_eq!(w.toggled(), None);
        w.action(0, false, false, 30.0);
        assert_eq!(w.toggled(), Some(true), "the action is over, its hold is not");
        w.tell(&WeaponUse { sheathed: Some(false), told: 2, stealthed: true, ..SWORD }, 40.0);
        assert_eq!(w.toggled(), None);
        // A Psyblade is always asked to be drawn.
        let mut blade = weapon(WeaponUse { class: 9, ..SWORD }, false);
        blade.tell(&WeaponUse { class: 9, sheathed: Some(false), ..SWORD }, 0.0);
        assert_eq!(blade.toggled(), Some(false));
    }
}
