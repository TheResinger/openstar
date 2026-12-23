//! The UI manager's throttled events (`spec/rules/ui-events.md` §3): game code asks for one as often as it likes, and
//! it goes out at most once per interval.
//!
//! The client keeps a row of timers on the UI manager (`FUN_1404218a0`), each with an interval and a callback that
//! fires one event with no arguments (`UpdateRewardProperties` with the properties that changed). The request
//! (`FUN_1400a8020`) does nothing while the timer is armed; else, an interval or more after the last firing, it fires
//! at once; else it arms the timer for the end of that interval. Here the clock the host sets
//! ([`Units::set_clock`]) fires the armed ones that are due.

use crate::ui_event::EventArg;
use crate::unit::Units;

/// An event the UI manager throttles.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Throttled {
    /// `+0xe88`.
    UpdateInventory,
    /// `+0x1020`.
    PlayerCurrencyChanged,
    /// `+0x10a8`.
    AccountCurrencyChanged,
    /// `+0x1130`.
    MoneyTradeLimitChanged,
    /// `+0x11b8`.
    GroupUpdated,
    /// `+0x1240`.
    PersonaUpdateCharacterStats,
    /// `+0x12c8`. Its argument lists [`Units::changed_reward_properties`].
    UpdateRewardProperties,
}

impl Throttled {
    fn name(self) -> &'static str {
        match self {
            Throttled::UpdateInventory => "UpdateInventory",
            Throttled::PlayerCurrencyChanged => "PlayerCurrencyChanged",
            Throttled::AccountCurrencyChanged => "AccountCurrencyChanged",
            Throttled::MoneyTradeLimitChanged => "MoneyTradeLimitChanged",
            Throttled::GroupUpdated => "Group_Updated",
            Throttled::PersonaUpdateCharacterStats => "PersonaUpdateCharacterStats",
            Throttled::UpdateRewardProperties => "UpdateRewardProperties",
        }
    }

    /// The timer's `+0x10`.
    fn interval_ms(self) -> u32 {
        match self {
            Throttled::PlayerCurrencyChanged
            | Throttled::MoneyTradeLimitChanged
            | Throttled::PersonaUpdateCharacterStats => 50,
            Throttled::UpdateInventory | Throttled::AccountCurrencyChanged | Throttled::UpdateRewardProperties => 200,
            Throttled::GroupUpdated => 1000,
        }
    }
}

#[derive(Debug)]
struct Timer {
    event: Throttled,
    /// The clock of the last firing.
    last: u32,
    /// Waiting for the interval to end.
    armed: bool,
}

/// The timers that have fired, in the order they first did.
#[derive(Debug, Default)]
pub(crate) struct Throttle {
    timers: Vec<Timer>,
}

impl Throttle {
    /// Asks for `event` at clock `now` (`FUN_1400a8020`); whether it goes out at once.
    fn request(&mut self, event: Throttled, now: u32) -> bool {
        let Some(t) = self.timers.iter_mut().find(|t| t.event == event) else {
            self.timers.push(Timer { event, last: now, armed: false });
            return true;
        };
        if t.armed {
            return false;
        }
        if now.wrapping_sub(t.last) >= event.interval_ms() {
            t.last = now;
            return true;
        }
        t.armed = true;
        false
    }

    /// The armed events whose interval has passed at clock `now`, disarmed.
    fn take_due(&mut self, now: u32) -> Vec<Throttled> {
        let mut due = Vec::new();
        for t in &mut self.timers {
            if t.armed && now.wrapping_sub(t.last) >= t.event.interval_ms() {
                t.armed = false;
                t.last = now;
                due.push(t.event);
            }
        }
        due
    }
}

impl Units {
    /// Asks for a throttled event.
    pub(crate) fn request_event(&self, event: Throttled) {
        let now_due = self.throttle.borrow_mut().request(event, self.clock());
        if now_due {
            self.fire_timer(event);
        }
    }

    /// Queues the throttled events that are due.
    pub(crate) fn fire_throttled(&self) {
        let due = self.throttle.borrow_mut().take_due(self.clock());
        for event in due {
            self.fire_timer(event);
        }
    }

    fn fire_timer(&self, event: Throttled) {
        let args = match event {
            Throttled::UpdateRewardProperties => vec![EventArg::List(self.changed_reward_properties())],
            _ => Vec::new(),
        };
        self.fire(event.name(), args);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn many_requests_give_one_event_per_interval() {
        let mut t = Throttle::default();
        let mut fired = Vec::new();
        // A request every 10 ms for a second: the first goes out at once, then one per interval.
        for now in (0..1000).step_by(10) {
            fired.extend(t.take_due(now).into_iter().map(|_| now));
            if t.request(Throttled::UpdateInventory, now) {
                fired.push(now);
            }
        }
        assert_eq!(fired, [0, 200, 400, 600, 800]);
        // The last request is not lost, and nothing follows it.
        assert_eq!(t.take_due(1000), [Throttled::UpdateInventory]);
        assert_eq!(t.take_due(5000), []);
        // After a quiet interval the next goes out at once again.
        assert!(t.request(Throttled::UpdateInventory, 5000));
    }

    #[test]
    fn each_event_has_its_own_timer() {
        let mut t = Throttle::default();
        assert!(t.request(Throttled::UpdateInventory, 0));
        assert!(t.request(Throttled::GroupUpdated, 150));
        assert!(!t.request(Throttled::UpdateInventory, 160));
        assert!(!t.request(Throttled::GroupUpdated, 160));
        assert_eq!(t.take_due(199), []);
        assert_eq!(t.take_due(200), [Throttled::UpdateInventory]);
        assert_eq!(t.take_due(1149), []);
        assert_eq!(t.take_due(1150), [Throttled::GroupUpdated]);
    }

    #[test]
    fn the_clock_may_wrap() {
        let mut t = Throttle::default();
        assert!(t.request(Throttled::UpdateInventory, u32::MAX - 99));
        assert!(!t.request(Throttled::UpdateInventory, u32::MAX));
        assert_eq!(t.take_due(u32::MAX), []);
        assert_eq!(t.take_due(100), [Throttled::UpdateInventory]);
    }
}
