//! The ability queue: whether a cast may be asked for while a timer still holds it back
//! (`spec/rules/ability-queue.md`).
//!
//! The client keeps no queue. Its cast check (`FUN_1403afb10`, with the cooldowns in `FUN_1403b14c0`) answers
//! [`QUEUED`] instead of a refusal when what is left of the cast in progress and of the cooldowns is no longer than
//! `player.abilityQueueMax`, and the request is then sent at once, as for a free ability. The server holds it.

use crate::SpellCast;

/// `Spell4CastResult.tbl` rows: `SpellAlreadyCasting`, `SpellGlobalCooldown`, `SpellCooldown`, `SpellGroupCooldown`
/// and `Queued`.
pub const ALREADY_CASTING: u16 = 13;
pub const GLOBAL_COOLDOWN: u16 = 14;
pub const SPELL_COOLDOWN: u16 = 15;
pub const GROUP_COOLDOWN: u16 = 16;
pub const QUEUED: u16 = 317;

/// `player.abilityQueueMax`'s default, in ms.
pub const DEFAULT_QUEUE_MAX_MS: u32 = 500;

/// What holds a spell back, in ms left.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Timers {
    /// The cast in progress, `None` without one that blocks the spell ([`SpellCast::blocked_by_cast`]). One whose
    /// time has run out but which has not ended still counts, with 0 left.
    pub cast: Option<u32>,
    /// The global cooldown, 0 for none or for a spell it does not hold ([`SpellCast::on_global_cooldown`]).
    pub global: u32,
    /// The spell's own cooldown, 0 for none.
    pub spell: u32,
    /// The longest of the spell's cooldown groups, 0 for none.
    pub group: u32,
}

/// What the timers say of a cast asked for now.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct TimerCheck {
    /// [`ALREADY_CASTING`], when the cast in progress lasts longer than the queue.
    pub cast: Option<u16>,
    /// The cooldown that refuses the spell, when the longest lasts longer than the queue.
    pub cooldown: Option<u16>,
    /// A timer is running that the queue covers.
    pub queued: bool,
}

impl Timers {
    /// The check with a queue of `queue_max_ms`. The two tests are separate, each against the whole queue: a timer
    /// is covered when it has no more than that left.
    ///
    /// The cooldowns are tested as one, by the longest of them, but the refusal names the last kind running: the
    /// group before the spell's own before the global one, whichever is longer.
    pub fn check(&self, queue_max_ms: u32) -> TimerCheck {
        let mut out = TimerCheck::default();
        if let Some(left) = self.cast {
            if queue_max_ms < left {
                out.cast = Some(ALREADY_CASTING);
            } else {
                out.queued = true;
            }
        }
        let kinds = [(self.group, GROUP_COOLDOWN), (self.spell, SPELL_COOLDOWN), (self.global, GLOBAL_COOLDOWN)];
        if let Some(&(_, reason)) = kinds.iter().find(|(left, _)| *left != 0) {
            if queue_max_ms < self.global.max(self.spell).max(self.group) {
                out.cooldown = Some(reason);
            } else {
                out.queued = true;
            }
        }
        out
    }
}

impl SpellCast {
    /// Whether the global cooldown holds the spell back: `Spell4.globalCooldownEnum` 0 or 2 (`FUN_1403b14c0`).
    pub fn on_global_cooldown(&self) -> bool {
        self.global_cooldown & !2 == 0
    }

    /// Whether a cast of `current` in progress holds this spell back (`FUN_1403afb10`): not when `current` has
    /// `Spell4.propertyFlags` bit 6 (descriptor `+0x108` 0x20), nor when this spell has bit 0 or 4 (0x04, 0x08).
    pub fn blocked_by_cast(&self, current: &SpellCast) -> bool {
        current.property_flags & 0x40 == 0 && self.property_flags & 0x11 == 0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_cooldown_is_queued_from_the_queues_length_down() {
        for (max, left, queued) in [
            (0, 1, false),
            (250, 251, false),
            (250, 250, true),
            (250, 1, true),
            (500, 501, false),
            (500, 500, true),
        ] {
            let check = Timers { spell: left, ..Default::default() }.check(max);
            let want = TimerCheck { queued, cooldown: (!queued).then_some(SPELL_COOLDOWN), cast: None };
            assert_eq!(check, want, "{left} ms left with {max}");
        }
        assert_eq!(Timers::default().check(0), TimerCheck::default(), "nothing running");
    }

    #[test]
    fn a_cast_in_progress_is_queued_the_same_way() {
        let check = |left, max| Timers { cast: Some(left), ..Default::default() }.check(max);
        let refused = TimerCheck { cast: Some(ALREADY_CASTING), ..Default::default() };
        let queued = TimerCheck { queued: true, ..Default::default() };
        assert_eq!(check(501, 500), refused);
        assert_eq!(check(500, 500), queued);
        assert_eq!(check(251, 250), refused);
        assert_eq!(check(250, 250), queued);
        assert_eq!(check(1, 0), refused);
        assert_eq!(check(0, 0), queued, "its time is up but it has not ended");
    }

    #[test]
    fn the_longest_cooldown_decides_and_the_last_kind_names_it() {
        let t = Timers { global: 900, spell: 100, group: 0, cast: None };
        assert_eq!(t.check(500).cooldown, Some(SPELL_COOLDOWN));
        assert_eq!(Timers { group: 1, ..t }.check(500).cooldown, Some(GROUP_COOLDOWN));
        assert_eq!(Timers { spell: 0, ..t }.check(500).cooldown, Some(GLOBAL_COOLDOWN));
        assert!(t.check(900).queued);
        // A covered cast does not save a spell on a long cooldown.
        let both = Timers { cast: Some(100), ..t }.check(500);
        assert_eq!((both.cast, both.cooldown), (None, Some(SPELL_COOLDOWN)));
    }

    #[test]
    fn flags_let_a_spell_past_the_cast_and_the_global_cooldown() {
        let with = |property_flags| SpellCast { property_flags, ..Default::default() };
        assert!(with(0).blocked_by_cast(&with(0)));
        assert!(!with(0x01).blocked_by_cast(&with(0)));
        assert!(!with(0x10).blocked_by_cast(&with(0)));
        assert!(!with(0).blocked_by_cast(&with(0x40)));
        assert!(with(0x40).blocked_by_cast(&with(0x11)));
        let on = |global_cooldown| SpellCast { global_cooldown, ..Default::default() }.on_global_cooldown();
        assert_eq!([0, 1, 2, 3].map(on), [true, false, true, false]);
    }
}
