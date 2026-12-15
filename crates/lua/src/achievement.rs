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
//! Not yet: the `Game.Achievement` objects and the rest of `AchievementsLib`, and the events `FUN_140643f00` fires
//! (`AlertAchievement`, `AchievementGranted`, `TradeskillAchievementUpdate`, `TradeskillAchievementComplete`).

use std::cell::RefCell;
use std::collections::HashMap;

use mlua::{Lua, Table, Value};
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
        }
    }
}

/// The achievement manager, kept in [`Units`].
pub type AchievementCell = RefCell<AchievementState>;

impl Units {
    /// The `Achievement.tbl` rows.
    /// Like the manager's creation (`FUN_14048c540`), the rows whose `percCompletionToShow` is not above 0 get an
    /// empty entry.
    pub fn with_achievements(self, rows: HashMap<u32, AchievementRow>) -> Units {
        {
            let mut a = self.achievements.borrow_mut();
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

    /// `FUN_1406449a0`: the categories with a listed achievement of the kind (`guild`), and those above them.
    /// PROVISIONAL: a prerequisite the checker here cannot evaluate fails.
    pub fn achievement_categories(&self, guild: bool) -> std::collections::HashSet<u32> {
        let a = self.achievements.borrow();
        let player = self.player().unwrap_or(0);
        let mut set = std::collections::HashSet::new();
        for id in a.progress.keys() {
            let Some(row) = a.rows.get(id) else { continue };
            if row.flags & 2 != 0 || (row.flags & 4 != 0) != guild {
                continue;
            }
            if matches!(a.root_category(row.category), 5 | 0x2e) {
                continue;
            }
            if row.prerequisite != 0 && self.check_prerequisite(player, row.prerequisite) != Some(true) {
                continue;
            }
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
        t.set("GetAchievementCategoryTree", lua.create_function(category_tree)?)?;
        crate::catalog::set_library_constants(lua, &t, "AchievementsLib")?;
        Ok(t)
    }
}

/// `AchievementsLib.GetAchievementCategoryTree(bGuild)` (`FUN_14074e4f0`): the tree's first three levels, each node
/// in the set as `{nCategoryId, strCategoryName, tGroups = {{nGroupId, strGroupName, tSubGroups = {{nSubGroupId,
/// strSubGroupName}}}}}`. A node out of the set is left out with everything under it.
fn category_tree(lua: &Lua, guild: Value) -> mlua::Result<Table> {
    let guild = !matches!(guild, Value::Nil | Value::Boolean(false));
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
