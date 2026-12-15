//! The Galactic Archive (`DAT_140c65990`): the articles the server has sent, `GalacticArchiveArticle.GetArticles`
//! and the `Game.GalacticArchiveArticle` / `Game.GalacticArchiveEntry` objects.
//!
//! The archive keeps a tree of article id -> entry (`+0x10`), each holding the article's `ArchiveArticle.tbl`
//! definition (`DAT_140c65998`, by id), an unlocked mask (`+0x10`) and a viewed mask (`+0x14`).
//! - 0x0104 GalacticArchiveArticleUpdate (`FUN_14049a860`) finds the article's entry, or makes one when the
//!   definitions have the id (an unknown id is dropped), stores the viewed mask and then the unlocked mask through
//!   `FUN_140499a20`: `GalacticArchiveRefresh` when the old mask was not 0 and the new one is,
//!   `GalacticArchiveArticleAdded(article)` when bit 31 turns on, and for each of bits 0..15 that turns on and
//!   names an entry, `GalacticArchiveEntryAdded(article, entry)` (and sound 0x6f, not played here)
//!   (`spec/protocol/0x0104-GalacticArchiveArticleUpdate.md`).
//! - 0x0102 GalacticArchiveReset (`FUN_14049a790`) drops every entry and fires `GalacticArchiveRefresh`.
//! - `GalacticArchiveArticle.GetArticles()` (`FUN_14066ad50`): a list of the articles whose unlocked mask has bit
//!   31 (the entry's `+0x48` virtual, `0x14049b010`), in id order.
//! - `GalacticArchiveArticle.GetAllCategories()` (`FUN_14066af40`): the `localizedTextId` (`+0x04`) text of each
//!   `ArchiveCategory.tbl` row, in row order (the table's count and row getters), as a 1-based list.
//!
//! **PROVISIONAL**: an article's entry `n` is taken to exist when its `archiveEntryId<n>` is not 0; the
//! definition's lookup (its `+0x18` virtual) is not traced.
//!
//! Not yet: the objects' getters and the library's other natives.

use std::collections::{BTreeMap, HashMap};

use mlua::{Lua, MultiValue, Table, UserData, UserDataMethods, Value};
use openstar_wire::AnyMessage;

use crate::module::ApiModule;
use crate::ui_event::EventArg;
use crate::unit::{units, Units};

/// The unlocked mask's bit for the article itself.
const ARTICLE_UNLOCKED: u32 = 0x8000_0000;

/// What the archive reads of `ArchiveArticle.tbl`: each article's `archiveEntryId00..15`; and the
/// `ArchiveCategory.tbl` names.
#[derive(Debug, Clone, Default)]
pub struct ArchiveTables {
    pub articles: HashMap<u32, [u32; 16]>,
    /// Each `ArchiveCategory.tbl` row's `localizedTextId` text, in row order.
    pub categories: Vec<String>,
}

/// An article the server has sent: its unlocked and viewed masks.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct ArchiveState {
    pub unlocked: u32,
    pub viewed: u32,
}

impl Units {
    /// Sets the `ArchiveArticle.tbl` rows the archive checks articles against.
    pub fn with_archive_tables(mut self, tables: ArchiveTables) -> Units {
        self.archive_tables = tables;
        self
    }

    /// The article `id`'s masks, if the server has sent it.
    pub fn archive_article(&self, id: u32) -> Option<ArchiveState> {
        self.archive.borrow().get(&id).copied()
    }

    /// 0x0104 and 0x0102, else the next message handler.
    pub(crate) fn apply_galactic_archive(&self, msg: &AnyMessage) -> bool {
        match msg {
            AnyMessage::GalacticArchiveReset(_) => {
                self.archive.borrow_mut().clear();
                self.fire("GalacticArchiveRefresh", vec![]);
                true
            }
            AnyMessage::GalacticArchiveArticleUpdate(m) => {
                let id = u32::from(m.article_id);
                let Some(entries) = self.archive_tables.articles.get(&id).copied() else {
                    // FUN_14049a860 returns without a definition.
                    return true;
                };
                let old = {
                    let mut archive = self.archive.borrow_mut();
                    let e = archive.entry(id).or_default();
                    e.viewed = m.viewed_mask;
                    std::mem::replace(&mut e.unlocked, m.unlock_mask)
                };
                // FUN_140499a20.
                let new = m.unlock_mask;
                if old != 0 && new == 0 {
                    self.fire("GalacticArchiveRefresh", vec![]);
                }
                let changed = old ^ new;
                if changed & new & ARTICLE_UNLOCKED != 0 {
                    self.fire("GalacticArchiveArticleAdded", vec![EventArg::ArchiveArticle(id)]);
                }
                for (bit, &entry) in entries.iter().enumerate() {
                    if changed & new & (1 << bit) != 0 && entry != 0 {
                        self.fire(
                            "GalacticArchiveEntryAdded",
                            vec![EventArg::ArchiveArticle(id), EventArg::ArchiveEntry(entry)],
                        );
                    }
                }
                true
            }
            _ => false,
        }
    }
}

/// A `Game.GalacticArchiveArticle` object: an `ArchiveArticle.tbl` id.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LuaArchiveArticle(pub u32);

/// A `Game.GalacticArchiveEntry` object: an `ArchiveEntry.tbl` id.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LuaArchiveEntry(pub u32);

fn article_of(v: &Value) -> Option<LuaArchiveArticle> {
    let Value::UserData(ud) = v else { return None };
    ud.borrow::<LuaArchiveArticle>().ok().map(|a| *a)
}

fn entry_of(v: &Value) -> Option<LuaArchiveEntry> {
    let Value::UserData(ud) = v else { return None };
    ud.borrow::<LuaArchiveEntry>().ok().map(|e| *e)
}

impl UserData for LuaArchiveArticle {
    fn add_methods<M: UserDataMethods<Self>>(m: &mut M) {
        // 0x14066a490. **PROVISIONAL**: equal when both name the same article.
        m.add_meta_function("__eq", |_, (a, b): (Value, Value)| {
            Ok(matches!((article_of(&a), article_of(&b)), (Some(a), Some(b)) if a == b))
        });
        for &(name, addr) in ARTICLE_NOT_BUILT {
            m.add_function(name, move |_, _: MultiValue| -> mlua::Result<()> {
                Err(mlua::Error::runtime(format!(
                    "GalacticArchiveArticle:{name} is not implemented (client FUN_{addr:x})"
                )))
            });
        }
    }
}

impl UserData for LuaArchiveEntry {
    fn add_methods<M: UserDataMethods<Self>>(m: &mut M) {
        // 0x14066a730. **PROVISIONAL**: equal when both name the same entry.
        m.add_meta_function("__eq", |_, (a, b): (Value, Value)| {
            Ok(matches!((entry_of(&a), entry_of(&b)), (Some(a), Some(b)) if a == b))
        });
        for &(name, addr) in ENTRY_NOT_BUILT {
            m.add_function(name, move |_, _: MultiValue| -> mlua::Result<()> {
                Err(mlua::Error::runtime(format!(
                    "GalacticArchiveEntry:{name} is not implemented (client FUN_{addr:x})"
                )))
            });
        }
    }
}

/// The `Game.GalacticArchiveArticle` methods not built here.
const ARTICLE_NOT_BUILT: &[(&str, u64)] = &[
    ("GetTitle", 0x14066b300),
    ("GetText", 0x14066b3e0),
    ("GetLinkName", 0x14066b5b0),
    ("GetEntries", 0x14066b6f0),
    ("GetIcon", 0x14066b920),
    ("GetCreaturePortrait", 0x14066ba60),
    ("GetWorldZone", 0x14066bb20),
    ("IsComplete", 0x14066bc80),
    ("GetCategories", 0x14066bd30),
    ("GetHeaderIcon", 0x14066bf10),
    ("GetHeaderCreature", 0x14066c040),
    ("IsViewed", 0x14066c0f0),
    ("SetViewed", 0x14066c1a0),
    ("GetLinks", 0x14066c250),
    ("GetCompletionTitle", 0x14066c540),
    ("GetChatLinkString", 0x14066c620),
];

/// The `Game.GalacticArchiveEntry` methods not built here.
const ENTRY_NOT_BUILT: &[(&str, u64)] = &[
    ("GetTitle", 0x14066cb20),
    ("GetText", 0x14066cc50),
    ("GetScientistText", 0x14066ce50),
    ("IsUnlocked", 0x14066d0c0),
    ("IsViewed", 0x14066d1a0),
    ("GetProgress", 0x14066d280),
    ("GetArticle", 0x14066d360),
    ("GetHeaderStyle", 0x14066d430),
    ("GetBodyStyle", 0x14066d520),
    ("GetHeaderIcon", 0x14066d610),
    ("GetHeaderCreature", 0x14066d770),
    ("GetBodyImage", 0x14066d860),
    ("GetCompletionTitle", 0x14066d9c0),
];

/// `GalacticArchiveArticle` (preloaded, `FUN_14066aa40`).
pub struct GalacticArchiveArticleLib;

impl ApiModule for GalacticArchiveArticleLib {
    fn name(&self) -> &'static str {
        "GalacticArchiveArticle"
    }

    fn preload(&self) -> bool {
        true
    }

    fn build(&self, lua: &Lua) -> mlua::Result<Table> {
        let t = lua.create_table()?;
        crate::catalog::set_library_constants(lua, &t, "GalacticArchiveArticle")?;
        // 0x14066a570: whether the value is an article object.
        t.set("is", lua.create_function(|_, v: Value| Ok(article_of(&v).is_some()))?)?;
        t.set(
            "GetAllCategories",
            lua.create_function(|lua, ()| {
                let names = units(lua).map(|u| u.archive_tables.categories.clone()).unwrap_or_default();
                lua.create_sequence_from(names)
            })?,
        )?;
        t.set(
            "GetArticles",
            lua.create_function(|lua, ()| {
                let list = lua.create_table()?;
                let Some(u) = units(lua) else { return Ok(list) };
                let unlocked: Vec<u32> = u
                    .archive
                    .borrow()
                    .iter()
                    .filter(|(_, s)| s.unlocked & ARTICLE_UNLOCKED != 0)
                    .map(|(&id, _)| id)
                    .collect();
                for id in unlocked {
                    list.raw_push(LuaArchiveArticle(id))?;
                }
                Ok(list)
            })?,
        )?;
        Ok(t)
    }
}

/// `GalacticArchiveEntry` (preloaded, `FUN_14066c710`).
pub struct GalacticArchiveEntryLib;

impl ApiModule for GalacticArchiveEntryLib {
    fn name(&self) -> &'static str {
        "GalacticArchiveEntry"
    }

    fn preload(&self) -> bool {
        true
    }

    fn build(&self, lua: &Lua) -> mlua::Result<Table> {
        let t = lua.create_table()?;
        crate::catalog::set_library_constants(lua, &t, "GalacticArchiveEntry")?;
        // 0x14066a7f0: whether the value is an entry object.
        t.set("is", lua.create_function(|_, v: Value| Ok(entry_of(&v).is_some()))?)?;
        Ok(t)
    }
}

/// The archive's entries by article id (`DAT_140c65990 + 0x10`).
pub(crate) type Archive = BTreeMap<u32, ArchiveState>;
