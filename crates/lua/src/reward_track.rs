//! The reward track manager (`CRewardTrackManager`, `DAT_140c65a38`): the player's reward tracks from 0x07D3 /
//! 0x07CD / 0x07D5, the active track per type, `RewardTrackLib.GetActiveRewardTracks` /
//! `GetActiveRewardTrackByType` and the `Game.RewardTrack` object (`spec/rules/challenges.md`).
//!
//! - 0x07D3 RewardTracksSnapshot (`FUN_1404d1640`): clears the tracks and the active slots (`FUN_1404d1570`), adds
//!   each entry without events, then fires `RewardTracksLoaded`.
//! - 0x07CD RewardTrackEntryUpdate (`FUN_1404d16d0`): adds or replaces the entry of a `RewardTrack.tbl` row whose
//!   `rewardTrackTypeEnum` is below 6. The entry is dropped when any of its rewards is not a `RewardTrackRewards.tbl`
//!   row (`FUN_1404d1230` fails). With `is_active` it becomes its type's active track (`mgr + 0xb8 + 8 * type`) and
//!   `RewardTrackActive(type, track, previous)` fires (`FUN_1404318f0`).
//! - 0x07D5 RewardTrackProgressUpdate (`FUN_1404d18e0`): updates a known entry's points, claimed mask and
//!   completion count and fires `RewardTrackUpdated(track)` (`FUN_1404d13a0`); with `is_active`, when the track is
//!   not already its type's active one, makes it so and fires `RewardTrackActive`.
//!
//! A `Game.RewardTrack` (`FUN_1404338e0`) holds a `RewardTrack.tbl` row; `GetActiveRewardTracks` lists the first
//! five type slots, as `FUN_1404d1c80` does.
//!
//! `RewardTrackUpdated` and `RewardTrackActive` reach the store's environment too, while it is open
//! ([`crate::store_ui`]).
//!
//! **PROVISIONAL / not built:** the points-gained notice `FUN_1404d13a0` raises through `FUN_1404283d0`,
//! `GetAllRewardTracks`, `ChooseRewardTrack`, and the `Game.RewardTrack`
//! methods in `REWARD_TRACK_NOT_BUILT`.

use std::collections::{BTreeMap, BTreeSet};

use mlua::{Lua, MultiValue, Table, UserData, UserDataMethods, Value};
use openstar_wire::{AnyMessage, RewardTrackEntry};

use crate::module::ApiModule;
use crate::ui_event::EventArg;
use crate::unit::{units, Units};

/// Slots `GetActiveRewardTracks` and `GetActiveRewardTrackByType` read (`mgr + 0xb8`, five pointers).
const LISTED_SLOTS: usize = 5;
/// Types a track may have to be kept (`FUN_1404d16d0`: `rewardTrackTypeEnum < 6`).
const TYPES: usize = 6;

/// `RewardTrack.tbl` and `RewardTrackRewards.tbl`, as far as the manager reads them.
#[derive(Debug, Clone, Default)]
pub struct RewardTrackTables {
    /// `RewardTrack.tbl` `ID` -> `rewardTrackTypeEnum`.
    pub kinds: BTreeMap<u32, u32>,
    /// `RewardTrackRewards.tbl` `ID`s.
    pub rewards: BTreeSet<u32>,
    /// Each track template's milestone costs (template `+0x10`, count `+0x18`; `template_costs`).
    pub costs: BTreeMap<u32, Vec<u32>>,
    /// The reward templates (`mgr + 0x30`), by `RewardTrackRewards.tbl` `ID`.
    pub reward_rows: BTreeMap<u32, RewardRow>,
    /// What the templates' rows show (template `+0x08`), by `RewardTrack.tbl` `ID`.
    pub texts: BTreeMap<u32, RewardTrackTexts>,
    /// Each template's parent (`+0x20`).
    pub parents: BTreeMap<u32, u32>,
    /// Each template's children (`+0x28`, count `+0x30`).
    pub children: BTreeMap<u32, Vec<u32>>,
}

/// The texts and sprites of a `RewardTrack.tbl` row.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct RewardTrackTexts {
    /// `localizedTextId`, as text.
    pub name: String,
    /// `localizedTextIdSummary`, as text.
    pub summary: String,
    /// `assetPathImage`.
    pub image: String,
    /// `assetPathButtonImage`.
    pub button_image: String,
}

/// A `RewardTrackRewards.tbl` row, as a reward template keeps it (`FUN_1404d3050`).
#[derive(Debug, Clone, Default, PartialEq)]
pub struct RewardRow {
    pub id: u32,
    /// `rewardTrackId`.
    pub track: u32,
    /// `flags`.
    pub flags: u32,
    /// `currencyTypeId`.
    pub currency_type: u32,
    /// `currencyAmount`.
    pub currency_amount: u32,
    /// `(rewardTrackRewardTypeEnumNN, rewardChoiceIdNN, rewardChoiceCountNN)`, as `reward_choices` keeps them.
    pub choices: Vec<(u32, u32, u32)>,
}

/// `FUN_1404d3050`: a reward's choices, taken in order until one has a type above 1 (AccountItem), no id or no
/// count. None (the template fails) when there are none, an account item has a count above 1, or the row's
/// `flags & 4` is set with more than one choice.
pub fn reward_choices(flags: u32, raw: &[(u32, u32, u32)]) -> Option<Vec<(u32, u32, u32)>> {
    let mut out = Vec::new();
    for &(kind, id, count) in raw.iter().take(3) {
        if kind > 1 || id == 0 || count == 0 {
            break;
        }
        if kind == 1 && count > 1 {
            return None;
        }
        out.push((kind, id, count));
    }
    if out.is_empty() || (flags & 4 != 0 && out.len() >= 2) {
        return None;
    }
    Some(out)
}

impl RewardTrackTables {
    /// Adds a `RewardTrack.tbl` row as the manager's init does (`FUN_1404d25c0`): a row whose costs are not a valid
    /// template (`template_costs`) gets no template and is not kept.
    pub fn add_track(&mut self, id: u32, kind: u32, raw_costs: &[u32]) {
        if let Some(costs) = template_costs(raw_costs) {
            self.kinds.insert(id, kind);
            self.costs.insert(id, costs);
        }
    }

    /// Links the templates to their parents, given as `(ID, rewardTrackIdParent, flags)`, as the end of the manager's
    /// init does (`FUN_1404d25c0`, `0x1404d2a90`): a track whose parent has no template, or whose parent has
    /// `flags & 1` (one child only) and a child already, loses its template (`FUN_1404d2f60`).
    pub fn link_parents(&mut self, rows: &[(u32, u32, u32)]) {
        let flags: BTreeMap<u32, u32> = rows.iter().map(|&(id, _, flags)| (id, flags)).collect();
        let parents: BTreeMap<u32, u32> = rows.iter().map(|&(id, parent, _)| (id, parent)).collect();
        for (&id, &parent) in parents.iter().filter(|&(_, &parent)| parent != 0) {
            if !self.costs.contains_key(&id) {
                continue;
            }
            let full = flags.get(&parent).is_some_and(|f| f & 1 != 0)
                && self.children.get(&parent).is_some_and(|c| !c.is_empty());
            if full || !self.costs.contains_key(&parent) {
                self.kinds.remove(&id);
                self.costs.remove(&id);
                self.texts.remove(&id);
                continue;
            }
            self.children.entry(parent).or_default().push(id);
            self.parents.insert(id, parent);
        }
    }

    /// Adds a `RewardTrackRewards.tbl` row as the manager's init does (`FUN_1404d25c0`): kept when its track has a
    /// template and its choices are valid (`reward_choices`).
    pub fn add_reward(&mut self, mut row: RewardRow, raw_choices: &[(u32, u32, u32)]) {
        if !self.costs.contains_key(&row.track) {
            return;
        }
        if let Some(choices) = reward_choices(row.flags, raw_choices) {
            row.choices = choices;
            self.rewards.insert(row.id);
            self.reward_rows.insert(row.id, row);
        }
    }
}

/// `FUN_1404d2150`: a template's milestone costs, `rewardPointCost00..09` up to the first 0. None (the template
/// fails) when there are none or one is below the one before it.
pub fn template_costs(raw: &[u32]) -> Option<Vec<u32>> {
    let mut out: Vec<u32> = Vec::new();
    for &c in raw.iter().take(10) {
        if c == 0 {
            break;
        }
        if out.last().is_some_and(|&prev| c < prev) {
            return None;
        }
        out.push(c);
    }
    (!out.is_empty()).then_some(out)
}

/// One track's live state (`FUN_1404d1230`).
#[derive(Debug, Clone, Default, PartialEq)]
pub struct RewardTrackState {
    /// `+0x24`.
    pub points: u32,
    /// `+0x20`: bit `1 << milestone`.
    pub claimed_mask: u32,
    /// `+0x28`.
    pub completion_count: u32,
    /// `+0x10`: `RewardTrackRewards.tbl` ids.
    pub rewards: Vec<u32>,
}

/// The tracks and the active one per type.
#[derive(Debug, Clone, Default)]
pub struct RewardTracks {
    entries: BTreeMap<u32, RewardTrackState>,
    active: [Option<u32>; TYPES],
}

impl RewardTracks {
    /// The live state of track `id`.
    pub fn get(&self, id: u32) -> Option<&RewardTrackState> {
        self.entries.get(&id)
    }

    /// The active track of type `kind`.
    pub fn active(&self, kind: usize) -> Option<u32> {
        self.active.get(kind).copied().flatten()
    }
}

impl Units {
    /// Sets the tables reward tracks are checked against.
    pub fn with_reward_track_tables(mut self, tables: RewardTrackTables) -> Units {
        self.reward_track_tables = tables;
        self
    }

    /// The player's reward tracks.
    pub fn reward_tracks(&self) -> std::cell::Ref<'_, RewardTracks> {
        self.reward_tracks.borrow()
    }

    /// `FUN_1404d16d0`: adds or replaces one entry; events only when not `silent`.
    fn add_reward_track(&self, e: &RewardTrackEntry, silent: bool) {
        let id = u32::from(e.reward_track_id);
        let Some(&kind) = self.reward_track_tables.kinds.get(&id) else { return };
        let kind = kind as usize;
        if kind >= TYPES {
            return;
        }
        let mut tracks = self.reward_tracks.borrow_mut();
        if !e.reward_ids.iter().all(|r| self.reward_track_tables.rewards.contains(r)) {
            tracks.entries.remove(&id);
            return;
        }
        tracks.entries.insert(
            id,
            RewardTrackState {
                points: e.progress_points,
                claimed_mask: e.claimed_reward_mask,
                completion_count: e.completion_count,
                rewards: e.reward_ids.clone(),
            },
        );
        if e.is_active {
            let previous = tracks.active[kind].replace(id);
            drop(tracks);
            if !silent {
                self.fire_reward_track_active(kind, id, previous);
            }
        }
    }

    /// `RewardTrackActive(type, track, previous)` (`FUN_1404318f0`).
    fn fire_reward_track_active(&self, kind: usize, id: u32, previous: Option<u32>) {
        let previous = previous.map_or(EventArg::Nil, EventArg::RewardTrack);
        self.fire("RewardTrackActive", vec![EventArg::Int(kind as i64), EventArg::RewardTrack(id), previous]);
    }

    /// Applies the reward track messages; returns whether `msg` was one.
    pub(crate) fn apply_reward_track(&self, msg: &AnyMessage) -> bool {
        match msg {
            AnyMessage::RewardTracksSnapshot(m) => {
                *self.reward_tracks.borrow_mut() = RewardTracks::default();
                for e in &m.tracks {
                    self.add_reward_track(e, true);
                }
                self.fire("RewardTracksLoaded", vec![]);
            }
            AnyMessage::RewardTrackEntryUpdate(m) => self.add_reward_track(&m.track, false),
            AnyMessage::RewardTrackProgressUpdate(m) => {
                let id = u32::from(m.reward_track_id);
                let mut tracks = self.reward_tracks.borrow_mut();
                let Some(e) = tracks.entries.get_mut(&id) else { return true };
                e.claimed_mask = m.claimed_reward_mask;
                e.points = m.progress_points;
                e.completion_count = m.completion_count;
                drop(tracks);
                self.fire("RewardTrackUpdated", vec![EventArg::RewardTrack(id)]);
                // The entry was only kept for a type below 6.
                let kind = self.reward_track_tables.kinds.get(&id).map_or(0, |&k| k as usize);
                let mut tracks = self.reward_tracks.borrow_mut();
                let previous = tracks.active[kind];
                if m.is_active && previous != Some(id) {
                    tracks.active[kind] = Some(id);
                    drop(tracks);
                    self.fire_reward_track_active(kind, id, previous);
                }
            }
            other => return self.apply_challenge(other),
        }
        true
    }
}

/// A `Game.RewardTrack` object: a `RewardTrack.tbl` id.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LuaRewardTrack(pub u32);

fn track_of(v: &Value) -> Option<LuaRewardTrack> {
    let Value::UserData(ud) = v else { return None };
    ud.borrow::<LuaRewardTrack>().ok().map(|t| *t)
}

/// The track `this` names and its type, if `RewardTrack.tbl` has it.
fn kind_of(lua: &Lua, this: &Value) -> Option<(u32, u32)> {
    let id = track_of(this)?.0;
    let kind = *units(lua)?.reward_track_tables.kinds.get(&id)?;
    Some((id, kind))
}

impl UserData for LuaRewardTrack {
    fn add_methods<M: UserDataMethods<Self>>(m: &mut M) {
        // FUN_1406bbeb0: the two tracks' ids.
        m.add_meta_function("__eq", |_, (a, b): (Value, Value)| {
            Ok(matches!((track_of(&a), track_of(&b)), (Some(a), Some(b)) if a == b))
        });
        // FUN_1406b9860 / FUN_1406b98e0: the row's `ID` / `rewardTrackTypeEnum`.
        m.add_function("GetId", |lua, this: Value| Ok(kind_of(lua, &this).map(|(id, _)| id)));
        m.add_function("GetType", |lua, this: Value| Ok(kind_of(lua, &this).map(|(_, kind)| kind)));
        // FUN_1406ba190: whether it is its type's active track (types above 4 never are).
        m.add_function("IsActive", |lua, this: Value| {
            let Some((id, kind)) = kind_of(lua, &this) else { return Ok(false) };
            let Some(u) = units(lua) else { return Ok(false) };
            let kind = kind as usize;
            Ok(kind < LISTED_SLOTS && u.reward_tracks().active(kind) == Some(id))
        });
        // FUN_1406bb870: the entry's points, nothing without one.
        m.add_function("GetRewardPointsEarned", |lua, this: Value| {
            let Some(t) = track_of(&this) else { return Ok(None) };
            Ok(units(lua).and_then(|u| u.reward_tracks().get(t.0).map(|e| e.points)))
        });
        // FUN_1406ba350: one entry per milestone of the template (module docs on `all_rewards`).
        m.add_function("GetAllRewards", |lua, this: Value| {
            let Some(t) = track_of(&this) else { return Ok(Value::Nil) };
            let Some(u) = units(lua) else { return Ok(Value::Nil) };
            Ok(Value::Table(all_rewards(lua, &u, t.0)?))
        });
        // FUN_1406b9960, FUN_1406b9ba0, FUN_1406b9de0, FUN_1406b9f00: the row's texts and sprites, an empty string
        // without one.
        for (name, field) in [
            ("GetName", (|t| &t.name) as fn(&RewardTrackTexts) -> &String),
            ("GetSummary", |t| &t.summary),
            ("GetImageAssetPath", |t| &t.image),
            ("GetButtonImageAssetPath", |t| &t.button_image),
        ] {
            m.add_function(name, move |lua, this: Value| {
                let Some(t) = track_of(&this) else { return Ok(String::new()) };
                Ok(units(lua).and_then(|u| u.reward_track_tables.texts.get(&t.0).map(|t| field(t).clone())).unwrap_or_default())
            });
        }
        // FUN_1406bba80 / FUN_1406bbb00: the parent and the first child, nil without one.
        m.add_function("GetParent", |lua, this: Value| {
            let Some(t) = track_of(&this) else { return Ok(None) };
            Ok(units(lua).and_then(|u| u.reward_track_tables.parents.get(&t.0).copied()).map(LuaRewardTrack))
        });
        m.add_function("GetChild", |lua, this: Value| {
            let Some(t) = track_of(&this) else { return Ok(None) };
            Ok(units(lua)
                .and_then(|u| u.reward_track_tables.children.get(&t.0).and_then(|c| c.first().copied()))
                .map(LuaRewardTrack))
        });
        // FUN_1406bbb90: the children, nil without any.
        m.add_function("GetChildren", |lua, this: Value| {
            let Some(t) = track_of(&this) else { return Ok(None) };
            Ok(units(lua)
                .and_then(|u| u.reward_track_tables.children.get(&t.0).cloned())
                .map(|c| c.into_iter().map(LuaRewardTrack).collect::<Vec<_>>()))
        });
        for &(name, addr) in REWARD_TRACK_NOT_BUILT {
            m.add_function(name, move |_, _: MultiValue| -> mlua::Result<()> {
                Err(mlua::Error::runtime(format!("RewardTrack:{name} is not implemented (client FUN_{addr:x})")))
            });
        }
    }
}

/// `FUN_1406ba350`: `{ [1..n] = milestone }` over the template's costs, `nRewardIdx` from 0.
///
/// With the player's entry for the track (`mgr + 0xa0`) a milestone's reward is the entry's reward at that index;
/// without one the client picks the one candidate of the template (`+0x38`) whose prerequisite passes.
/// **PROVISIONAL**: that template path is not built, so without an entry every milestone is unresolved.
///
/// An unresolved milestone: `idReward` 0, `bIsValid` false, `bIsStatic` true, `monReward` 0 credits,
/// `nNumRewardChoices` 0, `bIsCasque` / `bIsClaimed` / `bCanClaim` / `bIsAutoSoulbind` / `bIsAutoClaim` false and
/// the milestone's `nCost`. A resolved one (field names in instruction order, `0x1406ba92e`..`0x1406bad7f`):
/// `idReward`, `bIsValid` true, `bIsStatic`, `monReward` (`currencyTypeId` / `currencyAmount`, `FUN_140501210`),
/// `nNumRewardChoices`, `tRewardChoices` (`{eRewardType, nRewardCount, itemReward | accountItemReward}` per
/// choice; an item choice whose item is unknown is left out), `bIsCasque`, `bIsClaimed` (the entry's claimed bit),
/// `bCanClaim` (`FUN_1404d2240`: unclaimed and the milestone's cost reached), `nCost`, `bIsAutoSoulbind`,
/// `bIsAutoClaim`. **PROVISIONAL**: `bIsStatic` is false on the entry path; `bIsCasque` is `flags & 4` and
/// `bIsAutoSoulbind` `flags & 2` (the bit the item choice's soulbind reads), `bIsAutoClaim` is false, and each
/// choice's middle integer (its name is not recovered) is left out.
fn all_rewards(lua: &Lua, u: &Units, id: u32) -> mlua::Result<Table> {
    let tables = &u.reward_track_tables;
    let costs = tables.costs.get(&id).cloned().unwrap_or_default();
    let entry = u.reward_tracks().get(id).cloned();
    let out = lua.create_table()?;
    for (idx, &cost) in costs.iter().enumerate() {
        let e = lua.create_table()?;
        e.set("nRewardIdx", idx)?;
        let reward = entry.as_ref().and_then(|s| s.rewards.get(idx)).and_then(|r| tables.reward_rows.get(r));
        let Some(row) = reward else {
            e.set("idReward", 0)?;
            e.set("bIsValid", false)?;
            e.set("bIsStatic", true)?;
            e.set("monReward", crate::money::Money::new(1))?;
            e.set("nNumRewardChoices", 0)?;
            e.set("bIsCasque", false)?;
            e.set("bIsClaimed", false)?;
            e.set("bCanClaim", false)?;
            e.set("nCost", cost)?;
            e.set("bIsAutoSoulbind", false)?;
            e.set("bIsAutoClaim", false)?;
            out.push(e)?;
            continue;
        };
        let state = entry.as_ref().expect("a resolved reward comes from the entry");
        e.set("idReward", row.id)?;
        e.set("bIsValid", true)?;
        e.set("bIsStatic", false)?;
        let money = crate::money::Money {
            amount: i64::from(row.currency_amount),
            money_type: row.currency_type as i32,
            ..crate::money::Money::default()
        };
        e.set("monReward", money)?;
        e.set("nNumRewardChoices", row.choices.len())?;
        let choices = lua.create_table()?;
        let items = crate::item::data(lua);
        for &(kind, choice, count) in &row.choices {
            let c = lua.create_table()?;
            c.set("eRewardType", kind)?;
            c.set("nRewardCount", count)?;
            if kind == 0 {
                if !items.items.contains_key(&choice) {
                    continue;
                }
                c.set("itemReward", crate::item::LuaItem::Data(choice))?;
            } else {
                let a = lua.create_table()?;
                if let Some(r) = u.account_item_tables.items.get(&choice) {
                    crate::account_inventory::account_item_fields(lua, u, &a, r)?;
                }
                c.set("accountItemReward", a)?;
            }
            choices.push(c)?;
        }
        e.set("tRewardChoices", choices)?;
        e.set("bIsCasque", row.flags & 4 != 0)?;
        let claimed = state.claimed_mask >> (idx as u32 & 31) & 1 != 0;
        e.set("bIsClaimed", claimed)?;
        e.set("bCanClaim", !claimed && cost <= state.points)?;
        e.set("nCost", cost)?;
        e.set("bIsAutoSoulbind", row.flags & 2 != 0)?;
        e.set("bIsAutoClaim", false)?;
        out.push(e)?;
    }
    Ok(out)
}

/// The `Game.RewardTrack` methods not built here.
const REWARD_TRACK_NOT_BUILT: &[(&str, u64)] = &[
    ("GetNumRewards", 0x1406ba020),
    ("GetRewardCost", 0x1406ba0b0),
    ("IsUnlocked", 0x1406ba240),
    ("IsLinear", 0x1406ba2d0),
    ("ClaimRewardPoint", 0x1406bb960),
];

/// `RewardTrackLib` (preloaded, `FUN_1406f30a0`).
pub struct RewardTrackLib;

impl ApiModule for RewardTrackLib {
    fn name(&self) -> &'static str {
        "RewardTrackLib"
    }

    fn preload(&self) -> bool {
        true
    }

    fn build(&self, lua: &Lua) -> mlua::Result<Table> {
        let t = lua.create_table()?;
        crate::catalog::set_library_constants(lua, &t, "RewardTrackLib")?;
        // FUN_1406f2e90: nil with no active track, else `{ [1..n] = track }` in type order.
        t.set(
            "GetActiveRewardTracks",
            lua.create_function(|lua, ()| {
                let Some(u) = units(lua) else { return Ok(Value::Nil) };
                let active: Vec<u32> = (0..LISTED_SLOTS).filter_map(|k| u.reward_tracks().active(k)).collect();
                if active.is_empty() {
                    return Ok(Value::Nil);
                }
                let out = lua.create_table()?;
                for id in active {
                    out.push(LuaRewardTrack(id))?;
                }
                Ok(Value::Table(out))
            })?,
        )?;
        // FUN_1406f2fd0: the active track of type `n` (below 5), else nil.
        t.set(
            "GetActiveRewardTrackByType",
            lua.create_function(|lua, kind: Value| {
                let kind = match kind {
                    Value::Integer(i) => i as i64,
                    Value::Number(n) => n as i64,
                    _ => return Ok(None),
                };
                if !(0..LISTED_SLOTS as i64).contains(&kind) {
                    return Ok(None);
                }
                Ok(units(lua).and_then(|u| u.reward_tracks().active(kind as usize)).map(LuaRewardTrack))
            })?,
        )?;
        Ok(t)
    }
}

/// `RewardTrack` (`FUN_1406b9550`): `is(value)`, whether `value` is a `Game.RewardTrack` (`FUN_1406bbcf0`).
pub struct RewardTrackTypeLib;

impl ApiModule for RewardTrackTypeLib {
    fn name(&self) -> &'static str {
        "RewardTrack"
    }

    fn preload(&self) -> bool {
        true
    }

    fn build(&self, lua: &Lua) -> mlua::Result<Table> {
        let t = lua.create_table()?;
        crate::catalog::set_library_constants(lua, &t, "RewardTrack")?;
        t.set("is", lua.create_function(|_, v: Value| Ok(track_of(&v).is_some()))?)?;
        Ok(t)
    }
}
