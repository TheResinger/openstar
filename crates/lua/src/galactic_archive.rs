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
//! The article object's getters (`FUN_14066b300` ..) look the article up in the archive and, all but `GetTitle`,
//! need it unlocked; `SetViewed` (`FUN_14066c1a0`) marks it read and sends 0x0105. An entry object finds its
//! article through the definitions' entry map (`FUN_14066dab0`) and its slot's bits in that article's masks.
//!
//! Not yet: the links, chat links and the entries' styles and images.

use std::collections::{BTreeMap, HashMap};

use mlua::{Lua, MultiValue, Table, UserData, UserDataMethods, Value};
use openstar_wire::{AnyMessage, GalacticArchiveSetViewed};

use crate::module::ApiModule;
use crate::ui_event::EventArg;
use crate::unit::{units, ClientRequest, Units};

/// The unlocked mask's bit for the article itself.
const ARTICLE_UNLOCKED: u32 = 0x8000_0000;
/// The unlocked mask's bit for the article having been read (the entry's `+0x50` virtual, `0x14049b020`).
const ARTICLE_VIEWED: u32 = 0x4000_0000;
/// `archiveEntryFlags` bit 0: the entry has a Scientist text.
const ENTRY_SCIENTIST_TEXT: u32 = 1;
/// `archiveEntryFlags` bit 1: the entry is left out of `GetEntries` until unlocked.
const ENTRY_HIDDEN: u32 = 2;
/// The path manager's `+0x08` for the Scientist.
const PATH_SCIENTIST: u32 = 2;

/// One `ArchiveArticle.tbl` row (`DAT_140c65998`), as the archive and the article object read it.
#[derive(Debug, Clone, Default)]
pub struct ArticleRow {
    /// `archiveEntryId00..15` (`+0x2c`): slot `n` is bit `n` of the masks.
    pub entries: [u32; 16],
    /// `localizedTextIdTitle` (`+0x10`) as text.
    pub title: String,
    /// `localizedTextIdText00..05` (`+0x14`) as texts, up to the first missing one.
    pub text: Vec<String>,
    /// `creature2IdPortrait` (`+0x04`).
    pub creature: u32,
    /// `iconAssetPath` (`+0x08`).
    pub icon: String,
    /// `archiveCategoryId00..02` (`+0x70`).
    pub categories: [u32; 3],
    /// `worldZoneId` (`+0x80`).
    pub world_zone: u32,
    /// `characterTitleIdReward` (`+0x84`).
    pub title_reward: u32,
    /// `archiveArticleFlags`: bit 0 keeps the client from asking for it ([`Units::archive_requestable`]).
    pub flags: u32,
}

/// One `ArchiveEntry.tbl` row.
#[derive(Debug, Clone, Default)]
pub struct EntryRow {
    /// `localizedTextIdHeading` (`+0x04`) as text.
    pub heading: String,
    /// `localizedTextIdText00..05` (`+0x08`), up to the first missing one.
    pub text: Vec<String>,
    /// `localizedTextIdTextScientist00..05` (`+0x20`), up to the first missing one.
    pub scientist_text: Vec<String>,
    /// `archiveEntryFlags` (`+0x54`): bit 0 the Scientist text, bit 1 hidden until unlocked.
    pub flags: u32,
}

/// What the archive reads of `ArchiveArticle.tbl`, `ArchiveEntry.tbl` and `ArchiveCategory.tbl`.
#[derive(Debug, Clone, Default)]
pub struct ArchiveTables {
    pub articles: HashMap<u32, ArticleRow>,
    pub entries: HashMap<u32, EntryRow>,
    /// Each `ArchiveCategory.tbl` row's `ID` and `localizedTextId` text, in row order.
    pub categories: Vec<(u32, String)>,
}

impl ArchiveTables {
    /// The article listing entry `entry` and its slot (the definitions' entry map, `DAT_140c65998 + 0x30`, which
    /// `FUN_14066dab0` reads). **PROVISIONAL**: two entries are listed by two articles each; the lowest article id
    /// is taken, as the map's fill order is not traced.
    pub fn entry_article(&self, entry: u32) -> Option<(u32, usize)> {
        self.articles
            .iter()
            .filter_map(|(&id, row)| row.entries.iter().position(|&e| e == entry).map(|slot| (id, slot)))
            .min()
    }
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

    /// `FUN_14049aa10`: whether 0x0103 may ask for the article `id`: known, without flag 0x1, and not yet unlocked.
    pub(crate) fn archive_requestable(&self, id: u32) -> bool {
        let known = self.archive_tables.articles.get(&id).is_some_and(|a| a.flags & 1 == 0);
        known && self.archive_article(id).is_none_or(|a| a.unlocked & ARTICLE_UNLOCKED == 0)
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
                let Some(entries) = self.archive_tables.articles.get(&id).map(|a| a.entries) else {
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
            other => self.apply_tradeskill(other),
        }
    }
}

impl Units {
    /// The article `id`'s row and masks, when there is a player and the server has sent the article: the
    /// archive's lookup (`FUN_14048d310`) every article getter starts from.
    fn sent_article(&self, id: u32) -> Option<(&ArticleRow, ArchiveState)> {
        self.player()?;
        let state = self.archive.borrow().get(&id).copied()?;
        Some((self.archive_tables.articles.get(&id)?, state))
    }

    /// The same, only for an unlocked article (the entry's `+0x48` virtual).
    fn unlocked_article(&self, id: u32) -> Option<(&ArticleRow, ArchiveState)> {
        self.sent_article(id).filter(|(_, s)| s.unlocked & ARTICLE_UNLOCKED != 0)
    }

    /// `GalacticArchiveArticle:SetViewed` (`FUN_14066c1a0`): for an unlocked article not yet read, or whose
    /// viewed mask lags the unlocked one, marks both masks and sends 0x0105 GalacticArchiveSetViewed.
    pub fn set_article_viewed(&self, id: u32) {
        if self.player().is_none() {
            return;
        }
        {
            let mut archive = self.archive.borrow_mut();
            let Some(s) = archive.get_mut(&id) else { return };
            if s.unlocked & ARTICLE_UNLOCKED == 0 || (s.unlocked & ARTICLE_VIEWED != 0 && s.viewed == s.unlocked) {
                return;
            }
            s.viewed |= s.unlocked | ARTICLE_VIEWED;
            s.unlocked |= ARTICLE_VIEWED;
        }
        let Ok(article_id) = u16::try_from(id) else { return };
        self.push_request(ClientRequest::ArchiveSetViewed(GalacticArchiveSetViewed { article_id }));
    }

    /// Entry `entry`'s row, slot and its article's masks, when there is a player and the server has sent the
    /// article that lists it (`FUN_14066dab0`).
    fn sent_entry(&self, entry: u32) -> Option<(&EntryRow, usize, ArchiveState)> {
        self.player()?;
        let row = self.archive_tables.entries.get(&entry)?;
        let (article, slot) = self.archive_tables.entry_article(entry)?;
        let state = self.archive.borrow().get(&article).copied()?;
        Some((row, slot, state))
    }

    /// An unlocked article's entries for `GetEntries` (`FUN_14066b6f0`): those unlocked (the entry's `+0x58`
    /// virtual, `FUN_14049b030`) or not hidden until then (`archiveEntryFlags` bit 1). **PROVISIONAL**: in entry
    /// id order; the definition's entry map is taken to be keyed by id.
    pub fn article_entries(&self, id: u32) -> Vec<u32> {
        let Some((row, state)) = self.unlocked_article(id) else { return Vec::new() };
        let mut out: Vec<u32> = row
            .entries
            .iter()
            .enumerate()
            .filter(|&(slot, &e)| {
                let Some(entry) = self.archive_tables.entries.get(&e) else { return false };
                state.unlocked & (1 << slot) != 0 || entry.flags & ENTRY_HIDDEN == 0
            })
            .map(|(_, &e)| e)
            .collect();
        out.sort_unstable();
        out.dedup();
        out
    }
}

/// A unit-less getter's value: `f` over the store, else `default`.
fn with_units<T>(lua: &Lua, default: T, f: impl FnOnce(&Units) -> Option<T>) -> T {
    units(lua).and_then(|u| f(&u)).unwrap_or(default)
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
        // FUN_14066b300: the title of an article the server has sent, unlocked or not; else "".
        m.add_method("GetTitle", |lua, this, ()| {
            Ok(with_units(lua, String::new(), |u| u.sent_article(this.0).map(|(a, _)| a.title.clone())))
        });
        // FUN_14066b3e0: an unlocked article's texts run together; else "".
        m.add_method("GetText", |lua, this, ()| {
            Ok(with_units(lua, String::new(), |u| u.unlocked_article(this.0).map(|(a, _)| a.text.concat())))
        });
        // FUN_14066b6f0: an unlocked article's entries, as entry objects (FUN_140433000).
        m.add_method("GetEntries", |lua, this, ()| {
            let ids = with_units(lua, Vec::new(), |u| Some(u.article_entries(this.0)));
            lua.create_sequence_from(ids.into_iter().map(LuaArchiveEntry))
        });
        // FUN_14066bb20: the `WorldZone.tbl` row's name (FUN_14024db80), "" without a row or an unlocked article.
        m.add_method("GetWorldZone", |lua, this, ()| {
            Ok(with_units(lua, String::new(), |u| {
                let (a, _) = u.unlocked_article(this.0)?;
                Some(u.world_zones.get(&a.world_zone).map(|z| z.name.clone()).unwrap_or_default())
            }))
        });
        // FUN_14066bd30: category name -> 1-based index over the `ArchiveCategory.tbl` rows found; nil for a
        // locked article.
        m.add_method("GetCategories", |lua, this, ()| {
            let Some(u) = units(lua) else { return Ok(Value::Nil) };
            let Some((a, _)) = u.unlocked_article(this.0) else { return Ok(Value::Nil) };
            let t = lua.create_table()?;
            let mut index = 1;
            for id in a.categories {
                if let Some((_, name)) = u.archive_tables.categories.iter().find(|(c, _)| *c == id) {
                    t.set(name.as_str(), index)?;
                    index += 1;
                }
            }
            Ok(Value::Table(t))
        });
        // FUN_14066bf10: `iconAssetPath`, nil for a locked article.
        m.add_method("GetHeaderIcon", |lua, this, ()| {
            Ok(units(lua).and_then(|u| u.unlocked_article(this.0).map(|(a, _)| a.icon.clone())))
        });
        // FUN_14066c040: `creature2IdPortrait`, nil for a locked article.
        m.add_method("GetHeaderCreature", |lua, this, ()| {
            Ok(units(lua).and_then(|u| u.unlocked_article(this.0).map(|(a, _)| a.creature)))
        });
        // FUN_14066c0f0: an unlocked article's read bit (bit 30 of the unlocked mask); false otherwise.
        m.add_method("IsViewed", |lua, this, ()| {
            Ok(with_units(lua, false, |u| u.unlocked_article(this.0).map(|(_, s)| s.unlocked & ARTICLE_VIEWED != 0)))
        });
        // FUN_14066c1a0.
        m.add_method("SetViewed", |lua, this, ()| {
            if let Some(u) = units(lua) {
                u.set_article_viewed(this.0);
            }
            Ok(())
        });
        // FUN_14066c540: the `characterTitleIdReward` as a `Game.CharacterTitle` (FUN_14066db90), nil for none or a
        // locked article.
        m.add_method("GetCompletionTitle", |lua, this, ()| {
            let id = units(lua).and_then(|u| u.unlocked_article(this.0).map(|(a, _)| a.title_reward));
            Ok(id.filter(|&t| t != 0).map(crate::character_title::CharacterTitle))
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
        // FUN_14066cb20: the heading, once the server has sent the entry's article; else "".
        m.add_method("GetTitle", |lua, this, ()| {
            Ok(with_units(lua, String::new(), |u| u.sent_entry(this.0).map(|(e, _, _)| e.heading.clone())))
        });
        // FUN_14066cc50: an unlocked entry's texts run together (FUN_14066a9b0), the Scientist texts for a
        // Scientist (`DAT_140c65970 + 0x08` == 2) when `archiveEntryFlags` bit 0 is set; else "".
        m.add_method("GetText", |lua, this, ()| {
            Ok(with_units(lua, String::new(), |u| {
                let (e, slot, s) = u.sent_entry(this.0)?;
                if s.unlocked & (1 << slot) == 0 {
                    return None;
                }
                let scientist = u.paths().is_some_and(|p| p.active == PATH_SCIENTIST);
                let texts = if scientist && e.flags & ENTRY_SCIENTIST_TEXT != 0 { &e.scientist_text } else { &e.text };
                Some(texts.concat())
            }))
        });
        // FUN_14066d0c0: the entry's slot in its article's unlocked mask (the `+0x58` virtual, FUN_14049b030).
        m.add_method("IsUnlocked", |lua, this, ()| {
            Ok(with_units(lua, false, |u| u.sent_entry(this.0).map(|(_, slot, s)| s.unlocked & (1 << slot) != 0)))
        });
        // FUN_14066d1a0: the same slot in the viewed mask (the `+0x60` virtual, FUN_14049b070).
        m.add_method("IsViewed", |lua, this, ()| {
            Ok(with_units(lua, false, |u| u.sent_entry(this.0).map(|(_, slot, s)| s.viewed & (1 << slot) != 0)))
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
    ("GetLinkName", 0x14066b5b0),
    ("GetIcon", 0x14066b920),
    ("GetCreaturePortrait", 0x14066ba60),
    ("IsComplete", 0x14066bc80),
    ("GetLinks", 0x14066c250),
    ("GetChatLinkString", 0x14066c620),
];

/// The `Game.GalacticArchiveEntry` methods not built here.
const ENTRY_NOT_BUILT: &[(&str, u64)] = &[
    ("GetScientistText", 0x14066ce50),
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
                let names: Vec<String> = units(lua)
                    .map(|u| u.archive_tables.categories.iter().map(|(_, n)| n.clone()).collect())
                    .unwrap_or_default();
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
