//! The player's titles (`world + 0x6308`), `CharacterTitle` (preloaded) and the `Game.CharacterTitle` object.
//!
//! The titles are a tree keyed by `CharacterTitle.tbl` id (head at `world + 0x6310`); each value (`node + 0x28`)
//! holds `+0x08` the id, `+0x0c` the client clock when it arrived, `+0x10` its lifetime in ms, `+0x14` the bit
//! 0x018A's revoke sets and `+0x18` a second bit (`spec/protocol/0x018B-CharacterTitleList.md`, `_STRUCTS.md`
//! `CharacterTitleEntry`: wire fields `flag_04` and `revoked`, in that order).
//! - 0x018B CharacterTitleList (`0x1403edf51` -> `FUN_140615f20`) clears the tree and adds each entry with a
//!   `CharacterTitle.tbl` row (the first of a repeated id), then fires `PlayerTitleUpdate`.
//! - 0x018A CharacterTitleChange (`FUN_1403ca390`), for an id with a row: a grant writes the entry with the row's
//!   `lifeTimeSeconds` × 1000 and both bits clear; a revoke sets the first bit of an existing entry. Both fire
//!   `PlayerTitleUpdate`.
//! - 0x0189 UnitTitleUpdate (`FUN_14045b790`) sets the unit's active title (`unit + 0x168`, as 0x0262's kind-20
//!   body does through the same `FUN_14045b6f0`, which also renders the row's `localizedTextIdName` with the unit as
//!   `self` into `unit + 0x170`, and does neither for a unit with no name) and fires
//!   `PlayerTitleChange` for the player or the vehicle it rides (`world + 0x6490`, **PROVISIONAL**), and
//!   `UnitTitleChanged(unit)` for any other unit.
//!
//! A title is usable (`FUN_1403d6d10`) when its first bit is clear, its row's `lifeTimeSeconds` is 0 or the clock is
//! before arrival + lifetime, and its row's `scheduleId` is 0 or its second bit is set. `GetAvailableTitles`
//! (`FUN_14072c690`) lists, in id order, the titles whose row and `CharacterTitleCategory` row exist and which are
//! usable or lack `playerTitleFlagsEnum` bit 4; `CanUseTitle` (`FUN_14072c960`) asks whether the title is held and
//! usable, `IsActiveTitle` (`FUN_14072ca50`) whether it is the player's active one, and `SetTitle` (`FUN_14072c8c0`
//! -> `FUN_1403ca2f0`) sends 0x078E with its id when it is held and usable, and with 0 for nil (or anything that is
//! not a title).
//!
//! `Game.CharacterTitle` (`FUN_14066db90`) holds an id. `GetTitle` (`FUN_14072caf0` -> `FUN_1403ca5f0`) is the
//! row's `localizedTextIdTitle` text with the player as its `self` variable, `GetCategory` (`FUN_14072cc20`) its
//! category's `localizedTextId` text; both are "" with no player or row. `__eq` (`FUN_14072c2a0`) compares ids.
//!
//! `Unit:GetTitle` (`FUN_140652a40`) is that text (nil before any, "" for a missing unit), and `Unit:GetTitleOrName`
//! (`FUN_140652b00`) the unit's name while its title is 0.
//!
//! Not yet: `AlertTitle` (0x018A's alert text), `GetForUnit`, `GetSpell`, `GetLifetime` and `CannotRemove`.

use std::cell::RefCell;
use std::collections::{BTreeMap, HashMap};

use mlua::{Lua, MetaMethod, MultiValue, Table, UserData, UserDataMethods, Value};
use openstar_wire::{AnyMessage, SetCharacterTitle};

use crate::module::ApiModule;
use crate::pregame::weasel_named;
use crate::ui_event::EventArg;
use crate::unit::{units, ClientRequest, Units};

/// What the title natives read of a `CharacterTitle.tbl` row.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct TitleRow {
    /// `characterTitleCategoryId`.
    pub category: u32,
    /// `localizedTextIdName`, as text: a unit's title, with the unit as `self`.
    pub name: String,
    /// `localizedTextIdTitle`, as text.
    pub title: String,
    /// `lifeTimeSeconds`.
    pub lifetime_seconds: u32,
    /// `playerTitleFlagsEnum`.
    pub flags: u32,
    /// `scheduleId`.
    pub schedule: u32,
}

/// A held title (the tree's value).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct HeldTitle {
    /// `+0x0c`: the client clock when it arrived.
    pub received: u32,
    /// `+0x10`: its lifetime in ms.
    pub lifetime_ms: u32,
    /// `+0x14`: set by a revoke.
    pub revoked: bool,
    /// `+0x18`: the second bit, which lets a scheduled title be used.
    pub second: bool,
}

/// The title tables and the titles held.
#[derive(Debug, Clone, Default)]
pub struct TitleState {
    /// `CharacterTitle.tbl`, by id.
    pub rows: HashMap<u32, TitleRow>,
    /// `CharacterTitleCategory.tbl`'s `localizedTextId` text, by id.
    pub categories: HashMap<u32, String>,
    /// `world + 0x6308`, by id.
    pub held: BTreeMap<u32, HeldTitle>,
}

impl TitleState {
    /// `FUN_1403d6d10`.
    pub fn usable(&self, id: u32, clock: u32) -> bool {
        let (Some(t), Some(row)) = (self.held.get(&id), self.rows.get(&id)) else { return false };
        !t.revoked
            && (row.lifetime_seconds == 0 || clock < t.received.wrapping_add(t.lifetime_ms))
            && (row.schedule == 0 || t.second)
    }

    /// `GetAvailableTitles`' list, in id order.
    pub fn available(&self, clock: u32) -> Vec<u32> {
        self.held
            .keys()
            .copied()
            .filter(|id| {
                let Some(row) = self.rows.get(id) else { return false };
                self.categories.contains_key(&row.category) && (self.usable(*id, clock) || row.flags & 4 == 0)
            })
            .collect()
    }
}

/// The titles, kept in [`Units`].
pub type TitleCell = RefCell<TitleState>;

impl Units {
    /// `CharacterTitle.tbl` and `CharacterTitleCategory.tbl`'s texts.
    pub fn with_titles(self, rows: HashMap<u32, TitleRow>, categories: HashMap<u32, String>) -> Units {
        {
            let mut t = self.titles.borrow_mut();
            t.rows = rows;
            t.categories = categories;
        }
        self
    }

    /// Applies `msg` if it is 0x018B, 0x018A or 0x0189; returns whether it was.
    pub(crate) fn apply_character_title(&self, msg: &AnyMessage) -> bool {
        let clock = self.clock();
        match msg {
            AnyMessage::CharacterTitleList(m) => {
                {
                    let mut t = self.titles.borrow_mut();
                    t.held.clear();
                    for e in &m.titles {
                        let id = u32::from(e.title_id);
                        if t.rows.contains_key(&id) && !t.held.contains_key(&id) {
                            let held = HeldTitle {
                                received: clock,
                                lifetime_ms: e.lifetime_remaining_ms,
                                revoked: e.flag_04,
                                second: e.revoked,
                            };
                            t.held.insert(id, held);
                        }
                    }
                }
                self.fire("PlayerTitleUpdate", vec![]);
            }
            AnyMessage::CharacterTitleChange(m) => {
                let id = u32::from(m.title_id);
                {
                    let mut t = self.titles.borrow_mut();
                    let Some(lifetime) = t.rows.get(&id).filter(|_| id != 0).map(|r| r.lifetime_seconds) else {
                        return true;
                    };
                    if m.revoked {
                        if let Some(h) = t.held.get_mut(&id) {
                            h.revoked = true;
                        }
                    } else {
                        let held = HeldTitle { received: clock, lifetime_ms: lifetime.wrapping_mul(1000), ..Default::default() };
                        t.held.insert(id, held);
                    }
                }
                self.fire("PlayerTitleUpdate", vec![]);
            }
            AnyMessage::UnitTitleUpdate(m) => {
                if self.update(m.unit_id, |u| self.set_unit_title(u, u32::from(m.title_id))) {
                    let player = self.player();
                    let vehicle = player.and_then(|p| self.get(p)).map(|p| p.riding.0).filter(|&v| v != 0);
                    if player == Some(m.unit_id) || vehicle == Some(m.unit_id) {
                        self.fire("PlayerTitleChange", vec![]);
                    } else {
                        self.fire("UnitTitleChanged", vec![EventArg::Unit(m.unit_id)]);
                    }
                }
            }
            other => return self.apply_unit_guild(other),
        }
        true
    }

    /// `FUN_14045b6f0`: a named unit takes the title and its text (`FUN_1403ca8b0`: the row's `localizedTextIdName`
    /// with the unit as `self`, "" without a row); an unnamed one keeps its title and has its text emptied.
    pub(crate) fn set_unit_title(&self, u: &mut crate::unit::UnitState, title: u32) {
        if u.name.is_empty() {
            if let Some(t) = u.title_text.as_mut() {
                t.clear();
            }
            return;
        }
        u.title = title;
        let text = self.titles.borrow().rows.get(&title).map(|r| weasel_named(&r.name, &[("self", u.name.clone())]));
        u.title_text = Some(text.unwrap_or_default());
    }

    fn player_title_text(&self, id: u32, f: impl FnOnce(&TitleState, &TitleRow) -> String) -> String {
        if self.player().is_none() {
            return String::new();
        }
        let t = self.titles.borrow();
        t.rows.get(&id).map_or_else(String::new, |row| f(&t, row))
    }
}

/// A `Game.CharacterTitle`: a `CharacterTitle.tbl` id.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CharacterTitle(pub u32);

fn title_of(v: &Value) -> Option<u32> {
    let Value::UserData(ud) = v else { return None };
    ud.borrow::<CharacterTitle>().ok().map(|t| t.0)
}

fn first(args: &MultiValue) -> Option<u32> {
    args.iter().next().and_then(title_of)
}

/// `FUN_1403ca5f0`: the title's text with the player as `self`.
pub(crate) fn title_text(lua: &Lua, id: u32) -> String {
    let Some(u) = units(lua) else { return String::new() };
    let name = u.player().and_then(|p| u.get(p)).map(|p| p.name.clone()).unwrap_or_default();
    u.player_title_text(id, |_, row| weasel_named(&row.title, &[("self", name)]))
}

/// `FUN_14072cc20`.
fn category_text(lua: &Lua, id: u32) -> String {
    let Some(u) = units(lua) else { return String::new() };
    u.player_title_text(id, |t, row| t.categories.get(&row.category).cloned().unwrap_or_default())
}

/// The `Game.CharacterTitle` methods not built here.
const NOT_BUILT: &[(&str, u64)] = &[
    ("GetForUnit", 0x14072cd30),
    ("GetSpell", 0x14072cef0),
    ("GetLifetime", 0x14072cf70),
    ("CannotRemove", 0x14072d010),
];

impl UserData for CharacterTitle {
    fn add_methods<M: UserDataMethods<Self>>(m: &mut M) {
        m.add_function("GetTitle", |lua, args: MultiValue| Ok(first(&args).map_or_else(String::new, |id| title_text(lua, id))));
        m.add_function("GetCategory", |lua, args: MultiValue| {
            Ok(first(&args).map_or_else(String::new, |id| category_text(lua, id)))
        });
        for &(name, addr) in NOT_BUILT {
            m.add_function(name, move |_, _: MultiValue| -> mlua::Result<()> {
                Err(mlua::Error::runtime(format!("CharacterTitle:{name} is not implemented (client FUN_{addr:x})")))
            });
        }
        // FUN_14072c2a0: false unless both are titles with the same id.
        m.add_meta_function(MetaMethod::Eq, |_, (a, b): (Value, Value)| {
            Ok(matches!((title_of(&a), title_of(&b)), (Some(a), Some(b)) if a == b))
        });
    }
}

/// `CharacterTitle` (preloaded).
#[derive(Default)]
pub struct CharacterTitleLib;

impl ApiModule for CharacterTitleLib {
    fn name(&self) -> &'static str {
        "CharacterTitle"
    }

    fn preload(&self) -> bool {
        true
    }

    fn build(&self, lua: &Lua) -> mlua::Result<Table> {
        let t = lua.create_table()?;
        // FUN_14072c340.
        t.set("is", lua.create_function(|_, v: Value| Ok(title_of(&v).is_some()))?)?;
        t.set(
            "GetAvailableTitles",
            lua.create_function(|lua, ()| {
                let ids = units(lua).map(|u| u.titles.borrow().available(u.clock())).unwrap_or_default();
                lua.create_sequence_from(ids.into_iter().map(CharacterTitle))
            })?,
        )?;
        t.set(
            "CanUseTitle",
            lua.create_function(|lua, args: MultiValue| {
                let Some(u) = units(lua).filter(|u| u.player().is_some()) else { return Ok(false) };
                Ok(first(&args).is_some_and(|id| u.titles.borrow().usable(id, u.clock())))
            })?,
        )?;
        t.set(
            "IsActiveTitle",
            lua.create_function(|lua, args: MultiValue| {
                let Some(u) = units(lua) else { return Ok(false) };
                let Some(id) = first(&args).filter(|id| u.titles.borrow().rows.contains_key(id)) else { return Ok(false) };
                Ok(u.player().and_then(|p| u.get(p)).is_some_and(|p| p.title == id))
            })?,
        )?;
        t.set(
            "SetTitle",
            lua.create_function(|lua, args: MultiValue| {
                let Some(u) = units(lua) else { return Ok(()) };
                let title = first(&args).filter(|id| u.player().is_some() && u.titles.borrow().rows.contains_key(id));
                let id = match title {
                    // FUN_1403ca2f0: a held, usable title, else nothing is sent.
                    Some(id) if u.titles.borrow().usable(id, u.clock()) => id,
                    Some(_) => return Ok(()),
                    None => 0,
                };
                u.push_request(ClientRequest::SetCharacterTitle(SetCharacterTitle { title_id: id as u16 }));
                Ok(())
            })?,
        )?;
        crate::catalog::set_library_constants(lua, &t, "CharacterTitle")?;
        Ok(t)
    }
}
