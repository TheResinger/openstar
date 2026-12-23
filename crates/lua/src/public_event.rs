//! The public events the player is in (`CPublicEventClientManager`, `DAT_140c65980`, `spec/rules/public-events.md`)
//! and `PublicEvent.GetActiveEvents`.
//!
//! Kept here: the joined events by `PublicEvent.tbl` id, with their team, from 0x0112 PublicEventJoin
//! (`FUN_1405f2ae0`), until 0x0113 PublicEventLeave removes one; 0x00D6 PublicEventEnd records its result
//! (`event + 0x1d0`). Of their objectives the status, count and busy flag are kept, from 0x0112, 0x0132 and 0x0134, with
//! the units 0x08BB and 0x08BC bind to them: [`crate::quest_target`] marks units by them.
//!
//! The zone's active events (`CPublicEventDataManager`, `DAT_140c65988 + 0xd0`) come from 0x0700
//! ActivePublicEventState (`FUN_140496b10`): `active` adds the id and fires `PublicEventStart(event)`, else it is
//! removed and `PublicEventCleared(event)` fires (`spec/protocol/0x0700-ActivePublicEventState.md`).
//! `PublicEventsLib.GetActivePublicEventList()` (`FUN_140762360`) is `{ [id] = event }` over them, for ids with a
//! `PublicEvent.tbl` row (`DAT_140c65988 + 0x10`) whose `liveEventIdLifetime` (`+0x24`) is not a `LiveEvent.tbl`
//! row with flag 0x8 (`+0x0c`). **PROVISIONAL**: the two events fire only for ids with a `PublicEvent.tbl` row.
//!
//! `PublicEvent:IsActive` reads the joined events; `GetObjectives` and `GetMapRegions` serve the events not joined (see each).
//! `GetEventType` reads the row's type for any event, `HasLiveStats` whether a joined one is a PvP event.
//!
//! The votes (`DAT_140c65980 + 0x30`) are a list in arrival order; the front one is the active vote the UI shows.
//! 0x06F1 PublicEventVoteStart (`FUN_1405f5170`) and 0x06FE PublicEventVoteSync (`FUN_1405f54c0`) append one unless
//! a vote with the same row, context and event is already listed, and only for a `PublicEventVote.tbl` row; each
//! fires `PublicEventInitiateVote` when the list was empty. Start opens it votable at the current clock; Sync takes
//! the tallies (the first per choice), whether the player can still vote and the elapsed time. 0x06FF
//! PublicEventVoteTallied (`FUN_1405f5300`) adds one to a choice's tally of the vote with that event and row, and
//! 0x06FD PublicEventVoteEnd (`FUN_1405f53f0`) removes it; each fires its event (`PublicEventVoteTallied(nChoice)`,
//! `PublicEventVoteEnded(nWinner)`) when that vote was the front one or the list was empty, not for a later vote or
//! a vote not listed. `PublicEvent.GetActiveVote`, `CanVote` and `CastVote` read the front vote.
//!
//! Not yet: the `PublicEvent` object's other methods (`FUN_140432c80` pushes it), the objectives' objects, stats, timers, and
//! the events the client fires (`PublicEventStart`, `PublicEventLeave`, `PublicEventEnd`, ...).

use std::collections::BTreeMap;

use mlua::{Lua, MultiValue, Table, UserData, UserDataMethods, Value};
use openstar_wire::{
    ActivePublicEventState, PublicEventCastVote, PublicEventEnd, PublicEventJoin, PublicEventLeave,
    PublicEventObjectiveEntry, PublicEventObjectiveStateUpdate, PublicEventTeamChange, PublicEventTimerUpdate,
    PublicEventUnitDelta, PublicEventUnitSnapshot, PublicEventVoteEnd, PublicEventVoteStart, PublicEventVoteSync,
    PublicEventVoteTallied,
};

use crate::module::ApiModule;
use crate::ui_event::EventArg;
use crate::unit::{units, ClientRequest, Units};

/// A joined event.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct PublicEventState {
    /// `event + 0xb8`: the `PublicEventTeam.tbl` id.
    pub team: u32,
    /// `event + 0x1d0`: the `PublicEventParticipantRemoveReason` from 0x00D6, once it ended.
    pub result: Option<u32>,
    /// `event + 0x1c`: its clock is stopped (0x0112, 0x0136), which keeps every objective busy.
    pub paused: bool,
    /// `event + 0x58`: its objectives by `PublicEventObjective.tbl` id, as far as the server told of them.
    pub objectives: BTreeMap<u32, PublicEventObjective>,
}

/// An objective of a joined event.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct PublicEventObjective {
    /// `objective + 0x10`: `PublicEventStatus`, 1 active.
    pub status: u32,
    /// `objective + 0x18`: its count, a bit mask for the checklists.
    pub count: u32,
    /// `objective + 0x28`.
    pub busy: bool,
}

/// What [`crate::quest_target`] reads of a `PublicEventObjective.tbl` row.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct PublicEventObjectiveRow {
    /// `publicEventId` (`+0x04`).
    pub event: u32,
    /// `publicEventObjectiveFlags` (`+0x08`).
    pub flags: u32,
    /// `publicEventTeamId` (`+0x14`).
    pub team: u32,
    /// `publicEventObjectiveTypeEnum` (`+0x28`).
    pub kind: u32,
    /// `objectId` (`+0x30`).
    pub object: u32,
    /// `targetGroupIdRewardPane` (`+0x38`).
    pub marked_group: u32,
}

/// What the public event objects read of the tables.
#[derive(Debug, Clone, Default)]
pub struct PublicEventTables {
    /// `PublicEvent.tbl` ids, with whether their `liveEventIdLifetime` is a `LiveEvent.tbl` row with flag 0x8
    /// (left out of `GetActivePublicEventList`).
    pub events: std::collections::HashMap<u32, bool>,
    /// `PublicEvent.tbl` `worldLocation2Id` (`row + 0x14`) by id, for the rows that have one.
    pub locations: std::collections::HashMap<u32, u32>,
    /// `PublicEvent.tbl` `publicEventTypeEnum` (`row + 0x18`) by id.
    pub types: std::collections::HashMap<u32, u32>,
    /// `PublicEvent.tbl` `liveEventIdLifetime` (`row + 0x24`) by id, for the rows whose id is a `LiveEvent.tbl` row.
    pub live_events: std::collections::HashMap<u32, u32>,
    /// `PublicEvent.tbl` `minPlayerLevel` (`row + 0x20`) by id.
    pub min_levels: std::collections::HashMap<u32, u32>,
    /// `PublicEventObjective.tbl` rows by id.
    pub objectives: std::collections::HashMap<u32, PublicEventObjectiveRow>,
    /// `PublicEventVote.tbl` rows by id.
    pub votes: std::collections::HashMap<u32, VoteRow>,
}

/// A `PublicEventVote.tbl` row.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct VoteRow {
    /// `localizedTextIdTitle` (`+0x04`)'s text.
    pub title: String,
    /// `localizedTextIdDescription` (`+0x08`)'s text.
    pub description: String,
    /// `localizedTextIdOption00..04` (`+0x0c`)'s texts: each choice's description; a choice exists when its text
    /// is not empty.
    pub options: [String; 5],
    /// `localizedTextIdLabel00..04` (`+0x20`)'s texts, `None` for id 0 (the client pushes nil).
    pub labels: [Option<String>; 5],
    /// `durationMS` (`+0x34`).
    pub duration_ms: u32,
    /// `assetPathSprite` (`+0x38`).
    pub sprite: String,
}

/// A vote in the client manager's list (`FUN_1405f4b60` builds one, 0x38 bytes).
#[derive(Debug, Clone, Default, PartialEq)]
pub struct PublicEventVote {
    /// `+0x00`: the `PublicEventVote.tbl` row.
    pub vote: u32,
    /// `+0x08`: the public event id.
    pub event: u32,
    /// `+0x0c`: the vote's context id.
    pub context: u32,
    /// `+0x10`: whether the player can still vote.
    pub can_vote: bool,
    /// `+0x14`: when it started on the client clock (`DAT_140c636a8`).
    pub start: u32,
    /// `+0x18`: the tally per choice.
    pub tallies: BTreeMap<u32, u32>,
}

impl Units {
    /// Sets the `PublicEvent.tbl` / `LiveEvent.tbl` data the public events read.
    pub fn with_public_event_tables(mut self, tables: PublicEventTables) -> Units {
        self.public_event_tables = tables;
        self
    }

    /// The zone's active events (`DAT_140c65988 + 0xd0`).
    pub fn active_public_events(&self) -> std::cell::Ref<'_, std::collections::BTreeSet<u32>> {
        self.active_public_events.borrow()
    }

    /// 0x0700: marks the event active or cleared.
    pub(crate) fn active_public_event_state(&self, m: &ActivePublicEventState) {
        let id = m.public_event_id;
        let bonus = self.bonus_live_events();
        if m.active {
            self.active_public_events.borrow_mut().insert(id);
        } else {
            self.active_public_events.borrow_mut().remove(&id);
        }
        if self.public_event_tables.events.contains_key(&id) {
            let name = if m.active { "PublicEventStart" } else { "PublicEventCleared" };
            self.fire(name, vec![EventArg::PublicEvent(id)]);
        }
        if self.bonus_live_events() != bonus {
            self.fire("BonusEventsChanged", Vec::new());
        }
    }

    /// The joined events by `PublicEvent.tbl` id.
    pub fn public_events(&self) -> std::cell::Ref<'_, BTreeMap<u32, PublicEventState>> {
        self.public_events.borrow()
    }

    /// 0x0112: joins (or rejoins) the event.
    pub(crate) fn public_event_join(&self, m: &PublicEventJoin) {
        let state = PublicEventState { team: m.joined_team_id.into(), paused: m.timer_paused, ..Default::default() };
        self.public_events.borrow_mut().insert(m.public_event_id.into(), state);
        m.objectives.iter().for_each(|o| self.public_event_objective(o));
    }

    /// Changes a joined event's objective, by its row's event.
    fn with_event_objective(&self, id: u16, change: impl FnOnce(&mut PublicEventObjective)) {
        let id = u32::from(id);
        let Some(row) = self.public_event_tables.objectives.get(&id) else { return };
        if let Some(event) = self.public_events.borrow_mut().get_mut(&row.event) {
            change(event.objectives.entry(id).or_default());
        }
    }

    /// 0x0112's entries and 0x0132 (`FUN_1405f3520`): an objective as it is.
    pub(crate) fn public_event_objective(&self, o: &PublicEventObjectiveEntry) {
        self.with_event_objective(o.objective_id, |s| {
            *s = PublicEventObjective { status: o.state.status, count: o.state.count, busy: o.is_busy };
        });
    }

    /// 0x0134 (`FUN_1405f3680`): its status and count.
    pub(crate) fn public_event_objective_state(&self, m: &PublicEventObjectiveStateUpdate) {
        self.with_event_objective(m.objective_id, |s| (s.status, s.count) = (m.state.status, m.state.count));
    }

    /// 0x0136: the event's clock stops or goes on.
    pub(crate) fn public_event_timer(&self, m: &PublicEventTimerUpdate) {
        if let Some(e) = self.public_events.borrow_mut().get_mut(&u32::from(m.public_event_id)) {
            e.paused = m.timer_paused;
        }
    }

    /// 0x013A: the player's team in the event. **PROVISIONAL**: the client also resets the team's own objectives.
    pub(crate) fn public_event_team(&self, m: &PublicEventTeamChange) {
        if let Some(e) = self.public_events.borrow_mut().get_mut(&u32::from(m.public_event_id)) {
            e.team = m.team_id.into();
        }
    }

    /// 0x08BB (`FUN_14047e7e0`, `FUN_14047e920`): the events (0) and objectives (2) the unit is one of.
    pub(crate) fn public_event_unit(&self, m: &PublicEventUnitSnapshot) {
        self.update(m.unit_id, |u| {
            for r in &m.refs {
                match r.ref_type {
                    0 => _ = u.events.insert(r.target_id),
                    2 => _ = u.event_objectives.insert(r.target_id),
                    _ => {}
                }
            }
        });
    }

    /// 0x08BC: one of those comes (0, 2) or goes (1, 3).
    pub(crate) fn public_event_unit_delta(&self, m: &PublicEventUnitDelta) {
        self.update(m.unit_id, |u| {
            _ = match m.op {
                0 => u.events.insert(m.target_id),
                1 => u.events.remove(&m.target_id),
                2 => u.event_objectives.insert(m.target_id),
                3 => u.event_objectives.remove(&m.target_id),
                _ => false,
            };
        });
    }

    /// 0x0113 (`vtable + 0xe0`, `FUN_1405f2e90`): leaves the event.
    pub(crate) fn public_event_leave(&self, m: &PublicEventLeave) {
        self.public_events.borrow_mut().remove(&u32::from(m.public_event_id));
    }

    /// The votes, the active one first (`DAT_140c65980 + 0x30`).
    pub fn public_event_votes(&self) -> std::cell::Ref<'_, Vec<PublicEventVote>> {
        self.public_event_votes.borrow()
    }

    /// Appends a vote for 0x06F1 / 0x06FE unless it is listed, for a `PublicEventVote.tbl` row; fires
    /// `PublicEventInitiateVote` when the list was empty.
    fn add_public_event_vote(&self, vote: PublicEventVote) {
        let mut votes = self.public_event_votes.borrow_mut();
        let listed = |v: &PublicEventVote| v.vote == vote.vote && v.context == vote.context && v.event == vote.event;
        if votes.iter().any(listed) || !self.public_event_tables.votes.contains_key(&vote.vote) {
            return;
        }
        let first = votes.is_empty();
        votes.push(vote);
        drop(votes);
        if first {
            self.fire("PublicEventInitiateVote", Vec::new());
        }
    }

    /// 0x06F1 (`FUN_1405f5170`): a new vote, votable, started now.
    pub(crate) fn public_event_vote_start(&self, m: &PublicEventVoteStart) {
        self.add_public_event_vote(PublicEventVote {
            vote: m.vote_id.into(),
            event: m.public_event_id.into(),
            context: m.vote_context_id.into(),
            can_vote: true,
            start: self.clock(),
            tallies: BTreeMap::new(),
        });
    }

    /// 0x06FE (`FUN_1405f54c0`, `FUN_1405f4b60`): a vote under way, with its tallies (the first per choice).
    pub(crate) fn public_event_vote_sync(&self, m: &PublicEventVoteSync) {
        let mut tallies = BTreeMap::new();
        for t in &m.tallies {
            tallies.entry(t.choice_index).or_insert(t.vote_count);
        }
        self.add_public_event_vote(PublicEventVote {
            vote: m.vote_id.into(),
            event: m.public_event_id.into(),
            context: m.vote_context_id.into(),
            can_vote: m.can_vote,
            start: self.clock().wrapping_sub(m.elapsed_time_ms),
            tallies,
        });
    }

    /// The index of the vote with this event and row (0x06FF and 0x06FD match on those two only).
    fn public_event_vote_index(&self, event: u16, vote: u16) -> Option<usize> {
        let votes = self.public_event_votes.borrow();
        votes.iter().position(|v| v.event == u32::from(event) && v.vote == u32::from(vote))
    }

    /// 0x06FF (`FUN_1405f5300`): one more vote for a choice; the event fires for the front vote or an empty list.
    pub(crate) fn public_event_vote_tallied(&self, m: &PublicEventVoteTallied) {
        let index = self.public_event_vote_index(m.public_event_id, m.vote_id);
        if let Some(i) = index {
            let mut votes = self.public_event_votes.borrow_mut();
            *votes[i].tallies.entry(m.choice_index).or_insert(0) += 1;
        }
        if index == Some(0) || self.public_event_votes.borrow().is_empty() {
            self.fire("PublicEventVoteTallied", vec![EventArg::Int(m.choice_index.into())]);
        }
    }

    /// 0x06FD (`FUN_1405f53f0`): the vote ends; the event fires for the front vote or an empty list.
    pub(crate) fn public_event_vote_end(&self, m: &PublicEventVoteEnd) {
        let index = self.public_event_vote_index(m.public_event_id, m.vote_id);
        let was_empty = self.public_event_votes.borrow().is_empty();
        if let Some(i) = index {
            self.public_event_votes.borrow_mut().remove(i);
        }
        if index == Some(0) || was_empty {
            self.fire("PublicEventVoteEnded", vec![EventArg::Int(m.winning_choice.into())]);
        }
    }

    /// `FUN_1405f4d60`: votes for a choice of the front vote, when the choice has a description; the vote is no
    /// longer votable (`+0x10`) and 0x06EE goes out. **PROVISIONAL**: a choice past the fifth reads past the row
    /// in the client; here it has no description, so nothing is sent.
    pub fn cast_public_event_vote(&self, choice: u32) {
        let mut votes = self.public_event_votes.borrow_mut();
        let Some(v) = votes.first_mut() else { return };
        let Some(row) = self.public_event_tables.votes.get(&v.vote) else { return };
        if row.options.get(choice as usize).is_none_or(|t| t.is_empty()) {
            return;
        }
        v.can_vote = false;
        let request = PublicEventCastVote {
            public_event_id: v.event as u16,
            vote_id: v.vote as u16,
            vote_context_id: v.context as u16,
            choice_index: choice,
        };
        drop(votes);
        self.push_request(ClientRequest::PublicEventCastVote(request));
    }

    /// 0x00D6 (`FUN_1405f3b60`): the event's result.
    pub(crate) fn public_event_end(&self, m: &PublicEventEnd) {
        if let Some(e) = self.public_events.borrow_mut().get_mut(&u32::from(m.public_event_id)) {
            e.result = Some(m.result);
        }
    }
}

/// A `Game.PublicEvent` object: a `PublicEvent.tbl` id.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LuaPublicEvent(pub u32);

fn event_of(v: &Value) -> Option<LuaPublicEvent> {
    let Value::UserData(ud) = v else { return None };
    ud.borrow::<LuaPublicEvent>().ok().map(|e| *e)
}

/// `FUN_1405f82a0`: Warplot, the battlegrounds (`2..=6`) and Arena (`10`).
fn is_pvp_event_type(event_type: u32) -> bool {
    matches!(event_type, 2..=6 | 10)
}

impl UserData for LuaPublicEvent {
    fn add_methods<M: UserDataMethods<Self>>(m: &mut M) {
        // 0x140687820. **PROVISIONAL**: equal when both name the same event.
        m.add_meta_function("__eq", |_, (a, b): (Value, Value)| {
            Ok(matches!((event_of(&a), event_of(&b)), (Some(a), Some(b)) if a == b))
        });
        // FUN_140689a50: a table of the event's visible objectives (vtable `+0x1e8` false), from the joined event
        // the client manager holds (`FUN_140498a40(DAT_140c65980, id)`); empty without a player, for anything but
        // an event, or for an event the player has not joined. The joined events' objectives are not kept yet, so
        // one of those raises the catalogue's error.
        m.add_function("GetObjectives", |lua, this: Value| {
            let t = lua.create_table()?;
            let (Some(e), Some(u)) = (event_of(&this), units(lua)) else { return Ok(t) };
            if u.player().is_none() || !u.public_events().contains_key(&e.0) {
                return Ok(t);
            }
            Err(mlua::Error::runtime(
                "PublicEvent:GetObjectives is not implemented for a joined event (client FUN_140689a50)",
            ))
        });
        // FUN_1406899b0: false without a player or for an event not in the client manager (`FUN_140498a40`), else
        // its vtable `+0x68` (`0x14038c790`), which reads `event + 0x18`: 0x0112's handler (`FUN_1405f2ae0`) sets
        // it to 1, and refuses an event already active. **PROVISIONAL**: where the client clears it on 0x0113 is
        // not traced (the leave handler `FUN_1405f2e90` resets the event through vtable `+0xb8`); here a left
        // event is dropped from the joined events, so it reads false.
        m.add_function("IsActive", |lua, this: Value| {
            let (Some(e), Some(u)) = (event_of(&this), units(lua)) else { return Ok(false) };
            Ok(u.player().is_some() && u.public_events().contains_key(&e.0))
        });
        // FUN_14068a500: `{ { tHexes = { Vector2, ... }, tIndicator = Vector3 }, ... }` over the event's locations
        // (see `path_episode::push_map_regions`), keeping those in this world that share the player's phases (the
        // same test as `Units::location_in_world`). Empty without a player. An event the player has not joined
        // uses its row's `worldLocation2Id`; a joined one reads the client manager's event (`FUN_140498a40`,
        // vtable `+0x158`), whose location list is not kept yet, so it raises an error.
        m.add_function("GetMapRegions", |lua, this: Value| {
            let t = lua.create_table()?;
            let (Some(e), Some(u)) = (event_of(&this), units(lua)) else { return Ok(t) };
            if u.player().is_none() {
                return Ok(t);
            }
            if u.public_events().contains_key(&e.0) {
                return Err(mlua::Error::runtime(
                    "PublicEvent:GetMapRegions is not implemented for a joined event (client FUN_14068a500)",
                ));
            }
            let world = crate::gamelib::game_info(lua).map_or(0, |i| i.world_id.get());
            let locations = u.public_event_tables.locations.get(&e.0).copied().into_iter();
            let locations = locations.filter(|&l| u.location_in_world(world, l)).collect();
            crate::path_episode::push_map_regions(lua, &u, &t, locations)?;
            Ok(t)
        });
        // FUN_14068b750: the row's `publicEventTypeEnum` (the manager's event, vtable `+0x28` `0x1405f6df0`), nil
        // without a player or a row. The manager holds an event per row (`FUN_140498a40`), so one the player has
        // not joined has its type too.
        m.add_function("GetEventType", |lua, this: Value| {
            let (Some(e), Some(u)) = (event_of(&this), units(lua)) else { return Ok(None) };
            Ok(u.player().and_then(|_| u.public_event_tables.types.get(&e.0).copied()))
        });
        // FUN_14068b140: false without a player or for an event not active (vtable `+0x68`, see `IsActive`), else
        // whether its type is a PvP one (vtable `+0x98`, `FUN_1405f82a0`).
        m.add_function("HasLiveStats", |lua, this: Value| {
            let (Some(e), Some(u)) = (event_of(&this), units(lua)) else { return Ok(false) };
            let active = u.player().is_some() && u.public_events().contains_key(&e.0);
            Ok(active && u.public_event_tables.types.get(&e.0).is_some_and(|&t| is_pvp_event_type(t)))
        });
        for &(name, addr) in PUBLIC_EVENT_NOT_BUILT {
            m.add_function(name, move |_, _: MultiValue| -> mlua::Result<()> {
                Err(mlua::Error::runtime(format!("PublicEvent:{name} is not implemented (client FUN_{addr:x})")))
            });
        }
    }
}

/// The `Game.PublicEvent` methods not built here.
const PUBLIC_EVENT_NOT_BUILT: &[(&str, u64)] = &[
    ("RequestScoreboard", 0x140689580),
    ("GetName", 0x1406896f0),
    ("GetId", 0x140689920),
    ("GetObjective", 0x140689c70),
    ("GetElapsedTime", 0x140689da0),
    ("GetTotalTime", 0x140689e60),
    ("GetJoinedTeam", 0x140689f20),
    ("GetTeamCount", 0x140689fd0),
    ("GetMapZone", 0x14068a090),
    ("GetLocations", 0x14068a1a0),
    ("ShowHintArrow", 0x14068ad40),
    ("GetTrackedUnits", 0x14068adb0),
    ("GetLiveStats", 0x14068afb0),
    ("GetMyStats", 0x14068b1f0),
    ("GetStatsToDisplay", 0x14068b410),
    ("GetTrackedSpawns", 0x14068b570),
    ("GetParentEvent", 0x14068b800),
    ("GetRewardType", 0x14068b8d0),
    ("GetRewardThreshold", 0x14068b990),
    ("ShouldShowOnMiniMapEdge", 0x14050d090),
    ("GetLiveEvent", 0x14068ba90),
    ("PrepareInfractionReport", 0x14068bb80),
    ("GetStat", 0x14068bd60),
    ("ShouldShowMedalsUI", 0x14068be30),
    ("IsPriorityDisplay", 0x14068bf30),
    ("GetEndMessage", 0x14068bff0),
    ("ShouldUseCustomTracker", 0x14068c220),
];

/// `PublicEventsLib` (`0x140b76100`): `GetActivePublicEventList`.
#[derive(Default)]
pub struct PublicEventsLib;

impl ApiModule for PublicEventsLib {
    fn name(&self) -> &'static str {
        "PublicEventsLib"
    }

    fn preload(&self) -> bool {
        true
    }

    fn build(&self, lua: &Lua) -> mlua::Result<Table> {
        let t = lua.create_table()?;
        crate::catalog::set_library_constants(lua, &t, "PublicEventsLib")?;
        t.set(
            "GetActivePublicEventList",
            lua.create_function(|lua, ()| {
                let list = lua.create_table()?;
                let Some(u) = units(lua) else { return Ok(list) };
                for &id in u.active_public_events().iter() {
                    if u.public_event_tables.events.get(&id) == Some(&false) {
                        list.raw_set(id, LuaPublicEvent(id))?;
                    }
                }
                Ok(list)
            })?,
        )?;
        Ok(t)
    }
}

/// `PublicEvent` (preloaded, `FUN_140687d40`). Natives not built here raise the catalogue's errors.
#[derive(Default)]
pub struct PublicEventLib;

impl ApiModule for PublicEventLib {
    fn name(&self) -> &'static str {
        "PublicEvent"
    }

    fn preload(&self) -> bool {
        true
    }

    fn build(&self, lua: &Lua) -> mlua::Result<Table> {
        let t = lua.create_table()?;
        // `FUN_140688c50`: a list of the manager's active events as `PublicEvent` objects, skipping `LiveEvent` rows
        // flagged 0x8. Empty when the player is in none; with any, the objects are not built, so it raises.
        t.set(
            "GetActiveEvents",
            lua.create_function(|lua, ()| {
                let joined = units(lua).is_some_and(|u| !u.public_events().is_empty());
                if joined {
                    return Err(mlua::Error::runtime(
                        "PublicEvent.GetActiveEvents is not implemented for joined events (the PublicEvent object)",
                    ));
                }
                Ok(Value::Table(lua.create_table()?))
            })?,
        )?;
        // FUN_140688eb0: the front vote as `{ strSprite, fTimeRemaining, strTitle, strDescription, arOptions }`, or
        // nil without one. `fTimeRemaining` is the row's duration less the time since the vote started, an unsigned
        // millisecond count (so past the end it wraps to a large value), in seconds. `arOptions` lists the choices
        // whose description (`Option0n`) has text, each `{ nChoice, strChoiceDescription, strLabel, nTally }`, with
        // the 0-based choice, its label (nil without one) and its tally (0 when none came).
        t.set(
            "GetActiveVote",
            lua.create_function(|lua, ()| {
                let Some(u) = units(lua) else { return Ok(Value::Nil) };
                let votes = u.public_event_votes();
                let Some(v) = votes.first() else { return Ok(Value::Nil) };
                let Some(row) = u.public_event_tables.votes.get(&v.vote) else { return Ok(Value::Nil) };
                let t = lua.create_table()?;
                t.set("strSprite", row.sprite.as_str())?;
                let remaining = row.duration_ms.wrapping_add(v.start).wrapping_sub(u.clock());
                t.set("fTimeRemaining", f64::from(remaining as f32 * 0.001f32))?;
                t.set("strTitle", row.title.as_str())?;
                t.set("strDescription", row.description.as_str())?;
                let options = lua.create_table()?;
                for (i, (description, label)) in row.options.iter().zip(&row.labels).enumerate() {
                    if description.is_empty() {
                        continue;
                    }
                    let choice = i as u32;
                    let o = lua.create_table()?;
                    o.set("nChoice", choice)?;
                    o.set("strChoiceDescription", description.as_str())?;
                    o.set("strLabel", label.as_deref())?;
                    o.set("nTally", v.tallies.get(&choice).copied().unwrap_or(0))?;
                    options.raw_set(options.raw_len() + 1, o)?;
                }
                t.set("arOptions", options)?;
                Ok(Value::Table(t))
            })?,
        )?;
        // 0x140689520: whether the front vote is still votable; false without one.
        t.set(
            "CanVote",
            lua.create_function(|lua, ()| {
                Ok(units(lua).is_some_and(|u| u.public_event_votes().first().is_some_and(|v| v.can_vote)))
            })?,
        )?;
        // FUN_140689480: votes the 0-based choice (a non-number is 0) of the front vote (`FUN_1405f4d60`).
        t.set(
            "CastVote",
            lua.create_function(|lua, choice: Value| {
                let Some(u) = units(lua) else { return Ok(()) };
                let choice = match choice {
                    Value::Integer(i) => i as u32,
                    Value::Number(n) => n as i32 as u32,
                    Value::String(ref s) => {
                        let n = s.to_str().ok().and_then(|s| s.trim().parse::<f64>().ok());
                        n.map_or(0, |n| n as i32 as u32)
                    }
                    _ => 0,
                };
                u.cast_public_event_vote(choice);
                Ok(())
            })?,
        )?;
        // FUN_140687900: whether the value's metatable is `Game.PublicEvent`'s.
        t.set("is", lua.create_function(|_, v: Value| Ok(event_of(&v).is_some()))?)?;
        crate::catalog::set_library_constants(lua, &t, "PublicEvent")?;
        Ok(t)
    }
}
