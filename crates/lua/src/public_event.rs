//! The public events the player is in (`CPublicEventClientManager`, `DAT_140c65980`, `spec/rules/public-events.md`)
//! and `PublicEvent.GetActiveEvents`.
//!
//! Kept here: the joined events by `PublicEvent.tbl` id, with their team, from 0x0112 PublicEventJoin
//! (`FUN_1405f2ae0`), until 0x0113 PublicEventLeave removes one; 0x00D6 PublicEventEnd records its result
//! (`event + 0x1d0`).
//!
//! Not yet: the `PublicEvent` object (`FUN_140432c80`) and its methods, objectives, stats, timers, votes, and the
//! events the client fires (`PublicEventStart`, `PublicEventLeave`, `PublicEventEnd`, ...).

use std::collections::BTreeMap;

use mlua::{Lua, Table, Value};
use openstar_wire::{PublicEventEnd, PublicEventJoin, PublicEventLeave};

use crate::module::ApiModule;
use crate::unit::{units, Units};

/// A joined event.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct PublicEventState {
    /// `event + 0xb8`: the `PublicEventTeam.tbl` id.
    pub team: u32,
    /// `event + 0x1d0`: the `PublicEventParticipantRemoveReason` from 0x00D6, once it ended.
    pub result: Option<u32>,
}

impl Units {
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
        crate::catalog::set_library_constants(lua, &t, "PublicEvent")?;
        Ok(t)
    }
}
