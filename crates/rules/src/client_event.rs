//! The client's own events (`CClientEventManager`, `spec/rules/phasing.md` §6): what happens to the player changes the
//! world around them, by `ClientEvent.tbl` and `ClientEventAction.tbl`. Built here is what they do to the sky: the dead
//! see `Sky\Death.sky`, two seconds after they fall.
//!
//! An event that is triggered waits its delay, then joins the others that act on the same thing if its prerequisite
//! passes; of those the one of the highest priority acts. Every trigger looks at them all again, so an event whose
//! prerequisite has come to fail takes back what it did.
//!
//! **PROVISIONAL**: the actions on props (1, 2, 3, 7), music (4) and the zone's name (6) are left out.

use std::collections::HashMap;

use openstar_tables::format::Tbl;

use crate::{column, Error};

/// `ClientEvent.eventTypeEnum` of the player's death and their return, `eventData` being 1 and 0.
pub const EVENT_DEATH: u32 = 2;

/// Of the zone the player comes into, `eventData` being its `WorldZone` id, and of that zone and each one it is in.
pub const EVENT_ZONE: u32 = 0;
pub const EVENT_ZONE_WITHIN: u32 = 5;

/// Of a change in a quest, `eventData` being its id.
pub const EVENT_QUEST: u32 = 1;

/// `ClientEventAction.actionTypeEnum` of a sky over the exterior, and over interiors too.
const ACTION_SKY: u32 = 0;
const ACTION_SKY_EVERYWHERE: u32 = 5;

/// A `ClientEvent.tbl` row with its action, for a sky.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SkyEvent {
    pub id: u32,
    /// The world it is of, 0 for every one.
    pub world: u32,
    pub kind: u32,
    pub data: u32,
    pub prerequisite: u32,
    pub priority: u32,
    pub delay_ms: u32,
    /// The `ClientEventAction` row and its type: events of one type compete.
    pub action: u32,
    pub action_kind: u32,
    /// `actionData00`, a `WorldSky` id.
    pub sky: u32,
    /// `actionData01`: of several skies the one with the highest shows.
    pub order: u32,
}

/// The events about skies, and those acting.
#[derive(Debug, Clone, Default)]
pub struct ClientEvents {
    rows: Vec<SkyEvent>,
    world: u32,
    /// Triggered events and when their delay is over (`mgr + 0x00`).
    waiting: Vec<(SkyEvent, u32)>,
    /// By action type, the events whose prerequisite passed, the highest priority first, and the one acting
    /// (`mgr + 0x10`).
    buckets: [(Vec<SkyEvent>, Option<SkyEvent>); 2],
    /// The skies set (`world + 0x72e8`), the last set last.
    skies: Vec<SkyEvent>,
}

impl ClientEvents {
    pub fn new(rows: Vec<SkyEvent>) -> ClientEvents {
        ClientEvents { rows, ..Default::default() }
    }

    /// From `ClientEvent.tbl` and `ClientEventAction.tbl`.
    pub fn from_tbls(events: &Tbl, actions: &Tbl) -> Result<ClientEvents, Error> {
        let (a, e) = (actions, events);
        let id = column(a, "ID")?;
        let cols = [column(a, "actionTypeEnum")?, column(a, "actionData00")?, column(a, "actionData01")?];
        let actions: HashMap<u32, [u32; 3]> =
            (0..a.row_count).map(|r| (a.u32(r, id), cols.map(|c| a.u32(r, c)))).collect();
        let id = column(e, "ID")?;
        let (world, kind, data) = (column(e, "worldId")?, column(e, "eventTypeEnum")?, column(e, "eventData")?);
        let (prerequisite, priority) = (column(e, "prerequisiteId")?, column(e, "priority")?);
        let (delay, action) = (column(e, "delayMS")?, column(e, "clientEventActionId")?);
        let rows = (0..e.row_count).filter_map(|r| {
            let action = e.u32(r, action);
            let &[action_kind, sky, order] = actions.get(&action)?;
            matches!(action_kind, ACTION_SKY | ACTION_SKY_EVERYWHERE).then(|| SkyEvent {
                id: e.u32(r, id),
                world: e.u32(r, world),
                kind: e.u32(r, kind),
                data: e.u32(r, data),
                prerequisite: e.u32(r, prerequisite),
                priority: e.u32(r, priority),
                delay_ms: e.u32(r, delay),
                action,
                action_kind,
                sky,
                order,
            })
        });
        Ok(ClientEvents::new(rows.collect()))
    }

    /// Another world: nothing acts or waits any more.
    pub fn enter(&mut self, world: u32) {
        *self = ClientEvents { rows: std::mem::take(&mut self.rows), world, ..Default::default() };
    }

    /// The `eventData` of this world's events of type `kind`, each once.
    pub fn data_of(&self, kind: u32) -> Vec<u32> {
        let here = self.rows.iter().filter(|r| r.kind == kind && (r.world == 0 || r.world == self.world));
        let mut data: Vec<u32> = here.map(|r| r.data).collect();
        data.sort_unstable();
        data.dedup();
        data
    }

    /// The prerequisites a quest's change can turn: those of quest `quest`'s events, and with 0 those of the events that have
    /// joined, whatever brought them.
    pub fn prerequisites_of(&self, quest: u32) -> Vec<u32> {
        if quest == 0 {
            return self.buckets.iter().flat_map(|b| &b.0).map(|r| r.prerequisite).collect();
        }
        let of_it = |r: &&SkyEvent| (r.kind, r.data) == (EVENT_QUEST, quest) && (r.world == 0 || r.world == self.world);
        self.rows.iter().filter(of_it).map(|r| r.prerequisite).collect()
    }

    /// Something of type `kind` happened at `now_ms` (`FUN_1405f9e30`); `passes` checks a prerequisite for the player.
    pub fn trigger(&mut self, kind: u32, data: u32, now_ms: u32, passes: impl Fn(u32) -> bool) {
        let of_it: Vec<SkyEvent> = self
            .rows
            .iter()
            .filter(|r| (r.kind, r.data) == (kind, data) && (r.world == 0 || r.world == self.world))
            .copied()
            .collect();
        for row in of_it {
            if row.delay_ms == 0 {
                self.join(row, &passes);
            } else {
                self.waiting.push((row, now_ms.wrapping_add(row.delay_ms)));
            }
        }
        self.settle(&passes);
    }

    /// Bring in the events whose delay is over at `now_ms` (`FUN_1405fa6c0`).
    pub fn advance(&mut self, now_ms: u32, passes: impl Fn(u32) -> bool) {
        let over = |due: u32| (now_ms.wrapping_sub(due) as i32) >= 0;
        if !self.waiting.iter().any(|&(_, due)| over(due)) {
            return;
        }
        let (due, waiting): (Vec<_>, Vec<_>) =
            std::mem::take(&mut self.waiting).into_iter().partition(|&(_, due)| over(due));
        self.waiting = waiting;
        for (row, _) in due {
            self.join(row, &passes);
        }
        self.settle(&passes);
    }

    /// The `WorldSky` id over the zone's own.
    pub fn sky(&self) -> Option<u32> {
        self.first().map(|s| s.sky)
    }

    /// The same with the player in a building's room, which has a sky of its own: only one that is for interiors too
    /// shows there (`0x140356614`).
    pub fn sky_inside(&self) -> Option<u32> {
        self.first().filter(|s| s.action_kind == ACTION_SKY_EVERYWHERE).map(|s| s.sky)
    }

    /// Of those set the one of the highest order, of equals the last set.
    fn first(&self) -> Option<&SkyEvent> {
        self.skies.iter().max_by_key(|s| s.order)
    }

    /// `FUN_1405fa070`: among those of its action type, once and if its prerequisite passes.
    fn join(&mut self, row: SkyEvent, passes: &impl Fn(u32) -> bool) {
        if !passes(row.prerequisite) {
            return;
        }
        let (events, _) = &mut self.buckets[usize::from(row.action_kind == ACTION_SKY_EVERYWHERE)];
        if !events.contains(&row) {
            let at = events.iter().position(|e| row.priority >= e.priority).unwrap_or(events.len());
            events.insert(at, row);
        }
    }

    /// `FUN_1405fa3b0`, `FUN_1405fa4d0`: those whose prerequisite fails go and take their sky with them, and one of a
    /// higher priority than the one acting acts.
    fn settle(&mut self, passes: &impl Fn(u32) -> bool) {
        for (events, acting) in &mut self.buckets {
            for row in events.clone() {
                if !passes(row.prerequisite) {
                    events.retain(|e| *e != row);
                    acting.take_if(|a| *a == row);
                    self.skies.retain(|s| s.action != row.action);
                } else if acting.is_none_or(|a| a.priority < row.priority) {
                    self.skies.retain(|s| s.action != row.action);
                    self.skies.push(row);
                    *acting = Some(row);
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::spell_visual::tests::tbl;

    const DEAD: u32 = 1951;

    /// The two shipped rows about death, and one of another type with a lower priority.
    fn events() -> ClientEvents {
        let events = tbl(
            "ClientEvent",
            &[
                "ID", "worldId", "eventTypeEnum", "eventData", "prerequisiteId", "priority", "delayMS",
                "clientEventActionId",
            ],
            &[&[16, 0, 2, 1, DEAD, 999, 2000, 5], &[62, 1204, 2, 0, 6145, 100, 0, 30], &[7, 0, 9, 0, 8, 10, 0, 6]],
        );
        let actions = tbl(
            "ClientEventAction",
            &["ID", "actionTypeEnum", "actionData00", "actionData01"],
            &[&[5, 5, 97, 0], &[30, 0, 97, 0], &[6, 5, 394, 0], &[8, 4, 12, 0]],
        );
        ClientEvents::from_tbls(&events, &actions).unwrap()
    }

    #[test]
    fn the_dead_see_their_sky_after_two_seconds_and_until_they_live() {
        let mut e = events();
        e.enter(426);
        e.trigger(EVENT_DEATH, 1, 500, |p| p == DEAD);
        // A second message of the same death changes nothing.
        e.trigger(EVENT_DEATH, 1, 600, |p| p == DEAD);
        e.advance(2499, |p| p == DEAD);
        assert_eq!(e.sky(), None);
        e.advance(2500, |p| p == DEAD);
        assert_eq!((e.sky(), e.sky_inside()), (Some(97), Some(97)));
        e.advance(2600, |p| p == DEAD);
        assert_eq!(e.sky(), Some(97));
        e.trigger(EVENT_DEATH, 0, 9000, |_| false);
        assert_eq!(e.sky(), None);
    }

    #[test]
    fn one_who_lives_again_before_the_delay_is_over_sees_none() {
        let mut e = events();
        e.enter(426);
        e.trigger(EVENT_DEATH, 1, 0, |p| p == DEAD);
        e.trigger(EVENT_DEATH, 0, 1000, |_| false);
        e.advance(2000, |_| false);
        assert_eq!(e.sky(), None);
    }

    #[test]
    fn a_zone_darkens_until_its_quest_is_done() {
        // The Exiles' combat area of the tutorial.
        const COMBAT: u32 = 43175;
        let columns = ["ID", "worldId", "eventTypeEnum", "eventData", "prerequisiteId", "priority", "delayMS", "clientEventActionId"];
        let events = tbl("ClientEvent", &columns, &[&[1328, 3460, 5, 5967, COMBAT, 100, 5000, 1177], &[9, 0, 1, 10518, 7, 1, 0, 1177]]);
        let actions = tbl("ClientEventAction", &["ID", "actionTypeEnum", "actionData00", "actionData01"], &[&[1177, 0, 1020, 0]]);
        let mut e = ClientEvents::from_tbls(&events, &actions).unwrap();
        e.enter(3460);
        assert_eq!((e.data_of(EVENT_ZONE_WITHIN), e.data_of(EVENT_QUEST)), (vec![5967], vec![10518]));
        assert_eq!((e.prerequisites_of(10518), e.prerequisites_of(0)), (vec![7], vec![]));
        e.trigger(EVENT_ZONE_WITHIN, 5967, 0, |p| p == COMBAT);
        e.advance(4999, |p| p == COMBAT);
        assert_eq!(e.sky(), None);
        e.advance(5000, |p| p == COMBAT);
        // It is for the open air alone.
        assert_eq!((e.sky(), e.sky_inside(), e.prerequisites_of(0)), (Some(1020), None, vec![COMBAT]));
        e.trigger(EVENT_QUEST, 0, 6000, |_| false);
        assert_eq!(e.sky(), None);
        e.enter(426);
        assert!(e.data_of(EVENT_ZONE_WITHIN).is_empty());
    }

    #[test]
    fn a_worlds_own_events_are_of_that_world() {
        let mut e = events();
        e.enter(426);
        e.trigger(EVENT_DEATH, 0, 0, |_| true);
        assert_eq!(e.sky(), None);
        e.enter(1204);
        e.trigger(EVENT_DEATH, 0, 0, |_| true);
        assert_eq!(e.sky(), Some(97));
        e.enter(426);
        assert_eq!(e.sky(), None);
    }

    #[test]
    fn the_highest_priority_acts_and_the_next_takes_over() {
        let mut e = events();
        e.enter(426);
        e.trigger(9, 0, 0, |_| true);
        assert_eq!(e.sky(), Some(394));
        e.trigger(EVENT_DEATH, 1, 0, |_| true);
        e.advance(2000, |_| true);
        assert_eq!(e.sky(), Some(97));
        e.trigger(EVENT_DEATH, 0, 3000, |p| p == 8);
        assert_eq!(e.sky(), Some(394));
    }
}
