//! Soldier holdouts: the soldier event manager's events, the path manager's active set, the type-0 mission state
//! and the `Game.SoldierEvent` object (`spec/rules/paths.md` §5.1).
//!
//! The client builds one event object per `PathSoldierEvent.tbl` row at startup (`DAT_140c65958 + 0x28`,
//! `FUN_140616f80` / `FUN_1406161f0`, `0xb8` bytes, the row at `+0x98`), with the row's waves keyed by
//! `PathSoldierEventWave.waveIndex` (`+0x78`, `FUN_140617640`) and their number of distinct keys (`+0x90`). The
//! server's messages fill the object's status:
//! - 0x067B SoldierHoldoutStatus (`FUN_140612180` -> `FUN_140570b90` -> `FUN_1406163a0`) replaces it, adds the
//!   event to the path manager's active set (`DAT_140c65970 + 0x60`) and fires `SoldierHoldoutStatus(event)`;
//! - 0x0679 SoldierHoldoutNextWave (`FUN_140612610` -> `FUN_140570c10` -> `FUN_1406167b0`) starts the next wave and
//!   also adds the event to the set; `SoldierHoldoutNextWave(event)`;
//! - 0x067C SoldierHoldoutEnd (`FUN_140612740`) takes it out of the set; `SoldierHoldoutEnd(event, result)`;
//! - 0x0678 / 0x067A add and remove a tracked `(unit, kind)` pair, 0x0680 sets the build credits, 0x0681 adds a
//!   built tower (`UpdateSoldierBuild(event)`), 0x0676 opens the build window with the towers already built
//!   (`InvokeSoldierBuild(unit, event)`), 0x067F fires `SoldierHoldoutDeath(event)`.
//!
//! The set decides a holdout mission's state (`FUN_14056b410` type 0, the mission's vtable `+0xd8` at
//! `0x14056c100`): 3 when it holds the mission's `objectId`, else 2. 0x067B, 0x0679 and 0x067C each refresh the
//! matching mission of the current episode (`FUN_140572e80`, `FUN_14056b530`: `PlayerPathMissionUpdate`).
//!
//! **PROVISIONAL**: which mission `FUN_140572e80(current episode, event, 0)` returns was not read; here it is the
//! current episode's held type-0 missions whose `objectId` is the event. When the client resets the statuses
//! (`FUN_140616eb0`) is not known, so they last for the session. The commander barks and wave sound cues (`world +
//! 0x79f0`) are not played. `GetAuxiliaryUnits` (`FUN_140683b30`) and `GetEscapingUnits` (`FUN_1406835d0`) were not
//! read; they are taken to list kinds 1 and 2 as `GetDefendUnits` (`FUN_140683930`) lists kind 0. The preconditions
//! of 0x0678 / 0x067A (`FUN_1403cb8e0`, `0x1403ecfa3`) are taken to be only the event's.

use std::collections::{BTreeSet, HashMap};

use mlua::{Lua, MetaMethod, MultiValue, UserData, UserDataMethods, Value};
use openstar_wire::{
    SoldierBuildCredits, SoldierBuildOpen, SoldierHoldoutDeath, SoldierHoldoutEnd, SoldierHoldoutNextWave, SoldierHoldoutStatus,
    SoldierHoldoutUnitAdd, SoldierHoldoutUnitRemove, SoldierTowerBuilt,
};

use crate::ui_event::EventArg;
use crate::unit::{units, Units};

/// A `PathSoldierEvent.tbl` row with its waves.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct SoldierEventRow {
    /// `pathSoldierEventType` (`+0x04`).
    pub kind: u32,
    /// `maxTimeBetweenWaves` (`+0x08`).
    pub max_time_between_waves: u32,
    /// `maxEventTime` (`+0x0c`).
    pub max_event_time: u32,
    /// `towerDefenseBuildTimeMS` (`+0x14`).
    pub tower_defense_build_time: u32,
    /// `initialSpawnTime` (`+0x18`).
    pub initial_spawn_time: u32,
    /// The distinct `PathSoldierEventWave.waveIndex` values of the rows whose `pathSoldierEventId` is this row, in
    /// order (the keys of the event's wave map `+0x78`).
    pub waves: Vec<u32>,
}

impl SoldierEventRow {
    /// `IsTimedType` (bit mask `0x14c`): Timed, TimedDefend, WhackAMoleTimed, StopTheThievesTimed.
    pub fn is_timed(&self) -> bool {
        matches!(self.kind, 2 | 3 | 6 | 8)
    }

    /// `IsDefendType` (bit mask `0x19a`): Defend, TimedDefend, TowerDefense, StopTheThieves(Timed).
    pub fn is_defend(&self) -> bool {
        matches!(self.kind, 1 | 3 | 4 | 7 | 8)
    }

    /// `FUN_140616cf0`: the distinct wave keys up to and including `wave_key`.
    pub fn waves_released(&self, wave_key: u32) -> u32 {
        self.waves.iter().take_while(|&&k| k <= wave_key).count() as u32
    }

    /// Whether the event is on its last wave and of a type whose clocks then run on the whole event (Holdout,
    /// Defend, WhackAMole: `(type & ~5) == 0 && type != 4`).
    fn on_final_wave(&self, s: &HoldoutStatus) -> bool {
        self.waves_released(s.wave_key) as usize == self.waves.len() && matches!(self.kind, 0 | 1 | 5)
    }

    /// `FUN_140616b80` (`SoldierEvent:GetMaxTime`): a tower defense's build time in setup (mode 1); the whole
    /// event's time for a timed type or on the final wave; else the initial spawn time in mode 2 and the time
    /// between waves otherwise.
    pub fn max_time(&self, s: &HoldoutStatus) -> u32 {
        if self.kind == 4 && s.mode == 1 {
            return self.tower_defense_build_time;
        }
        if self.is_timed() || self.on_final_wave(s) {
            return self.max_event_time;
        }
        if s.mode == 2 {
            self.initial_spawn_time
        } else {
            self.max_time_between_waves
        }
    }

    /// `FUN_140682f40` (`SoldierEvent:GetElapsedTime`) at client clock `now`: since the event began on the final
    /// wave of a Holdout, Defend or WhackAMole, else the wave's elapsed time; at most [`Self::max_time`] (unsigned).
    pub fn elapsed(&self, s: &HoldoutStatus, now: u32) -> i32 {
        let t = if self.on_final_wave(s) {
            now.wrapping_sub(s.event_start)
        } else {
            now.wrapping_add(s.wave_elapsed).wrapping_sub(s.wave_start)
        };
        t.min(self.max_time(s)) as i32
    }
}

/// An event object's status (`FUN_1406161f0` zeroes it).
#[derive(Debug, Clone, Default, PartialEq)]
pub struct HoldoutStatus {
    /// `+0x00`: `PlayerPathSoldierEventMode` (0 inactive, 1 setup, 2 initial delay, 3 active).
    pub mode: u32,
    /// `+0x04`: the wave's elapsed ms when its clock was anchored.
    pub wave_elapsed: u32,
    /// `+0x08`: the client clock the wave's clock is anchored at.
    pub wave_start: u32,
    /// `+0x0c`: the client clock the event began at, set once (while 0).
    pub event_start: u32,
    /// `+0x10`: the released wave's key.
    pub wave_key: u32,
    /// `+0x14`.
    pub boss: bool,
    /// `+0x18`.
    pub anchor_unit: u32,
    /// `+0x1c`.
    pub max_defend_health: f32,
    /// `+0x20`.
    pub max_auxiliary_health: f32,
    /// `+0x28`: the tracked `(unit id, kind)` pairs.
    pub units: BTreeSet<(u32, u32)>,
    /// `+0x48`: the built `PathSoldierTowerDefense.tbl` IDs.
    pub built: BTreeSet<u32>,
    /// `+0x68`.
    pub build_credits: u32,
}

/// The soldier events' statuses and the path manager's active set.
#[derive(Debug, Clone, Default)]
pub struct SoldierEvents {
    /// `DAT_140c65970 + 0x60`: the active `PathSoldierEvent.tbl` IDs.
    pub active: BTreeSet<u32>,
    /// The statuses the server has set, by event ID; an event not here has the zeroed status.
    pub status: HashMap<u32, HoldoutStatus>,
}

impl Units {
    /// The event's row (`FUN_140617410` finds its object, which exists for every row).
    pub fn soldier_event(&self, id: u32) -> Option<&SoldierEventRow> {
        self.path_data().soldier_events.get(&id)
    }

    /// The event's status, zeroed for one the server has not set.
    pub fn holdout_status(&self, id: u32) -> HoldoutStatus {
        self.soldier_events.borrow().status.get(&id).cloned().unwrap_or_default()
    }

    /// Whether the path manager's set holds the event.
    pub fn is_holdout_active(&self, id: u32) -> bool {
        self.soldier_events.borrow().active.contains(&id)
    }

    fn with_status(&self, id: u32, f: impl FnOnce(&mut HoldoutStatus)) {
        f(self.soldier_events.borrow_mut().status.entry(id).or_default());
    }

    /// `FUN_140572e80` + `FUN_14056b530`: `PlayerPathMissionUpdate` for the current episode's holdout missions on
    /// the event (PROVISIONAL, see the module docs).
    fn refresh_holdout_missions(&self, event: u32) {
        let missions: Vec<u32> = {
            let e = self.path_episodes.borrow();
            let Some(records) = e.current.and_then(|c| e.episodes.get(&c)) else { return };
            records
                .keys()
                .copied()
                .filter(|&m| {
                    self.path_data().mission(m).is_some_and(|r| r.mission_type == 0 && r.object_id == event)
                })
                .collect()
        };
        for m in missions {
            self.fire("PlayerPathMissionUpdate", vec![EventArg::PathMission(m)]);
        }
    }

    /// 0x067B (`FUN_140612180`): with a path manager and the event, `FUN_140570b90` adds it to the active set and
    /// replaces its status (`FUN_1406163a0`), then the mission refresh and `SoldierHoldoutStatus(event)`.
    pub(crate) fn soldier_holdout_status(&self, m: &SoldierHoldoutStatus) {
        let id = u32::from(m.event_id);
        let Some(timed) = self.soldier_event(id).map(SoldierEventRow::is_timed) else { return };
        if self.paths().is_none() {
            return;
        }
        let now = self.clock();
        self.soldier_events.borrow_mut().active.insert(id);
        self.with_status(id, |s| {
            s.anchor_unit = m.anchor_unit_id;
            s.max_defend_health = m.max_defend_health;
            s.max_auxiliary_health = m.max_aux_health;
            s.boss = m.boss;
            s.wave_key = m.wave_index;
            s.mode = m.mode;
            s.build_credits = 0;
            s.units.clear();
            s.built.clear();
            if s.event_start == 0 {
                s.event_start = now.wrapping_sub(m.total_elapsed_ms);
            }
            if timed && m.mode == 3 {
                s.wave_elapsed = 0;
                s.wave_start = now.wrapping_sub(m.elapsed_ms);
            } else {
                s.wave_start = now;
                s.wave_elapsed = m.elapsed_ms;
            }
            s.units.extend(m.units.iter().map(|u| (u.unit_id, u.kind)));
        });
        self.refresh_holdout_missions(id);
        self.fire("SoldierHoldoutStatus", vec![EventArg::SoldierEvent(id)]);
    }

    /// 0x0679 (`FUN_140612610`): `FUN_140570c10` adds the event to the active set and starts the wave
    /// (`FUN_1406167b0`: an untimed event's wave clock restarts), then the mission refresh and
    /// `SoldierHoldoutNextWave(event)`.
    pub(crate) fn soldier_holdout_next_wave(&self, m: &SoldierHoldoutNextWave) {
        let id = u32::from(m.event_id);
        let Some(timed) = self.soldier_event(id).map(SoldierEventRow::is_timed) else { return };
        if self.paths().is_none() {
            return;
        }
        let now = self.clock();
        self.soldier_events.borrow_mut().active.insert(id);
        self.with_status(id, |s| {
            if !timed {
                s.wave_start = now;
            }
            s.boss = m.boss;
            s.wave_elapsed = 0;
            s.wave_key = m.wave_index;
        });
        self.refresh_holdout_missions(id);
        self.fire("SoldierHoldoutNextWave", vec![EventArg::SoldierEvent(id)]);
    }

    /// 0x067C (`FUN_140612740`): with the event and a path manager, it leaves the active set, the mission refresh,
    /// then `SoldierHoldoutEnd(event, result)`.
    pub(crate) fn soldier_holdout_end(&self, m: &SoldierHoldoutEnd) {
        let id = u32::from(m.event_id);
        if self.soldier_event(id).is_none() || self.paths().is_none() {
            return;
        }
        self.soldier_events.borrow_mut().active.remove(&id);
        self.refresh_holdout_missions(id);
        self.fire("SoldierHoldoutEnd", vec![EventArg::SoldierEvent(id), EventArg::Int(i64::from(m.result))]);
    }

    /// 0x0678 (`FUN_1403cb8e0`): the pair joins the tracked units; kind 0 sets the defend maximum, kind 1 the
    /// auxiliary one; `UpdateSoldierBuild(event)`.
    pub(crate) fn soldier_holdout_unit_add(&self, m: &SoldierHoldoutUnitAdd) {
        let id = u32::from(m.event_id);
        if self.soldier_event(id).is_none() {
            return;
        }
        self.with_status(id, |s| {
            s.units.insert((m.unit_id, m.kind));
            match m.kind {
                0 => s.max_defend_health = m.max_health,
                1 => s.max_auxiliary_health = m.max_health,
                _ => {}
            }
        });
        self.fire("UpdateSoldierBuild", vec![EventArg::SoldierEvent(id)]);
    }

    /// 0x067A (`0x1403ecfa3`, `FUN_140617e50`): the pair leaves the tracked units; `UpdateSoldierBuild(event)`.
    pub(crate) fn soldier_holdout_unit_remove(&self, m: &SoldierHoldoutUnitRemove) {
        let id = u32::from(m.event_id);
        if self.soldier_event(id).is_none() {
            return;
        }
        self.with_status(id, |s| {
            s.units.remove(&(m.unit_id, m.kind));
        });
        self.fire("UpdateSoldierBuild", vec![EventArg::SoldierEvent(id)]);
    }

    /// Whether a build message applies: a local player and the event in setup (mode 1).
    fn in_setup(&self, id: u32) -> bool {
        self.player().is_some() && self.soldier_event(id).is_some() && self.holdout_status(id).mode == 1
    }

    /// 0x0680 (`0x1403ecf8c`): in setup, the new credit total; `UpdateSoldierBuild(event)`.
    pub(crate) fn soldier_build_credits(&self, m: &SoldierBuildCredits) {
        let id = u32::from(m.event_id);
        if !self.in_setup(id) {
            return;
        }
        self.with_status(id, |s| s.build_credits = m.credits);
        self.fire("UpdateSoldierBuild", vec![EventArg::SoldierEvent(id)]);
    }

    /// 0x0681 (`0x1403ecf57`): in setup, the tower joins the built set; `UpdateSoldierBuild(event)`.
    pub(crate) fn soldier_tower_built(&self, m: &SoldierTowerBuilt) {
        let id = u32::from(m.event_id);
        if !self.in_setup(id) {
            return;
        }
        self.with_status(id, |s| {
            s.built.insert(u32::from(m.tower_id));
        });
        self.fire("UpdateSoldierBuild", vec![EventArg::SoldierEvent(id)]);
    }

    /// 0x0676 (`FUN_1403cb7f0`): with the interaction `SoldierBuild` open, a known unit and the event in setup, the
    /// towers join the built set (which is not emptied first); `InvokeSoldierBuild(unit, event)`.
    pub(crate) fn soldier_build_open(&self, m: &SoldierBuildOpen) {
        let id = u32::from(m.event_id);
        let open = self.interaction().1 == crate::activation::rows::SOLDIER_BUILD;
        if !open || self.get(m.unit_id).is_none() || !self.in_setup(id) {
            return;
        }
        self.with_status(id, |s| s.built.extend(m.tower_ids.iter().copied()));
        self.fire("InvokeSoldierBuild", vec![EventArg::Unit(m.unit_id), EventArg::SoldierEvent(id)]);
    }

    /// 0x067F (`FUN_140612850`): `SoldierHoldoutDeath(event)` for an event with its row.
    pub(crate) fn soldier_holdout_death(&self, m: &SoldierHoldoutDeath) {
        let id = u32::from(m.event_id);
        if self.soldier_event(id).is_some() {
            self.fire("SoldierHoldoutDeath", vec![EventArg::SoldierEvent(id)]);
        }
    }

    /// The live tracked units of `kind`, in the set's order (`FUN_1403d90d0` resolves each).
    fn holdout_units(&self, s: &HoldoutStatus, kind: u32) -> Vec<u32> {
        s.units.iter().filter(|&&(u, k)| k == kind && self.get(u).is_some()).map(|&(u, _)| u).collect()
    }
}

/// A `Game.SoldierEvent`: the `PathSoldierEvent.tbl` ID (the object holds the row, `FUN_1404331c0`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LuaSoldierEvent(pub u32);

fn event_of(v: &Value) -> Option<u32> {
    let Value::UserData(ud) = v else { return None };
    ud.borrow::<LuaSoldierEvent>().ok().map(|e| e.0)
}

/// What every method needs (`DAT_140c65970`, the player `world + 0x78`, the event's object): the store, the row
/// and the status.
fn ready(lua: &Lua, this: &Value) -> Option<(std::rc::Rc<Units>, SoldierEventRow, HoldoutStatus)> {
    let u = units(lua).filter(|u| u.paths().is_some() && u.player().is_some())?;
    let id = event_of(this)?;
    let row = u.soldier_event(id)?.clone();
    let status = u.holdout_status(id);
    Some((u, row, status))
}

/// `FUN_140683930` and its kind 1 and 2 counterparts: a list of the live tracked units of `kind`, empty when not
/// [`ready`].
fn unit_list(lua: &Lua, this: &Value, kind: u32) -> mlua::Result<mlua::Table> {
    let t = lua.create_table()?;
    if let Some((u, _, s)) = ready(lua, this) {
        for id in u.holdout_units(&s, kind) {
            t.raw_push(crate::unit::push_unit(lua, &u, id)?)?;
        }
    }
    Ok(t)
}

impl UserData for LuaSoldierEvent {
    fn add_methods<M: UserDataMethods<Self>>(m: &mut M) {
        // FUN_140678d10: both SoldierEvents with the same row ID.
        m.add_meta_function(MetaMethod::Eq, |_, (a, b): (Value, Value)| {
            Ok(matches!((event_of(&a), event_of(&b)), (Some(a), Some(b)) if a == b))
        });
        // FUN_140682d60: `pathSoldierEventType`, nil when not ready.
        m.add_function("GetType", |lua, this: Value| Ok(ready(lua, &this).map(|(_, r, _)| r.kind)));
        // FUN_140682ea0: the boss flag (`+0x14`), false when not ready.
        m.add_function("IsBoss", |lua, this: Value| Ok(ready(lua, &this).is_some_and(|(_, _, s)| s.boss)));
        // FUN_140682e00: the mode (`+0x00`); false (a boolean) when not ready.
        m.add_function("GetState", |lua, this: Value| {
            Ok(match ready(lua, &this) {
                Some((_, _, s)) => Value::Integer(i64::from(s.mode)),
                None => Value::Boolean(false),
            })
        });
        // FUN_140682f40: [`SoldierEventRow::elapsed`] on the client clock, 0 when not ready.
        m.add_function("GetElapsedTime", |lua, this: Value| {
            Ok(ready(lua, &this).map_or(0, |(u, r, s)| r.elapsed(&s, u.clock())))
        });
        // FUN_140683060: [`SoldierEventRow::max_time`], 0 when not ready.
        m.add_function("GetMaxTime", |lua, this: Value| Ok(ready(lua, &this).map_or(0, |(_, r, s)| r.max_time(&s))));
        // FUN_140683110 / FUN_1406831d0: the type's bit in `0x19a` / `0x14c`, false when not ready.
        m.add_function("IsDefendType", |lua, this: Value| Ok(ready(lua, &this).is_some_and(|(_, r, _)| r.is_defend())));
        m.add_function("IsTimedType", |lua, this: Value| Ok(ready(lua, &this).is_some_and(|(_, r, _)| r.is_timed())));
        // FUN_140683290 -> FUN_140616c10(ev, 0): the live defend units' health summed (u32, as f32).
        m.add_function("GetDefendHealth", |lua, this: Value| {
            let Some((u, _, s)) = ready(lua, &this) else { return Ok(0.0) };
            let health = u.holdout_units(&s, 0).iter().filter_map(|&id| u.get(id).map(|x| x.health)).collect::<Vec<_>>();
            let sum = health.into_iter().fold(0u32, u32::wrapping_add);
            Ok(f64::from(sum as f32))
        });
        // FUN_140683340: how many auxiliary units (kind 1) are live.
        m.add_function("GetAuxiliaryHealth", |lua, this: Value| {
            Ok(ready(lua, &this).map_or(0, |(u, _, s)| u.holdout_units(&s, 1).len() as u32))
        });
        // FUN_140683490 / FUN_140683530: `+0x1c` / `+0x20`.
        m.add_function("GetMaxDefendHealth", |lua, this: Value| {
            Ok(ready(lua, &this).map_or(0.0, |(_, _, s)| f64::from(s.max_defend_health)))
        });
        m.add_function("GetMaxAuxiliaryHealth", |lua, this: Value| {
            Ok(ready(lua, &this).map_or(0.0, |(_, _, s)| f64::from(s.max_auxiliary_health)))
        });
        // FUN_1406837d0: the wave map's distinct keys (`+0x90`).
        m.add_function("GetWaveCount", |lua, this: Value| {
            Ok(ready(lua, &this).map_or(0, |(_, r, _)| r.waves.len() as u32))
        });
        // FUN_140683880 -> FUN_140616cf0.
        m.add_function("GetWavesReleased", |lua, this: Value| {
            Ok(ready(lua, &this).map_or(0, |(_, r, s)| r.waves_released(s.wave_key)))
        });
        // FUN_140683d30: `+0x68`.
        m.add_function("GetBuildCredits", |lua, this: Value| {
            Ok(ready(lua, &this).map_or(0, |(_, _, s)| s.build_credits))
        });
        // FUN_140683930 (kind 0); FUN_140683b30 and FUN_1406835d0 taken to be kinds 1 and 2 (PROVISIONAL).
        m.add_function("GetDefendUnits", |lua, this: Value| unit_list(lua, &this, 0));
        m.add_function("GetAuxiliaryUnits", |lua, this: Value| unit_list(lua, &this, 1));
        m.add_function("GetEscapingUnits", |lua, this: Value| unit_list(lua, &this, 2));
        m.add_function("GetImprovements", |_, _: MultiValue| -> mlua::Result<()> {
            Err(mlua::Error::runtime(
                "SoldierEvent:GetImprovements is not implemented (client FUN_140683dd0: SoldierImprovement objects)",
            ))
        });
    }
}
