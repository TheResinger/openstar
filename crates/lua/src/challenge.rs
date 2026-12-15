//! The challenge manager (`CChallengeManager`, `DAT_140c65948`): the challenges' live state from 0x00C7
//! ChallengeStateList, the active challenge per type, `ChallengesLib.GetActiveChallengeList` and the
//! `Game.Challenges` object (`spec/rules/challenges.md`, `spec/protocol/0x00C7-ChallengeStateList.md`).
//!
//! 0x00C7 (`FUN_14048ded0`) adds or overwrites each entry by `challenge_id` (`mgr + 0x30`), whether or not
//! `Challenge.tbl` has the row, and fires `ChallengeTimeUpdated(id)`. Then, by the entry's `challenge_type` slot
//! (`mgr + 0x68 + 8 * type`): when the slot already holds this challenge, a stopped one (`is_activated == 0`)
//! empties it and a running one fires `ChallengeUpdated(id)`; when it holds another, a running challenge takes the
//! slot and fires `ChallengeUpdated(id)`.
//!
//! `GetActiveChallengeList` (`FUN_1407109c0`) is `{ [id] = Game.Challenges }` for each entry with a `Challenge.tbl`
//! row that is running or whose start area the player is in (`+0x30` or `+0x2c`).
//!
//! The remaining times (`+0x3c` / `+0x44` / `+0x4c`) become deadlines on the client clock on receipt; `GetTimer`
//! counts down to them.
//!
//! **PROVISIONAL / not built:** the tier goals
//! a new entry copies into its definition, the zone completion counts (`FUN_1404cf010`), the display state
//! (`FUN_14048dde0`, `FUN_14048d200`), 0x00C6 and the shared-challenge messages, the other `ChallengesLib`
//! natives and the `Game.Challenges` methods in `CHALLENGE_NOT_BUILT`.

use std::collections::{BTreeMap, BTreeSet};

use mlua::{Lua, MultiValue, Table, UserData, UserDataMethods, Value};
use openstar_wire::{AnyMessage, ChallengeEntry};

use crate::module::ApiModule;
use crate::ui_event::EventArg;
use crate::unit::{units, Units};

/// A challenge definition (`CChallengeDef`, built from a `Challenge.tbl` row by `FUN_14048cb50`), the fields the
/// built natives read.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct ChallengeDef {
    /// `+0x04`: `challengeTypeEnum`.
    pub kind: u32,
    /// `+0x0c`: `challengeFlags`.
    pub flags: u32,
    /// `+0x18`: `completionCount`, -1 for unlimited.
    pub completion_total: i32,
    /// `+0x1c`: `worldZoneIdRestriction`.
    pub restriction_zone: u32,
    /// `+0x20`: `triggerVolume2IdRestriction`.
    pub trigger_volume: u32,
    /// `+0x24`: `worldLocation2IdStartLocation`.
    pub start_location: u32,
    /// `+0x3c`: `worldLocation2IdIndicator`.
    pub indicator: u32,
    /// `+0x58` / `+0x5c`: `questDirectionIdActive` / `questDirectionIdInactive`.
    pub quest_directions: [u32; 2],
    /// `+0x38`: `worldZoneId`.
    pub zone: u32,
    /// `+0x2c..`: the `count` of each `challengeTierId00..02` row, up to the first that `ChallengeTier.tbl` lacks.
    pub tier_counts: Vec<u32>,
    /// `+0x44`: `localizedTextIdName`'s text.
    pub name: String,
    /// `+0x48`: `localizedTextIdProgress`'s text, empty for none.
    pub description: String,
    /// `+0x50`: `localizedTextIdLocation`'s text, empty for none.
    pub location_name: String,
}

/// `Challenge.tbl` / `ChallengeTier.tbl`, as far as the built natives read them.
#[derive(Debug, Clone, Default)]
pub struct ChallengeTables {
    /// By `ID`: the rows whose `challengeTierId00` is a `ChallengeTier.tbl` row (`FUN_14048cb50` drops the others).
    pub defs: BTreeMap<u32, ChallengeDef>,
}

/// The challenges' live state and the running one per type.
#[derive(Debug, Clone, Default)]
pub struct Challenges {
    entries: BTreeMap<u32, ChallengeEntry>,
    /// By wire `challenge_type` (4 bits).
    active: [Option<u32>; 16],
}

impl Challenges {
    /// The live entry of challenge `id`.
    pub fn get(&self, id: u32) -> Option<&ChallengeEntry> {
        self.entries.get(&id)
    }

    /// The running challenge in slot `kind`.
    pub fn active(&self, kind: usize) -> Option<u32> {
        self.active.get(kind).copied().flatten()
    }
}

impl Units {
    /// Sets the `Challenge.tbl` rows the challenge objects read.
    pub fn with_challenge_tables(mut self, tables: ChallengeTables) -> Units {
        self.challenge_tables = tables;
        self
    }

    /// The challenges' live state.
    pub fn challenges(&self) -> std::cell::Ref<'_, Challenges> {
        self.challenges.borrow()
    }

    /// Applies 0x00C7; returns whether `msg` was it.
    pub(crate) fn apply_challenge(&self, msg: &AnyMessage) -> bool {
        let AnyMessage::ChallengeStateList(m) = msg else { return self.apply_galactic_archive(msg) };
        let now = self.clock();
        for e in &m.entries {
            let id = u32::from(e.challenge_id);
            let slot = usize::from(e.challenge_type);
            // The three remaining times become deadlines on the client clock (`DAT_140c636a8`).
            let mut e = e.clone();
            e.active_time_remaining_ms = e.active_time_remaining_ms.wrapping_add(now);
            e.cooldown_remaining_ms = e.cooldown_remaining_ms.wrapping_add(now);
            e.left_area_remaining_ms = e.left_area_remaining_ms.wrapping_add(now);
            let e = &e;
            let updated = {
                let mut c = self.challenges.borrow_mut();
                c.entries.insert(id, e.clone());
                if c.active[slot] == Some(id) {
                    if !e.is_activated {
                        c.active[slot] = None;
                    }
                    e.is_activated
                } else if e.is_activated {
                    c.active[slot] = Some(id);
                    true
                } else {
                    false
                }
            };
            self.fire("ChallengeTimeUpdated", vec![EventArg::Int(i64::from(id))]);
            if updated {
                self.fire("ChallengeUpdated", vec![EventArg::Int(i64::from(id))]);
            }
        }
        true
    }
}

/// A `Game.Challenges` object: a `Challenge.tbl` id.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LuaChallenge(pub u32);

fn challenge_of(v: &Value) -> Option<LuaChallenge> {
    let Value::UserData(ud) = v else { return None };
    ud.borrow::<LuaChallenge>().ok().map(|c| *c)
}

/// The challenge `this` names and its definition, when there is a player (`DAT_140c65898 + 0x78`).
fn definition(lua: &Lua, this: &Value) -> Option<(u32, ChallengeDef)> {
    let id = challenge_of(this)?.0;
    let u = units(lua)?;
    u.player()?;
    Some((id, u.challenge_tables.defs.get(&id)?.clone()))
}

/// `f` of the live entry of the challenge `this` names, with a player and a definition.
fn with_entry<R>(lua: &Lua, this: &Value, f: impl FnOnce(&ChallengeDef, &ChallengeEntry, u32) -> R) -> Option<R> {
    let (id, def) = definition(lua, this)?;
    let u = units(lua)?;
    let c = u.challenges();
    Some(f(&def, c.get(id)?, u.clock()))
}

/// `FUN_14048d940(mgr, id)`: the `WorldLocation2` id the challenge points at. A running challenge, or a stopped one
/// with a restriction zone, first tries its active / inactive quest direction; then a challenge with a restriction
/// zone or trigger volume points at its start location unless it is running (and the start location is set); else
/// at its indicator. Errors for a quest direction, as the quest direction manager (`FUN_140487750` /
/// `FUN_140487e40`) is not built.
fn challenge_location(id: u32, d: &ChallengeDef, e: Option<&ChallengeEntry>) -> mlua::Result<u32> {
    let running = e.is_some_and(|e| e.is_activated);
    let quest_direction = match e {
        Some(_) if running => d.quest_directions[0],
        Some(_) if d.restriction_zone != 0 => d.quest_directions[1],
        _ => 0,
    };
    if quest_direction != 0 {
        return Err(mlua::Error::runtime(format!(
            "the location of challenge {id} through quest direction {quest_direction} is not implemented \
             (client FUN_14048d940)"
        )));
    }
    if (d.restriction_zone != 0 || d.trigger_volume != 0) && d.start_location != 0 && !running {
        return Ok(d.start_location);
    }
    Ok(d.indicator)
}

/// A `WorldZone.tbl` row's name (`FUN_14024db80`, text at `+0x04`), "" for a zone it lacks.
fn zone_name(lua: &Lua, zone: u32) -> String {
    units(lua).and_then(|u| u.world_zones.get(&zone).map(|z| z.name.clone())).unwrap_or_default()
}

/// `FUN_14048dd20`: the seconds left to a deadline on the client clock, as the client's float.
fn seconds_left(deadline: u32, now: u32) -> f32 {
    deadline.wrapping_sub(now) as f32 * 0.001
}

impl UserData for LuaChallenge {
    fn add_methods<M: UserDataMethods<Self>>(m: &mut M) {
        // FUN_140684cd0.
        m.add_meta_function("__eq", |_, (a, b): (Value, Value)| {
            Ok(matches!((challenge_of(&a), challenge_of(&b)), (Some(a), Some(b)) if a == b))
        });
        // FUN_1406850e0: the id, 0 with no player.
        m.add_function("GetId", |lua, this: Value| Ok(definition(lua, &this).map_or(0, |(id, _)| id)));
        // FUN_140685170: `challengeTypeEnum`, 5 (`ChallengeType_Item` with an item of its own) answered as 4.
        m.add_function("GetType", |lua, this: Value| {
            Ok(definition(lua, &this).map_or(0, |(_, d)| if d.kind == 5 { 4 } else { d.kind }))
        });
        // FUN_1406859e0: the entry's `is_activated`, false without one.
        m.add_function("IsActivated", |lua, this: Value| {
            Ok(with_entry(lua, &this, |_, e, _| e.is_activated).unwrap_or(false))
        });
        // FUN_1406862d0: nil without an entry; else the seconds left of the run (`+0x3c`) while running, of the
        // cooldown (`+0x44`) while cooling down, else 0.
        m.add_function("GetTimer", |lua, this: Value| {
            Ok(with_entry(lua, &this, |_, e, now| {
                if e.is_activated {
                    seconds_left(e.active_time_remaining_ms, now)
                } else if e.is_in_cooldown {
                    seconds_left(e.cooldown_remaining_ms, now)
                } else {
                    0.0
                }
            }))
        });
        // FUN_1406863e0: nil without an entry, else `duration_ms` in seconds.
        m.add_function("GetDuration", |lua, this: Value| {
            Ok(with_entry(lua, &this, |_, e, _| e.duration_ms as f32 * 0.001))
        });
        // FUN_140685ad0: true for a charged challenge (`challengeFlags & 0x10`) with no charges left, else the
        // entry's `is_in_cooldown`; false without one.
        m.add_function("IsInCooldown", |lua, this: Value| {
            Ok(with_entry(lua, &this, |d, e, _| (d.flags & 0x10 != 0 && e.remaining_charges == 0) || e.is_in_cooldown)
                .unwrap_or(false))
        });
        // FUN_140685440 / FUN_140685640: the entry's `current_tier` / `completion_count`, 0 without one.
        m.add_function("GetCurrentTier", |lua, this: Value| {
            Ok(with_entry(lua, &this, |_, e, _| e.current_tier as i32).unwrap_or(0))
        });
        m.add_function("GetCompletionCount", |lua, this: Value| {
            Ok(with_entry(lua, &this, |_, e, _| e.completion_count as i32).unwrap_or(0))
        });
        // FUN_140685740: the definition's `completionCount` (-1 unlimited), 0 with no player.
        m.add_function("GetCompletionTotal", |lua, this: Value| {
            Ok(definition(lua, &this).map_or(0, |(_, d)| d.completion_total))
        });
        // FUN_140685950: `challengeFlags & 0x8`.
        m.add_function("IsTimeTiered", |lua, this: Value| {
            Ok(definition(lua, &this).is_some_and(|(_, d)| d.flags & 0x8 != 0))
        });
        // FUN_140685f70: `{ idZone, strZoneName }` for `worldZoneId`, the name empty for a zone `WorldZone.tbl`
        // lacks; nil with no player.
        m.add_function("GetZoneInfo", |lua, this: Value| {
            let Some((_, d)) = definition(lua, &this) else { return Ok(None) };
            let t = lua.create_table()?;
            t.set("idZone", d.zone)?;
            t.set("strZoneName", zone_name(lua, d.zone))?;
            Ok(Some(t))
        });
        // FUN_1406860c0: `{ idSubZone, strLocationName, strSubZoneName }` for `worldZoneIdRestriction` and
        // `localizedTextIdLocation`; nil with no player.
        m.add_function("GetZoneRestrictionInfo", |lua, this: Value| {
            let Some((_, d)) = definition(lua, &this) else { return Ok(None) };
            let t = lua.create_table()?;
            t.set("idSubZone", d.restriction_zone)?;
            t.set("strLocationName", d.location_name)?;
            t.set("strSubZoneName", zone_name(lua, d.restriction_zone))?;
            Ok(Some(t))
        });
        // FUN_140685db0: `localizedTextIdProgress`'s text through the client's text formatter, "" with no player.
        // PROVISIONAL: the formatter (`FUN_1400b6f30`, vtable `PTR_FUN_140b69230`) is given no arguments and the
        // texts sampled have no tokens, so the text is returned as it is.
        m.add_function("GetDescription", |lua, this: Value| {
            Ok(definition(lua, &this).map_or(String::new(), |(_, d)| d.description))
        });
        // FUN_1406876b0: with the player in the start area (`FUN_14048d5a0`, the entry's `+0x2c`), the straight
        // distance from the player to the location `FUN_14048d940` picks, when that `WorldLocation2` row is in the
        // world (`FUN_1403f8270`); else `FLT_MAX`.
        m.add_function("GetDistance", |lua, this: Value| {
            let far = f64::from(f32::MAX);
            let Some((id, d)) = definition(lua, &this) else { return Ok(far) };
            let Some(u) = units(lua) else { return Ok(far) };
            let entry = u.challenges().get(id).cloned();
            if !entry.as_ref().is_some_and(|e| e.in_start_area) {
                return Ok(far);
            }
            let loc = challenge_location(id, &d, entry.as_ref())?;
            let world = crate::gamelib::game_info(lua).map_or(0, |i| i.world_id.get());
            let Some(row) = u.path_data.world_locations.get(&loc).filter(|_| u.location_in_world(world, loc)) else {
                return Ok(far);
            };
            let p = u.player_position.get();
            let v = [p[0] - row.position[0], p[1] - row.position[1], p[2] - row.position[2]];
            Ok(f64::from((v[0] * v[0] + v[1] * v[1] + v[2] * v[2]).sqrt()))
        });
        // FUN_140685cf0: the name's text, "" with no player.
        m.add_function("GetName", |lua, this: Value| Ok(definition(lua, &this).map_or(String::new(), |(_, d)| d.name)));
        for &(name, addr) in CHALLENGE_NOT_BUILT {
            m.add_function(name, move |_, _: MultiValue| -> mlua::Result<()> {
                Err(mlua::Error::runtime(format!("Challenges:{name} is not implemented (client FUN_{addr:x})")))
            });
        }
    }
}

/// The `Game.Challenges` methods not built here.
const CHALLENGE_NOT_BUILT: &[(&str, u64)] = &[
    ("GetCurrentCount", 0x140685210),
    ("GetTotalCount", 0x140685330),
    ("GetDisplayTier", 0x140685540),
    ("GetLastRewardTier", 0x1406857d0),
    ("GetRewardTrack", 0x1406858d0),
    ("IsFullyComplete", 0x140685be0),
    ("GetStartLocationRestrictionId", 0x140686240),
    ("GetAllTierCounts", 0x1406864e0),
    ("NeedsHintArrow", 0x140686730),
    ("GetMapStartLocation", 0x1406867d0),
    ("GetMapStartRegions", 0x140686b50),
    ("GetMapLocation", 0x140686e20),
    ("GetMapRegions", 0x1406871a0),
    ("ShouldDisplayPercentProgress", 0x140687610),
];

/// `ChallengesLib.GetActiveChallengeList` (`FUN_1407109c0`).
fn active_challenge_list(lua: &Lua) -> mlua::Result<Table> {
    let out = lua.create_table()?;
    let Some(u) = units(lua) else { return Ok(out) };
    let ids: BTreeSet<u32> = u
        .challenges()
        .entries
        .iter()
        .filter(|(id, e)| u.challenge_tables.defs.contains_key(id) && (e.in_start_area || e.is_activated))
        .map(|(id, _)| *id)
        .collect();
    for id in ids {
        out.set(id, LuaChallenge(id))?;
    }
    Ok(out)
}

/// `ChallengesLib` (preloaded, `FUN_140711f80`).
pub struct ChallengesLib;

impl ApiModule for ChallengesLib {
    fn name(&self) -> &'static str {
        "ChallengesLib"
    }

    fn preload(&self) -> bool {
        true
    }

    fn build(&self, lua: &Lua) -> mlua::Result<Table> {
        let t = lua.create_table()?;
        crate::catalog::set_library_constants(lua, &t, "ChallengesLib")?;
        t.set("GetActiveChallengeList", lua.create_function(|lua, ()| active_challenge_list(lua))?)?;
        Ok(t)
    }
}

/// `Challenges` (`FUN_1406850b6`): `is(value)`, whether `value` is a `Game.Challenges` (`FUN_140684d90`).
pub struct ChallengesTypeLib;

impl ApiModule for ChallengesTypeLib {
    fn name(&self) -> &'static str {
        "Challenges"
    }

    fn preload(&self) -> bool {
        true
    }

    fn build(&self, lua: &Lua) -> mlua::Result<Table> {
        let t = lua.create_table()?;
        crate::catalog::set_library_constants(lua, &t, "Challenges")?;
        t.set("is", lua.create_function(|_, v: Value| Ok(challenge_of(&v).is_some()))?)?;
        Ok(t)
    }
}
