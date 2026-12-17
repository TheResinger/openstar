//! The reward rotation manager (`DAT_140c65c20`, built at world entry by `FUN_140635840`): the bonus reward
//! rotations of 0x07CA, the grants of 0x07C7..0x07CB, and `GameLib.RequestRewardUpdate`, `GetRewardRotation` and
//! `GetRewardRotations`.
//!
//! **Requests.** `RequestRewardUpdate(eContentType)` (`FUN_1407091e0`) reads its argument as an integer
//! (`FUN_140056d60`, `luaL_checkinteger`: a number or numeric string, else an error) and, while the manager exists,
//! asks it to send 0x07CC RequestRewardRotationUpdate (`FUN_140636ba0`) for a content type below 7. Each type has a
//! send limit (`+0x150 + type * 0x14`: window start, sends in the window, reset span, most sends, window length),
//! which `FUN_140635840` sets to one send per 1000 ms with the window starting 1000 ms before the manager was built,
//! so the first request is sent: within the window a send counts unless the window is full, when it is dropped;
//! past the reset span a new window starts at the clock with one send.
//!
//! **Rotations** (`spec/protocol/0x07CA-RewardRotationsUpdate.md`). Per content type (`mgr + 8 + type * 0x20`), a
//! map from `RewardRotationContent.tbl` ID to its items, essences and modifiers, each reward a row id, an entry id,
//! an expiry (`FILETIME`) and a granted mark. 0x07CA adds rewards, sets the type's refresh time and sweeps the
//! expired ones; each changed type fires `RewardRotationsUpdated(eContentType)`.
//!
//! **Grants** (`mgr + 0x140`, `spec/protocol/_STRUCTS.md` `RewardRotationGrant`): which rewards the player received,
//! sorted by (type, content id, kind, reward id). 0x07C8 replaces them, 0x07CB adds or updates one, 0x07C9 updates
//! a known one (each marking the matching rewards granted when the kind's flag bit is set, never unmarking), and
//! 0x07C7 removes one and unmarks its rewards.
//!
//! **Content index** (`mgr + 0x118`, `FUN_140635b60`): for each content id, the `WorldZone.tbl`, `World.tbl`,
//! `MatchTypeRewardRotationContent.tbl` (normal and veteran columns) and `PublicEvent.tbl` rows whose
//! `rewardRotationContentId` names it, in table order. `GetRewardRotations` lists one entry per such row.
//!
//! **The reward tables** (`FUN_140634870`): an array of one table per reward the player qualifies for (level at
//! least the row's `minPlayerLevel`, and `worldDifficultyFlags` bit 1 for veteran, bit 0 otherwise):
//! - items (`FUN_140639710`): `nRewardType` 1, `nRewardItemType` (`rewardItemTypeEnum`), `strIcon` (`iconPath`),
//!   and `monReward` (type 1: `count` of currency `rewardItemObject`; type 3: `count` of account currency
//!   `rewardItemObject`) or `itemReward` and `nCount` (type 2, left out when the item is unknown);
//! - essences (`FUN_140639c80`): `nRewardType` 2, `strIcon` (the account currency's `iconName`), `monReward` (1 of
//!   account currency `accountCurrencyTypeId`) and `nMultiplier`, the product of the rotation's modifiers' `value`s
//!   whose `rewardPropertyId` is 38;
//! - modifiers (`FUN_140639e60`), property 38 left out: `nRewardType` 3, `eRewardProperty`, `nObjectId`
//!   (`rewardPropertyData`), `eValueType` 2 and `nValue`;
//!
//! each with `nSecondsRemaining` (whole seconds to the expiry, 0 once past) and `bGranted`.
//!
//! **PROVISIONAL**: the manager is taken to exist whenever a unit store is attached; a negative content type, which
//! the client indexes its limits with unchecked, sends nothing; without a wall clock the time is 0. A PeriodicQuest
//! rotation's rewards are all marked granted when the contract manager (`DAT_140c65930 + 0x10`) has no quest for the
//! zone the player could take (`FUN_140636d10`); that manager is not kept here (`crate::contracts`), so it has none
//! and they are always marked. The sort comparator `FUN_14063ace0` is taken to use the binary searches' key order.

use std::collections::{BTreeMap, HashMap};

use mlua::{Lua, Table, Value};
use openstar_wire::{AnyMessage, RequestRewardRotationUpdate, RewardRotationEntry, RewardRotationGrant};

use crate::money::Money;
use crate::ui_event::EventArg;
use crate::unit::{units, ClientRequest, Units};

/// `RewardRotationContent.contentTypeEnum` values the client sends for (`FUN_140636ba0`: below 7).
pub const CONTENT_TYPES: usize = 7;

/// `GameLib.CodeEnumRewardRotationContentType`.
pub mod content_type {
    pub const DUNGEON: usize = 1;
    pub const PERIODIC_QUEST: usize = 2;
    pub const EXPEDITION: usize = 3;
    pub const WORLD_BOSS: usize = 4;
    pub const PVP: usize = 5;
    pub const DUNGEON_NORMAL: usize = 6;
}

/// `GameLib.CodeEnumRewardRotationRewardType`.
pub mod reward_kind {
    pub const ITEM: u8 = 1;
    pub const ESSENCE: u8 = 2;
    pub const MODIFIER: u8 = 3;
}

/// The reward property folded into the essences' multiplier (`0x26`).
pub const MULTIPLIER_PROPERTY: u32 = 38;

/// `FILETIME` ticks per second.
const TICKS_PER_SECOND: u64 = 10_000_000;

/// One content type's send limit (`+0x150 + type * 0x14`).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SendLimit {
    /// `+0x00`: when the window began, on the client clock.
    pub start: u32,
    /// `+0x04`: sends in the window.
    pub count: u32,
    /// `+0x08`: past this, a new window starts at the clock.
    pub reset_ms: u32,
    /// `+0x0c`: the most sends in a window.
    pub max: u32,
    /// `+0x10`: the window's length.
    pub window_ms: u32,
}

impl SendLimit {
    /// `FUN_140635840`'s limit for a manager built at `clock`.
    pub fn new(clock: u32) -> SendLimit {
        SendLimit { start: clock.wrapping_sub(1000), count: 0, reset_ms: 1000, max: 1, window_ms: 1000 }
    }

    /// A limit with these settings, its window begun `reset_ms` before `clock` (as the client's constructors set
    /// it), so that the first send starts a new window.
    pub fn with(clock: u32, reset_ms: u32, max: u32, window_ms: u32) -> SendLimit {
        SendLimit { start: clock.wrapping_sub(reset_ms), count: 0, reset_ms, max, window_ms }
    }

    /// `FUN_140636ba0`'s check: whether a send at `now` is allowed, counting it.
    pub fn allow(&mut self, now: u32) -> bool {
        let elapsed = now.wrapping_sub(self.start);
        if elapsed < self.window_ms {
            if self.count == self.max {
                return false;
            }
            self.count += 1;
        } else if elapsed < self.reset_ms {
            self.start = self.start.wrapping_add(self.window_ms);
        } else {
            self.start = now;
            self.count = 1;
        }
        true
    }
}

/// A `RewardRotationItem.tbl` row.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct ItemRow {
    /// `rewardItemTypeEnum` (`+0x04`): `CodeEnumRewardRotationItemType`, 1 currency, 2 item, 3 account currency.
    pub kind: u32,
    /// `rewardItemObject` (`+0x08`): the currency type, `Item2` id or account currency type.
    pub object: u32,
    /// `count` (`+0x0c`).
    pub count: u32,
    /// `iconPath` (`+0x10`).
    pub icon: String,
    /// `minPlayerLevel` (`+0x18`).
    pub min_level: u32,
    /// `worldDifficultyFlags` (`+0x1c`).
    pub difficulty_flags: u32,
}

/// A `RewardRotationEssence.tbl` row.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct EssenceRow {
    /// `accountCurrencyTypeId` (`+0x04`).
    pub currency: u32,
    /// `minPlayerLevel` (`+0x08`).
    pub min_level: u32,
    /// `worldDifficultyFlags` (`+0x0c`).
    pub difficulty_flags: u32,
}

/// A `RewardRotationModifier.tbl` row.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct ModifierRow {
    /// `rewardPropertyId` (`+0x04`).
    pub property: u32,
    /// `rewardPropertyData` (`+0x08`).
    pub data: u32,
    /// `value` (`+0x0c`).
    pub value: f32,
    /// `minPlayerLevel` (`+0x10`).
    pub min_level: u32,
    /// `worldDifficultyFlags` (`+0x14`).
    pub difficulty_flags: u32,
}

/// What names one content id (the index node, `FUN_140635b60`), each list in table order.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct ContentLinks {
    /// `WorldZone.tbl` rows (node `+0x18`): id and `localizedTextIdName` as text.
    pub zones: Vec<(u32, String)>,
    /// `World.tbl` rows (node `+0x28`): id and `localizedTextIdName` as text.
    pub worlds: Vec<(u32, String)>,
    /// `MatchTypeRewardRotationContent.matchTypeEnum` of the rows naming it in `rewardRotationContentIdRandomNormal`
    /// (node `+0x38`).
    pub normal_match_types: Vec<u32>,
    /// ... and in `rewardRotationContentIdRandomVeteran` (node `+0x48`).
    pub veteran_match_types: Vec<u32>,
    /// `PublicEvent.tbl` ids (node `+0x58`).
    pub public_events: Vec<u32>,
}

/// The tables the manager reads.
#[derive(Debug, Clone, Default)]
pub struct RewardRotationTables {
    /// `RewardRotationContent.tbl`: `ID` -> `contentTypeEnum`.
    pub contents: HashMap<u32, u32>,
    pub items: HashMap<u32, ItemRow>,
    pub essences: HashMap<u32, EssenceRow>,
    pub modifiers: HashMap<u32, ModifierRow>,
    /// The content index, by content id.
    pub links: HashMap<u32, ContentLinks>,
}

/// One reward of a rotation (0x18 bytes).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RotationReward {
    /// `+0x00`: the reward's row id.
    pub row: u32,
    /// `+0x04`: the entry id it came with.
    pub entry: u32,
    /// `+0x08`: when it expires, a `FILETIME`.
    pub expiry: u64,
    /// `+0x10`.
    pub granted: bool,
}

/// One content's rotation (0x30 bytes): the three reward lists.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Rotation {
    pub items: Vec<RotationReward>,
    pub essences: Vec<RotationReward>,
    pub modifiers: Vec<RotationReward>,
}

impl Rotation {
    /// The list of reward kind `kind` (1 / 2 / 3).
    fn list_mut(&mut self, kind: u8) -> Option<&mut Vec<RotationReward>> {
        match kind {
            reward_kind::ITEM => Some(&mut self.items),
            reward_kind::ESSENCE => Some(&mut self.essences),
            reward_kind::MODIFIER => Some(&mut self.modifiers),
            _ => None,
        }
    }

    fn lists_mut(&mut self) -> [&mut Vec<RotationReward>; 3] {
        [&mut self.items, &mut self.essences, &mut self.modifiers]
    }
}

/// The rotations, refresh times and grants.
#[derive(Debug, Clone, Default)]
pub struct RewardRotations {
    /// Per content type, the rotations by content id (`mgr + 8 + type * 0x20`).
    pub types: [BTreeMap<u32, Rotation>; CONTENT_TYPES],
    /// Per content type, when to ask again (`mgr + 0xe0 + type * 8`), a `FILETIME`.
    pub refresh: [u64; CONTENT_TYPES],
    /// The grants, sorted by [`grant_key`] (`mgr + 0x140`).
    pub grants: Vec<RewardRotationGrant>,
}

/// The grants' sort key (`FUN_1406368d0`'s comparison).
pub fn grant_key(g: &RewardRotationGrant) -> (u8, u32, u8, u32) {
    (g.content_type, g.content_id, g.reward_kind, g.reward_id)
}

/// The flag bit that marks a reward of `kind` granted (`FUN_14063a0e0`).
pub fn granted_mask(kind: u8) -> u32 {
    match kind {
        reward_kind::ITEM | reward_kind::MODIFIER => 1,
        reward_kind::ESSENCE => 0x8000_0000,
        _ => 0,
    }
}

impl RewardRotations {
    /// The rotation of `content_id` in type `kind`.
    pub fn rotation(&self, kind: usize, content_id: u32) -> Option<&Rotation> {
        self.types.get(kind)?.get(&content_id)
    }

    /// `FUN_14063a0e0`: with the kind's flag bit set, marks the matching rewards granted.
    fn mark(&mut self, g: &RewardRotationGrant) {
        if g.granted_flags & granted_mask(g.reward_kind) == 0 {
            return;
        }
        self.set_granted(g, true);
    }

    /// Sets the mark of every reward of the grant's kind in its rotation whose row is the grant's reward
    /// (`FUN_14063a0e0` / `FUN_14063a270`).
    fn set_granted(&mut self, g: &RewardRotationGrant, granted: bool) {
        let Some(rotation) = self.types.get_mut(usize::from(g.content_type)).and_then(|t| t.get_mut(&g.content_id))
        else {
            return;
        };
        if let Some(list) = rotation.list_mut(g.reward_kind) {
            list.iter_mut().filter(|r| r.row == g.reward_id).for_each(|r| r.granted = granted);
        }
    }

    /// `FUN_14063aa90`: whether the grants mark this reward granted.
    fn is_granted(&self, kind: usize, content_id: u32, reward_kind: u8, row: u32) -> bool {
        self.grants
            .iter()
            .find(|g| {
                usize::from(g.content_type) == kind
                    && g.content_id == content_id
                    && g.reward_kind == reward_kind
                    && g.reward_id == row
            })
            .is_some_and(|g| g.granted_flags & granted_mask(reward_kind) != 0)
    }

    /// The index of the grant with `g`'s key, or where it would go.
    fn search(&self, g: &RewardRotationGrant) -> Result<usize, usize> {
        self.grants.binary_search_by_key(&grant_key(g), grant_key)
    }

    /// 0x07C8 (`FUN_140636840`).
    pub fn grants_snapshot(&mut self, grants: &[RewardRotationGrant]) {
        self.grants = grants.to_vec();
        self.grants.sort_by_key(grant_key);
        for g in self.grants.clone() {
            self.mark(&g);
        }
    }

    /// 0x07CB (`FUN_1406368d0`).
    pub fn grant_add(&mut self, g: &RewardRotationGrant) {
        match self.search(g) {
            Ok(i) => self.grants[i].granted_flags = g.granted_flags,
            Err(i) => self.grants.insert(i, g.clone()),
        }
        self.mark(g);
    }

    /// 0x07C9 (`FUN_1406369c0`).
    pub fn grant_update(&mut self, g: &RewardRotationGrant) {
        if let Ok(i) = self.search(g) {
            self.grants[i].granted_flags = g.granted_flags;
            let stored = self.grants[i].clone();
            self.mark(&stored);
        }
    }

    /// 0x07C7 (`FUN_140636ac0`).
    pub fn grant_remove(&mut self, g: &RewardRotationGrant) {
        if let Ok(i) = self.search(g) {
            self.grants.remove(i);
        }
        self.set_granted(g, false);
    }

    /// 0x07CA (`FUN_140636280`) at `now` (a `FILETIME`): the types that changed.
    pub fn update(&mut self, tables: &RewardRotationTables, entries: &[RewardRotationEntry], now: u64) -> Vec<usize> {
        let mut changed = [false; CONTENT_TYPES];
        for e in entries {
            let content_id = u32::from(e.content_id);
            let Some(&kind) = tables.contents.get(&content_id) else { continue };
            let kind = kind as usize;
            if kind >= CONTENT_TYPES {
                continue;
            }
            let expiry = expiry(now, e.days_remaining);
            let stored = self.refresh[kind];
            // The client compares the days with the stored FILETIME as floats (spec step 4).
            if stored == 0 || e.days_remaining < stored as f32 || stored <= now {
                self.refresh[kind] = expiry;
            }
            let granted = self.is_granted(kind, content_id, e.reward_kind, e.reward_id);
            let rotation = self.types[kind].entry(content_id).or_default();
            let Some(list) = rotation.list_mut(e.reward_kind) else { continue };
            if list.iter().any(|r| r.entry == e.entry_id) {
                continue;
            }
            list.push(RotationReward { row: e.reward_id, entry: e.entry_id, expiry, granted });
            changed[kind] = true;
        }
        for (kind, rotations) in self.types.iter_mut().enumerate() {
            for rotation in rotations.values_mut() {
                for list in rotation.lists_mut() {
                    let before = list.len();
                    list.retain(|r| now < r.expiry);
                    if list.len() != before {
                        changed[kind] = true;
                    }
                }
            }
        }
        (0..CONTENT_TYPES).filter(|&k| changed[k]).collect()
    }
}

/// The expiry `FUN_140636280` gives a reward with `days` left at `now`: whole days and the fraction apart.
pub fn expiry(now: u64, days: f32) -> u64 {
    let whole = days as i64;
    let fraction = ((days - whole as f32) * 8.64e11) as i64;
    (now as i64).wrapping_add(whole.wrapping_mul(864_000_000_000)).wrapping_add(fraction) as u64
}

/// `nSecondsRemaining`: whole seconds from `now` to `expiry`, 0 once it passed.
pub fn seconds_remaining(now: u64, expiry: u64) -> f32 {
    if now < expiry { ((expiry - now) / TICKS_PER_SECOND) as f32 } else { 0.0 }
}

/// Whether a row with these limits is offered to the player (`FUN_140639710` and the others).
fn qualifies(level: u32, min_level: u32, flags: u32, veteran: bool) -> bool {
    level >= min_level && flags & if veteran { 2 } else { 1 } != 0
}

impl Units {
    /// Sets the tables the reward rotation manager reads.
    pub fn with_reward_rotation_tables(mut self, tables: RewardRotationTables) -> Units {
        self.reward_rotation_tables = tables;
        self
    }

    /// The rotations, refresh times and grants.
    pub fn reward_rotations(&self) -> std::cell::Ref<'_, RewardRotations> {
        self.reward_rotations.borrow()
    }

    /// `FUN_140636ba0`: queues 0x07CC for `content_type` unless it is out of range or its limit drops it.
    pub fn request_reward_update(&self, content_type: i32) {
        let Some(i) = usize::try_from(content_type).ok().filter(|&i| i < CONTENT_TYPES) else { return };
        let now = self.clock();
        if self.reward_send_limits.borrow_mut()[i].allow(now) {
            self.push_request(ClientRequest::RequestRewardUpdate(RequestRewardRotationUpdate {
                content_type: i as u32,
            }));
        }
    }

    /// Applies the reward rotation messages; returns whether `msg` was one.
    pub(crate) fn apply_reward_rotation(&self, msg: &AnyMessage) -> bool {
        match msg {
            AnyMessage::RewardRotationsUpdate(m) => {
                let now = self.utc_now().unwrap_or(0);
                let changed = self.reward_rotations.borrow_mut().update(&self.reward_rotation_tables, &m.entries, now);
                for kind in changed {
                    self.fire("RewardRotationsUpdated", vec![EventArg::Int(kind as i64)]);
                }
            }
            AnyMessage::RewardRotationGrantsSnapshot(m) => self.reward_rotations.borrow_mut().grants_snapshot(&m.grants),
            AnyMessage::RewardRotationGrantAdd(m) => self.reward_rotations.borrow_mut().grant_add(&m.grant),
            AnyMessage::RewardRotationGrantUpdate(m) => self.reward_rotations.borrow_mut().grant_update(&m.grant),
            AnyMessage::RewardRotationGrantRemove(m) => self.reward_rotations.borrow_mut().grant_remove(&m.grant),
            _ => return false,
        }
        true
    }

    fn rotation_player_level(&self) -> u32 {
        self.player().and_then(|p| self.get(p).map(|u| u.level)).unwrap_or(0)
    }
}

/// `FUN_140634870`: one table per reward of `rotation` the player qualifies for.
fn reward_tables(lua: &Lua, u: &Units, rotation: &Rotation, veteran: bool, now: u64) -> mlua::Result<Vec<Table>> {
    let tables = &u.reward_rotation_tables;
    let level = u.rotation_player_level();
    let currencies = crate::money::currency_data(lua);
    let items = crate::item::data(lua);
    let mut out = Vec::new();
    let finish = |t: &Table, r: &RotationReward| -> mlua::Result<()> {
        t.set("nSecondsRemaining", seconds_remaining(now, r.expiry))?;
        t.set("bGranted", r.granted)
    };
    for r in &rotation.items {
        let Some(row) = tables.items.get(&r.row) else { continue };
        if !qualifies(level, row.min_level, row.difficulty_flags, veteran) {
            continue;
        }
        let t = lua.create_table()?;
        t.set("nRewardType", reward_kind::ITEM)?;
        t.set("nRewardItemType", row.kind)?;
        if !row.icon.is_empty() {
            t.set("strIcon", row.icon.as_str())?;
        }
        match row.kind {
            1 => t.set(
                "monReward",
                Money { amount: i64::from(row.count), money_type: row.object as i32, ..Money::default() },
            )?,
            2 => {
                if !items.items.contains_key(&row.object) {
                    continue;
                }
                t.set("itemReward", crate::item::LuaItem::Data(row.object))?;
                t.set("nCount", row.count)?;
            }
            3 => t.set("monReward", Money::account(row.object as i32, i64::from(row.count)))?,
            _ => continue,
        }
        finish(&t, r)?;
        out.push(t);
    }
    let multiplier = rotation
        .modifiers
        .iter()
        .filter_map(|m| tables.modifiers.get(&m.row))
        .filter(|m| m.property == MULTIPLIER_PROPERTY)
        .fold(1.0f32, |acc, m| acc * m.value);
    for r in &rotation.essences {
        let Some(row) = tables.essences.get(&r.row) else { continue };
        if !qualifies(level, row.min_level, row.difficulty_flags, veteran) {
            continue;
        }
        let t = lua.create_table()?;
        t.set("nRewardType", reward_kind::ESSENCE)?;
        if let Some(c) = currencies.account_currencies.get(&row.currency).filter(|c| !c.icon.is_empty()) {
            t.set("strIcon", c.icon.as_str())?;
        }
        t.set("monReward", Money::account(row.currency as i32, 1))?;
        t.set("nSecondsRemaining", seconds_remaining(now, r.expiry))?;
        t.set("nMultiplier", multiplier)?;
        t.set("bGranted", r.granted)?;
        out.push(t);
    }
    for r in &rotation.modifiers {
        let Some(row) = tables.modifiers.get(&r.row) else { continue };
        if row.property == MULTIPLIER_PROPERTY || !qualifies(level, row.min_level, row.difficulty_flags, veteran) {
            continue;
        }
        let t = lua.create_table()?;
        t.set("nRewardType", reward_kind::MODIFIER)?;
        t.set("eRewardProperty", row.property)?;
        t.set("nObjectId", row.data)?;
        t.set("eValueType", 2)?;
        t.set("nValue", row.value)?;
        finish(&t, r)?;
        out.push(t);
    }
    Ok(out)
}

/// `{ [1..n] = reward }`.
fn reward_array(lua: &Lua, rewards: Vec<Table>) -> mlua::Result<Table> {
    let t = lua.create_table()?;
    for r in rewards {
        t.push(r)?;
    }
    Ok(t)
}

/// `GameLib.GetRewardRotation(nContentId, bVeteran)` (`FUN_140709210` -> `FUN_140636c40`).
fn get_reward_rotation(lua: &Lua, u: &Units, content_id: u32, veteran: bool) -> mlua::Result<Value> {
    let Some(&kind) = u.reward_rotation_tables.contents.get(&content_id) else { return Ok(Value::Nil) };
    let kind = kind as usize;
    if kind >= CONTENT_TYPES {
        return Ok(Value::Nil);
    }
    let now = u.utc_now().unwrap_or(0);
    if u.reward_rotations().refresh[kind] < now {
        u.request_reward_update(kind as i32);
    }
    let Some(rotation) = u.reward_rotations().rotation(kind, content_id).cloned() else { return Ok(Value::Nil) };
    Ok(Value::Table(reward_array(lua, reward_tables(lua, u, &rotation, veteran, now)?)?))
}

/// `GameLib.GetRewardRotations()` (`FUN_140709370` -> `FUN_140636d10`): every type's rotations, one entry per row
/// of the content index, each with its rewards (`arRewards`), left out when it has none.
fn get_reward_rotations(lua: &Lua, u: &Units) -> mlua::Result<Table> {
    for kind in 0..CONTENT_TYPES {
        u.request_reward_update(kind as i32);
    }
    let out = lua.create_table()?;
    let now = u.utc_now().unwrap_or(0);
    for kind in 0..CONTENT_TYPES {
        let ids: Vec<u32> = u.reward_rotations().types[kind].keys().copied().collect();
        for content_id in ids {
            let Some(links) = u.reward_rotation_tables.links.get(&content_id) else { continue };
            // Each entry: `nContentType`, `nContentId`, then `fields`, then `arRewards`.
            let push = |veteran: bool, fields: &dyn Fn(&Table) -> mlua::Result<()>| -> mlua::Result<()> {
                let Some(rotation) = u.reward_rotations().rotation(kind, content_id).cloned() else { return Ok(()) };
                let rewards = reward_tables(lua, u, &rotation, veteran, now)?;
                if rewards.is_empty() {
                    return Ok(());
                }
                let e = lua.create_table()?;
                e.set("nContentType", kind)?;
                e.set("nContentId", content_id)?;
                fields(&e)?;
                e.set("arRewards", reward_array(lua, rewards)?)?;
                out.push(e)
            };
            let match_types = |list: &[u32], veteran: bool| -> mlua::Result<()> {
                for &m in list {
                    push(veteran, &|e| {
                        e.set("eMatchType", m)?;
                        e.set("bIsVeteran", veteran)
                    })?;
                }
                Ok(())
            };
            match kind {
                content_type::DUNGEON | content_type::EXPEDITION | content_type::DUNGEON_NORMAL => {
                    for (_, name) in &links.worlds {
                        for veteran in [false, true] {
                            push(veteran, &|e| {
                                e.set("strWorld", name.as_str())?;
                                e.set("bIsVeteran", veteran)
                            })?;
                        }
                    }
                    match_types(&links.normal_match_types, false)?;
                    match_types(&links.veteran_match_types, true)?;
                }
                content_type::PERIODIC_QUEST => {
                    for (_, name) in &links.zones {
                        // No contract quest is known for the zone (module docs): every reward is marked granted.
                        if let Some(rotation) = u.reward_rotations.borrow_mut().types[kind].get_mut(&content_id) {
                            rotation.lists_mut().into_iter().flatten().for_each(|r| r.granted = true);
                        }
                        push(false, &|e| e.set("strZoneName", name.as_str()))?;
                    }
                }
                content_type::WORLD_BOSS => {
                    for &event in &links.public_events {
                        push(false, &|e| {
                            if u.public_event_tables.events.contains_key(&event) {
                                e.set("peWorldBoss", crate::public_event::LuaPublicEvent(event))?;
                            }
                            Ok(())
                        })?;
                    }
                }
                content_type::PVP => {
                    for (_, name) in &links.worlds {
                        push(false, &|e| e.set("strWorld", name.as_str()))?;
                    }
                    match_types(&links.normal_match_types, false)?;
                }
                _ => {}
            }
        }
    }
    Ok(out)
}

/// Adds the reward rotation natives to `GameLib`.
pub(crate) fn add_reward_rotation_natives(lua: &Lua, t: &Table) -> mlua::Result<()> {
    // FUN_1407091e0.
    t.set(
        "RequestRewardUpdate",
        lua.create_function(|lua, content_type: f64| {
            if let Some(u) = units(lua) {
                u.request_reward_update(content_type as i64 as i32);
            }
            Ok(())
        })?,
    )?;
    // FUN_140709210: the content id as an integer, the veteran flag as a truth value.
    t.set(
        "GetRewardRotation",
        lua.create_function(|lua, (content_id, veteran): (f64, Value)| {
            let Some(u) = units(lua) else { return Ok(Value::Nil) };
            let veteran = !matches!(veteran, Value::Nil | Value::Boolean(false));
            get_reward_rotation(lua, &u, content_id as i64 as u32, veteran)
        })?,
    )?;
    // FUN_140709370.
    t.set(
        "GetRewardRotations",
        lua.create_function(|lua, ()| {
            let Some(u) = units(lua) else { return Ok(Value::Nil) };
            Ok(Value::Table(get_reward_rotations(lua, &u)?))
        })?,
    )?;
    Ok(())
}
