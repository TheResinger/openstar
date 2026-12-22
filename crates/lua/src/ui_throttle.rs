//! The UI manager's throttled events (`spec/rules/ui-events.md` §3): game code asks for one as often as it likes, and
//! it goes out once per interval.
//!
//! The client keeps a row of timers on the UI manager (`FUN_1404218a0`), each with an interval and a callback that
//! fires one event with no arguments (`UpdateRewardProperties` with the properties that changed). Here a request arms
//! the event's timer unless it is armed already, and the clock the host sets ([`Units::set_clock`]) fires the due ones.
//!
//! **PROVISIONAL**: the client's request function and the tick were not read, so the event is taken to go out the
//! interval after the first request, not at once; [`UNREAD_INTERVAL_MS`] stands in for the intervals not read.

use crate::ui_event::EventArg;
use crate::unit::Units;

/// The interval of the timers whose own was not read: that of `UpdateInventory` and `AccountCurrencyChanged`.
const UNREAD_INTERVAL_MS: u32 = 200;

/// An event the UI manager throttles.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Throttled {
    /// `+0xe88`.
    UpdateInventory,
    /// `+0x1020`, interval not read.
    PlayerCurrencyChanged,
    /// `+0x10a8`.
    AccountCurrencyChanged,
    /// `+0x1130`, interval not read.
    MoneyTradeLimitChanged,
    /// `+0x11b8`, interval not read.
    GroupUpdated,
    /// `+0x1240`, interval not read.
    PersonaUpdateCharacterStats,
    /// `+0x12c8`, interval not read. Its argument lists [`Units::changed_reward_properties`].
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

    fn interval_ms(self) -> u32 {
        match self {
            Throttled::UpdateInventory | Throttled::AccountCurrencyChanged => 200,
            _ => UNREAD_INTERVAL_MS,
        }
    }
}

/// The armed timers, in the order they were armed.
#[derive(Debug, Default)]
pub(crate) struct Throttle {
    armed: Vec<(Throttled, u32)>,
}

impl Throttle {
    /// Asks for `event` at clock `now`: arms its timer unless it runs already.
    fn request(&mut self, event: Throttled, now: u32) {
        if !self.armed.iter().any(|&(e, _)| e == event) {
            self.armed.push((event, now));
        }
    }

    /// The events whose interval has passed at clock `now`, disarmed.
    fn take_due(&mut self, now: u32) -> Vec<Throttled> {
        let mut due = Vec::new();
        self.armed.retain(|&(event, since)| {
            let waits = now.wrapping_sub(since) < event.interval_ms();
            if !waits {
                due.push(event);
            }
            waits
        });
        due
    }
}

impl Units {
    /// Asks for a throttled event.
    pub(crate) fn request_event(&self, event: Throttled) {
        self.throttle.borrow_mut().request(event, self.clock());
    }

    /// Queues the throttled events that are due.
    pub(crate) fn fire_throttled(&self) {
        let due = self.throttle.borrow_mut().take_due(self.clock());
        for event in due {
            let args = match event {
                Throttled::UpdateRewardProperties => vec![EventArg::List(self.changed_reward_properties())],
                _ => Vec::new(),
            };
            self.fire(event.name(), args);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn many_requests_give_one_event_per_interval() {
        let mut t = Throttle::default();
        let mut fired = Vec::new();
        // A request every 10 ms for a second.
        for now in (0..1000).step_by(10) {
            fired.extend(t.take_due(now).into_iter().map(|e| (now, e)));
            t.request(Throttled::UpdateInventory, now);
        }
        assert_eq!(fired, [200, 400, 600, 800].map(|at| (at, Throttled::UpdateInventory)));
        // The last request is not lost, and nothing follows it.
        assert_eq!(t.take_due(1000), [Throttled::UpdateInventory]);
        assert_eq!(t.take_due(5000), []);
    }

    #[test]
    fn each_event_has_its_own_timer() {
        let mut t = Throttle::default();
        t.request(Throttled::UpdateInventory, 0);
        t.request(Throttled::GroupUpdated, 150);
        assert_eq!(t.take_due(199), []);
        assert_eq!(t.take_due(200), [Throttled::UpdateInventory]);
        assert_eq!(t.take_due(350), [Throttled::GroupUpdated]);
    }

    #[test]
    fn the_clock_may_wrap() {
        let mut t = Throttle::default();
        t.request(Throttled::UpdateInventory, u32::MAX - 99);
        assert_eq!(t.take_due(u32::MAX), []);
        assert_eq!(t.take_due(100), [Throttled::UpdateInventory]);
    }
}
