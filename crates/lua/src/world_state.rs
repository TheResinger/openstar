//! The world's session settings, the pending-removal warning and the nav point, and the `GameLib` natives over them.
//!
//! - 0x00F1 WorldSettings (`FUN_1403b67e0`, `spec/protocol/0x00F1-WorldSettings.md`) stores the difficulty at world
//!   `+0x6424`, the prime level at `+0x6428` and flag bit 0 at `+0x642c`. A world change (0x00AD,
//!   `FUN_1403b6de0`) puts the difficulty back to 2 (`None`) until the next 0x00F1. `GetWorldDifficulty`
//!   (`0x1406f6350`), `GetWorldPrimeLevel` (`0x140708da0`) and `GetInstanceSettings` (`FUN_140701530`:
//!   `bWorldForcesLevelScaling`, `eWorldDifficulty`) read them.
//! - 0x0845 ServerTimeOfDay (`0x1403ec841`, `spec/protocol/0x0845-ServerTimeOfDay.md`) sets the world's clock, which
//!   `GetWorldTimeOfDay` (`0x1406f8540`) reads in seconds since midnight.
//! - 0x0689 PendingWorldRemovalWarning (`FUN_1403c85c0`) arms the timer at world `+0x6768` for `GameFormula` row
//!   1123 `dataint0` (30 000 ms without the row) and fires `PendingWorldRemovalWarning(reason)`; the timer's expiry
//!   and 0x0687 / 0x0688 (`FUN_1403c8690`) clear it and fire `PendingWorldRemovalCancel`.
//!   `GetPendingRemovalWarningRemaining` (`0x1406f5690`) is the whole seconds left (0 with no timer), and
//!   `LeavePendingRemovalInstance` (`FUN_1406f56f0`) sends 0x057C only while the timer runs.
//! - 0x025E CharacterInitialize (`FUN_1403b5f80`) copies its bit at `+0x4f4` (`unknown_4f4`) to world `+0x751c`
//!   (`0x1403b6234`), the realm's PvP flag; `IsPvpServer` (`0x140701310`) returns whether it is non-zero. It is
//!   not the player's own PvP flag (`unit + 0x15a8`). Only 0x025E writes it, once per session.
//! - 0x025E also copies its `+0x4f0` (`unknown_4f0`, an `f32`) to world `+0x55c` (`0x1403b629a`) and its `+0xdc`
//!   (`unknown_d8_to_e0[1]`, signed) to world `+0x560` (`0x1403b6214`): `GetGearScore` (`0x1406f9c10`) and
//!   `GetAttributePoints` (`0x1406febc0`) read them, 0 before any 0x025E. **PROVISIONAL:** other writers of the two
//!   fields were not searched for.
//! - 0x01B2 PlayerPrimeLevels (dispatcher case `0x1403f122c`, `spec/protocol/0x01B2-PlayerPrimeLevels.md`) replaces
//!   the `(world id, prime level)` list at world `+0x8010` (count `+0x8018`), which world creation empties
//!   (`FUN_1403e1400`). `GetPrimeLevelAchieved(nWorldId)` (`FUN_140708d50` -> `FUN_1403fa980`) is the first entry
//!   for the world (1 without one), capped at the world's highest prime level
//!   ([`Units::max_prime_level`], `FUN_140645690`'s formula). `GetPrimeLevelsAchieved` (`FUN_1407089c0`) lists
//!   `{ strWorldName, nLevel }` for the entries whose `World.tbl` row has flag 0x40 and whose level is not 0, in list
//!   order; `GetWorldMaxPrimeLevel` (`FUN_140708dd0`) is the current world's highest prime level.
//! - `GetWorldHeroismMenaceLevel` (`0x140708e60`): `heroismMenaceLevel` of the current world's `World.tbl` row
//!   (world `+0x7258`), 0 without one.
//! - The nav point (world `+0x7ee0..+0x7ef4`): `IsNavPointSet` (`0x140704df0`) reads the flag at `+0x7ef4`,
//!   `ClearNavPoint` (`FUN_140705210`) zeroes the point and flag and fires `NavPointCleared`. `GetNavPoint`
//!   (`FUN_1407053b0` -> `FUN_140705250`) is nil while the flag is clear, else `{ tPosition = { x, y, z },
//!   nMapZoneId, strZoneName }`: the name of the map zone with that id (`FUN_140448420` in the map-zone manager),
//!   left out when there is none. **PROVISIONAL:** the name is also left out when the zone's object answers flag
//!   bit 0 (vtable `+0x18`, then `+0x30`); that is taken to be `MapZone.tbl` `flags` bit 0.
//! - The interact hint arrow (world `+0x7f20` type, `+0x7f24` id, `+0x7f28` extra data): world creation
//!   (`FUN_1403e1400`, `0x1403e32dd`) sets type 10 (`CodeEnumHintType.None`) and zeroes the rest; only
//!   `SetInteractHintArrowObject` (`FUN_140707eb0`) changes it. `GetInteractHintArrowObject` (`FUN_140708120`)
//!   returns `{ eHintArrowType, nExtraData, objTarget }`: `objTarget` is the number 0 for types 2, 5 and 10 and the
//!   object the id names otherwise, left out when it cannot be found.
//! - `SetInteractHintArrowObject(obj, nExtra)` (`FUN_140707eb0`) sets it from the argument's class, tried in this
//!   order: a challenge (7), a path mission (0), a public event (3, its id through vtable `+0x20`), a public event
//!   objective (4), a quest (1, with the optional second argument as the extra data, -1 without it), a unit the
//!   world knows (6; left as it is when the unit and the player are both PvP flagged, `FUN_1403b48b0`, and the
//!   unit is hostile to the player, `FUN_14045a950` = 0); anything else gives the nav point (8) when its x, y or z
//!   is not 0, else the server point (9) when world `+0x7f14` is set, else None (10). The extra data is 0 but for
//!   a quest. **PROVISIONAL:** public event objectives have no Lua object here yet and the server point
//!   (`+0x7f14`) is not modelled, so neither is ever chosen.
//!
//! - The city direction (world `+0x7ed0` its `CityDirection.tbl` id, `+0x7ed4` its world location):
//!   `ClearCityDirection` (`FUN_140704db0`) zeroes both and fires `CityDirectionClear(id)` with the id it held,
//!   0 included. `MarkCityDirection(idDestination)` (`FUN_140704d70` -> `FUN_1403a9f00`; the argument an integer,
//!   `FUN_140056d60`) returns false unless the player's interaction (world `+0x6640` its unit, `+0x6644` its type) is
//!   the CityDirections one (0x51) with a unit, the `CityDirection.tbl` row exists and the current zone (world
//!   `+0x7150`) is the row's `worldZoneId` or lies in it (`FUN_1403c9450`). Of the row's four `worldLocation2Id`s it
//!   takes the `WorldLocation2` row nearest the player (squared 3D distance from world `+0x78`'s `+0x11e0`, the
//!   first of equals), false when none exists. A city direction already marked is cleared first, firing
//!   `CityDirectionClear(id)` with it; then the id and location are stored, `CityDirectionMarked(tLocInfo)` fires
//!   (`FUN_14042f9d0`: `idDestination`, `strName` the row's `localizedTextIdName`, `tLoc` the location's position)
//!   and the interaction ends (`FUN_1403a71f0(world, 0, 0x65, 1)`: `CityDirectionsClose`, then 0x07EA SetInteraction
//!   `{0, 0x65}`); it returns true. **PROVISIONAL:** nothing opens an interaction yet (the CityDirections list,
//!   `FUN_1403a9da0` / `CityDirectionsList`, comes from `FUN_1403a71f0` opening type 0x51), so it returns false in
//!   play.
//! - `OpenFortunes` (`FUN_1407086a0` -> `FUN_1403fa280`, the same routine interaction type 0x58 runs) returns
//!   nothing. It fires `StoreClosed` (`FUN_1404351e0`) when the store's screen state machine (world `+0x7fe0`) is
//!   not in state 4 and none of its child states is anything but 4, then, when the controlled unit's `+0x2ac` is 0
//!   (or there is none) and the Fortunes manager (`DAT_140c65a48`) exists with nothing at `+0x18`, switches the
//!   screen to the Fortunes one (0xcd) and starts it (`FUN_1404d6290`). State 4 is a closed screen, so an open store
//!   closes ([`crate::store_ui`]). **PROVISIONAL:** no Fortunes manager exists here, so no screen opens.
//! - `CanSetNavPoint` (`FUN_140704e20`) is false with no player; `SetNavPoint` (`FUN_140704e90`) reads the table
//!   argument's `x`, `y`, `z` (`FUN_140062650`) and the optional map zone id (argument 2), stores them at world
//!   `+0x7ee0` / `+0x7ef0`, sets the flag and fires `NavPointSet` with the point.
//! - `ShowNavPointHintArrow` (`FUN_140705590` -> `FUN_1403aa0a0`): with a controlled unit (world `+0x6490`) and the
//!   nav point set, the arrow effect held at world `+0x7ef8` is replaced: the destination arrow
//!   ([`DESTINATION_ARROW_MODEL`], on the controlled unit) when the player is within 10 units vertically and 5
//!   horizontally of the point (`FUN_1404860d0(point, 5.0, 10.0)`, y up), else the explorer arrow
//!   ([`EXPLORER_ARROW_MODEL`]). Kept as [`WorldState::nav_arrow`]; the effect's callback
//!   (`FUN_1403aa1e0`) drops the arrow when the nav point is cleared and swaps the explorer arrow for the destination
//!   arrow once the player arrives ([`crate::hint_arrow`]).
//!
//! - The instance portal dialog: 0x0164 InstanceSettingsDialog (`FUN_1403b9720`) keeps the portal's unit id at world
//!   `+0x7d84` and fires `ShowInstanceGameModeDialog(tData)` (`FUN_1404259d0`: `bDifficultyNormal` /
//!   `bDifficultyVeteran` from the difficulty flags' bits 0 / 1, `bFlagsScaling` / `bHasPrimeLevels` from the instance
//!   flags' bits 0 / 9, `nMaxPrimeLevelWorld`, `nMaxPrimeLevelGroup`, `nExistingPrimeLevel`, `nScalingLevel`,
//!   `nExistingDifficulty`, `bExistingScaling`, `bIsRaid`, `bPrimeAllowed`). `SetInstanceSettings(eDifficulty,
//!   nRally, nPrimeLevel)` (`FUN_140701650`) sends 0x0163 with the portal for a difficulty below 2 (each of the first
//!   two arguments a number or numeric string, else 0; the rally sent as 0 / 1; the prime level an integer when
//!   given, 0 when nil or left out) and clears the portal; another difficulty sends nothing and keeps it.
//!   `ResetSingleInstance()` (`FUN_1407017d0`) sends 0x0153 with the portal. `OnClosedInstanceSettings(bNotify)`
//!   (`FUN_140701800`) always clears the portal; when `bNotify` is true it first ends the interaction
//!   (`FUN_1403a71f0(world, 0, 0x65, 1)`: 0x07EA SetInteraction `{0, 0x65}`) and sends 0x00D2 with the portal, and
//!   it returns its argument (the native returns 1 value it never pushed). 0x0155 InstanceResetSingleResult and 0x0154
//!   InstanceResetError fire `OnInstanceResetResult(bSuccess)` (dispatcher `0x1403ef805`), the error with false.
//!   **PROVISIONAL:** 0x0164 does not set the interaction ([`crate::interaction`]) to the
//!   `InstancePortal` interaction (type 0x24, when the portal's creature type entry has `+0x14 == 1`). Whether a world
//!   change clears the portal is not traced; it is not.
//!
//! PROVISIONAL: whether a world change also stops the removal timer or clears the nav point is not traced; neither
//! is done. `CanSetNavPoint` and `SetNavPoint` both ask the player's
//! scene actor (`unit + 0x16f0`, created by the 0x0262 handler `FUN_140456960` through `CScene` vtable `+0xb8`,
//! `FUN_1403688a0`: a `FUN_14038aa40` object, vtable `0x140b65d10`) through its vtable `+0x78` (`FUN_14038d0b0`):
//! the actor's `+0x398`, which `FUN_14038c060` recomputes as "no scene volume holds the actor" (`FUN_1403589f0`, a
//! hash of 2048-unit cells of scene objects that each test containment, or `FUN_140358d20` over its bounds); without
//! it, `SetNavPoint` goes through `FUN_14042fbc0` instead. The scene volumes are not modelled, so with a player both
//! take the actor as outside every volume. Not yet: the 0x00F1 flag bits 2 and 3 timers, and
//! `GetInteractHintArrowObject`'s public event objectives and server point, which read as not found.

use std::collections::HashMap;

use mlua::{Lua, Table, Value};
use openstar_wire::{
    CloseInstanceSettings, InstanceSettingsDialog, LeavePendingRemovalInstance, LeaveWorld, PendingWorldRemovalWarning,
    PlayerPrimeLevels, ResetSingleInstance, SelectInstanceSettings, ServerTimeOfDay, WorldSettings,
};

use crate::interaction::END_INTERACTION;
use crate::ui_event::EventArg;
use crate::unit::{units, ClientRequest, Units};

/// `world_difficulty` before 0x00F1 and after a world change (`None`).
pub const DIFFICULTY_NONE: u32 = 2;
/// `GameFormula` row whose `dataint0` is the pending-removal countdown (ms).
const REMOVAL_FORMULA: u32 = 1123;
/// The countdown when that row is missing (`0x1403c8607`).
const REMOVAL_FALLBACK_MS: u32 = 30_000;

/// What the world keeps of 0x00F1, the removal timer and the nav point.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct WorldState {
    /// `+0x6424`.
    pub difficulty: u32,
    /// `+0x6428`.
    pub prime_level: u32,
    /// `+0x642c`, flag bit 0.
    pub forces_level_scaling: bool,
    /// The removal timer: when it started and how long it runs (ms).
    pub removal: Option<(u32, u32)>,
    /// `+0x7ef4`.
    pub nav_point_set: bool,
    /// `+0x7ee0..+0x7eec`: the nav point's x, y, z, and `+0x7ef0` the map zone id `SetNavPoint` was given.
    pub nav_point: ([f32; 3], u32),
    /// `+0x55c` / `+0x560`: 0x025E's gear score and attribute points.
    pub gear_score: f32,
    pub attribute_points: i32,
    /// `+0x7ed0`: the marked `CityDirection.tbl` id, 0 for none.
    pub city_direction: u32,
    /// `+0x7ed4`: the marked city direction's `WorldLocation2` id.
    pub city_direction_location: u32,
    /// `+0x6640` / `+0x6644`: the player's interaction, its unit and its type (`0x65` for none).
    pub interaction: (u32, u32),
    /// `+0x751c`, from 0x025E.
    pub pvp_server: bool,
    /// `+0x7f20 / +0x7f24 / +0x7f28`: the interact hint arrow's type, target id and extra data.
    pub hint_arrow: (u32, u32, i32),
    /// `+0x7ef8`: the nav point arrow effect `ShowNavPointHintArrow` last made.
    pub nav_arrow: Option<NavArrow>,
    /// `+0x7d84`: the instance portal 0x0164 opened the settings dialog for, 0 for none.
    pub portal_unit: u32,
    /// The world's clock, from 0x0845.
    pub clock: Option<WorldClock>,
}

/// The world's clock as 0x0845 last set it.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct WorldClock {
    /// `+0x72c4`: the time of day then, in seconds.
    pub base: f32,
    /// `+0x72cc`: seconds of the day for each real one.
    pub rate: f32,
    /// `+0x72d0`: the client clock then.
    pub received_ms: u32,
}

/// Seconds in a world's day (`DAT_140c44f18`).
const DAY: f32 = 86_400.0;

/// The nav point arrow effects `FUN_1403aa0a0` chooses between.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NavArrow {
    /// [`EXPLORER_ARROW_MODEL`], pointing the way (`FUN_140486dc0`).
    Explorer,
    /// [`DESTINATION_ARROW_MODEL`], attached to the controlled unit (`FUN_140486f10`, its `+0x11b0`).
    Destination,
}

impl NavArrow {
    /// The effect's model.
    pub fn model(self) -> &'static str {
        match self {
            NavArrow::Explorer => EXPLORER_ARROW_MODEL,
            NavArrow::Destination => DESTINATION_ARROW_MODEL,
        }
    }
}

/// The arrow `ShowNavPointHintArrow` shows while the player is away from the nav point.
pub const EXPLORER_ARROW_MODEL: &str = "Art\\FX\\Model\\Props\\Explorer_Arrow_01_BLU\\Explorer_Arrow_01_BLU.m3";
/// The arrow it shows once the player is at the nav point.
pub const DESTINATION_ARROW_MODEL: &str =
    "Art\\FX\\Model\\Props\\Destination_Arrow_01_BLU\\Destination_Arrow_01_BLU.m3";

/// `GameLib.CodeEnumHintType.PathMission`.
pub const HINT_PATH_MISSION: u32 = 0;
/// `GameLib.CodeEnumHintType.Quest`.
pub const HINT_QUEST: u32 = 1;
/// `GameLib.CodeEnumHintType.PublicEvent`.
pub const HINT_PUBLIC_EVENT: u32 = 3;
/// `GameLib.CodeEnumHintType.PublicEventObjective`.
pub const HINT_OBJECTIVE: u32 = 4;
/// `GameLib.CodeEnumHintType.Unit`.
pub const HINT_UNIT: u32 = 6;
/// `GameLib.CodeEnumHintType.Challenge`.
pub const HINT_CHALLENGE: u32 = 7;
/// `GameLib.CodeEnumHintType.NavPoint`.
pub const HINT_NAV_POINT: u32 = 8;
/// The server's point (`world + 0x7f00`).
pub const HINT_SERVER_POINT: u32 = 9;
/// `GameLib.CodeEnumHintType.None`.
pub const HINT_NONE: u32 = 10;

impl Default for WorldState {
    fn default() -> Self {
        WorldState { difficulty: DIFFICULTY_NONE, prime_level: 0, forces_level_scaling: false, removal: None, nav_point_set: false, nav_point: ([0.0; 3], 0), gear_score: 0.0, attribute_points: 0, city_direction: 0, city_direction_location: 0, interaction: (0, u32::from(END_INTERACTION)), pvp_server: false, hint_arrow: (HINT_NONE, 0, 0), nav_arrow: None, portal_unit: 0, clock: None }
    }
}

/// `CityDirection.tbl`, as `MarkCityDirection` reads it (`FUN_1401f2da0`).
#[derive(Debug, Clone, Default, PartialEq)]
pub struct CityDirectionRow {
    /// `cityDirectionTypeEnum` (`+0x04`).
    pub kind: u32,
    /// `localizedTextIdName` (`+0x08`), resolved.
    pub name: String,
    /// `worldZoneId` (`+0x0c`).
    pub zone: u32,
    /// `worldLocation2Id00..03` (`+0x10..+0x1c`).
    pub locations: [u32; 4],
}

/// The CityDirections interaction type (`0x140c48150` entry 0x51).
pub const CITY_DIRECTIONS_INTERACTION: u32 = 0x51;

impl Units {
    /// The `CityDirection.tbl` rows.
    pub fn with_city_directions(mut self, rows: HashMap<u32, CityDirectionRow>) -> Units {
        self.city_directions = rows;
        self
    }

    /// `CityDirectionsList`'s argument, `{ { strName, eType, idDestination } }`: the directions
    /// [`Units::mark_city_direction`] would mark in this zone, by id. **PROVISIONAL**: the filter and the order are
    /// taken from there.
    pub(crate) fn city_direction_list(&self) -> Vec<EventArg> {
        let zone = self.zone_state().current;
        let mut rows: Vec<_> = self.city_directions.iter().filter(|(_, r)| self.is_zone_in_zone(zone, r.zone)).collect();
        rows.sort_unstable_by_key(|(&id, _)| id);
        rows.into_iter()
            .map(|(&id, r)| {
                EventArg::Table(vec![
                    ("strName", EventArg::Str(r.name.clone())),
                    ("eType", EventArg::Int(r.kind.into())),
                    ("idDestination", EventArg::Int(id.into())),
                ])
            })
            .collect()
    }

    /// `FUN_1403a9f00` (module docs): marks city direction `id`, true when it was marked.
    pub fn mark_city_direction(&self, id: u32) -> bool {
        let (unit, kind) = self.world.borrow().interaction;
        if unit == 0 || kind != CITY_DIRECTIONS_INTERACTION {
            return false;
        }
        let Some(row) = self.city_directions.get(&id) else { return false };
        if !self.is_zone_in_zone(self.zone_state().current, row.zone) {
            return false;
        }
        let p = self.player_position.get();
        let mut best: Option<(u32, [f32; 3], f32)> = None;
        for &loc in &row.locations {
            let Some(l) = self.path_data.world_locations.get(&loc) else { continue };
            let d = [p[0] - l.position[0], p[1] - l.position[1], p[2] - l.position[2]];
            let d = d[0] * d[0] + d[1] * d[1] + d[2] * d[2];
            if best.is_none_or(|(_, _, b)| d < b) {
                best = Some((loc, l.position, d));
            }
        }
        let Some((loc, position, _)) = best else { return false };
        let old = self.world.borrow().city_direction;
        if old != 0 {
            let mut w = self.world.borrow_mut();
            w.city_direction = 0;
            w.city_direction_location = 0;
            drop(w);
            self.fire("CityDirectionClear", vec![EventArg::Int(i64::from(old))]);
        }
        {
            let mut w = self.world.borrow_mut();
            w.city_direction = id;
            w.city_direction_location = loc;
        }
        self.fire(
            "CityDirectionMarked",
            vec![EventArg::Table(vec![
                ("idDestination", EventArg::Int(i64::from(id))),
                ("strName", EventArg::Str(row.name.clone())),
                // FUN_1400fa3c0: a table of the position's x, y and z.
                (
                    "tLoc",
                    EventArg::Table(vec![
                        ("x", EventArg::Float(f64::from(position[0]))),
                        ("y", EventArg::Float(f64::from(position[1]))),
                        ("z", EventArg::Float(f64::from(position[2]))),
                    ]),
                ),
            ])],
        );
        self.end_interaction();
        true
    }

    /// `FUN_1403aa0a0` (module docs): replaces the nav point arrow, when there is a controlled unit and a nav point.
    pub fn show_nav_point_hint_arrow(&self) {
        if self.controlled_unit().is_none() || !self.world.borrow().nav_point_set {
            return;
        }
        let near = self.at_nav_point();
        self.world.borrow_mut().nav_arrow = Some(if near { NavArrow::Destination } else { NavArrow::Explorer });
        self.arrow_made(crate::hint_arrow::ArrowOf::NavPoint);
    }

    /// Whether the player is at the nav point.
    pub(crate) fn at_nav_point(&self) -> bool {
        let ([x, y, z], _) = self.world.borrow().nav_point;
        let [px, py, pz] = self.player_position.get();
        // FUN_1404860d0(point, 5.0, 10.0): the vertical gap first, then the horizontal distance.
        (py - y).abs() <= 10.0 && (x - px) * (x - px) + 0.0 + (z - pz) * (z - pz) <= 5.0 * 5.0
    }

    /// The world settings, removal timer and nav point as they stand.
    pub fn world_state(&self) -> WorldState {
        *self.world.borrow()
    }

    /// 0x00F1 WorldSettings.
    pub fn world_settings(&self, m: &WorldSettings) {
        let mut w = self.world.borrow_mut();
        w.difficulty = m.difficulty.into();
        w.prime_level = m.prime_level;
        w.forces_level_scaling = m.flags & 1 != 0;
    }

    /// 0x0845 ServerTimeOfDay (dispatcher case `0x1403ec841`).
    pub(crate) fn server_time_of_day(&self, m: &ServerTimeOfDay) {
        // A day of no length would give no time at all; it is taken as a real day.
        let rate = if m.day_length_seconds == 0 { 1.0 } else { DAY / m.day_length_seconds as f32 };
        let clock = WorldClock { base: m.game_seconds as f32, rate, received_ms: self.clock() };
        self.world.borrow_mut().clock = Some(clock);
    }

    /// The world's time of day in seconds (world `+0x72c0`, which `FUN_1403e85d0` computes each frame), `None` before
    /// the server has sent it. The client's own clock then runs from midnight at the rate of a real day.
    pub fn time_of_day(&self) -> Option<f32> {
        let clock = self.world.borrow().clock?;
        let elapsed = self.clock().wrapping_sub(clock.received_ms) as f32 * clock.rate * 0.001;
        Some((elapsed + clock.base) % DAY)
    }

    /// 0x01B2 PlayerPrimeLevels: the dispatcher sets the count to 0 and appends the entries (`FUN_1403705b0`).
    pub fn set_prime_levels(&self, m: &PlayerPrimeLevels) {
        *self.prime_levels.borrow_mut() = m.entries.iter().map(|e| (e.world_id.into(), e.level.into())).collect();
    }

    /// `FUN_1403fa980(worldId)`: the first 0x01B2 entry for the world (1 without one), at most the world's highest
    /// prime level (0 without its `World.tbl` row).
    pub fn prime_level_achieved(&self, world_id: u32) -> u32 {
        let achieved = self.prime_levels.borrow().iter().find(|e| e.0 == world_id).map_or(1, |e| e.1);
        achieved.min(self.max_prime_level(world_id))
    }

    /// `FUN_1407089c0`'s entries: the flag-0x40 worlds' names and levels, in 0x01B2's order.
    pub fn prime_levels_achieved(&self) -> Vec<(String, u32)> {
        let data = &self.content_finder;
        let levels = self.prime_levels.borrow();
        let named = levels.iter().filter_map(|&(world, level)| {
            let row = data.worlds.get(&world).filter(|w| w.flags & 0x40 != 0 && level != 0)?;
            Some((data.texts.get(&row.name_text).cloned().unwrap_or_default(), level))
        });
        named.collect()
    }

    /// The hint arrow's type, target id and extra data, as `SetInteractHintArrowObject` (`FUN_140707eb0`) writes
    /// them.
    pub fn set_hint_arrow(&self, kind: u32, id: u32, extra: i32) {
        self.world.borrow_mut().hint_arrow = (kind, id, extra);
    }

    /// Shows the hint arrow of the object `SetInteractHintArrowObject` keeps (`FUN_1404d9450`): a quest's (with the extra
    /// data as the objective), a challenge's or the nav point's. **PROVISIONAL**: a path mission's (`FUN_14056f370`), a
    /// public event's and its objective's, and a unit's (`FUN_14047ea60`) are not built.
    pub(crate) fn show_interact_hint_arrow(&self) {
        let (kind, id, extra) = self.world.borrow().hint_arrow;
        match kind {
            HINT_QUEST if self.quest_known(id) => self.show_quest_hint_arrow(id, u32::try_from(extra).ok()),
            HINT_CHALLENGE => self.show_challenge_hint_arrow(id),
            HINT_NAV_POINT => self.show_nav_point_hint_arrow(),
            _ => {}
        }
    }

    /// The object a hint arrow of a type that names one by id points at (`FUN_140708120`), while the client has it: a
    /// path mission, a quest (its id not 0), a joined public event or a challenge the server listed.
    fn hint_target(&self, kind: u32, id: u32) -> Option<EventArg> {
        match kind {
            HINT_PATH_MISSION => self.path_data().mission(id).map(|_| EventArg::PathMission(id)),
            HINT_QUEST => self.quest_known(id).then_some(EventArg::Quest(id)),
            HINT_PUBLIC_EVENT => self.public_events().contains_key(&id).then_some(EventArg::PublicEvent(id)),
            HINT_CHALLENGE => self.challenges().get(id).map(|_| EventArg::Challenge(id)),
            _ => None,
        }
    }

    /// 0x025E's realm PvP flag (`world + 0x751c`).
    pub(crate) fn set_pvp_server(&self, pvp: bool) {
        self.world.borrow_mut().pvp_server = pvp;
    }

    /// 0x025E's gear score (`+0x4f0`, the bits of an `f32`) and attribute points (`+0xdc`).
    pub(crate) fn set_character_scores(&self, gear_score_bits: u32, attribute_points: u32) {
        let mut w = self.world.borrow_mut();
        w.gear_score = f32::from_bits(gear_score_bits);
        w.attribute_points = attribute_points as i32;
    }

    /// A world change (0x00AD): the difficulty is `None` until the next 0x00F1.
    pub(crate) fn world_changed(&self) {
        self.world.borrow_mut().difficulty = DIFFICULTY_NONE;
    }

    /// 0x00AD WorldEntryPrepare for `World.tbl` row `world`: the old world's units and casts go. A player already in
    /// a world changes it (`FUN_1403b6de0`), which also ends the removal warning and the trade and fires
    /// `PendingWorldRemovalCancel`, `P2PCancelTrade(1)` and `ChangeWorld`; entering from the character screen is
    /// another handler, which fires none of them.
    ///
    /// Until 0x0061 the world loads, and the UI has no frames ([`Units::is_world_loading`]).
    pub fn change_world(&self, world: u32) {
        self.world_loading.set(true);
        self.set_current_world(world);
        self.clear();
        if self.in_world.get() {
            self.cancel_world_removal();
            *self.trade.borrow_mut() = None;
            self.fire("P2PCancelTrade", vec![EventArg::Int(1)]);
            self.fire("ChangeWorld", Vec::new());
        }
    }

    /// Whether a world is loading, when `CWorld::Update` (`FUN_1403e85d0`) leaves out the in-game UI's frame
    /// (`FUN_14053a990`): it runs only with every bit of `world + 0x7b48` set (0x7f), which 0x00AD clears
    /// (`FUN_1403e70d0`) and 0x0061 completes. So no addon sees a frame or a timer while `GameLib.GetPlayerUnit()` is
    /// nil between two worlds. The bits the client sets for its own loading are not kept here.
    pub fn is_world_loading(&self) -> bool {
        self.world_loading.get()
    }

    /// 0x0061 WorldEntered (`FUN_1403c74d0`): `ZoneCompletionUpdated(mapZoneId)` for the map zone the search
    /// (`FUN_140448be0`, no hint) finds where the player stands, when there is one, then `PlayerEnteredWorld`. The
    /// host gives the player's position and zone first.
    pub fn entered_world(&self) {
        self.login_data_ends();
        self.in_world.set(true);
        self.world_loading.set(false);
        let world = self.communicator.borrow().world;
        if let Some(zone) = self.player().and_then(|_| self.current_map_zone(world, None)) {
            let id = i64::from(zone.id);
            self.fire("ZoneCompletionUpdated", vec![EventArg::Int(id)]);
        }
        self.fire("PlayerEnteredWorld", Vec::new());
    }

    /// 0x0594 LeaveWorld (`FUN_1403b6a80`): back to the character screen, `LogOut`. The reasons that are a lost
    /// connection show the error screen instead, without the event.
    pub(crate) fn leave_world(&self, m: &LeaveWorld) {
        self.in_world.set(false);
        if m.to_character_select && !matches!(m.reason, 6 | 7 | 8 | 12 | 15 | 16 | 19 | 20) {
            self.fire("LogOut", Vec::new());
        }
    }

    /// `player.moveSpeed` changed in the world (`FUN_1404dafb0`): `PlayerMovementSpeedUpdate(eMoveSpeed)`.
    pub fn move_speed_changed(&self, speed: u32) {
        self.move_speed_setting.set(speed);
        self.fire("PlayerMovementSpeedUpdate", vec![EventArg::Int(speed.into())]);
    }

    pub(crate) fn pending_world_removal(&self, m: &PendingWorldRemovalWarning) {
        let ms = self.formulas().int(REMOVAL_FORMULA, 0, REMOVAL_FALLBACK_MS);
        self.world.borrow_mut().removal = Some((self.clock(), ms));
        self.fire("PendingWorldRemovalWarning", vec![EventArg::Int(m.reason.into())]);
    }

    /// 0x0687 / 0x0688 and the timer's expiry (`FUN_1403c8690`).
    pub(crate) fn cancel_world_removal(&self) {
        self.world.borrow_mut().removal = None;
        self.fire("PendingWorldRemovalCancel", Vec::new());
    }

    /// 0x0164 InstanceSettingsDialog (`FUN_1403b9720` -> `FUN_1404259d0`, module docs).
    pub(crate) fn instance_settings_dialog(&self, m: &InstanceSettingsDialog) {
        self.world.borrow_mut().portal_unit = m.unit_id;
        let int = |v: u8| EventArg::Int(v.into());
        let data = EventArg::Table(vec![
            ("bDifficultyNormal", EventArg::Bool(m.difficulty_flags & 1 != 0)),
            ("bDifficultyVeteran", EventArg::Bool(m.difficulty_flags & 2 != 0)),
            ("bFlagsScaling", EventArg::Bool(m.instance_flags & 1 != 0)),
            ("bHasPrimeLevels", EventArg::Bool(m.instance_flags & 0x200 != 0)),
            ("nMaxPrimeLevelWorld", int(m.unknown_10)),
            ("nMaxPrimeLevelGroup", int(m.unknown_11)),
            ("nExistingPrimeLevel", int(m.unknown_18)),
            ("nScalingLevel", int(m.unknown_12)),
            ("nExistingDifficulty", int(m.unknown_c)),
            ("bExistingScaling", EventArg::Bool(m.existing_scaling)),
            ("bIsRaid", EventArg::Bool(m.is_raid)),
            ("bPrimeAllowed", EventArg::Bool(m.prime_allowed)),
        ]);
        self.fire("ShowInstanceGameModeDialog", vec![data]);
    }

    /// 0x0155 InstanceResetSingleResult / 0x0154 InstanceResetError (dispatcher `0x1403ef805`).
    pub(crate) fn instance_reset_result(&self, succeeded: bool) {
        self.fire("OnInstanceResetResult", vec![EventArg::Bool(succeeded)]);
    }

    /// Ends the removal timer once the clock passes it.
    pub(crate) fn expire_world_removal(&self) {
        let clock = self.clock();
        let due = self.world.borrow().removal.is_some_and(|(start, ms)| clock.wrapping_sub(start) >= ms);
        if due {
            self.cancel_world_removal();
        }
    }

    /// `GetPendingRemovalWarningRemaining`: whole seconds left, 0 with no timer.
    pub fn removal_seconds_left(&self) -> u32 {
        let clock = self.clock();
        self.world.borrow().removal.map_or(0, |(start, ms)| {
            let left = start.wrapping_add(ms).wrapping_sub(clock) as i32;
            left.max(0) as u32 / 1000
        })
    }
}

/// Adds the world-state natives to `GameLib`.
pub(crate) fn add_world_state_natives(lua: &Lua, t: &Table) -> mlua::Result<()> {
    let state = |lua: &Lua| units(lua).map(|u| u.world_state()).unwrap_or_default();
    t.set("GetWorldDifficulty", lua.create_function(move |lua, ()| Ok(state(lua).difficulty))?)?;
    t.set("GetWorldPrimeLevel", lua.create_function(move |lua, ()| Ok(state(lua).prime_level))?)?;
    // 0x1406f8540. **PROVISIONAL**: 0 before 0x0845, where the client counts from when it made the world.
    t.set(
        "GetWorldTimeOfDay",
        lua.create_function(|lua, ()| Ok(units(lua).and_then(|u| u.time_of_day()).unwrap_or(0.0)))?,
    )?;
    // FUN_140708d50: the world id is a required integer (`FUN_140056d60`); 0 without the unit store.
    // FUN_1407089c0.
    t.set(
        "GetPrimeLevelsAchieved",
        lua.create_function(|lua, ()| {
            let r = lua.create_table()?;
            let entries = units(lua).map(|u| u.prime_levels_achieved()).unwrap_or_default();
            for (i, (name, level)) in entries.into_iter().enumerate() {
                let e = lua.create_table()?;
                e.set("strWorldName", name)?;
                e.set("nLevel", level)?;
                r.set(i + 1, e)?;
            }
            Ok(r)
        })?,
    )?;
    // FUN_140708dd0 and 0x140708e60, over the current world (world `+0x48`, `+0x7258`).
    let world = |lua: &Lua| crate::gamelib::game_info(lua).map_or(0, |i| i.world_id.get());
    t.set(
        "GetWorldMaxPrimeLevel",
        lua.create_function(move |lua, ()| Ok(units(lua).map_or(0, |u| u.max_prime_level(world(lua)))))?,
    )?;
    t.set(
        "GetWorldHeroismMenaceLevel",
        lua.create_function(move |lua, ()| {
            let w = world(lua);
            Ok(units(lua).and_then(|u| u.content_finder.worlds.get(&w).map(|r| r.heroism_menace_level)).unwrap_or(0))
        })?,
    )?;
    t.set(
        "GetPrimeLevelAchieved",
        lua.create_function(|lua, world: f64| {
            Ok(units(lua).map_or(0, |u| u.prime_level_achieved(world as i64 as u32)))
        })?,
    )?;
    t.set(
        "GetInstanceSettings",
        lua.create_function(move |lua, ()| {
            let w = state(lua);
            let r = lua.create_table()?;
            r.set("bWorldForcesLevelScaling", w.forces_level_scaling)?;
            r.set("eWorldDifficulty", w.difficulty)?;
            Ok(r)
        })?,
    )?;
    t.set(
        "GetPendingRemovalWarningRemaining",
        lua.create_function(|lua, ()| Ok(units(lua).map_or(0, |u| u.removal_seconds_left())))?,
    )?;
    t.set(
        "LeavePendingRemovalInstance",
        lua.create_function(|lua, ()| {
            if let Some(u) = units(lua).filter(|u| u.world_state().removal.is_some()) {
                u.push_request(ClientRequest::LeavePendingRemoval(LeavePendingRemovalInstance {}));
            }
            Ok(())
        })?,
    )?;
    // FUN_140701650 / FUN_1407017d0 / FUN_140701800 (module docs).
    t.set("SetInstanceSettings", lua.create_function(set_instance_settings)?)?;
    t.set(
        "ResetSingleInstance",
        lua.create_function(|lua, ()| {
            if let Some(u) = units(lua) {
                let portal_unit_id = u.world_state().portal_unit;
                u.push_request(ClientRequest::ResetSingleInstance(ResetSingleInstance { portal_unit_id }));
            }
            Ok(())
        })?,
    )?;
    t.set(
        "OnClosedInstanceSettings",
        lua.create_function(|lua, notify: Value| {
            if let Some(u) = units(lua) {
                let portal_unit_id = std::mem::take(&mut u.world.borrow_mut().portal_unit);
                if !matches!(notify, Value::Nil | Value::Boolean(false)) {
                    u.end_interaction();
                    u.push_request(ClientRequest::CloseInstanceSettings(CloseInstanceSettings { portal_unit_id }));
                }
            }
            Ok(notify)
        })?,
    )?;
    // FUN_140708120.
    t.set(
        "GetInteractHintArrowObject",
        lua.create_function(move |lua, ()| {
            let (kind, id, extra) = state(lua).hint_arrow;
            let r = lua.create_table()?;
            r.set("eHintArrowType", kind)?;
            r.set("nExtraData", extra)?;
            match kind {
                // FUN_140649870: the unit, when the client knows it.
                HINT_UNIT => {
                    if let Some(u) = units(lua) {
                        r.set("objTarget", crate::unit::push_unit(lua, &u, id)?)?;
                    }
                }
                HINT_OBJECTIVE | HINT_SERVER_POINT => {}
                HINT_NAV_POINT => r.set("objTarget", nav_point_table(lua)?)?,
                HINT_PATH_MISSION | HINT_QUEST | HINT_PUBLIC_EVENT | HINT_CHALLENGE => {
                    if let Some(target) = units(lua).and_then(|u| u.hint_target(kind, id)) {
                        r.set("objTarget", target.into_value(lua)?)?;
                    }
                }
                _ => r.set("objTarget", 0)?,
            }
            Ok(r)
        })?,
    )?;
    // FUN_140707eb0.
    t.set(
        "SetInteractHintArrowObject",
        lua.create_function(|lua, (obj, extra): (Value, Option<f64>)| {
            let Some(u) = units(lua) else { return Ok(()) };
            let ud = match &obj {
                Value::UserData(ud) => Some(ud),
                _ => None,
            };
            let id_of = |kind: u32| -> Option<u32> {
                let ud = ud?;
                match kind {
                    HINT_CHALLENGE => ud.borrow::<crate::challenge::LuaChallenge>().ok().map(|c| c.0),
                    HINT_PATH_MISSION => ud.borrow::<crate::path_episode::LuaPathMission>().ok().map(|m| m.0),
                    HINT_PUBLIC_EVENT => ud.borrow::<crate::public_event::LuaPublicEvent>().ok().map(|e| e.0),
                    HINT_QUEST => ud.borrow::<crate::quest::LuaQuest>().ok().map(|q| q.0),
                    _ => ud.borrow::<crate::unit::LuaUnit>().ok().map(|x| x.0).filter(|&id| u.get(id).is_some()),
                }
            };
            let set = |kind: u32, id: u32, extra: i32| u.set_hint_arrow(kind, id, extra);
            for kind in [HINT_CHALLENGE, HINT_PATH_MISSION, HINT_PUBLIC_EVENT] {
                if let Some(id) = id_of(kind) {
                    set(kind, id, 0);
                    return Ok(());
                }
            }
            if let Some(id) = id_of(HINT_QUEST) {
                set(HINT_QUEST, id, extra.map_or(-1, |e| e as i64 as i32));
                return Ok(());
            }
            if let Some(id) = id_of(HINT_UNIT) {
                let player = u.player();
                let refused = player.is_some_and(|p| {
                    u.is_pvp_flagged(id)
                        && u.is_pvp_flagged(p)
                        && u.disposition(p, id) == openstar_rules::faction::HOSTILE
                });
                if !refused {
                    set(HINT_UNIT, id, 0);
                }
                return Ok(());
            }
            let ([x, y, z], _) = u.world_state().nav_point;
            let kind = if x != 0.0 || y != 0.0 || z != 0.0 { HINT_NAV_POINT } else { HINT_NONE };
            set(kind, 0, 0);
            Ok(())
        })?,
    )?;
    t.set("IsPvpServer", lua.create_function(move |lua, ()| Ok(state(lua).pvp_server))?)?;
    // FUN_140704e20.
    t.set("CanSetNavPoint", lua.create_function(|lua, ()| Ok(units(lua).is_some_and(|u| u.player().is_some())))?)?;
    // FUN_140704e90.
    t.set(
        "SetNavPoint",
        lua.create_function(|lua, (pos, zone): (Option<Table>, Option<f64>)| {
            let Some(u) = units(lua).filter(|u| u.player().is_some()) else { return Ok(()) };
            let field = |k: &str| pos.as_ref().and_then(|t| t.get::<Option<f64>>(k).ok().flatten()).unwrap_or(0.0) as f32;
            let point = [field("x"), field("y"), field("z")];
            {
                let mut w = u.world.borrow_mut();
                w.nav_point = (point, zone.unwrap_or(0.0) as u32);
                w.nav_point_set = true;
            }
            // One table (catalogue, `0x140704e90`): the point, as the stock addons' `OnNavPointSet(tLoc)` takes it.
            let at = ["x", "y", "z"].into_iter().zip(point.map(|v| EventArg::Float(v.into()))).collect();
            u.fire("NavPointSet", vec![EventArg::Table(at)]);
            Ok(())
        })?,
    )?;
    t.set("IsNavPointSet", lua.create_function(move |lua, ()| Ok(state(lua).nav_point_set))?)?;
    // FUN_1407053b0.
    t.set(
        "GetNavPoint",
        lua.create_function(move |lua, ()| if state(lua).nav_point_set { nav_point_table(lua).map(Some) } else { Ok(None) })?,
    )?;
    t.set(
        "GetGearScore",
        lua.create_function(|lua, ()| Ok(units(lua).map_or(0.0, |u| f64::from(u.world.borrow().gear_score))))?,
    )?;
    t.set(
        "GetAttributePoints",
        lua.create_function(|lua, ()| Ok(units(lua).map_or(0, |u| u.world.borrow().attribute_points)))?,
    )?;
    t.set(
        "ClearCityDirection",
        lua.create_function(|lua, ()| {
            if let Some(u) = units(lua) {
                let id = {
                    let mut w = u.world.borrow_mut();
                    w.city_direction_location = 0;
                    std::mem::take(&mut w.city_direction)
                };
                u.fire("CityDirectionClear", vec![EventArg::Int(i64::from(id))]);
            }
            Ok(())
        })?,
    )?;
    t.set(
        "MarkCityDirection",
        lua.create_function(|lua, id: Value| {
            let id = crate::chat::check_integer(&id, 1, "MarkCityDirection")? as u32;
            Ok(units(lua).is_some_and(|u| u.mark_city_direction(id)))
        })?,
    )?;
    // FUN_1407086a0 -> FUN_1403fa280: closes the store screen (`StoreClosed`, FUN_1404351e0) when it is open (world
    // +0x7fe0 in a state other than 4) with nothing over it, then opens the Fortunes screen (0xcd) when the
    // controlled unit is out of combat (+0x6490 +0x2ac) and the Fortunes manager (DAT_140c65a48) exists and is
    // idle. No Fortunes manager exists here, so only the store closes.
    t.set(
        "OpenFortunes",
        lua.create_function(|lua, ()| {
            if let Some(u) = units(lua).filter(|u| u.store_is_open()) {
                u.request_store(crate::store_ui::StoreRequest::Close);
            }
            Ok(())
        })?,
    )?;
    t.set(
        "ShowNavPointHintArrow",
        lua.create_function(|lua, ()| {
            if let Some(u) = units(lua) {
                u.show_nav_point_hint_arrow();
            }
            Ok(())
        })?,
    )?;
    t.set(
        "ClearNavPoint",
        lua.create_function(|lua, ()| {
            if let Some(u) = units(lua) {
                let mut w = u.world.borrow_mut();
                w.nav_point_set = false;
                w.nav_point = ([0.0; 3], 0);
                drop(w);
                u.fire("NavPointCleared", Vec::new());
            }
            Ok(())
        })?,
    )?;
    Ok(())
}

/// `{ tPosition, nMapZoneId, strZoneName }` of the nav point (`FUN_140705250`).
fn nav_point_table(lua: &Lua) -> mlua::Result<Table> {
    let ([x, y, z], zone) = units(lua).map_or(([0.0; 3], 0), |u| u.world_state().nav_point);
    let r = lua.create_table()?;
    let pos = lua.create_table()?;
    pos.set("x", x)?;
    pos.set("y", y)?;
    pos.set("z", z)?;
    r.set("tPosition", pos)?;
    r.set("nMapZoneId", zone)?;
    let name = units(lua).and_then(|u| {
        let z = u.map_zones().get(zone).filter(|z| z.flags & 1 == 0)?;
        Some(z.name.clone())
    });
    r.set("strZoneName", name)?;
    Ok(r)
}

/// A number, or a string Lua converts to one, truncated; anything else is 0 (`FUN_140701650`'s first two arguments).
fn lenient_int(v: &Value) -> i64 {
    match v {
        Value::Integer(i) => *i,
        Value::Number(n) => *n as i64,
        Value::String(s) => s.to_str().ok().and_then(|s| s.trim().parse::<f64>().ok()).map_or(0, |n| n as i64),
        _ => 0,
    }
}

/// `GameLib.SetInstanceSettings(eDifficulty, nRally, nPrimeLevel)` (`FUN_140701650`, module docs).
fn set_instance_settings(lua: &Lua, (difficulty, rally, prime): (Value, Value, Value)) -> mlua::Result<()> {
    let difficulty = lenient_int(&difficulty) as u32;
    let rally = lenient_int(&rally) as i32 != 0;
    // Read only when given (its type above nil), as `lua_tointeger` (`FUN_140056d60`).
    let prime_level = match prime {
        Value::Nil => 0,
        v => crate::money::to_int(&v),
    };
    let Some(u) = units(lua) else { return Ok(()) };
    if difficulty < 2 {
        let portal_unit_id = std::mem::take(&mut u.world.borrow_mut().portal_unit);
        u.push_request(ClientRequest::SelectInstanceSettings(SelectInstanceSettings {
            portal_unit_id,
            difficulty: difficulty as u8,
            prime_level: prime_level as u8,
            rally: rally.into(),
        }));
    }
    Ok(())
}
