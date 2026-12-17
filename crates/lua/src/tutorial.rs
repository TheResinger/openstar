//! `GameLib.GetTutorialLayouts` (`FUN_1406fd3b0`): the tutorial prompt layouts the `Tutorial` addon loads its
//! forms from, and `GameLib.GetPendingTutorials` (`FUN_1406fd0b0`): the tutorials shown to this character and not
//! yet dismissed.
//!
//! The client walks `TutorialLayout.tbl` in row order and gives `{ [i] = { nId, strForm, bIsRelative } }`: the
//! row's `ID`, its `form` string and bit 0 of its `flags`. With no rows (or the table not loaded) it returns
//! nothing. The `strForm` key is set through `FUN_1400f0090`, whose key argument (`0x140b41778`, "strForm") the
//! decompiler does not show; it was read from the assembly at `0x1406fd5ae`.
//!
//! The tutorial manager (`DAT_140c658d8`) keeps, per character (`+0x48`, keyed by the player unit's `+0x1a8`), the
//! set of tutorial IDs `FUN_140437a10` has shown as a popup and queued; `FUN_140437990` finds the local
//! character's set and `GetPendingTutorials` lists it in ascending ID order as `{ [i] = { nTutorialId } }`, or
//! returns nothing while the character has no set (before its first popup). Openstar does not apply 0x0179
//! TutorialPopup yet, so no set exists and the answer is nothing, which the stock `TutorialPrompts` allows for.
//!
//! The manager's viewed set (`+0x20`) answers `GameLib.IsTutorialViewed` (`FUN_1406fd2b0`: a non-zero id in the
//! set). `GameLib.MarkTutorialViewed(id, bViewed)` (`FUN_1406fd350` -> `FUN_140437dd0`, nothing without a player)
//! adds the id for a truthy `bViewed`, also dropping it from the character's pending set, and removes it otherwise.
//! **PROVISIONAL:** the client then saves the manager (`FUN_140438f60`); here the set starts empty each session and
//! is not saved.
//!
//! **The tutorials** (manager `+0x08`, tutorial id to a record: the `Tutorial.tbl` row at `+0x00`, its pages from
//! `+0x08`, a vector `GameLib.PlayTutorialSound` indexes by page). **PROVISIONAL:** the code that fills the map is not
//! traced; here it holds every `Tutorial.tbl` row with its `TutorialPage.tbl` rows in `page` order.
//! - `GetTutorialsForCategory(e)` (`FUN_1406fd270`) and `GetAllTutorials()` (`0x1406fd2a0`, category 31) both call
//!   `FUN_140438080`: for each tutorial in id order whose category is `e` (any for 31), without `flags & 8` and
//!   with a page, `{ id, title, tutorialCategoryEnum, viewed }`, the title being the first page's
//!   `localizedTextIdTitle`. Nil before the manager is ready (`+0x10`).
//! - `GetTutorial(id)` (`FUN_1406fbfe0`): nil for an unknown tutorial or one without pages; otherwise
//!   `{ nTutorialId, eTutorialCategory, bIsViewed, [i] = page }`, each page `{ strTitle, nLayoutId, strLayoutForm,
//!   tSprites, tBody }`: `localizedTextIdTitle`, `tutorialLayoutId` and that `TutorialLayout` row's `form` ("" without
//!   it), `sprite00..02` and `localizedTextIdBody00..02`. The client renders each body through the text formatter with
//!   `unitSelf` (the player) and `unitTarget` (its target) as variables. **PROVISIONAL:** bodies are the plain text,
//!   and empty sprites and missing bodies are left out of their lists.
//! - `IsTutorialNoPageAlert(id)` (`FUN_1406fda40`): the tutorial's `flags & 4`; nothing for an unknown tutorial.
//!
//! **The visibility flags**: the console variable `tutorial.visibilityFlags` (`0x140c3b380`, set up by
//! `FUN_1409373c0` to -1, every category shown), one bit per `tutorialCategoryEnum`.
//! `GetTutorialVisibilityFlags()` (`FUN_1406fd6d0`) gives `{ [1..31] = bit i - 1 }`, `IsTutorialCategoryVisible(e)`
//! (`FUN_1406fd980`) bit `e & 31`, `ToggleTutorialVisibilityFlags(e)` (`FUN_1406fd9e0`) flips that bit, and
//! `ResetTutorials()` (`FUN_1406fd940`, nothing without the manager) sets every bit and then (`FUN_140437f00`) empties
//! the viewed set and the characters' pending sets. **PROVISIONAL:** the client then saves the manager; nothing is
//! saved here. `DisableTutorialType(id)` (`FUN_1406fd6b0` -> `FUN_140437fd0`, nothing for id 0) clears the bit of
//! the tutorial's category (its row's `+0x08`, `tutorialCategoryEnum`, `& 31`); an unknown tutorial changes nothing.
//!
//! **The tutorial sound**: the manager's one sound channel (`+0x60`). The page argument of the sound natives is
//! 1-based (1 when absent, a page below 1 taken as 0, so index -1). `PlayTutorialSound(id, page)` (`FUN_1406fdaf0`
//! -> `FUN_14043a1f0`) plays the page's `soundEventId` when the page exists, has one, and the tutorial has
//! `flags & 2` or its category is visible; `StopTutorialSound()` (`FUN_1406fdb80`) stops the channel;
//! `HasTutorialSound(id, page)` (`FUN_1406fdbb0`) is whether the page has a sound, nothing for an unknown tutorial.
//! Openstar has no sound system: the playing sound is kept for the host ([`Units::tutorial_sound`]).
//! **PROVISIONAL**: `HasTutorialSound` does not bound the page index; a page out of range gives false here, and
//! the client's end-of-sound callback (`LAB_14043a2f0`) is not modelled, so the sound stays until stopped.
//!
//! **The tutorial anchors**: `GameLib.GetTutorialAnchorInfo(nAnchorId)` (`FUN_1406fdcd0`) reads argument 1 as an
//! integer and looks the `TutorialAnchor.tbl` row up (`FUN_140246d00`); with no row it returns nothing, otherwise
//! `{ eTutorialAnchorOrientation = tutorialAnchorOrientationEnum, nHorizOffset = hOffset, nVertOffset = vOffset,
//! bOrientToBottom = flags & 1 }`. The offsets are `UInt` columns the client pushes as signed ints (`FUN_1400f06f0`).
//! The two offset keys are the wide strings at `0x140b41710` (`nHorizOffset`) and `0x140b416f8` (`nVertOffset`);
//! **PROVISIONAL:** which column goes under which key is taken from the names (`hOffset` -> `nHorizOffset`).
//!
//! Not yet: 0x0179 and its checks (`TutorialPage.tbl` flags, category visibility, minimum level, prerequisite)
//! and the `ShowTutorial` event.

use std::collections::{BTreeMap, BTreeSet};

use mlua::{Lua, Table, Value};

use crate::unit::{units, Units};

/// A `TutorialLayout.tbl` row.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct TutorialLayout {
    /// `ID`.
    pub id: u32,
    /// `form`.
    pub form: String,
    /// `flags`.
    pub flags: u32,
}

/// A `TutorialPage.tbl` row, its texts resolved.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct TutorialPage {
    /// `page`.
    pub page: u32,
    /// `tutorialLayoutId`.
    pub layout: u32,
    /// `localizedTextIdTitle`'s text, `None` without one.
    pub title: Option<String>,
    /// `localizedTextIdBody00..02`'s texts, `None` for each without one.
    pub bodies: [Option<String>; 3],
    /// `sprite00..02`.
    pub sprites: [String; 3],
    /// `soundEventId`.
    pub sound: u32,
}

/// A `TutorialAnchor.tbl` row.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct TutorialAnchor {
    /// `tutorialAnchorOrientationEnum`.
    pub orientation: u32,
    /// `hOffset`, a `UInt` column read as signed.
    pub h_offset: i32,
    /// `vOffset`, the same.
    pub v_offset: i32,
    /// `flags`: 1 orient to the bottom.
    pub flags: u32,
}

/// A `Tutorial.tbl` row and its pages.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Tutorial {
    /// `flags`: 4 a no-page alert, 8 left out of the lists.
    pub flags: u32,
    /// `tutorialCategoryEnum`.
    pub category: u32,
    /// The pages in `page` order.
    pub pages: Vec<TutorialPage>,
}

/// `tutorial.visibilityFlags`.
pub const VISIBILITY_FLAGS: &str = "tutorial.visibilityFlags";

/// The tutorial visibility flags (the console variable, -1 when unset or not a number).
fn visibility_flags(lua: &Lua) -> u32 {
    match crate::host::host(lua).cvars.borrow().get(VISIBILITY_FLAGS) {
        Some(crate::host::CVar::Number(n)) => *n as i64 as u32,
        _ => u32::MAX,
    }
}

fn set_visibility_flags(lua: &Lua, flags: u32) {
    let v = crate::host::CVar::Number(f64::from(flags as i32));
    crate::host::host(lua).cvars.borrow_mut().insert(VISIBILITY_FLAGS.into(), v);
}

/// `FUN_140438080`: the listable tutorials of `category` (31 for all).
fn tutorial_list(lua: &Lua, category: u32) -> mlua::Result<Value> {
    let Some(u) = units(lua) else { return Ok(Value::Nil) };
    let out = lua.create_table()?;
    let viewed = u.viewed_tutorials.borrow();
    let listed = u.tutorials.iter().filter(|(_, t)| category == 31 || t.category == category);
    for (id, t) in listed.filter(|(_, t)| t.flags & 8 == 0) {
        let Some(first) = t.pages.first() else { continue };
        let row = lua.create_table()?;
        row.set("id", *id)?;
        row.set("title", first.title.as_deref())?;
        row.set("tutorialCategoryEnum", t.category)?;
        row.set("viewed", viewed.contains(id))?;
        out.raw_push(row)?;
    }
    Ok(Value::Table(out))
}

/// `FUN_1406fbfe0`: see the module docs.
fn get_tutorial(lua: &Lua, id: u32) -> mlua::Result<Value> {
    let Some(u) = units(lua) else { return Ok(Value::Nil) };
    let Some(t) = u.tutorials.get(&id).filter(|t| !t.pages.is_empty()) else { return Ok(Value::Nil) };
    let out = lua.create_table()?;
    out.set("nTutorialId", id)?;
    out.set("eTutorialCategory", t.category)?;
    out.set("bIsViewed", id != 0 && u.viewed_tutorials.borrow().contains(&id))?;
    for p in &t.pages {
        let page = lua.create_table()?;
        page.set("strTitle", p.title.as_deref())?;
        page.set("nLayoutId", p.layout)?;
        let form = u.tutorial_layouts.iter().find(|l| l.id == p.layout).map_or("", |l| l.form.as_str());
        page.set("strLayoutForm", form)?;
        let sprites = lua.create_table()?;
        for s in p.sprites.iter().filter(|s| !s.is_empty()) {
            sprites.raw_push(s.as_str())?;
        }
        page.set("tSprites", sprites)?;
        let body = lua.create_table()?;
        for b in p.bodies.iter().flatten() {
            body.raw_push(b.as_str())?;
        }
        page.set("tBody", body)?;
        out.raw_push(page)?;
    }
    Ok(Value::Table(out))
}

/// The page index the sound natives take from their second argument (`FUN_1406fdaf0`).
fn sound_page(page: Option<f64>) -> i64 {
    page.map_or(1, |p| (p as i64 as i32).max(0) as i64) - 1
}

/// `FUN_14043a1f0`.
fn play_tutorial_sound(lua: &Lua, id: u32, page: i64) {
    let Some(u) = units(lua) else { return };
    let Some(t) = u.tutorials.get(&id) else { return };
    let Some(p) = usize::try_from(page).ok().and_then(|i| t.pages.get(i)).filter(|p| p.sound != 0) else { return };
    if t.flags & 2 == 0 && visibility_flags(lua) >> (t.category & 31) & 1 == 0 {
        return;
    }
    u.tutorial_sound.set(Some(p.sound));
}

impl Units {
    /// The tutorial sound `GameLib.PlayTutorialSound` started and `StopTutorialSound` has not stopped: its
    /// `soundEventId`.
    pub fn tutorial_sound(&self) -> Option<u32> {
        self.tutorial_sound.get()
    }

    /// The tutorials by id.
    pub fn with_tutorials(mut self, tutorials: BTreeMap<u32, Tutorial>) -> Units {
        self.tutorials = tutorials;
        self
    }

    /// `TutorialLayout.tbl` in row order.
    pub fn with_tutorial_layouts(mut self, layouts: Vec<TutorialLayout>) -> Units {
        self.tutorial_layouts = layouts;
        self
    }

    /// `TutorialAnchor.tbl` by `ID`.
    pub fn with_tutorial_anchors(mut self, anchors: std::collections::HashMap<u32, TutorialAnchor>) -> Units {
        self.tutorial_anchors = anchors;
        self
    }

    /// Replaces the local character's pending tutorial set (`None`: the character has none yet).
    pub fn set_pending_tutorials(&self, pending: Option<BTreeSet<u32>>) {
        *self.pending_tutorials.borrow_mut() = pending;
    }
}

/// Adds the tutorial natives to `GameLib`.
pub(crate) fn add_tutorial_natives(lua: &Lua, t: &Table) -> mlua::Result<()> {
    t.set("GetTutorialsForCategory", lua.create_function(|lua, e: f64| tutorial_list(lua, e as i64 as u32))?)?;
    t.set("GetAllTutorials", lua.create_function(|lua, ()| tutorial_list(lua, 31))?)?;
    t.set("GetTutorial", lua.create_function(|lua, id: f64| get_tutorial(lua, id as i64 as u32))?)?;
    t.set(
        "PlayTutorialSound",
        lua.create_function(|lua, (id, page): (f64, Option<f64>)| {
            play_tutorial_sound(lua, id as i64 as u32, sound_page(page));
            Ok(())
        })?,
    )?;
    t.set(
        "StopTutorialSound",
        lua.create_function(|lua, ()| {
            if let Some(u) = units(lua) {
                u.tutorial_sound.set(None);
            }
            Ok(())
        })?,
    )?;
    t.set(
        "HasTutorialSound",
        lua.create_function(|lua, (id, page): (f64, Option<f64>)| {
            let Some(u) = units(lua) else { return Ok(None) };
            let Some(t) = u.tutorials.get(&(id as i64 as u32)) else { return Ok(None) };
            let p = usize::try_from(sound_page(page)).ok().and_then(|i| t.pages.get(i));
            Ok(Some(p.is_some_and(|p| p.sound != 0)))
        })?,
    )?;
    t.set(
        "IsTutorialNoPageAlert",
        lua.create_function(|lua, id: f64| {
            let id = id as i64 as u32;
            Ok(units(lua).and_then(|u| u.tutorials.get(&id).map(|t| t.flags & 4 != 0)))
        })?,
    )?;
    t.set(
        "GetTutorialVisibilityFlags",
        lua.create_function(|lua, ()| {
            let flags = visibility_flags(lua);
            let out = lua.create_table()?;
            for i in 1..=31u32 {
                out.raw_set(i, flags & (1 << (i - 1)) != 0)?;
            }
            Ok(out)
        })?,
    )?;
    t.set(
        "IsTutorialCategoryVisible",
        lua.create_function(|lua, e: f64| Ok(visibility_flags(lua) >> (e as i64 as u32 & 31) & 1 != 0))?,
    )?;
    t.set(
        "ToggleTutorialVisibilityFlags",
        lua.create_function(|lua, e: f64| {
            set_visibility_flags(lua, visibility_flags(lua) ^ 1 << (e as i64 as u32 & 31));
            Ok(())
        })?,
    )?;
    t.set(
        "DisableTutorialType",
        lua.create_function(|lua, id: f64| {
            let id = id as i64 as u32;
            let category = units(lua).and_then(|u| u.tutorials.get(&id).map(|t| t.category));
            if let (true, Some(category)) = (id != 0, category) {
                set_visibility_flags(lua, visibility_flags(lua) & !(1 << (category & 31)));
            }
            Ok(())
        })?,
    )?;
    t.set(
        "ResetTutorials",
        lua.create_function(|lua, ()| {
            let Some(u) = units(lua) else { return Ok(()) };
            set_visibility_flags(lua, u32::MAX);
            u.viewed_tutorials.borrow_mut().clear();
            if let Some(set) = u.pending_tutorials.borrow_mut().as_mut() {
                set.clear();
            }
            Ok(())
        })?,
    )?;
    // FUN_1406fdcd0: the `TutorialAnchor.tbl` row (`FUN_140246d00`) as a table, nothing without one (module docs).
    t.set(
        "GetTutorialAnchorInfo",
        lua.create_function(|lua, id: f64| {
            let anchor = units(lua).and_then(|u| u.tutorial_anchors.get(&(id as i64 as u32)).copied());
            let Some(a) = anchor else { return Ok(mlua::MultiValue::new()) };
            let out = lua.create_table()?;
            out.set("eTutorialAnchorOrientation", a.orientation)?;
            out.set("nHorizOffset", a.h_offset)?;
            out.set("nVertOffset", a.v_offset)?;
            out.set("bOrientToBottom", a.flags & 1 != 0)?;
            Ok(mlua::MultiValue::from_vec(vec![Value::Table(out)]))
        })?,
    )?;
    t.set(
        "GetTutorialLayouts",
        lua.create_function(|lua, ()| {
            let Some(u) = units(lua).filter(|u| !u.tutorial_layouts.is_empty()) else {
                return Ok(Value::Nil);
            };
            let out = lua.create_table()?;
            for (i, l) in u.tutorial_layouts.iter().enumerate() {
                let row = lua.create_table()?;
                row.set("nId", l.id)?;
                row.set("strForm", l.form.as_str())?;
                row.set("bIsRelative", l.flags & 1 != 0)?;
                out.set(i + 1, row)?;
            }
            Ok(Value::Table(out))
        })?,
    )?;
    t.set(
        "GetPendingTutorials",
        lua.create_function(|lua, ()| {
            let Some(u) = units(lua) else { return Ok(Value::Nil) };
            let pending = u.pending_tutorials.borrow();
            let Some(set) = pending.as_ref() else { return Ok(Value::Nil) };
            let out = lua.create_table()?;
            for (i, id) in set.iter().enumerate() {
                let row = lua.create_table()?;
                row.set("nTutorialId", *id)?;
                out.set(i + 1, row)?;
            }
            Ok(Value::Table(out))
        })?,
    )?;
    t.set(
        "IsTutorialViewed",
        lua.create_function(|lua, id: Option<u32>| {
            let id = id.unwrap_or(0);
            Ok(id != 0 && units(lua).is_some_and(|u| u.viewed_tutorials.borrow().contains(&id)))
        })?,
    )?;
    t.set(
        "MarkTutorialViewed",
        lua.create_function(|lua, (id, viewed): (Option<u32>, Value)| {
            let Some(u) = units(lua).filter(|u| u.player().is_some()) else { return Ok(()) };
            let id = id.unwrap_or(0);
            if !matches!(viewed, Value::Nil | Value::Boolean(false)) {
                u.viewed_tutorials.borrow_mut().insert(id);
                if let Some(set) = u.pending_tutorials.borrow_mut().as_mut() {
                    set.remove(&id);
                }
            } else {
                u.viewed_tutorials.borrow_mut().remove(&id);
            }
            Ok(())
        })?,
    )?;
    Ok(())
}
