//! The public events the player is in (`CPublicEventClientManager`, `DAT_140c65980`, `spec/rules/public-events.md`)
//! and `PublicEvent.GetActiveEvents`.
//!
//! Kept here: the joined events by `PublicEvent.tbl` id, with their team, from 0x0112 PublicEventJoin
//! (`FUN_1405f2ae0`), until 0x0113 PublicEventLeave removes one; 0x00D6 PublicEventEnd records its result
//! (`event + 0x1d0`).
//!
//! The zone's active events (`CPublicEventDataManager`, `DAT_140c65988 + 0xd0`) come from 0x0700
//! ActivePublicEventState (`FUN_140496b10`): `active` adds the id and fires `PublicEventStart(event)`, else it is
//! removed and `PublicEventCleared(event)` fires (`spec/protocol/0x0700-ActivePublicEventState.md`).
//! `PublicEventsLib.GetActivePublicEventList()` (`FUN_140762360`) is `{ [id] = event }` over them, for ids with a
//! `PublicEvent.tbl` row (`DAT_140c65988 + 0x10`) whose `liveEventIdLifetime` (`+0x24`) is not a `LiveEvent.tbl`
//! row with flag 0x8 (`+0x0c`). **PROVISIONAL**: the two events fire only for ids with a `PublicEvent.tbl` row.
//!
//! `PublicEvent:IsActive` reads the joined events; `GetObjectives` and `GetMapRegions` serve the events not joined (see each).
//!
//! Not yet: the `PublicEvent` object's other methods (`FUN_140432c80` pushes it), objectives, stats, timers, votes, and the
//! events the client fires (`PublicEventStart`, `PublicEventLeave`, `PublicEventEnd`, ...).

use std::collections::BTreeMap;

use mlua::{Lua, MultiValue, Table, UserData, UserDataMethods, Value};
use openstar_wire::{ActivePublicEventState, PublicEventEnd, PublicEventJoin, PublicEventLeave};

use crate::module::ApiModule;
use crate::ui_event::EventArg;
use crate::unit::{units, Units};

/// A joined event.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct PublicEventState {
    /// `event + 0xb8`: the `PublicEventTeam.tbl` id.
    pub team: u32,
    /// `event + 0x1d0`: the `PublicEventParticipantRemoveReason` from 0x00D6, once it ended.
    pub result: Option<u32>,
}

/// What the public event objects read of the tables.
#[derive(Debug, Clone, Default)]
pub struct PublicEventTables {
    /// `PublicEvent.tbl` ids, with whether their `liveEventIdLifetime` is a `LiveEvent.tbl` row with flag 0x8
    /// (left out of `GetActivePublicEventList`).
    pub events: std::collections::HashMap<u32, bool>,
    /// `PublicEvent.tbl` `worldLocation2Id` (`row + 0x14`) by id, for the rows that have one.
    pub locations: std::collections::HashMap<u32, u32>,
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
        if m.active {
            self.active_public_events.borrow_mut().insert(id);
        } else {
            self.active_public_events.borrow_mut().remove(&id);
        }
        if self.public_event_tables.events.contains_key(&id) {
            let name = if m.active { "PublicEventStart" } else { "PublicEventCleared" };
            self.fire(name, vec![EventArg::PublicEvent(id)]);
        }
    }

    /// The joined events by `PublicEvent.tbl` id.
    pub fn public_events(&self) -> std::cell::Ref<'_, BTreeMap<u32, PublicEventState>> {
        self.public_events.borrow()
    }

    /// 0x0112: joins (or rejoins) the event.
    pub(crate) fn public_event_join(&self, m: &PublicEventJoin) {
        let state = PublicEventState { team: m.joined_team_id.into(), result: None };
        self.public_events.borrow_mut().insert(m.public_event_id.into(), state);
    }

    /// 0x0113 (`vtable + 0xe0`, `FUN_1405f2e90`): leaves the event.
    pub(crate) fn public_event_leave(&self, m: &PublicEventLeave) {
        self.public_events.borrow_mut().remove(&u32::from(m.public_event_id));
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
    ("HasLiveStats", 0x14068b140),
    ("GetMyStats", 0x14068b1f0),
    ("GetStatsToDisplay", 0x14068b410),
    ("GetTrackedSpawns", 0x14068b570),
    ("GetEventType", 0x14068b750),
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
        // FUN_140687900: whether the value's metatable is `Game.PublicEvent`'s.
        t.set("is", lua.create_function(|_, v: Value| Ok(event_of(&v).is_some()))?)?;
        crate::catalog::set_library_constants(lua, &t, "PublicEvent")?;
        Ok(t)
    }
}
