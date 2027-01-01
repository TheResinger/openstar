//! The `Game.PublicEvent` and `Game.PublicEventObjective` objects, over the joined events of
//! [`crate::public_event`] (`spec/rules/public-events.md`).

use std::collections::BTreeSet;

use mlua::{Lua, MultiValue, Table, UserData, UserDataMethods, Value};

use crate::hint_arrow::PlaceOf;
use crate::live_event::LuaLiveEvent;
use crate::public_event::PublicEventObjectiveRow;
use crate::ui_event::EventArg;
use crate::unit::{units, Units};

/// A `Game.PublicEvent` object: a `PublicEvent.tbl` id.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LuaPublicEvent(pub u32);

pub(crate) fn event_of(v: &Value) -> Option<LuaPublicEvent> {
    let Value::UserData(ud) = v else { return None };
    ud.borrow::<LuaPublicEvent>().ok().map(|e| *e)
}

/// `FUN_1405f82a0`: Warplot, the battlegrounds (`2..=6`) and Arena (`10`).
fn is_pvp_event_type(event_type: u32) -> bool {
    matches!(event_type, 2..=6 | 10)
}

/// `publicEventFlags`: the medal bar on Normal and on Veteran difficulty, the event listed first, and no standard
/// tracker entry.
const EVENT_MEDALS_NORMAL: u32 = 0x1000;
const EVENT_MEDALS_VETERAN: u32 = 0x2000;
const EVENT_PRIORITY: u32 = 0x4000;
const EVENT_CUSTOM_TRACKER: u32 = 0x8000;
/// `publicEventObjectiveFlags`: on the minimap, and on its edge.
const OBJECTIVE_ON_MINIMAP: u32 = 0x400;
const OBJECTIVE_ON_MINIMAP_EDGE: u32 = 0x10000;
/// `publicEventObjectiveTypeSpecificFlags` of a warplot's points and pools: where they are.
const WARPLOT_NORTH: u32 = 0x80;
const WARPLOT_RED: u32 = 0x100;
const WARPLOT_CENTER: u32 = 0x200;
/// `PublicEventObjectiveType`: the two a team has.
const CAPTURE_POINT_DEFEND: u32 = 27;
const CAPTURE_POINT: u32 = 30;
/// `LiveEvent.flags` 0x8: told nobody of.
const SILENT_LIVE_EVENT: u32 = 0x8;
/// `MedalPoints` of `PublicEventStatType`.
const STAT_MEDAL_POINTS: u32 = 13;

impl Units {
    fn event_flags(&self, id: u32) -> u32 {
        self.public_event_tables.flags.get(&id).copied().unwrap_or(0)
    }

    /// The `WorldLocation2` ids of an event (`vtable + 0x158`): its row's and, for one the player joined, the
    /// server's, twice when both name it (checked against the real client on 2026-12-29); those of this world and phase.
    pub(crate) fn event_locations(&self, world: u32, id: u32) -> Vec<u32> {
        let mut locations: Vec<u32> = self.public_event_tables.locations.get(&id).copied().into_iter().collect();
        if let Some(e) = self.public_events().get(&id) {
            locations.extend(&e.locations);
        }
        locations.into_iter().filter(|&l| self.location_in_world(world, l)).collect()
    }

    /// An objective's (`FUN_1405f1830`): its row's and the server's, twice when both name it, as an event's (the real client
    /// has two regions where both do, 2026-12-29); those of this world and phase.
    pub(crate) fn objective_locations(&self, world: u32, id: u32) -> Vec<u32> {
        let Some(row) = self.public_event_tables.objectives.get(&id) else { return Vec::new() };
        let mut locations: Vec<u32> = [row.location].into_iter().filter(|&l| l != 0).collect();
        if let Some(e) = self.public_events().get(&row.event) {
            locations.extend(e.objective_locations.get(&id).into_iter().flatten());
        }
        locations.into_iter().filter(|&l| self.location_in_world(world, l)).collect()
    }

    /// Whether the live event has a row the player is told of.
    pub(crate) fn live_event_told(&self, live: u32) -> bool {
        self.live_event_tables.rows.get(&live).is_some_and(|r| r.flags & SILENT_LIVE_EVENT == 0)
    }

    /// The live event an objective under way counts for.
    fn objective_live_event(&self, id: u32, row: &PublicEventObjectiveRow) -> Option<&crate::live_event::LiveEventRow> {
        self.live_event_tables.rows.get(&row.live_event).filter(|_| self.event_objective_active(id))
    }

    /// `GetContestedAreaRatio` (`FUN_14068e520`), in percent: how far the point is from the player's team's side, below 0 when
    /// no team has it and the objective is not of that team (its row's, vtable `+0x170`, `FUN_1405f6c40`).
    fn contested_ratio(&self, id: u32, row: &PublicEventObjectiveRow) -> f32 {
        let (state, mine) = (self.event_objective(id), self.public_events().get(&row.event).map_or(0, |e| e.team));
        let ratio = match state.count {
            0 if mine == row.team => state.ratio,
            0 => -state.ratio,
            owner if owner == mine => 1.0 - state.ratio,
            _ => state.ratio,
        };
        ratio * 100.0
    }

    /// How many teams the event has (`event + 0xa8`), 1 when it lists none. **PROVISIONAL**: what fills that list is not read.
    /// It is taken to be the teams of the event's objectives: two for the shipped PvP events, and one or none for the others.
    fn event_team_count(&self, id: u32) -> usize {
        let of_event = self.public_event_tables.objectives.values().filter(|r| r.event == id && r.team != 0);
        of_event.map(|r| r.team).collect::<BTreeSet<_>>().len().max(1)
    }

    /// The units the event (0x08BB, 0x08BC) or, with `objective`, the objective marks, in id order.
    pub(crate) fn marked_units(&self, id: u32, objective: bool) -> Vec<u32> {
        let marks = |u: &crate::unit::UnitState| if objective { &u.event_objectives } else { &u.events }.contains(&id);
        let units = self.units.borrow();
        let mut marked: Vec<u32> = units.iter().filter(|(_, u)| marks(u)).map(|(&id, _)| id).collect();
        marked.sort_unstable();
        marked
    }

    /// The objective's text for the player's team or, for another team, the other one (`FUN_14068d5b0`,
    /// `FUN_14068d8a0`). **PROVISIONAL**: the state strings of a `State` objective and `bShowCount` are left out.
    fn objective_text(&self, id: u32, short: bool) -> String {
        let row = self.public_event_tables.objectives.get(&id);
        let text = self.public_event_tables.objective_texts.get(&id);
        let (Some(row), Some(text)) = (row, text) else { return String::new() };
        let team = self.public_events().get(&row.event).map_or(0, |e| e.team);
        match (team == row.team, short) {
            (true, false) => &text.description,
            (true, true) => &text.short,
            (false, false) => &text.other_description,
            (false, true) => &text.other_short,
        }
        .clone()
    }
}

fn current_world(lua: &Lua) -> u32 {
    crate::gamelib::game_info(lua).map_or(0, |i| i.world_id.get())
}

/// `{ Vector3, ... }` of the locations. **PROVISIONAL**: what `GetLocations` (`FUN_14068a1a0`, `FUN_14068f2f0`) pushes
/// is taken from the addons, which hand each entry to the minimap as a position.
fn position_list(lua: &Lua, u: &Units, locations: Vec<u32>) -> mlua::Result<Table> {
    let t = lua.create_table()?;
    let new_vector3: mlua::Function = lua.globals().get::<Table>("Vector3")?.get("New")?;
    for l in locations {
        if let Some(loc) = u.path_data().world_locations.get(&l) {
            let [x, y, z] = loc.position;
            t.raw_push(new_vector3.call::<Value>((x, y, z))?)?;
        }
    }
    Ok(t)
}

fn unit_list(lua: &Lua, u: &Units, units: Vec<u32>) -> mlua::Result<Table> {
    let list = lua.create_table()?;
    for id in units {
        list.raw_push(crate::unit::push_unit(lua, u, id)?)?;
    }
    Ok(list)
}

/// The event `this` names, with the units; `None` for anything else or without a player.
fn with_player(lua: &Lua, this: &Value) -> Option<(u32, std::rc::Rc<Units>)> {
    let (event, u) = (event_of(this)?, units(lua)?);
    u.player()?;
    Some((event.0, u))
}

impl UserData for LuaPublicEvent {
    fn add_methods<M: UserDataMethods<Self>>(m: &mut M) {
        // 0x140687820. **PROVISIONAL**: equal when both name the same event.
        m.add_meta_function("__eq", |_, (a, b): (Value, Value)| {
            Ok(matches!((event_of(&a), event_of(&b)), (Some(a), Some(b)) if a == b))
        });
        // 0x140689920: the row's id.
        m.add_function("GetId", |_, this: Value| Ok(event_of(&this).map(|e| e.0)));
        // 0x1406896f0: the row's name. **PROVISIONAL**: nil without a row.
        m.add_function("GetName", |lua, this: Value| {
            let (Some(e), Some(u)) = (event_of(&this), units(lua)) else { return Ok(None) };
            Ok(u.public_event_tables.names.get(&e.0).cloned())
        });
        // FUN_140689a50: a table of the event's visible objectives (vtable `+0x1e8` false), from the event the client
        // manager holds (`FUN_140498a40(DAT_140c65980, id)`); empty without a player, for anything but an event, or
        // for an event the player never joined. **PROVISIONAL**: in id order.
        m.add_function("GetObjectives", |lua, this: Value| {
            let t = lua.create_table()?;
            let Some((id, u)) = with_player(lua, &this) else { return Ok(t) };
            let joined = u.public_events().get(&id).map(|e| e.objectives.keys().copied().collect::<Vec<_>>());
            for objective in joined.into_iter().flatten().filter(|&o| !u.event_objective_hidden(o)) {
                t.raw_push(LuaPublicEventObjective(objective))?;
            }
            Ok(t)
        });
        // FUN_140689c70: the event's objective of that id, hidden or not; nil when the server told of none.
        m.add_function("GetObjective", |lua, (this, objective): (Value, Value)| {
            let Some((id, u)) = with_player(lua, &this) else { return Ok(None) };
            let objective = crate::costume::int_arg(lua, objective, 0, "GetObjective")? as u32;
            let known = u.public_events().get(&id).is_some_and(|e| e.objectives.contains_key(&objective));
            Ok(known.then_some(LuaPublicEventObjective(objective)))
        });
        // FUN_1406899b0: false without a player or for an event not in the client manager (`FUN_140498a40`), else
        // its vtable `+0x68` (`0x14038c790`), which reads `event + 0x18`: 0x0112's handler (`FUN_1405f2ae0`) sets
        // it to 1 and 0x00D6 (`FUN_1405f30a0`) to 0; a left event reads false too.
        m.add_function("IsActive", |lua, this: Value| {
            Ok(with_player(lua, &this).is_some_and(|(id, u)| u.in_public_event(id)))
        });
        // FUN_14068a500: `{ { tHexes = { Vector2, ... }, tIndicator = Vector3 }, ... }` over the event's locations
        // (see `path_episode::push_map_regions`), keeping those in this world that share the player's phases (the
        // same test as `Units::location_in_world`). Empty without a player.
        m.add_function("GetMapRegions", |lua, this: Value| {
            let t = lua.create_table()?;
            let Some((id, u)) = with_player(lua, &this) else { return Ok(t) };
            let locations = u.event_locations(current_world(lua), id);
            crate::path_episode::push_map_regions(lua, &u, &t, locations)?;
            Ok(t)
        });
        // FUN_14068a1a0: where the event is.
        m.add_function("GetLocations", |lua, this: Value| {
            let Some((id, u)) = with_player(lua, &this) else { return lua.create_table() };
            position_list(lua, &u, u.event_locations(current_world(lua), id))
        });
        // FUN_14068b750: the row's `publicEventTypeEnum` (the manager's event, vtable `+0x28` `0x1405f6df0`), nil
        // without a player or a row. The manager holds an event per row (`FUN_140498a40`), so one the player has
        // not joined has its type too.
        m.add_function("GetEventType", |lua, this: Value| {
            Ok(with_player(lua, &this).and_then(|(id, u)| u.public_event_tables.types.get(&id).copied()))
        });
        // FUN_14068b140: false without a player or for an event not active (vtable `+0x68`, see `IsActive`), else
        // whether its type is a PvP one (vtable `+0x98`, `FUN_1405f82a0`).
        m.add_function("HasLiveStats", |lua, this: Value| {
            Ok(with_player(lua, &this).is_some_and(|(id, u)| {
                u.in_public_event(id) && u.public_event_tables.types.get(&id).is_some_and(|&t| is_pvp_event_type(t))
            }))
        });
        // FUN_140689da0, FUN_140689e60: both in milliseconds; the total is `failureTimeMs`, 0 for an untimed event.
        m.add_function("GetElapsedTime", |lua, this: Value| {
            Ok(with_player(lua, &this).map_or(0, |(id, u)| u.event_elapsed(id)))
        });
        m.add_function("GetTotalTime", |lua, this: Value| {
            let total = |(id, u): (u32, std::rc::Rc<Units>)| u.public_event_tables.failure_times.get(&id).copied();
            Ok(with_player(lua, &this).and_then(total).unwrap_or(0))
        });
        // FUN_14068bf30, FUN_14068c220.
        m.add_function("IsPriorityDisplay", |lua, this: Value| {
            Ok(with_player(lua, &this).is_some_and(|(id, u)| u.event_flags(id) & EVENT_PRIORITY != 0))
        });
        m.add_function("ShouldUseCustomTracker", |lua, this: Value| {
            Ok(with_player(lua, &this).is_some_and(|(id, u)| u.event_flags(id) & EVENT_CUSTOM_TRACKER != 0))
        });
        // FUN_14068be30: the row's flag for the world's difficulty (0x00F1; none before it).
        m.add_function("ShouldShowMedalsUI", |lua, this: Value| {
            Ok(with_player(lua, &this).is_some_and(|(id, u)| {
                let flag = match u.world.borrow().difficulty {
                    0 => EVENT_MEDALS_NORMAL,
                    1 => EVENT_MEDALS_VETERAN,
                    _ => 0,
                };
                u.event_flags(id) & flag != 0
            }))
        });
        // 0x14050d090 pushes false, whatever the event.
        m.add_function("ShouldShowOnMiniMapEdge", |_, _: MultiValue| Ok(false));
        // FUN_14068b8d0, and FUN_14068b990 -> FUN_1405f82d0: tier 1 to 3, any other 0.
        m.add_function("GetRewardType", |lua, this: Value| {
            let reward = |(id, u): (u32, std::rc::Rc<Units>)| u.public_events().get(&id).map(|e| e.reward_type);
            Ok(with_player(lua, &this).and_then(reward).unwrap_or(0))
        });
        m.add_function("GetRewardThreshold", |lua, (this, tier): (Value, Value)| {
            let Some((id, u)) = with_player(lua, &this) else { return Ok(0) };
            let tier = crate::costume::int_arg(lua, tier, 0, "GetRewardThreshold")? as u32;
            let events = u.public_events();
            let threshold = events.get(&id).and_then(|e| e.thresholds.get(tier.wrapping_sub(1) as usize));
            Ok(threshold.copied().unwrap_or(0))
        });
        // FUN_14068bd60: the player's own stat of that `PublicEventStatType`.
        m.add_function("GetStat", |lua, (this, stat): (Value, Value)| {
            let Some((id, u)) = with_player(lua, &this) else { return Ok(0) };
            let stat = crate::costume::int_arg(lua, stat, STAT_MEDAL_POINTS as i32, "GetStat")? as u32;
            let events = u.public_events();
            Ok(events.get(&id).and_then(|e| e.stats.get(&stat)).copied().unwrap_or(0))
        });
        // FUN_14068b1f0: the player's stats as a table; nil for an event never joined.
        m.add_function("GetMyStats", |lua, this: Value| {
            let Some((id, u)) = with_player(lua, &this) else { return Ok(Value::Nil) };
            let Some(stats) = u.public_events().get(&id).map(|e| e.stats.clone()) else { return Ok(Value::Nil) };
            u.my_stats_table(id, &stats, "strPlayerName").into_value(lua)
        });
        // 0x14068bff0: `localizedTextIdEnd`'s text, nil without one.
        m.add_function("GetEndMessage", |lua, this: Value| {
            let (Some(e), Some(u)) = (event_of(&this), units(lua)) else { return Ok(None) };
            Ok(u.public_event_tables.end_texts.get(&e.0).filter(|t| !t.is_empty()).cloned())
        });
        // FUN_140689580: `(bOn)`, any value but nil and false (`crate::public_event_stats`).
        m.add_function("RequestScoreboard", |lua, (this, on): (Value, Value)| {
            if let Some((id, u)) = with_player(lua, &this) {
                u.request_scoreboard(id, !matches!(on, Value::Nil | Value::Boolean(false)));
            }
            Ok(Value::Nil)
        });
        // FUN_140689f20: the player's team (`+0x170`), 0 for an event never joined.
        m.add_function("GetJoinedTeam", |lua, this: Value| {
            Ok(with_player(lua, &this).and_then(|(id, u)| u.public_events().get(&id).map(|e| e.team)).unwrap_or(0))
        });
        // FUN_140689fd0 (vtable `+0x178`, `0x1405f4210`), 0 for an event the player is not in.
        m.add_function("GetTeamCount", |lua, this: Value| {
            let joined = with_player(lua, &this).filter(|(id, u)| u.in_public_event(*id));
            Ok(joined.map_or(0, |(id, u)| u.event_team_count(id)))
        });
        // FUN_14068a090: the map zone at the row's `worldLocation2Id` (`FUN_140448be0`), 0 for none.
        m.add_function("GetMapZone", |lua, this: Value| {
            let zone = |(id, u): (u32, std::rc::Rc<Units>)| Some(u.location_map_zone(*u.public_event_tables.locations.get(&id)?));
            Ok(with_player(lua, &this).and_then(zone).unwrap_or(0))
        });
        // FUN_14068ad40 (vtable `+0x188`).
        m.add_function("ShowHintArrow", |lua, this: Value| {
            if let Some((id, u)) = with_player(lua, &this) {
                u.show_place_arrow(PlaceOf::Event(id));
            }
            Ok(())
        });
        // FUN_14068adb0, FUN_14068b570: the units here of the event's own (`+0xd0`), for one the player is in; else an empty
        // table and nil.
        m.add_function("GetTrackedUnits", |lua, this: Value| {
            let joined = with_player(lua, &this).filter(|(id, u)| u.in_public_event(*id));
            joined.map_or_else(|| lua.create_table(), |(id, u)| unit_list(lua, &u, u.marked_units(id, false)))
        });
        m.add_function("GetTrackedSpawns", |lua, this: Value| {
            let joined = with_player(lua, &this).filter(|(id, u)| u.in_public_event(*id));
            joined.map(|(id, u)| unit_list(lua, &u, u.marked_units(id, false))).transpose()
        });
        // FUN_14068afb0: nil for an event the player is not in.
        m.add_function("GetLiveStats", |lua, this: Value| {
            let Some((id, u)) = with_player(lua, &this).filter(|(id, u)| u.in_public_event(*id)) else {
                return Ok(Value::Nil);
            };
            let Some((board, team)) = u.public_events().get(&id).map(|e| (e.scoreboard.clone(), e.team)) else {
                return Ok(Value::Nil);
            };
            EventArg::Table(u.scoreboard_fields(id, &board, team, false).into()).into_value(lua)
        });
        // FUN_14068b410: the names of the stats' fields.
        m.add_function("GetStatsToDisplay", |lua, this: Value| {
            Ok(with_player(lua, &this).map(|(id, u)| u.stats_to_display(id)))
        });
        // FUN_14068b800, FUN_14068ba90: `publicEventIdParent`, nil without one; `liveEventIdLifetime` of an event the player
        // is in, but for one with flag 0x8.
        m.add_function("GetParentEvent", |lua, this: Value| {
            let parent = |(id, u): (u32, std::rc::Rc<Units>)| u.public_event_tables.parents.get(&id).copied();
            Ok(with_player(lua, &this).and_then(parent).map(LuaPublicEvent))
        });
        m.add_function("GetLiveEvent", |lua, this: Value| {
            let live = |(id, u): (u32, std::rc::Rc<Units>)| {
                let live = *u.public_event_tables.live_events.get(&id).filter(|_| u.in_public_event(id))?;
                u.live_event_told(live).then_some(LuaLiveEvent(live))
            };
            Ok(with_player(lua, &this).and_then(live))
        });
        m.add_function("PrepareInfractionReport", |lua, (this, place, reason): (Value, Value, Value)| {
            let Some((id, u)) = with_player(lua, &this) else { return Ok(None) };
            crate::public_event_stats::prepare_report(lua, &u, id, place, reason)
        });
    }
}

/// A `Game.PublicEventObjective` object: a `PublicEventObjective.tbl` id.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LuaPublicEventObjective(pub u32);

pub(crate) fn objective_of(v: &Value) -> Option<LuaPublicEventObjective> {
    let Value::UserData(ud) = v else { return None };
    ud.borrow::<LuaPublicEventObjective>().ok().map(|o| *o)
}

/// What `read` gives of the objective `this` and its row, nil for anything else.
fn of_objective<R>(lua: &Lua, this: &Value, read: impl FnOnce(&Units, u32, &PublicEventObjectiveRow) -> R) -> Option<R> {
    let (id, u) = (objective_of(this)?.0, units(lua)?);
    let row = u.public_event_tables.objectives.get(&id)?;
    Some(read(&u, id, row))
}

/// Registers a method that reads one value of the objective.
fn getter<M, R>(m: &mut M, name: &'static str, read: fn(&Units, u32, &PublicEventObjectiveRow) -> R)
where
    M: UserDataMethods<LuaPublicEventObjective>,
    R: mlua::IntoLua + 'static,
{
    m.add_function(name, move |lua, this: Value| match of_objective(lua, &this, read) {
        Some(value) => value.into_lua(lua),
        None => Ok(Value::Nil),
    });
}

impl UserData for LuaPublicEventObjective {
    fn add_methods<M: UserDataMethods<Self>>(m: &mut M) {
        // 0x140687ac0. **PROVISIONAL**: equal when both name the same objective.
        m.add_meta_function("__eq", |_, (a, b): (Value, Value)| {
            Ok(matches!((objective_of(&a), objective_of(&b)), (Some(a), Some(b)) if a == b))
        });
        // The rest by the row and the state the server told; **PROVISIONAL**: nil without a row.
        // 0x14068db80, 0x1406900a0, 0x140690160.
        getter(m, "GetObjectiveId", |_, id, _| id);
        getter(m, "GetObjectiveType", |_, _, r| r.kind);
        getter(m, "GetEvent", |_, _, r| LuaPublicEvent(r.event));
        getter(m, "GetCount", |u, id, _| u.event_objective_counts(id).map(|c| c.0));
        getter(m, "GetRequiredCount", |u, id, _| u.event_objective_counts(id).map(|c| c.1));
        getter(m, "ShowPercent", |_, _, r| r.shows_percent());
        getter(m, "ShowHealthBar", |_, _, r| r.shows_health_bar());
        // 0x14068dd50, 0x14068de40, 0x140690250, 0x140690730.
        getter(m, "GetStatus", |u, id, _| u.event_objective(id).status);
        getter(m, "GetNotificationMode", |u, id, _| u.event_objective(id).notification);
        getter(m, "IsBusy", |u, id, _| u.event_objective_busy(id));
        getter(m, "IsHidden", |u, id, _| u.event_objective_hidden(id));
        // 0x1406907f0, 0x140691380, 0x14068f140.
        getter(m, "GetCategory", |_, _, r| r.category);
        getter(m, "GetDisplayOrder", |_, _, r| r.display_order);
        getter(m, "GetTeam", |_, _, r| r.team);
        // 0x14068df30, 0x14068e020: milliseconds; the total is `failureTimeMs`.
        getter(m, "GetElapsedTime", |u, id, _| u.event_objective_elapsed(id));
        getter(m, "GetTotalTime", |_, _, r| r.failure_time_ms);
        // 0x14068d5b0, 0x14068d8a0: with the items and creatures the text names (`$m(item=6200)`).
        for (name, short) in [("GetDescription", false), ("GetShortDescription", true)] {
            m.add_function(name, move |lua, this: Value| {
                let read: fn(&Units, u32, &PublicEventObjectiveRow) -> String = match short {
                    false => |u, id, _| u.objective_text(id, false),
                    true => |u, id, _| u.objective_text(id, true),
                };
                Ok(of_objective(lua, &this, read).map(|t| crate::spell_tokens::format(lua, &t, &[])))
            });
        }
        // 0x140690f20, 0x140691150: the banners' texts, nil without one.
        getter(m, "GetJoinMessage", |u, id, _| {
            u.public_event_tables.objective_texts.get(&id).map(|t| t.join.clone()).filter(|t| !t.is_empty())
        });
        getter(m, "GetStartMessage", |u, id, _| {
            u.public_event_tables.objective_texts.get(&id).map(|t| t.start.clone()).filter(|t| !t.is_empty())
        });
        // 0x140690330, 0x140690410.
        getter(m, "ShouldShowOnMinimap", |_, _, r| r.flags & OBJECTIVE_ON_MINIMAP != 0);
        getter(m, "ShouldShowOnMinimapEdge", |_, _, r| r.flags & OBJECTIVE_ON_MINIMAP_EDGE != 0);
        // 0x14068dc10: the spell of the objective's 0x0176 shortcut (owner type 3), nil without one. **PROVISIONAL**: that it
        // asks nothing of the objective's status.
        getter(m, "GetSpell", |u, id, _| {
            Some(u.context_spell(3, id)).filter(|&spell| spell != 0).map(crate::buff::LuaSpell)
        });
        // 0x14068f2f0.
        m.add_function("GetLocations", |lua, this: Value| {
            let (Some(o), Some(u)) = (objective_of(&this), units(lua)) else { return lua.create_table() };
            position_list(lua, &u, u.objective_locations(current_world(lua), o.0))
        });
        // 0x14068f700: a region for each of its locations, then for each one 0x0138 gave it, with the zone each lies in
        // (`nWorldZoneId`). **PROVISIONAL**: a location of another world, which the client places by the socket that comes
        // with it (`FUN_14043e6d0`), is left out.
        m.add_function("GetMapRegions", |lua, this: Value| {
            let t = lua.create_table()?;
            let (Some(o), Some(u)) = (objective_of(&this), units(lua)) else { return Ok(t) };
            let world = current_world(lua);
            let mut locations = u.objective_locations(world, o.0);
            let event = u.public_event_tables.objectives.get(&o.0).map_or(0, |r| r.event);
            if let Some(e) = u.public_events().get(&event) {
                let regions = e.objective_regions.get(&o.0).into_iter().flatten().map(|r| r.1);
                locations.extend(regions.filter(|&l| u.location_in_world(world, l)));
            }
            for l in locations {
                let Some(loc) = u.path_data().world_locations.get(&l) else { continue };
                if let Some(region) = crate::path_episode::map_region(lua, loc, "tHexes")? {
                    region.set("nWorldZoneId", loc.zone)?;
                    t.raw_push(region)?;
                }
            }
            Ok(t)
        });
        // 0x14068f200 (vtable `+0x208`): the team that has a capture point, 0 for one nobody has or that is not under way.
        // **PROVISIONAL**: any other type's own team (`publicEventTeamId`); the slot of their class is not read, the real
        // client gave 1 for one of type 3 whose row has team 1 (2026-12-29).
        getter(m, "GetOwningTeam", |u, id, r| match r.kind {
            _ if !u.event_objective_active(id) => 0,
            CAPTURE_POINT_DEFEND | CAPTURE_POINT => u.event_objective(id).owner,
            _ => r.team,
        });
        // 0x14068fff0 (vtable `+0x1f8`, `0x1405f1b60`), of an objective under way.
        getter(m, "ShowHintArrow", |u, id, _| {
            if u.event_objective_active(id) {
                u.show_place_arrow(PlaceOf::Objective(id));
            }
            Value::Nil
        });
        // 0x140690500: the units here of the objective's own (`+0xa0`).
        m.add_function("GetTrackedUnits", |lua, this: Value| {
            let (Some(o), Some(u)) = (objective_of(&this), units(lua)) else { return lua.create_table() };
            let marked = if u.event_objective_active(o.0) { u.marked_units(o.0, true) } else { Vec::new() };
            unit_list(lua, &u, marked)
        });
        // 0x1406908b0: not for a state, a script without a maximum and a bomb; true for anything else.
        m.add_function("ShouldShowRequiredCount", |lua, this: Value| {
            Ok(of_objective(lua, &this, |_, _, r| !matches!(r.kind, 24 | 25 | 31)).unwrap_or(true))
        });
        // 0x140690990: `publicEventObjectiveIdParent` of an objective under way, nil without one.
        getter(m, "GetParentObjective", |u, id, r| {
            (r.parent != 0 && u.event_objective_active(id)).then_some(LuaPublicEventObjective(r.parent))
        });
        // 0x140690aa0, 0x140690c20: the name and the summary, with the player as its argument, of the `liveEventIdCounter`
        // of an objective under way; nil without one.
        getter(m, "GetLiveEventName", |u, id, r| u.objective_live_event(id, r).map(|e| e.name.clone()));
        getter(m, "GetLiveEventSummary", |u, id, r| {
            u.objective_live_event(id, r).map(|e| u.format_args(&e.summary, u.player_arg().as_slice()))
        });
        // 0x140690e80.
        getter(m, "GetMedalPoints", |_, _, r| r.medal_points);
        // 0x14068e420, 0x14068e520: of a contested area (type 23) under way, else 0.
        getter(m, "GetContestedAreaOwningTeam", |u, id, r| {
            if r.kind == 23 && u.event_objective_active(id) { u.event_objective(id).count } else { 0 }
        });
        getter(m, "GetContestedAreaRatio", |u, id, r| {
            f64::from(if r.kind == 23 && u.event_objective_active(id) { u.contested_ratio(id, r) } else { 0.0 })
        });
        // 0x14068e6c0: what a depot of virtual items (type 28) under way holds, each as `FUN_140416130` has a virtual item.
        m.add_function("GetVirtualDepotItems", |lua, this: Value| {
            let list = lua.create_table()?;
            let held = of_objective(lua, &this, |u, id, r| {
                let active = u.event_objective_active(id);
                u.public_events().get(&r.event).filter(|_| active).and_then(|e| e.depots.get(&id)).cloned()
            });
            let data = crate::item::data(lua);
            for (item, count) in held.flatten().unwrap_or_default() {
                if let Some(t) = crate::item::virtual_item_table(lua, &data, item, count)? {
                    list.raw_push(t)?;
                }
            }
            Ok(list)
        });
        // 0x14068e970: `{ bNorthSide }` of an objective under way, with `bRedSide` and `bCenter` for a resource pool (21) or
        // a capture point (30), by `publicEventObjectiveTypeSpecificFlags` (the row's `+0x0c`); else an empty table.
        m.add_function("GetWarplotLocation", |lua, this: Value| {
            let t = lua.create_table()?;
            let row = of_objective(lua, &this, |u, id, r| u.event_objective_active(id).then_some(*r)).flatten();
            if let Some(row) = row {
                t.set("bNorthSide", row.type_flags & WARPLOT_NORTH != 0)?;
                if matches!(row.kind, 21 | 30) {
                    t.set("bRedSide", row.type_flags & WARPLOT_RED != 0)?;
                    t.set("bCenter", row.type_flags & WARPLOT_CENTER != 0)?;
                }
            }
            Ok(t)
        });
    }
}
