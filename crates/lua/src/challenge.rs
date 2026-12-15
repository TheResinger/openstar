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
//! **PROVISIONAL / not built:** the timers (`+0x3c` / `+0x44` / `+0x4c` become deadlines on receipt), the tier goals
//! a new entry copies into its definition, the zone completion counts (`FUN_1404cf010`), the display state
//! (`FUN_14048dde0`, `FUN_14048d200`), 0x00C6 and the shared-challenge messages, the other `ChallengesLib`
//! natives and the `Game.Challenges` methods in `CHALLENGE_NOT_BUILT`.

use std::collections::{BTreeMap, BTreeSet};

use mlua::{Lua, MultiValue, Table, UserData, UserDataMethods, Value};
use openstar_wire::{AnyMessage, ChallengeEntry};

use crate::module::ApiModule;
use crate::ui_event::EventArg;
use crate::unit::{units, Units};

/// `Challenge.tbl`, as far as the built natives read it.
#[derive(Debug, Clone, Default)]
pub struct ChallengeTables {
    /// `ID` -> `challengeTypeEnum` (the definition's `+0x04`).
    pub kinds: BTreeMap<u32, u32>,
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
        let AnyMessage::ChallengeStateList(m) = msg else { return false };
        for e in &m.entries {
            let id = u32::from(e.challenge_id);
            let slot = usize::from(e.challenge_type);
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

/// The challenge `this` names and its `challengeTypeEnum`, when there is a player (`DAT_140c65898 + 0x78`).
fn definition(lua: &Lua, this: &Value) -> Option<(u32, u32)> {
    let id = challenge_of(this)?.0;
    let u = units(lua)?;
    u.player()?;
    Some((id, *u.challenge_tables.kinds.get(&id)?))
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
            Ok(definition(lua, &this).map_or(0, |(_, kind)| if kind == 5 { 4 } else { kind }))
        });
        // FUN_1406859e0: the entry's `is_activated`, false without one.
        m.add_function("IsActivated", |lua, this: Value| {
            let Some((id, _)) = definition(lua, &this) else { return Ok(false) };
            Ok(units(lua).and_then(|u| u.challenges().get(id).map(|e| e.is_activated)).unwrap_or(false))
        });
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
    ("GetCurrentTier", 0x140685440),
    ("GetDisplayTier", 0x140685540),
    ("GetCompletionCount", 0x140685640),
    ("GetCompletionTotal", 0x140685740),
    ("GetLastRewardTier", 0x1406857d0),
    ("GetRewardTrack", 0x1406858d0),
    ("IsTimeTiered", 0x140685950),
    ("IsInCooldown", 0x140685ad0),
    ("IsFullyComplete", 0x140685be0),
    ("GetName", 0x140685cf0),
    ("GetDescription", 0x140685db0),
    ("GetZoneInfo", 0x140685f70),
    ("GetZoneRestrictionInfo", 0x1406860c0),
    ("GetStartLocationRestrictionId", 0x140686240),
    ("GetTimer", 0x1406862d0),
    ("GetDuration", 0x1406863e0),
    ("GetAllTierCounts", 0x1406864e0),
    ("NeedsHintArrow", 0x140686730),
    ("GetMapStartLocation", 0x1406867d0),
    ("GetMapStartRegions", 0x140686b50),
    ("GetMapLocation", 0x140686e20),
    ("GetMapRegions", 0x1406871a0),
    ("ShouldDisplayPercentProgress", 0x140687610),
    ("GetDistance", 0x1406876b0),
];

/// `ChallengesLib.GetActiveChallengeList` (`FUN_1407109c0`).
fn active_challenge_list(lua: &Lua) -> mlua::Result<Table> {
    let out = lua.create_table()?;
    let Some(u) = units(lua) else { return Ok(out) };
    let ids: BTreeSet<u32> = u
        .challenges()
        .entries
        .iter()
        .filter(|(id, e)| u.challenge_tables.kinds.contains_key(id) && (e.in_start_area || e.is_activated))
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
