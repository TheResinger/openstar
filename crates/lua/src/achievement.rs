//! The achievement manager (`DAT_140c65c28`) as far as the achievement points, and
//! `AchievementsLib.GetAchievementPoints`.
//!
//! 0x00AE AchievementList (the snapshot, `0x1403ecc20`) and 0x00AF AchievementUpdate (`FUN_140611f20`) apply each
//! `AchievementRecord` through `FUN_140643f00` (`spec/protocol/0x00AE-AchievementSnapshot.md`,
//! `0x00AF-AchievementUpdate.md`):
//! - the progress map (`mgr + 0x68`, by id) gains a new entry only for an id the client has an `Achievement.tbl`
//!   row for (`FUN_140643e20`); an existing one is overwritten, and a revoke (0x00AF's flag) erases it;
//! - then, when an entry is left and its completion time is non-zero, the row's points are added: 0 when its
//!   `flags` has bit 2, else 10, 25 or 50 for `achievementPointEnum` 1, 2 or 3 (0 otherwise). A row with `flags`
//!   bit 4 adds to the guild's points (`world + 0x7f78`), the rest to the character's (`world + 0x7f74`).
//!
//! The points are added again every time a completed record is applied, as the client does: they are never
//! recomputed or reset. `GetAchievementPoints` (`0x14074fe60`) reads the character's, 0 with no world.
//!
//! The manager is created (`FUN_14048c540`) with an empty entry for every row whose `percCompletionToShow` is not
//! above 0, so those are in the map before the server sends anything.
//!
//! `GetAchievementCategoryTree` (`FUN_14074e4f0`) lists the category tree (`mgr + 0x88`), built at load
//! (`FUN_1406431b0` -> `FUN_140644c60`): each `AchievementCategory.tbl` row in table order goes under its parent's
//! node (`achievementCategoryIdParent`, the parent's node made first if it has none yet), children appended in that
//! order. Only the categories in the set `FUN_1406449a0` builds are listed: for each entry of the progress map whose
//! row has `flags` bit 1 clear, `flags` bit 2 equal to the argument's truth (guild achievements), a root category
//! (`FUN_140644d30`) other than 5 and 46, and a `prerequisiteId` of 0 or one the player passes, its category and
//! all the categories above it.
//!
//! Each completed record applied also pushes its id onto the recent list (`mgr + 0x100`) when the row lacks `flags`
//! bit 1 and its root category is not 5 or 46, duplicates included, and the list is sorted newest first
//! (`0x140642c30`). `GetRecentCompletedAchievements(nMax = 5, bGuild)` (`FUN_14074d090`) walks it, skipping ids no
//! longer in the map or of the other kind, and returns up to `nMax` `Game.Achievement` objects.
//!
//! `Game.Achievement` wraps the manager's static entry for a row (`mgr + 0x18`, `0x30` bytes: the row, its parent
//! tier and its first child tier in table order, linked at load from `achievementIdParentTier`).
//!
//! The tradeskill achievements live under the roots 5 and 46, which the lists above leave out, and are listed by their
//! own natives:
//! - `GetTradeskillAchievementCategoryTree(nTradeskillId)` (`FUN_14074f1e0`): the `Tradeskill.tbl` row's
//!   `achievementCategoryId` (`+0x14`) is looked for among the children of the roots 5 and 46 (in tree order, a
//!   root without an `AchievementCategory.tbl` row skipped), and the first match with a row is returned as
//!   `{nGroupId, strGroupName, tSubGroups = {{nSubGroupId, strSubGroupName}}}`, its children without a row left out.
//!   Nothing is returned for a tradeskill without a row or a category not found there.
//! - `GetTradeskillAchievementLayout(nCategoryId)` (`FUN_14074fa90`): the progress map's entries in id order whose row
//!   has `flags` bits 1 and 2 clear, a `prerequisiteId` of 0 or one the player passes, `achievementCategoryId` equal
//!   to the argument and a `TradeskillAchievementLayout.tbl` row, as `Game.Achievement` objects.
//! - `Game.Achievement:GetTradeskillLayout()` (`0x140693ff0`): the layout row (`mgr + 0xc0`, keyed by
//!   `achievementId`, the first row of an id kept), as `{x = gridX, y = gridY, arParents = {{x, y}, ...}}`, the
//!   parents those of `achievementIdParent00..04` that are non-zero and have a layout row themselves, in that order;
//!   nil without a layout row.
//!
//! Not yet: the other `Game.Achievement` methods (the counts, the checklists, the date, the rewards), the rest of
//! `AchievementsLib`, and the events `FUN_140643f00` fires
//! (`AlertAchievement`, `AchievementGranted`, `TradeskillAchievementUpdate`, `TradeskillAchievementComplete`).

use std::cell::RefCell;
use std::collections::HashMap;

use mlua::{Lua, MetaMethod, MultiValue, Table, UserData, UserDataMethods, Value};
use openstar_wire::{AchievementRecord, AnyMessage};

use crate::module::ApiModule;
use crate::unit::{units, Units};

/// What `FUN_140643f00` reads of an `Achievement.tbl` row.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct AchievementRow {
    /// `flags`: bit 2 gives no points, bit 4 makes it a guild achievement.
    pub flags: u32,
    /// `achievementPointEnum`.
    pub point_enum: u32,
    /// `achievementCategoryId` (`+0x08`).
    pub category: u32,
    /// `percCompletionToShow` (`+0x20`): not above 0, the row is in the map from the start.
    pub perc_to_show: f32,
    /// `prerequisiteId` (`+0x34`).
    pub prerequisite: u32,
    /// `achievementTypeId` (`+0x04`).
    pub type_id: u32,
    /// `objectId` (`+0x24`).
    pub object_id: u32,
    /// `achievementIdParentTier` (`+0x44`).
    pub parent_tier: u32,
    /// `localizedTextIdTitle` (`+0x14`), `localizedTextIdDesc` (`+0x18`) and `localizedTextIdProgress` (`+0x1c`).
    pub texts: [u32; 3],
}

/// `FUN_1406428d0`: the kind of progress an `achievementTypeId` keeps; 1, 3 and 5 are checklists.
pub fn progress_kind(type_id: u32) -> u32 {
    match type_id {
        5..=9 | 0x10 | 0x1c | 0x50 | 0x65 | 0x68 | 0x79 | 0x8c | 0x8d => 1,
        0xd | 0x26..=0x28 | 0x2c | 0x2f | 0x31 | 0x33 => 5,
        0x16 => 3,
        0x25 | 0x2a | 0x35 | 0x37 | 0x41 | 0x42 | 0x45 | 0x46 | 0x49 | 0x4a | 0x52 | 0x60 | 0x6a..=0x6d | 0x72
        | 0x86 | 0x9d => 4,
        0x2d | 0x34 | 0x4c | 0x4d | 0x75 => 7,
        0x36 | 0x40 | 0x5e | 0x66 | 0x6f | 0x70 | 0x76 | 0x8a | 0x8b => 8,
        99 => 2,
        0x74 => 9,
        _ => 0,
    }
}

/// An `AchievementCategory.tbl` row.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct AchievementCategoryRow {
    /// `ID`.
    pub id: u32,
    /// `localizedTextId`'s text.
    pub name: String,
    /// `achievementCategoryIdParent`.
    pub parent: u32,
}

/// A `TradeskillAchievementLayout.tbl` row: an achievement's place in a tradeskill tree.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct TradeskillLayout {
    /// `achievementId` (`+0x04`), the key of the layout map.
    pub achievement: u32,
    /// `achievementIdParent00..04` (`+0x08`).
    pub parents: [u32; 5],
    /// `gridX` (`+0x1c`).
    pub x: u32,
    /// `gridY` (`+0x20`).
    pub y: u32,
}

/// A node of the category tree (`0x18` bytes: the id and the children).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct CategoryNode {
    pub id: u32,
    pub children: Vec<CategoryNode>,
}

impl AchievementRow {
    /// The points a completion adds, and whether they go to the guild.
    pub fn points(&self) -> (u32, bool) {
        let by_enum = match self.point_enum {
            1 => 10,
            2 => 25,
            3 => 50,
            _ => 0,
        };
        let guild = self.flags & 4 != 0;
        let points = if self.flags & 2 != 0 { 0 } else { by_enum };
        (points, guild)
    }
}

/// The achievement manager's state.
#[derive(Debug, Clone, Default)]
pub struct AchievementState {
    /// `Achievement.tbl`, by id.
    pub rows: HashMap<u32, AchievementRow>,
    /// `mgr + 0x68`: the progress records, by id.
    pub progress: HashMap<u32, AchievementRecord>,
    /// `world + 0x7f74`.
    pub points: u32,
    /// `world + 0x7f78`.
    pub guild_points: u32,
    /// `AchievementCategory.tbl`, by id.
    pub categories: HashMap<u32, AchievementCategoryRow>,
    /// `mgr + 0x88`: the category tree's roots.
    pub tree: Vec<CategoryNode>,
    /// The first child tier of each row, in table order (`entry + 0x10`).
    pub child_tier: HashMap<u32, u32>,
    /// The rows' texts, by text id.
    pub texts: HashMap<u32, String>,
    /// `mgr + 0x100`: the recently completed achievements, newest first.
    pub recent: Vec<u32>,
    /// `mgr + 0xc0`: the tradeskill trees' layout rows, by achievement id.
    pub tradeskill_layouts: HashMap<u32, TradeskillLayout>,
}

/// `FUN_140644c60`: the node of `id` in `roots`, made (with its parents) if missing; `None` when a row is missing.
fn category_node<'a>(
    roots: &'a mut Vec<CategoryNode>,
    rows: &HashMap<u32, AchievementCategoryRow>,
    id: u32,
    depth: u32,
) -> Option<&'a mut CategoryNode> {
    let row = rows.get(&id)?;
    // A cycle in the data would recurse forever in the client; stop it here.
    if depth > 32 {
        return None;
    }
    let list = if row.parent == 0 {
        roots
    } else {
        &mut category_node(roots, rows, row.parent, depth + 1)?.children
    };
    let i = match list.iter().position(|n| n.id == id) {
        Some(i) => i,
        None => {
            list.push(CategoryNode { id, children: Vec::new() });
            list.len() - 1
        }
    };
    list.get_mut(i)
}

impl AchievementState {
    /// `FUN_140644d30`: the root above `category` (the last one whose row exists).
    fn root_category(&self, category: u32) -> u32 {
        let mut id = category;
        for _ in 0..32 {
            match self.categories.get(&id) {
                Some(row) if row.parent != 0 => id = row.parent,
                _ => break,
            }
        }
        id
    }
}

impl AchievementState {
    /// `FUN_140643f00`, as far as the progress map and the points.
    pub fn apply(&mut self, r: &AchievementRecord, revoke: bool) {
        let id = u32::from(r.achievement_id);
        let Some(row) = self.rows.get(&id).copied() else {
            // A new entry needs the row; an existing one cannot lack it, since only rows make entries.
            return;
        };
        if revoke {
            self.progress.remove(&id);
            return;
        }
        self.progress.insert(id, r.clone());
        if r.value_c != 0 {
            let (points, guild) = row.points();
            let total = if guild { &mut self.guild_points } else { &mut self.points };
            *total = total.wrapping_add(points);
            if row.flags & 2 == 0 && !matches!(self.root_category(row.category), 5 | 0x2e) {
                self.recent.push(id);
                // `0x140642c30`: the later completion first. PROVISIONAL: ties keep their order (a stable sort).
                let time = |id: &u32| self.progress.get(id).map_or(0, |r| r.value_c);
                let mut recent = std::mem::take(&mut self.recent);
                recent.sort_by_key(|id| std::cmp::Reverse(time(id)));
                self.recent = recent;
            }
        }
    }

    /// The text of the row's `slot`th text id (title, description, progress).
    fn text(&self, id: u32, slot: usize) -> String {
        let Some(row) = self.rows.get(&id) else { return String::new() };
        self.texts.get(&row.texts[slot]).cloned().unwrap_or_default()
    }
}

/// The achievement manager, kept in [`Units`].
pub type AchievementCell = RefCell<AchievementState>;

impl Units {
    /// The `Achievement.tbl` rows.
    /// Like the manager's creation (`FUN_14048c540`), the rows whose `percCompletionToShow` is not above 0 get an
    /// empty entry.
    /// The rows in table order: a row's child tier is the first row naming it as `achievementIdParentTier`.
    pub fn with_achievements(self, rows: impl IntoIterator<Item = (u32, AchievementRow)>) -> Units {
        {
            let rows: Vec<(u32, AchievementRow)> = rows.into_iter().collect();
            let mut a = self.achievements.borrow_mut();
            for (id, row) in &rows {
                if row.parent_tier != 0 {
                    a.child_tier.entry(row.parent_tier).or_insert(*id);
                }
            }
            let rows: HashMap<u32, AchievementRow> = rows.into_iter().collect();
            for (&id, row) in &rows {
                if row.perc_to_show <= 0.0 {
                    if let Ok(achievement_id) = u16::try_from(id) {
                        a.progress.entry(id).or_insert(AchievementRecord { achievement_id, ..Default::default() });
                    }
                }
            }
            a.rows = rows;
        }
        self
    }

    /// An achievement's `localizedTextIdTitle` as text, `None` without its row.
    pub(crate) fn achievement_title(&self, id: u32) -> Option<String> {
        let a = self.achievements.borrow();
        let title = a.rows.get(&id)?.texts[0];
        Some(a.texts.get(&title).cloned().unwrap_or_default())
    }

    /// The texts the rows name.
    pub fn with_achievement_texts(self, texts: HashMap<u32, String>) -> Units {
        self.achievements.borrow_mut().texts = texts;
        self
    }

    /// `AchievementCategory.tbl` in table order, and the tree built from it (`FUN_1406431b0`).
    pub fn with_achievement_categories(self, rows: Vec<AchievementCategoryRow>) -> Units {
        {
            let mut a = self.achievements.borrow_mut();
            a.categories = rows.iter().map(|r| (r.id, r.clone())).collect();
            let mut tree = Vec::new();
            for r in &rows {
                category_node(&mut tree, &a.categories, r.id, 0);
            }
            a.tree = tree;
        }
        self
    }

    /// `TradeskillAchievementLayout.tbl` in table order (`FUN_1406431b0`): the first row of an achievement is kept.
    pub fn with_tradeskill_layouts(self, rows: Vec<TradeskillLayout>) -> Units {
        {
            let mut a = self.achievements.borrow_mut();
            for r in rows {
                a.tradeskill_layouts.entry(r.achievement).or_insert(r);
            }
        }
        self
    }

    /// `FUN_14074fa90`: the entries, in id order, of `category` placed in a tradeskill tree.
    /// PROVISIONAL: a prerequisite the checker here cannot evaluate fails.
    pub fn tradeskill_layout_achievements(&self, category: u32) -> Vec<u32> {
        let a = self.achievements.borrow();
        let mut ids: Vec<u32> = a.progress.keys().copied().filter(|id| a.tradeskill_layouts.contains_key(id)).collect();
        ids.sort_unstable();
        ids.retain(|id| {
            a.rows.get(id).is_some_and(|row| {
                row.flags & 6 == 0
                    && row.category == category
                    && (row.prerequisite == 0
                        || self.check_prerequisite(self.player().unwrap_or(0), row.prerequisite) == Some(true))
            })
        });
        ids
    }

    /// `FUN_1406449a0`: the categories with a listed achievement of the kind (`guild`), and those above them.
    /// PROVISIONAL: a prerequisite the checker here cannot evaluate fails.
    pub fn achievement_categories(&self, guild: bool) -> std::collections::HashSet<u32> {
        let a = self.achievements.borrow();
        let mut set = std::collections::HashSet::new();
        for id in a.progress.keys() {
            let Some(row) = a.rows.get(id).filter(|r| self.achievement_listed(&a, r, guild)) else { continue };
            let mut c = row.category;
            for _ in 0..32 {
                if c == 0 || !set.insert(c) {
                    break;
                }
                match a.categories.get(&c) {
                    Some(r) => c = r.parent,
                    None => break,
                }
            }
        }
        set
    }

    /// What `FUN_1406449a0` and `FUN_140644610` keep of the manager's entries: `flags` bit 1 clear, bit 2 matching
    /// `guild`, a root category other than 5 and 46, and a `prerequisiteId` of 0 or one the player passes.
    /// PROVISIONAL: a prerequisite the checker here cannot evaluate fails.
    fn achievement_listed(&self, a: &AchievementState, row: &AchievementRow, guild: bool) -> bool {
        row.flags & 2 == 0
            && (row.flags & 4 != 0) == guild
            && !matches!(a.root_category(row.category), 5 | 0x2e)
            && (row.prerequisite == 0
                || self.check_prerequisite(self.player().unwrap_or(0), row.prerequisite) == Some(true))
    }

    /// `FUN_140644610`: the listed entries, in id order, in `category` (or, with `nested`, under it).
    pub fn achievements_in_category(&self, category: u32, nested: bool, guild: bool) -> Vec<u32> {
        let a = self.achievements.borrow();
        let mut ids: Vec<u32> = a.progress.keys().copied().collect();
        ids.sort_unstable();
        ids.retain(|id| {
            let Some(row) = a.rows.get(id).filter(|r| self.achievement_listed(&a, r, guild)) else { return false };
            if !nested {
                return row.category == category;
            }
            let mut c = row.category;
            for _ in 0..32 {
                if c == 0 {
                    break;
                }
                if c == category {
                    return true;
                }
                match a.categories.get(&c) {
                    Some(r) => c = r.parent,
                    None => break,
                }
            }
            false
        });
        ids
    }

    /// The character's and the guild's achievement points.
    pub fn achievement_points(&self) -> (u32, u32) {
        let a = self.achievements.borrow();
        (a.points, a.guild_points)
    }

    /// Applies `msg` if it is 0x00AE or 0x00AF; returns whether it was.
    pub(crate) fn apply_achievement(&self, msg: &AnyMessage) -> bool {
        let (records, revoke) = match msg {
            AnyMessage::AchievementList(m) => (&m.achievements, false),
            AnyMessage::AchievementUpdate(m) => (&m.achievements, m.flag),
            other => return self.apply_character_title(other),
        };
        let mut a = self.achievements.borrow_mut();
        for r in records {
            a.apply(r, revoke);
        }
        true
    }
}

/// `AchievementsLib` (preloaded). Natives not built here raise the catalogue's errors.
#[derive(Default)]
pub struct AchievementsLib;

impl ApiModule for AchievementsLib {
    fn name(&self) -> &'static str {
        "AchievementsLib"
    }

    fn preload(&self) -> bool {
        true
    }

    fn build(&self, lua: &Lua) -> mlua::Result<Table> {
        let t = lua.create_table()?;
        // `0x14074fe60`: world `+0x7f74`, 0 with no world.
        t.set(
            "GetAchievementPoints",
            lua.create_function(|lua, ()| Ok(units(lua).map_or(0, |u| u.achievement_points().0)))?,
        )?;
        // `0x14074feb0`: world `+0x7f78` (the guild points 0x00AE / 0x00AF accumulate), 0 with no world.
        t.set(
            "GetGuildAchievementPoints",
            lua.create_function(|lua, ()| Ok(units(lua).map_or(0, |u| u.achievement_points().1)))?,
        )?;
        // FUN_14074d350: the category's `achievementCategoryIdParent` (`+0x0c`), nil for an id without a row.
        t.set(
            "GetCategoryParent",
            lua.create_function(|lua, id: Value| {
                let id = crate::quest_log::number_arg(&id);
                Ok(units(lua).and_then(|u| u.achievements.borrow().categories.get(&id).map(|r| r.parent)))
            })?,
        )?;
        t.set("GetCategoryForMatchingGame", lua.create_function(category_for_matching_game)?)?;
        t.set("GetAchievementCategoryTree", lua.create_function(category_tree)?)?;
        t.set("GetRecentCompletedAchievements", lua.create_function(recent_completed)?)?;
        t.set("GetTradeskillAchievementCategoryTree", lua.create_function(tradeskill_category_tree)?)?;
        // FUN_14074fa90.
        t.set(
            "GetTradeskillAchievementLayout",
            lua.create_function(|lua, category: Value| {
                let out = lua.create_table()?;
                let Some(u) = units(lua) else { return Ok(out) };
                for id in u.tradeskill_layout_achievements(crate::quest_log::number_arg(&category)) {
                    out.raw_push(Achievement(id))?;
                }
                Ok(out)
            })?,
        )?;
        // FUN_14074d400: (nCategoryId, bIncludeSubcategories, bGuild).
        t.set(
            "GetAchievementsForCategory",
            lua.create_function(|lua, (category, nested, guild): (Option<u32>, Value, Value)| {
                let out = lua.create_table()?;
                let Some(u) = units(lua) else { return Ok(out) };
                for id in u.achievements_in_category(category.unwrap_or(0), truthy(&nested), truthy(&guild)) {
                    out.raw_push(Achievement(id))?;
                }
                Ok(out)
            })?,
        )?;
        crate::catalog::set_library_constants(lua, &t, "AchievementsLib")?;
        Ok(t)
    }
}

fn truthy(v: &Value) -> bool {
    !matches!(v, Value::Nil | Value::Boolean(false))
}

/// The category a random queue of `match_type` names (`FUN_14074dd70`'s switch): Battleground and Open Arena 70,
/// Dungeon, Prime Dungeon and Prime Expedition 65, Adventure 78, Expedition and its kin 162, any other 363.
pub fn random_match_category(match_type: u32) -> u32 {
    match match_type {
        0 | 5 => 0x46,
        1 | 10 | 14 => 0x41,
        2 => 0x4e,
        8 | 11 | 15 => 0xa2,
        _ => 0x16b,
    }
}

/// `AchievementsLib.GetCategoryForMatchingGame(matchingGame)` (`FUN_14074dd70`): nil unless the argument is a
/// `Game.MatchMakingEntry`; else `{ nCategoryId, strCategoryName }` of
/// - a random entry (no game type, `+0x18`): the category of its `MatchType` ([`random_match_category`]);
/// - an entry with a map (`+0x10`): the map's `achievementCategoryId` (`MatchingGameMap` `+0x1c`); a map with none
///   gives an empty table;
/// - an entry with a game type but no map: the first `MatchingGameMap` row, in table order, of the same game type
///   with a category that has a row.
///
/// A category id without an `AchievementCategory.tbl` row gives nil.
fn category_for_matching_game(lua: &Lua, entry: Value) -> mlua::Result<Value> {
    let Some(e) = crate::content_finder::entry_of(&entry) else { return Ok(Value::Nil) };
    let Some(u) = units(lua) else { return Ok(Value::Nil) };
    let a = u.achievements.borrow();
    let row = |id: u32| a.categories.get(&id);
    let found = match (&e.game_type, &e.map) {
        (None, _) => row(random_match_category(e.match_type)),
        (Some(_), Some(m)) if m.achievement_category == 0 => return Ok(Value::Table(lua.create_table()?)),
        (Some(_), Some(m)) => row(m.achievement_category),
        (Some(t), None) => u
            .content_finder
            .maps
            .iter()
            .filter(|m| m.achievement_category != 0)
            .filter(|m| u.content_finder.types.get(&m.game_type_id).is_some_and(|mt| mt.id == t.id))
            .find_map(|m| row(m.achievement_category)),
    };
    let Some(r) = found else { return Ok(Value::Nil) };
    let t = lua.create_table()?;
    t.set("nCategoryId", r.id)?;
    t.set("strCategoryName", r.name.as_str())?;
    Ok(Value::Table(t))
}

/// `AchievementsLib.GetAchievementCategoryTree(bGuild)` (`FUN_14074e4f0`): the tree's first three levels, each node
/// in the set as `{nCategoryId, strCategoryName, tGroups = {{nGroupId, strGroupName, tSubGroups = {{nSubGroupId,
/// strSubGroupName}}}}}`. A node out of the set is left out with everything under it.
fn category_tree(lua: &Lua, guild: Value) -> mlua::Result<Table> {
    let guild = truthy(&guild);
    let out = lua.create_table()?;
    let Some(u) = units(lua) else { return Ok(out) };
    let set = u.achievement_categories(guild);
    let a = u.achievements.borrow();
    let name = |id: u32| a.categories.get(&id).map(|r| r.name.clone()).unwrap_or_default();
    for c in a.tree.iter().filter(|n| set.contains(&n.id)) {
        let ct = lua.create_table()?;
        ct.set("nCategoryId", c.id)?;
        ct.set("strCategoryName", name(c.id))?;
        let groups = lua.create_table()?;
        for g in c.children.iter().filter(|n| set.contains(&n.id)) {
            let gt = lua.create_table()?;
            gt.set("nGroupId", g.id)?;
            gt.set("strGroupName", name(g.id))?;
            let subs = lua.create_table()?;
            for s in g.children.iter().filter(|n| set.contains(&n.id)) {
                let st = lua.create_table()?;
                st.set("nSubGroupId", s.id)?;
                st.set("strSubGroupName", name(s.id))?;
                subs.raw_push(st)?;
            }
            gt.set("tSubGroups", subs)?;
            groups.raw_push(gt)?;
        }
        ct.set("tGroups", groups)?;
        out.raw_push(ct)?;
    }
    Ok(out)
}

/// `AchievementsLib.GetTradeskillAchievementCategoryTree(nTradeskillId)` (`FUN_14074f1e0`).
fn tradeskill_category_tree(lua: &Lua, tradeskill: Value) -> mlua::Result<MultiValue> {
    let Some(u) = units(lua) else { return Ok(MultiValue::new()) };
    let Some(target) = u
        .tradeskill_tables()
        .tradeskills
        .get(&crate::quest_log::number_arg(&tradeskill))
        .map(|d| d.achievement_category)
    else {
        return Ok(MultiValue::new());
    };
    let a = u.achievements.borrow();
    let roots = a.tree.iter().filter(|n| matches!(n.id, 5 | 0x2e) && a.categories.contains_key(&n.id));
    let Some((group, row)) =
        roots.flat_map(|r| &r.children).filter(|g| g.id == target).find_map(|g| Some((g, a.categories.get(&g.id)?)))
    else {
        return Ok(MultiValue::new());
    };
    let out = lua.create_table()?;
    out.set("nGroupId", row.id)?;
    out.set("strGroupName", row.name.as_str())?;
    let subs = lua.create_table()?;
    for s in group.children.iter().filter_map(|s| a.categories.get(&s.id)) {
        let st = lua.create_table()?;
        st.set("nSubGroupId", s.id)?;
        st.set("strSubGroupName", s.name.as_str())?;
        subs.raw_push(st)?;
    }
    out.set("tSubGroups", subs)?;
    Ok(MultiValue::from_vec(vec![Value::Table(out)]))
}

/// `AchievementsLib.GetRecentCompletedAchievements(nMax = 5, bGuild)` (`FUN_14074d090`).
fn recent_completed(lua: &Lua, (max, guild): (Option<i64>, Value)) -> mlua::Result<Table> {
    let max = max.unwrap_or(5);
    let guild = !matches!(guild, Value::Nil | Value::Boolean(false));
    let out = lua.create_table()?;
    let Some(u) = units(lua) else { return Ok(out) };
    let a = u.achievements.borrow();
    let mut n = 0;
    for &id in &a.recent {
        if n >= max {
            break;
        }
        let Some(row) = a.progress.contains_key(&id).then(|| a.rows.get(&id)).flatten() else { continue };
        if (row.flags & 4 != 0) == guild {
            out.raw_push(Achievement(id))?;
            n += 1;
        }
    }
    Ok(out)
}

/// `Game.Achievement`: an `Achievement.tbl` row's static entry.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Achievement(pub u32);

/// The `Game.Achievement` methods not built here.
const NOT_BUILT: &[(&str, u64)] = &[
    ("GetCategory", 0x140693b00),
    ("GetCategoryFullName", 0x140693c00),
    ("GetGroup", 0x140693d70),
    ("GetSubGroupId", 0x140693e70),
    ("GetSubGroup", 0x140693ef0),
    ("GetDateCompleted", 0x140694400),
    ("GetWorldZoneId", 0x140694700),
    ("GetNumCompleted", 0x140694800),
    ("GetNumNeeded", 0x1406948a0),
    ("GetChecklistItems", 0x140694a00),
    ("GetRewards", 0x140694ee0),
    ("GetTradeskillRewards", 0x140694fe0),
    ("GetTradeskillSchematicsRequired", 0x140695720),
];

impl Achievement {
    fn row(&self, lua: &Lua) -> Option<AchievementRow> {
        units(lua).and_then(|u| u.achievements.borrow().rows.get(&self.0).copied())
    }

    fn text(&self, lua: &Lua, slot: usize) -> String {
        units(lua).map_or_else(String::new, |u| u.achievements.borrow().text(self.0, slot))
    }

    /// `FUN_140643ea0`: the progress entry, if the map has one.
    fn completion(&self, lua: &Lua) -> Option<u64> {
        units(lua).and_then(|u| u.achievements.borrow().progress.get(&self.0).map(|r| r.value_c))
    }

    /// An achievement object for `id`, nil when no row has it.
    fn of(lua: &Lua, id: u32) -> Option<Achievement> {
        units(lua).filter(|u| u.achievements.borrow().rows.contains_key(&id)).map(|_| Achievement(id))
    }
}

impl UserData for Achievement {
    fn add_methods<M: UserDataMethods<Self>>(m: &mut M) {
        // FUN_1406934a0.
        m.add_method("GetId", |lua, a, ()| Ok(a.row(lua).map_or(0, |_| a.0)));
        // FUN_140693520 / FUN_140693740 / FUN_140693920: the title, description and progress texts. PROVISIONAL: the
        // title is formatted with the player as its unit argument, which these plain texts do not substitute.
        m.add_method("GetName", |lua, a, ()| Ok(a.text(lua, 0)));
        m.add_method("GetDescription", |lua, a, ()| Ok(a.text(lua, 1)));
        m.add_method("GetProgressText", |lua, a, ()| Ok(a.text(lua, 2)));
        // FUN_140693d00.
        m.add_method("GetCategoryId", |lua, a, ()| Ok(a.row(lua).map_or(0, |r| r.category)));
        // FUN_140694370: an entry with a completion time.
        m.add_method("IsComplete", |lua, a, ()| Ok(a.completion(lua).is_some_and(|t| t != 0)));
        // FUN_140694530.
        m.add_method("GetPoints", |lua, a, ()| Ok(a.row(lua).map_or(0, |r| r.points().0)));
        // FUN_1406945e0 / FUN_140694670.
        m.add_method("GetParentTier", |lua, a, ()| {
            Ok(a.row(lua).and_then(|r| (r.parent_tier != 0).then(|| Achievement::of(lua, r.parent_tier)).flatten()))
        });
        m.add_method("GetChildTier", |lua, a, ()| {
            let child = units(lua).and_then(|u| u.achievements.borrow().child_tier.get(&a.0).copied());
            Ok(child.and_then(|c| Achievement::of(lua, c)))
        });
        // 0x140693ff0.
        m.add_method("GetTradeskillLayout", |lua, a, ()| {
            let Some(u) = units(lua) else { return Ok(None) };
            let layouts = &u.achievements.borrow().tradeskill_layouts;
            let Some(l) = layouts.get(&a.0) else { return Ok(None) };
            let out = lua.create_table()?;
            out.set("x", l.x)?;
            out.set("y", l.y)?;
            let parents = lua.create_table()?;
            for p in l.parents.iter().filter(|&&p| p != 0).filter_map(|p| layouts.get(p)) {
                let pt = lua.create_table()?;
                pt.set("x", p.x)?;
                pt.set("y", p.y)?;
                parents.raw_push(pt)?;
            }
            out.set("arParents", parents)?;
            Ok(Some(out))
        });
        // FUN_140694780: `flags` bit 2.
        m.add_method("IsGuildAchievement", |lua, a, ()| Ok(a.row(lua).map(|r| r.flags & 4 != 0)));
        // FUN_140694940: an entry whose type keeps a checklist.
        m.add_method("IsChecklist", |lua, a, ()| {
            Ok(a.completion(lua).is_some() && a.row(lua).is_some_and(|r| matches!(progress_kind(r.type_id), 1 | 3 | 5)))
        });
        // FUN_1406958a0 / FUN_140695940: type 0x4B shows a currency, its `objectId` the system.
        m.add_method("IsCurrencyShown", |lua, a, ()| Ok(a.row(lua).map(|r| r.type_id == 0x4b)));
        m.add_method("GetCurrencySystem", |lua, a, ()| Ok(a.row(lua).filter(|r| r.type_id == 0x4b).map(|r| r.object_id)));
        for &(name, addr) in NOT_BUILT {
            m.add_function(name, move |_, _: MultiValue| -> mlua::Result<()> {
                Err(mlua::Error::runtime(format!("Game.Achievement:{name} is not implemented (client FUN_{addr:x})")))
            });
        }
        // FUN_140693090: false unless both are achievements with the same id.
        m.add_meta_function(MetaMethod::Eq, |_, (a, b): (Value, Value)| {
            let id = |v: &Value| match v {
                Value::UserData(u) => u.borrow::<Achievement>().ok().map(|a| a.0),
                _ => None,
            };
            Ok(matches!((id(&a), id(&b)), (Some(a), Some(b)) if a == b))
        });
    }
}
