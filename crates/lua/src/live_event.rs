//! `LiveEventsLib` (preloaded, `FUN_1406f3ad0`) and the `Game.LiveEvent` object: the live events running on the realm,
//! which the Welcome window lists (`LiveEvents.lua`).
//!
//! The client keeps the started events in a map at `DAT_140c65988 + 0xd8`, by id.
//!
//! **PROVISIONAL**: what fills that map. No message of its own was found, but `PublicEvent.tbl` ties a public event to
//! the live event it runs for (`liveEventIdLifetime`), and 0x0700 ActivePublicEventState lists the active public events.
//! On the test server 0x0700 names event 671 at world entry, whose live event is 14, "Protostar Winterfest", the one
//! the real client's Welcome window shows there. So a live event runs here while one of its public events is active,
//! and `BonusEventsChanged` fires when that changes the bonus list.
//!
//! **PROVISIONAL**: the object's getters are not read. They answer the `LiveEvent.tbl` columns their names and
//! `LiveEvents.lua`'s use of them say.
//!
//! Not yet: `GetVisibleLiveEventList`, `GetActiveLiveEvents` and `GetLiveEvent`, which no stock addon calls.

use std::collections::{BTreeMap, BTreeSet};

use mlua::{Lua, Table, UserData, UserDataMethods, Value};

use crate::item::LuaItem;
use crate::module::ApiModule;
use crate::public_event::LuaPublicEvent;
use crate::unit::{units, Units};

/// `LiveEvent.LiveEventFlags.SuccessOnExpire`.
const SUCCESS_ON_EXPIRE: u32 = 0x4;
/// `LiveEvent.LiveEventFlags.BonusEvent`: `GetBonusLiveEventList` lists it.
const BONUS_EVENT: u32 = 0x20;
/// `PublicEventType_LiveEvent`: the public event a live event's progress runs as.
const PUBLIC_EVENT_TYPE_LIVE: u32 = 16;
const FACTION_DOMINION: u32 = 166;
const FACTION_EXILE: u32 = 167;

/// A `LiveEvent.tbl` row, with its texts.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct LiveEventRow {
    /// `liveEventTypeEnum`.
    pub kind: u32,
    /// `maxValue`.
    pub max_value: u32,
    /// `flags` (`+0x0c`).
    pub flags: u32,
    /// `liveEventCategoryEnum`.
    pub category: u32,
    /// `liveEventIdParent`, 0 for none.
    pub parent: u32,
    pub name: String,
    pub summary: String,
    /// `iconPath`.
    pub icon: String,
    /// `iconPathButton`.
    pub button_icon: String,
    /// `spritePathTitle`.
    pub title_sprite: String,
    /// `spritePathBackground`.
    pub background: String,
    /// `currencyTypeIdEarned`, 0 for none.
    pub currency: u32,
    /// `localizedTextIdCurrencyEarnedTooltip`'s text, the key of the tooltip's string.
    pub currency_tooltip: String,
    /// `worldLocation2IdExile` / `worldLocation2IdDominion`.
    pub locations: [u32; 2],
    /// `item2Id` of its `LiveEventDisplayItem.tbl` rows, in table order.
    pub items: Vec<u32>,
}

/// `LiveEvent.tbl` by id.
#[derive(Debug, Clone, Default)]
pub struct LiveEventTables {
    pub rows: BTreeMap<u32, LiveEventRow>,
}

impl Units {
    /// Sets the `LiveEvent.tbl` data.
    pub fn with_live_event_tables(mut self, tables: LiveEventTables) -> Units {
        self.live_event_tables = tables;
        self
    }

    /// The running live events whose row is flagged as a bonus event (`FUN_1406f37f0`), by id.
    pub fn bonus_live_events(&self) -> BTreeSet<u32> {
        let events = &self.public_event_tables.live_events;
        let running = self.active_public_events();
        let running = running.iter().filter_map(|id| events.get(id).copied());
        running.filter(|id| self.live_event_tables.rows.get(id).is_some_and(|r| r.flags & BONUS_EVENT != 0)).collect()
    }

    /// The active public event of type 16 that runs for a live event.
    fn live_public_event(&self, live: u32) -> Option<u32> {
        let tables = &self.public_event_tables;
        let running = self.active_public_events();
        running.iter().copied().find(|id| {
            tables.live_events.get(id) == Some(&live) && tables.types.get(id) == Some(&PUBLIC_EVENT_TYPE_LIVE)
        })
    }
}

/// A `Game.LiveEvent` object (`FUN_1406b91f0`): a `LiveEvent.tbl` id.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LuaLiveEvent(pub u32);

fn live_event_of(v: &Value) -> Option<LuaLiveEvent> {
    let Value::UserData(ud) = v else { return None };
    ud.borrow::<LuaLiveEvent>().ok().map(|e| *e)
}

/// `f` of the row `this` names, nil without one.
fn with_row<R>(lua: &Lua, this: &Value, f: impl FnOnce(&LiveEventRow) -> R) -> Option<R> {
    let id = live_event_of(this)?.0;
    units(lua)?.live_event_tables.rows.get(&id).map(f)
}

/// `GetStartLocation`: `{ tPosition, nMapZoneId }` of the location for the player's faction, nil without one.
fn start_location(lua: &Lua, this: &Value) -> mlua::Result<Option<Table>> {
    let Some([exile, dominion]) = with_row(lua, this, |r| r.locations) else { return Ok(None) };
    let Some(u) = units(lua) else { return Ok(None) };
    let id = match u.player().and_then(|p| u.get(p)).map_or(0, |p| p.initial_faction) {
        FACTION_EXILE => exile,
        FACTION_DOMINION => dominion,
        _ => 0,
    };
    let Some(place) = u.path_data.world_locations.get(&id) else { return Ok(None) };
    let position = lua.create_table()?;
    for (key, v) in ["x", "y", "z"].into_iter().zip(place.position) {
        position.set(key, v)?;
    }
    let t = lua.create_table()?;
    t.set("tPosition", position)?;
    t.set("nMapZoneId", u.location_map_zone(id))?;
    Ok(Some(t))
}

impl UserData for LuaLiveEvent {
    fn add_methods<M: UserDataMethods<Self>>(m: &mut M) {
        m.add_meta_function("__eq", |_, (a, b): (Value, Value)| {
            Ok(matches!((live_event_of(&a), live_event_of(&b)), (Some(a), Some(b)) if a == b))
        });
        m.add_function("GetId", |_, this: Value| Ok(live_event_of(&this).map(|e| e.0)));
        m.add_function("GetEventType", |lua, this: Value| Ok(with_row(lua, &this, |r| r.kind)));
        m.add_function("GetMaxValue", |lua, this: Value| Ok(with_row(lua, &this, |r| r.max_value)));
        m.add_function("ShouldSucceedOnExpire", |lua, this: Value| {
            Ok(with_row(lua, &this, |r| r.flags & SUCCESS_ON_EXPIRE != 0))
        });
        m.add_function("GetEventCategory", |lua, this: Value| Ok(with_row(lua, &this, |r| r.category)));
        m.add_function("GetParent", |lua, this: Value| {
            let parent = with_row(lua, &this, |r| r.parent).filter(|&p| p != 0);
            Ok(parent.map(LuaLiveEvent))
        });
        m.add_function("GetName", |lua, this: Value| Ok(with_row(lua, &this, |r| r.name.clone())));
        m.add_function("GetSummary", |lua, this: Value| Ok(with_row(lua, &this, |r| r.summary.clone())));
        m.add_function("GetIcon", |lua, this: Value| Ok(with_row(lua, &this, |r| r.icon.clone())));
        m.add_function("GetButtonIcon", |lua, this: Value| Ok(with_row(lua, &this, |r| r.button_icon.clone())));
        m.add_function("GetTitleSprite", |lua, this: Value| Ok(with_row(lua, &this, |r| r.title_sprite.clone())));
        m.add_function("GetBackgroundSprite", |lua, this: Value| Ok(with_row(lua, &this, |r| r.background.clone())));
        // 0 for an event that earns no currency (`LiveEvents.lua` compares with it).
        m.add_function("GetEarnedCurrencyType", |lua, this: Value| Ok(with_row(lua, &this, |r| r.currency)));
        m.add_function("GetEarnedCurrencyTooltip", |lua, this: Value| {
            Ok(with_row(lua, &this, |r| r.currency_tooltip.clone()))
        });
        // `{ tItems, tStoreLinks }`. No `LiveEventDisplayItem.tbl` row in build 16042 has a `storeLinkId`, so there
        // are no store links.
        m.add_function("GetDisplayItems", |lua, this: Value| {
            let Some(ids) = with_row(lua, &this, |r| r.items.clone()) else { return Ok(None) };
            let items = lua.create_table()?;
            for id in ids {
                items.raw_push(LuaItem::Data(id))?;
            }
            let t = lua.create_table()?;
            t.set("tItems", items)?;
            t.set("tStoreLinks", lua.create_table()?)?;
            Ok(Some(t))
        });
        m.add_function("GetActivePublicEvent", |lua, this: Value| {
            let Some(e) = live_event_of(&this) else { return Ok(None) };
            Ok(units(lua).and_then(|u| u.live_public_event(e.0)).map(LuaPublicEvent))
        });
        m.add_function("GetStartLocation", |lua, this: Value| start_location(lua, &this));
    }
}

/// `LiveEventsLib`. Natives not built here raise the catalogue's errors.
#[derive(Default)]
pub struct LiveEventsLib;

impl ApiModule for LiveEventsLib {
    fn name(&self) -> &'static str {
        "LiveEventsLib"
    }

    fn preload(&self) -> bool {
        true
    }

    fn build(&self, lua: &Lua) -> mlua::Result<Table> {
        let t = lua.create_table()?;
        // `FUN_1406f37f0`: a list of the started events whose `LiveEvent.tbl` row has flag 0x20, each as a
        // `LiveEvent` object; empty with no started event.
        t.set(
            "GetBonusLiveEventList",
            lua.create_function(|lua, ()| {
                let list = lua.create_table()?;
                for id in units(lua).map(|u| u.bonus_live_events()).unwrap_or_default() {
                    list.raw_push(LuaLiveEvent(id))?;
                }
                Ok(list)
            })?,
        )?;
        crate::catalog::set_library_constants(lua, &t, "LiveEventsLib")?;
        Ok(t)
    }
}
