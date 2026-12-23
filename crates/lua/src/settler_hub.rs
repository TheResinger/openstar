//! The Settler hubs and infrastructures (the settler hub manager, `DAT_140c65960`, built by `FUN_1404931c0`;
//! `spec/rules/paths.md` §2.1, §2.4) and the `PlayerPathLib` natives that read them: `GetSettlerHubValues`,
//! `GetCurrentSettlerHubMission`, `GetCurrentSettlerInfrastructure` and `GetInfrastructureStatusForMission`.
//!
//! **Static data** ([`crate::path_episode::PathData`]): a hub per `PathSettlerHub.tbl` row (`+0x30`, by ID,
//! `FUN_140432960`); the `PathSettlerInfrastructure.tbl` rows with `count` and `creature2IdDepot` nonzero (`+0xa8`,
//! `FUN_1403d2d60`), each also listed under its hubs `pathSettlerHubId00` / `01` in table order (`hub + 0x38`); and
//! the depots (`+0x88`), `PathSettlerImprovementGroup.tbl` `creature2IdDepot` to its hub. A hub's missions
//! (`hub + 0x70`, `FUN_140494f70`) are the `PathMission.tbl` rows whose `objectId` is the hub, of type 0x13 (Settler
//! Hub), then 0x1B, then 0x15.
//!
//! **State**: 0x08B7 SettlerHubValues writes a hub's three avenue totals (`hub + 0x60..+0x68`, `FUN_140611eb0`) and
//! fires `SettlerHubUpdated`; 0x0674 SettlerInfrastructureUpdate an infrastructure's state (`infra + 0x10`, 0
//! Inactive, 1 Building, 2 Built) and percent (`infra + 0x14`, f32 0..100) and fires `SettlerInfrastructureUpdated`
//! (no arguments: its format string is empty, `0x1403ed0cf`); 0x0675 fires `SettlerInfrastructureStarted`; 0x066D
//! SettlerDepotOpen opens a depot's window, `InvokeSettlerBuild(unit, improvements)` (`FUN_14042dfd0`), with a list of
//! `Game.SettlerImprovement`s, of which `GetName` and `GetAvenueType` are built.
//!
//! **PROVISIONAL**:
//! - the hub's public-event branch (`flags & 1`, `FUN_1403d6400`) is left out: no shipped row sets the flag, and a
//!   hub with it never counts as live here;
//! - the hub's vtable `+8` call in `FUN_1405746c0` was not traced and is taken to return 0;
//! - the zone a hub is looked up from (`world + 0x7150`) is taken to be the current zone (`world + 0x74ec`), as in
//!   [`crate::quest_direction`];
//! - within one mission type, a hub's missions are in ID order, and a zone's hubs in ID order (the multimaps'
//!   insertion order);
//! - a target unit's `Creature2` row is taken to exist when its creature id is nonzero;
//! - a mission prerequisite this crate cannot evaluate counts as met;
//! - the "world" the natives need is taken to be the local player;
//! - a depot named by two improvement groups keeps the first group's hub;
//! - an improvement group of 0x066D is left out when it has no row or its hub has none (the client tests the pointer
//!   at the group's `+0x20`, taken to be the hub); the depot's UI sound 0x62 is not played;
//! - 0x0674 stores the state where the client calls the infrastructure's vtable `+8` with it (on a change).

use mlua::{Lua, MetaMethod, MultiValue, UserData, UserDataMethods, Value};
use openstar_wire::{SettlerDepotOpen, SettlerHubValues, SettlerInfrastructureUpdate};

use crate::path_episode::LuaPathMission;
use crate::ui_event::EventArg;
use crate::unit::{units, Units};

/// A `PathSettlerHub.tbl` row (`hub + 0x08`).
#[derive(Debug, Clone, Default, PartialEq)]
pub struct SettlerHubRow {
    /// `maxAvenueEconomy` / `maxAvenueSecurity` / `maxAvenueQualityOfLife` (`+0x04..+0x0c`).
    pub max_avenue: [u32; 3],
    /// `localizedTextIdEconomy` / `localizedTextIdSecurity` / `localizedTextIdQualityOfLife` (`+0x10..+0x18`) as
    /// text.
    pub improvement: [String; 3],
    /// `worldZoneId` (`+0x1c`).
    pub world_zone: u32,
    /// `flags` (`+0x24`): bit 0 makes the hub live through its public event objectives.
    pub flags: u32,
    /// `item2IdResource00..02` (`+0x28..+0x30`).
    pub resources: [u32; 3],
}

/// A `PathSettlerInfrastructure.tbl` row (`infra + 0x08`).
#[derive(Debug, Clone, Default, PartialEq)]
pub struct SettlerInfrastructureRow {
    /// `ID` (`+0x00`).
    pub id: u32,
    /// `pathSettlerHubId00` / `pathSettlerHubId01` (`+0x04`, `+0x08`).
    pub hubs: [u32; 2],
    /// `localizedTextIdObjective` (`+0x0c`) as text.
    pub objective: String,
    /// `worldZoneId` (`+0x14`).
    pub world_zone: u32,
    /// `count` (`+0x18`).
    pub count: u32,
    /// `maxTime` (`+0x1c`, ms).
    pub max_time: u32,
    /// `creature2IdDepot` (`+0x20`).
    pub depot: u32,
}

/// A `PathSettlerImprovementGroup.tbl` row (`group + 0x18`).
#[derive(Debug, Clone, Default, PartialEq)]
pub struct SettlerImprovementGroupRow {
    /// `pathSettlerHubId` (`+0x04`).
    pub hub: u32,
    /// `localizedTextIdName` (`+0x10`) as text.
    pub name: String,
    /// `settlerAvenueTypeEnum` (`+0x14`).
    pub avenue: u32,
}

/// What the server has said of the hubs and infrastructures.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct SettlerState {
    /// Each hub's avenue totals (`hub + 0x60..+0x68`), 0 until 0x08B7.
    pub hub_values: std::collections::HashMap<u32, [u32; 3]>,
    /// Each infrastructure's state (`infra + 0x10`) and percent (`infra + 0x14`), (0, 0.0) until 0x0674.
    pub infrastructures: std::collections::HashMap<u32, (u32, f32)>,
}

/// Texts 0x20928 / 0x20929 / 0x2092a (table `0x140b72540`): the avenues' names, Economy, Security and Quality of
/// Life.
pub const AVENUE_TEXTS: [u32; 3] = [0x20928, 0x20929, 0x2092a];

/// `PathSettlerHub.tbl` `flags` bit 0: the public-event hub.
const PUBLIC_EVENT_HUB: u32 = 1;
/// The Settler path (`DAT_140c65970 + 0x08`).
const SETTLER: u32 = 1;
/// `pathMissionTypeEnum` of a Settler infrastructure mission.
const INFRASTRUCTURE_MISSION: u32 = 0x15;
/// The hub mission types, in the order `FUN_140494f70` adds them.
const HUB_MISSION_TYPES: [u32; 3] = [0x13, 0x1b, 0x15];
/// `GameFormula.tbl` 514 (`0x202`): `datafloat0` scales an infrastructure's `maxTime` to `nTimePerContribution`
/// (0.1 in the shipped table; `DAT_140dc4bd0`, 0 without the row).
const TIME_PER_CONTRIBUTION_FORMULA: u32 = 0x202;
/// `0x140b79d3c`.
const PERCENT: f32 = 0.01;
/// A bound on the zone parent walk.
const MAX_ZONE_DEPTH: usize = 64;

impl crate::path_episode::PathData {
    /// `hub + 0x70` (`FUN_140494f70`): the missions whose `objectId` is the hub, by type 0x13, 0x1b, 0x15, each type
    /// in ID order, of those the static data has (`FUN_140491c60`).
    pub fn hub_missions(&self, hub: u32) -> Vec<u32> {
        let mut out = Vec::new();
        for ty in HUB_MISSION_TYPES {
            out.extend(
                self.missions
                    .iter()
                    .filter(|(&id, m)| m.mission_type == ty && m.object_id == hub && self.mission(id).is_some())
                    .map(|(&id, _)| id),
            );
        }
        out
    }
}

impl Units {
    /// 0x08B7 (`FUN_140611eb0`): a known hub's three avenue totals, then `SettlerHubUpdated`.
    pub(crate) fn settler_hub_values_received(&self, m: &SettlerHubValues) {
        let hub = u32::from(m.hub_id);
        if !self.path_data.settler_hubs.contains_key(&hub) {
            return;
        }
        self.settler.borrow_mut().hub_values.insert(hub, m.avenue_values);
        self.fire("SettlerHubUpdated", Vec::new());
    }

    /// 0x0674 (`0x1403ed09d`): with a local player (`world + 0x78`) and a known infrastructure (`FUN_1403d2d60`),
    /// its state and percent, then `SettlerInfrastructureUpdated`.
    pub(crate) fn settler_infrastructure_update(&self, m: &SettlerInfrastructureUpdate) {
        if self.player().is_none() || self.settler_infrastructure(m.infrastructure_id).is_none() {
            return;
        }
        self.settler.borrow_mut().infrastructures.insert(m.infrastructure_id, (u32::from(m.state), m.percent));
        self.fire("SettlerInfrastructureUpdated", Vec::new());
    }

    /// 0x0675 (`0x1403ed0e0`): `SettlerInfrastructureStarted`; the message's word is not read.
    pub(crate) fn settler_infrastructure_started(&self) {
        self.fire("SettlerInfrastructureStarted", Vec::new());
    }

    /// 0x066D (`0x1403ece32`, `FUN_14042dfd0`): with the interaction `SettlerImprovement` open, a known depot and some
    /// groups, `InvokeSettlerBuild(unit, improvements)`.
    pub(crate) fn settler_depot_open(&self, m: &SettlerDepotOpen) {
        let open = self.interaction().1 == crate::activation::rows::SETTLER_IMPROVEMENT;
        if self.player().is_none() || !open || m.group_ids.is_empty() || self.get(m.depot_unit_id).is_none() {
            return;
        }
        let known = |id: &&u32| {
            let group = self.path_data.settler_groups.get(id);
            group.is_some_and(|g| self.path_data.settler_hubs.contains_key(&g.hub))
        };
        let list = m.group_ids.iter().filter(known).map(|&id| EventArg::SettlerImprovement(id)).collect();
        self.fire("InvokeSettlerBuild", vec![EventArg::Unit(m.depot_unit_id), EventArg::List(list)]);
    }

    /// A hub's avenue totals (`hub + 0x60..+0x68`).
    pub fn settler_hub_avenues(&self, hub: u32) -> [u32; 3] {
        self.settler.borrow().hub_values.get(&hub).copied().unwrap_or_default()
    }

    /// An infrastructure's state and percent (`infra + 0x10`, `+0x14`).
    pub fn settler_infrastructure_state(&self, id: u32) -> (u32, f32) {
        self.settler.borrow().infrastructures.get(&id).copied().unwrap_or_default()
    }

    /// `FUN_1403d2d60`: the infrastructure, if the manager keeps it.
    pub(crate) fn settler_infrastructure(&self, id: u32) -> Option<&SettlerInfrastructureRow> {
        self.path_data.settler_infrastructures.iter().find(|i| i.id == id)
    }

    /// `FUN_1403d7c30(mission, player, 0)` ([`Units::mission_open_to_player`]) for a mission the static data has.
    fn hub_mission_open(&self, mission: u32) -> bool {
        let Some(row) = self.path_data.mission(mission) else { return false };
        self.mission_open_to_player(row).unwrap_or(true)
    }

    /// `FUN_1405746c0(hub, player)` and, with `need_record`, `FUN_1403d6310`: whether the hub is live for the local
    /// player. The Settler path must be active, and one of the hub's missions open to the player (and, with
    /// `need_record`, held in the player's episodes, `FUN_14047c430` -> `FUN_1403d7bc0`).
    fn settler_hub_live(&self, hub: u32, need_record: bool) -> bool {
        let Some(row) = self.path_data.settler_hubs.get(&hub) else { return false };
        if row.flags & PUBLIC_EVENT_HUB != 0 || self.player().is_none() {
            return false;
        }
        if self.paths().is_none_or(|p| p.active != SETTLER) {
            return false;
        }
        self.path_data
            .hub_missions(hub)
            .into_iter()
            .any(|m| (!need_record || self.mission_record(m).is_some()) && self.hub_mission_open(m))
    }

    /// `FUN_1403d3950(_, creature, player)`: the hub whose depot is the creature, when it is live
    /// (`FUN_1403d6310`).
    pub(crate) fn settler_depot_hub(&self, creature: u32) -> Option<u32> {
        if creature == 0 {
            return None;
        }
        let hub = *self.path_data.settler_depots.get(&creature)?;
        self.settler_hub_live(hub, true).then_some(hub)
    }

    /// `FUN_1405744f0(zone, player)`: from the `WorldZone.tbl` row `zone` up its `parentZoneId` chain, the first
    /// live hub ([`Units::settler_hub_live`]) whose `worldZoneId` is the zone.
    fn settler_zone_hub(&self, zone: u32) -> Option<u32> {
        let mut z = zone;
        for _ in 0..MAX_ZONE_DEPTH {
            let row = self.world_zones.get(&z)?;
            let found = self
                .path_data
                .settler_hubs
                .iter()
                .find(|(&id, h)| h.world_zone == z && self.settler_hub_live(id, false))
                .map(|(&id, _)| id);
            if found.is_some() {
                return found;
            }
            z = row.parent;
        }
        None
    }

    /// The current zone's hub ([`Units::settler_zone_hub`] from `world + 0x7150`).
    fn current_zone_hub(&self) -> Option<u32> {
        self.settler_zone_hub(self.zone_state().current)
    }

    /// `FUN_1405721c0`: the current hub mission. The hub is that of the depot the controlled unit (`world + 0x6490`)
    /// targets (`+0x108`, its creature, [`Units::settler_depot_hub`]), else the current zone's. Its first mission in
    /// the current episode (`FUN_1403d83c0`, `mgr + 0x58`) with a record there that is open to the player.
    pub fn current_settler_hub_mission(&self) -> Option<u32> {
        self.player()?;
        let target = self.controlled_unit().and_then(|c| self.get(c)).map_or(0, |c| c.target);
        let by_depot = (target != 0)
            .then(|| self.get(target))
            .flatten()
            .and_then(|t| self.settler_depot_hub(t.creature_id));
        let hub = by_depot.or_else(|| self.current_zone_hub())?;
        let current = self.path_episodes.borrow().current?;
        self.path_data.hub_missions(hub).into_iter().find(|&m| {
            self.path_data.mission(m).is_some_and(|r| r.episode == current)
                && self.mission_record(m).is_some()
                && self.hub_mission_open(m)
        })
    }

    /// `FUN_140618780(hub)`: the hub's first infrastructure (table order) whose `worldZoneId` holds the current zone
    /// (`FUN_1403c92e0`: the zone or one of its parents).
    fn hub_infrastructure(&self, hub: u32) -> Option<&SettlerInfrastructureRow> {
        let zone = self.zone_state().current;
        self.path_data
            .settler_infrastructures
            .iter()
            .find(|i| i.hubs.contains(&hub) && self.is_zone_in_zone(zone, i.world_zone))
    }

    /// `FUN_1404804a0(mgr, infra, 0x15)`: in the player's episodes (`mgr + 0x40`) of the Settler path
    /// (`FUN_140491ef0(0x15)`), the mission of type 0x15 whose `objectId` is the infrastructure.
    fn infrastructure_mission(&self, infra: u32) -> Option<u32> {
        let path = crate::path_episode::mission_path(INFRASTRUCTURE_MISSION);
        let held = self.path_episodes.borrow();
        for (&episode, records) in &held.episodes {
            if self.path_data.episode(episode).is_none_or(|e| e.path_type != path) {
                continue;
            }
            for &m in records.keys() {
                let row = self.path_data.mission(m);
                if row.is_some_and(|r| r.mission_type == INFRASTRUCTURE_MISSION && r.object_id == infra) {
                    return Some(m);
                }
            }
        }
        None
    }
}

/// A `Game.SettlerImprovement`: the `PathSettlerImprovementGroup.tbl` ID (the object holds the group,
/// `FUN_1404342e0`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LuaSettlerImprovement(pub u32);

/// The `Game.SettlerImprovement` methods the client registers (`0x140c5c280`) that are not built here.
const IMPROVEMENT_NOT_BUILT: &[(&str, u64)] = &[
    ("GetPosition", 0x140681240),
    ("GetContributionValue", 0x140681390),
    ("GetRemainingTime", 0x1406814c0),
    ("IsInfiniteDuration", 0x140681540),
    ("GetCurrentTier", 0x1406815d0),
    ("GetImprovements", 0x140681700),
    ("BuildTier", 0x140682320),
];

impl UserData for LuaSettlerImprovement {
    fn add_methods<M: UserDataMethods<Self>>(m: &mut M) {
        // FUN_140678810.
        m.add_meta_function(MetaMethod::Eq, |_, (a, b): (Value, Value)| {
            let id = |v: &Value| match v {
                Value::UserData(ud) => ud.borrow::<LuaSettlerImprovement>().ok().map(|i| i.0),
                _ => None,
            };
            Ok(id(&a).is_some() && id(&a) == id(&b))
        });
        // FUN_140681170: the row's name, "" when not ready.
        m.add_method("GetName", |lua, this, ()| {
            let row = ready(lua).and_then(|u| u.path_data().settler_groups.get(&this.0).cloned());
            Ok(row.map_or_else(String::new, |r| r.name))
        });
        // FUN_140681660: 0 when not ready.
        m.add_method("GetAvenueType", |lua, this, ()| {
            Ok(ready(lua).and_then(|u| u.path_data().settler_groups.get(&this.0).map(|r| r.avenue)).unwrap_or(0))
        });
        for &(name, addr) in IMPROVEMENT_NOT_BUILT {
            m.add_function(name, crate::path_episode::not_built("SettlerImprovement", name, addr));
        }
    }
}

/// The store, when it has a path manager and a local player (the natives' world).
fn ready(lua: &Lua) -> Option<std::rc::Rc<Units>> {
    units(lua).filter(|u| u.paths().is_some() && u.player().is_some())
}

/// `PlayerPathLib.GetSettlerHubValues([pmMission])` (`FUN_1406ef8d0`): the hub of the mission's `objectId`
/// (`FUN_140432960`, any mission type). The mission is the argument's record (`FUN_1403d7bc0`), else the current
/// hub mission ([`Units::current_settler_hub_mission`]); nil without one, or without the hub.
///
/// `{ arAvenues = { [1..3] = { strName, strImprovement, nValue, nMax } }, arResources = { { itemResource, nCount },
/// ... }, pmHubMission, pmInfrastructure }`: the avenue's static name ([`AVENUE_TEXTS`]), the row's text, the total
/// capped at the row's maximum (unsigned) and that maximum; each `item2IdResource0i` with an `Item2.tbl` row and its
/// count in containers of scan mask 2 (`FUN_1403ac840(world + 0xa0, 2, id)`, the supply satchel's included); the
/// mission (`FUN_140491c60`); and the hub's infrastructure mission (`FUN_140618780`, `FUN_1404804a0`) when there is
/// one.
pub(crate) fn settler_hub_values(lua: &Lua, args: MultiValue) -> mlua::Result<Value> {
    let Some(u) = ready(lua) else { return Ok(Value::Nil) };
    let mission = match args.front() {
        None | Some(Value::Nil) => u.current_settler_hub_mission(),
        Some(v) => crate::path_episode::mission_of(v).filter(|&m| u.mission_record(m).is_some()),
    };
    let Some(mission) = mission else { return Ok(Value::Nil) };
    let Some(row) = u.path_data().mission(mission) else { return Ok(Value::Nil) };
    let hub_id = row.object_id;
    let Some(hub) = u.path_data().settler_hubs.get(&hub_id) else { return Ok(Value::Nil) };
    let values = u.settler_hub_avenues(hub_id);
    let avenues = lua.create_table()?;
    for i in 0..3 {
        let a = lua.create_table()?;
        a.set("strName", u.ui_texts.get(&AVENUE_TEXTS[i]).cloned().unwrap_or_default())?;
        a.set("strImprovement", hub.improvement[i].clone())?;
        a.set("nValue", values[i].min(hub.max_avenue[i]))?;
        a.set("nMax", hub.max_avenue[i])?;
        avenues.raw_set(i + 1, a)?;
    }
    let items = crate::item::data(lua);
    let resources = lua.create_table()?;
    for &item in &hub.resources {
        if !items.items.contains_key(&item) {
            continue;
        }
        let r = lua.create_table()?;
        r.set("itemResource", crate::item::LuaItem::Data(item))?;
        r.set("nCount", u.item_count(2, item))?;
        resources.raw_push(r)?;
    }
    let t = lua.create_table()?;
    t.set("arAvenues", avenues)?;
    t.set("arResources", resources)?;
    t.set("pmHubMission", LuaPathMission(mission))?;
    if let Some(m) = u.hub_infrastructure(hub_id).and_then(|i| u.infrastructure_mission(i.id)) {
        t.set("pmInfrastructure", LuaPathMission(m))?;
    }
    Ok(Value::Table(t))
}

/// `PlayerPathLib.GetCurrentSettlerHubMission()` (`FUN_1406eff70`): [`Units::current_settler_hub_mission`].
pub(crate) fn current_settler_hub_mission(lua: &Lua, _: ()) -> mlua::Result<Option<LuaPathMission>> {
    Ok(ready(lua).and_then(|u| u.current_settler_hub_mission()).map(LuaPathMission))
}

/// `PlayerPathLib.GetCurrentSettlerInfrastructure()` (`FUN_1406effe0`): the current zone's hub (no depot route),
/// its infrastructure and the player's mission of it, as `{ eState, nPercent, strObjective, pmInfrastructure }`
/// (keys `0x140b3ff50`, `0x140b3ff38`, `0x140b3ff18`, `0x140b3fef0`); `nPercent` is the percent truncated
/// (`cvttss2si`). nil when any is missing.
pub(crate) fn current_settler_infrastructure(lua: &Lua, _: ()) -> mlua::Result<Value> {
    let Some(u) = ready(lua) else { return Ok(Value::Nil) };
    let Some(hub) = u.current_zone_hub() else { return Ok(Value::Nil) };
    let Some(infra) = u.hub_infrastructure(hub) else { return Ok(Value::Nil) };
    let Some(mission) = u.infrastructure_mission(infra.id) else { return Ok(Value::Nil) };
    let (state, percent) = u.settler_infrastructure_state(infra.id);
    let t = lua.create_table()?;
    t.set("eState", state)?;
    t.set("nPercent", percent as i64)?;
    t.set("strObjective", infra.objective.clone())?;
    t.set("pmInfrastructure", LuaPathMission(mission))?;
    Ok(Value::Table(t))
}

/// `PlayerPathLib.GetInfrastructureStatusForMission(pmMission)` (`FUN_1406f0270`): for a `Game.PathMission` with a
/// record, of type 0x15, whose infrastructure (`objectId`, `FUN_1403d2d60`) the manager keeps; nil otherwise.
/// Every product is in f32, truncated toward zero; a number its state does not set is 0:
/// - `eState`, and `nPercent` (the percent truncated) in every state;
/// - Building (1): `nCurrentCount = count * pct * 0.01`, `nMaxCount = count`;
/// - Built (2): `nRemainingTime = maxTime * pct * 0.01`, `nMaxTime = maxTime`, `nTimePerContribution = maxTime *
///   GameFormula 514 datafloat0`;
/// - `strObjective` and `pmInfrastructure` (the mission).
pub(crate) fn infrastructure_status_for_mission(lua: &Lua, args: MultiValue) -> mlua::Result<Value> {
    let Some(u) = ready(lua) else { return Ok(Value::Nil) };
    let Some(mission) = args.front().and_then(crate::path_episode::mission_of) else { return Ok(Value::Nil) };
    if u.mission_record(mission).is_none() {
        return Ok(Value::Nil);
    }
    let Some(row) = u.path_data().mission(mission).filter(|r| r.mission_type == INFRASTRUCTURE_MISSION) else {
        return Ok(Value::Nil);
    };
    let Some(infra) = u.settler_infrastructure(row.object_id) else { return Ok(Value::Nil) };
    let (state, pct) = u.settler_infrastructure_state(infra.id);
    let (count, max_time) = (infra.count as f32, infra.max_time as f32);
    let (mut current, mut max_count, mut remaining, mut max, mut per) = (0i64, 0i64, 0i64, 0i64, 0i64);
    match state {
        1 => {
            current = (count * pct * PERCENT) as i64;
            max_count = i64::from(infra.count);
        }
        2 => {
            remaining = (max_time * pct * PERCENT) as i64;
            max = i64::from(infra.max_time);
            per = (max_time * u.formulas().float(TIME_PER_CONTRIBUTION_FORMULA, 0, 0.0)) as i64;
        }
        _ => {}
    }
    let t = lua.create_table()?;
    t.set("eState", state)?;
    t.set("nCurrentCount", current)?;
    t.set("nMaxCount", max_count)?;
    t.set("nRemainingTime", remaining)?;
    t.set("nMaxTime", max)?;
    t.set("nTimePerContribution", per)?;
    t.set("nPercent", pct as i64)?;
    t.set("strObjective", infra.objective.clone())?;
    t.set("pmInfrastructure", LuaPathMission(mission))?;
    Ok(Value::Table(t))
}
