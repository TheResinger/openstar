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
//! returns nothing while the character has no set (before its first popup).
//!
//! **Raising a tutorial** (`FUN_140437a10(id, bInstant, context, ...)`, [`Units::show_tutorial`]): 0x0179 TutorialPopup
//! (`0x1403ef28c`, not instant, no context), the addons' `Event_ShowTutorial` (`FUN_14042e610`) and some 50 places in
//! the client call it. It does nothing without a player, for a tutorial that was viewed (`+0x28`), that is pending for
//! the character or that the manager does not hold; for one whose category is hidden, unless its `flags & 2`; below
//! its `requiredLevel`; and when the player does not meet its `prerequisiteId`. Then `ShowTutorial(id, bInstant,
//! strPopup, eAnchor, bForce)` fires (`FUN_140430d20`, `"ibSib"`): the text of `localizedTextIdContextualPopup`,
//! `tutorialAnchorId` and `flags & 2`; with a context (a window and three numbers, `Event_ShowTutorial`'s arguments 3 to
//! 6), those follow (`"ibSibWiii"`). Only one that is neither asked for as instant nor has `flags & 1` becomes pending;
//! the others fire with `bInstant` set, and the addon marks them viewed. The stock `TutorialPrompts` draws an instant
//! one at once and keeps the others as alerts; one with a popup text and an anchor becomes a callout beside the window
//! that answers for the anchor (`Tutorial_RequestUIAnchor` between the addons).
//! **PROVISIONAL:** a prerequisite with a condition not built counts as met.
//!
//! The client's own tutorials, by the function that raises them, are listed in `spec/rules/tutorials.md`; of those the
//! quest log's and the dialog's are raised here.
//!
//! The manager's viewed set (`+0x20`) answers `GameLib.IsTutorialViewed` (`FUN_1406fd2b0`: a non-zero id in the
//! set). `GameLib.MarkTutorialViewed(id, bViewed)` (`FUN_1406fd350` -> `FUN_140437dd0`, nothing without a player)
//! adds the id for a truthy `bViewed`, also dropping it from the character's pending set, and removes it otherwise.
//!
//! **Saving**: both sets are the user's, for all accounts, in `Tutorials.xml` in the user folder, which the manager
//! reads when it is made (`FUN_140438480`) and writes with every change (`FUN_140438f60`): the elements
//! `ViewedTutorials` with a `Tutorial ID="..."` each, and `PendingTutorials` with a `Character ID="..."` holding the
//! same ([`Units::tutorials_xml`], [`Units::load_tutorials_xml`]). The server is told nothing.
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
//!   `unitSelf` (the player) and `unitTarget` (its target) as variables. Each list has its three entries whatever is in
//!   them (`FUN_1400fad30` counts on for one that is missing), as the pages' pictures go to the first, the left and the
//!   right one by position. **PROVISIONAL:** `unitTarget` is not bound, and a missing body is "" (the client's could be
//!   nil, which would end the addon's walk over the list there).
//! - `IsTutorialNoPageAlert(id)` (`FUN_1406fda40`): the tutorial's `flags & 4`; nothing for an unknown tutorial.
//!
//! **The visibility flags**: the console variable `tutorial.visibilityFlags` (`0x140c3b380`, set up by
//! `FUN_1409373c0` to -1, every category shown), one bit per `tutorialCategoryEnum`.
//! `GetTutorialVisibilityFlags()` (`FUN_1406fd6d0`) gives `{ [1..31] = bit i - 1 }`, `IsTutorialCategoryVisible(e)`
//! (`FUN_1406fd980`) bit `e & 31`, `ToggleTutorialVisibilityFlags(e)` (`FUN_1406fd9e0`) flips that bit, and
//! `ResetTutorials()` (`FUN_1406fd940`, nothing without the manager) sets every bit and then (`FUN_140437f00`) empties
//! the viewed set and the characters' pending sets, and saves. `DisableTutorialType(id)` (`FUN_1406fd6b0` -> `FUN_140437fd0`, nothing for id 0) clears the bit of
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
//! `TutorialLayout.tbl` row 8 names the form `TutorialForm_Transparent`, which the shipped `TutorialPrompts.xml` does not
//! have; the addon leaves out a form that does not load, and no `TutorialPage.tbl` row uses layout 8.

use std::collections::{BTreeMap, BTreeSet};

use mlua::{Lua, MultiValue, Table, Value};

use crate::ui_event::EventArg;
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
    /// `flags`: 1 shown at once and never pending, 2 shown whatever the settings hide, 4 a no-page alert, 8 left out
    /// of the lists.
    pub flags: u32,
    /// `tutorialCategoryEnum`.
    pub category: u32,
    /// `localizedTextIdContextualPopup`'s text, `None` without one.
    pub popup: Option<String>,
    /// `tutorialAnchorId`.
    pub anchor: u32,
    /// `requiredLevel`.
    pub min_level: u32,
    /// `prerequisiteId`, 0 for none.
    pub prerequisite: u32,
    /// The pages in `page` order.
    pub pages: Vec<TutorialPage>,
}

/// `Tutorial.flags`.
const FLAG_INSTANT: u32 = 1;
const FLAG_FORCED: u32 = 2;

/// The tutorials the client raises for the quests, the communicator and the dialog, by `Tutorial.tbl` id.
pub(crate) mod raised {
    /// A quest becomes Accepted (`FUN_1405fbdc0`).
    pub const QUEST_ACCEPTED: u32 = 0x3f;
    /// The same with a quest active already.
    pub const SECOND_QUEST: u32 = 0x176;
    /// A quest becomes Achieved, by its state or by an objective (`FUN_1405fb830`).
    pub const QUEST_ACHIEVED: u32 = 0x40;
    /// The same of one that is turned in over the communicator.
    pub const QUEST_ACHIEVED_COMM: u32 = 0x42;
    /// A quest becomes Botched.
    pub const QUEST_BOTCHED: u32 = 0x41;
    /// An NPC has a quest to offer (`FUN_140555350`).
    pub const DIALOG_TOPIC: u32 = 0x161;
    /// The dialog shows a quest it offers (`FUN_140558930`).
    pub const DIALOG_OFFER: u32 = 0x162;
    /// A quest offered over the communicator is declined (`FUN_140556de0`).
    pub const COMM_DECLINED: u32 = 0xb1;
}

/// `tutorial.visibilityFlags`.
pub const VISIBILITY_FLAGS: &str = "tutorial.visibilityFlags";

/// The visibility flags in `cvars`, every category shown when unset.
pub(crate) fn visibility_cvar(cvars: &crate::cvars::ConsoleVars) -> u32 {
    match cvars.get(VISIBILITY_FLAGS) {
        Some(crate::host::CVar::Number(n)) => *n as i64 as u32,
        _ => u32::MAX,
    }
}

/// The tutorial visibility flags (the console variable, -1 when unset or not a number).
fn visibility_flags(lua: &Lua) -> u32 {
    visibility_cvar(&crate::host::host(lua).cvars.borrow())
}

fn set_visibility_flags(lua: &Lua, flags: u32) {
    let v = crate::host::CVar::Number(f64::from(flags as i32));
    crate::host::host(lua).cvars.borrow_mut().set(VISIBILITY_FLAGS, v);
    if let Some(u) = units(lua) {
        u.tutorial_visibility.set(flags);
    }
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
        for s in &p.sprites {
            sprites.raw_push(s.as_str())?;
        }
        page.set("tSprites", sprites)?;
        let body = lua.create_table()?;
        for b in &p.bodies {
            body.raw_push(b.as_deref().map(|b| u.tutorial_text(b)).unwrap_or_default())?;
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

    /// The key of the local character's pending set (`unit + 0x1a8`), 0 without one.
    fn tutorial_character(&self) -> u64 {
        self.player().and_then(|p| self.get(p)).and_then(|u| u.character).map_or(0, |(_, id)| id)
    }

    /// Replaces the local character's pending tutorial set (`None`: the character has none yet).
    pub fn set_pending_tutorials(&self, pending: Option<BTreeSet<u32>>) {
        let character = self.tutorial_character();
        let mut sets = self.pending_tutorials.borrow_mut();
        match pending {
            Some(set) => sets.insert(character, set),
            None => sets.remove(&character),
        };
    }

    /// The local character's pending tutorials (`FUN_140437990`), `None` before its first.
    pub fn pending_tutorials(&self) -> Option<BTreeSet<u32>> {
        self.pending_tutorials.borrow().get(&self.tutorial_character()).cloned()
    }

    /// `FUN_140437dd0`.
    fn mark_tutorial_viewed(&self, id: u32, viewed: bool) {
        if viewed {
            self.viewed_tutorials.borrow_mut().insert(id);
            if let Some(set) = self.pending_tutorials.borrow_mut().get_mut(&self.tutorial_character()) {
                set.remove(&id);
            }
        } else {
            self.viewed_tutorials.borrow_mut().remove(&id);
        }
        self.tutorials_changed.set(true);
    }

    /// `FUN_140437a10` up to the event: `ShowTutorial`'s first five arguments, `None` when the tutorial is not to be
    /// shown (module docs).
    pub(crate) fn raise_tutorial(&self, id: u32, instant: bool) -> Option<Vec<EventArg>> {
        let player = self.player()?;
        let level = self.get(player)?.level;
        let character = self.tutorial_character();
        let pending = self.pending_tutorials.borrow().get(&character).is_some_and(|s| s.contains(&id));
        if pending || self.viewed_tutorials.borrow().contains(&id) {
            return None;
        }
        let t = self.tutorials.get(&id)?;
        let forced = t.flags & FLAG_FORCED != 0;
        let visible = forced || self.tutorial_visibility.get() >> (t.category & 31) & 1 != 0;
        if !visible || level < t.min_level {
            return None;
        }
        if t.prerequisite != 0 && self.check_prerequisite(player, t.prerequisite) == Some(false) {
            return None;
        }
        let instant = instant || t.flags & FLAG_INSTANT != 0;
        if !instant {
            self.pending_tutorials.borrow_mut().entry(character).or_default().insert(id);
            self.tutorials_changed.set(true);
        }
        Some(vec![
            EventArg::Int(id.into()),
            EventArg::Bool(instant),
            t.popup.as_deref().map_or(EventArg::Nil, |text| EventArg::Str(self.tutorial_text(text))),
            EventArg::Int(t.anchor.into()),
            EventArg::Bool(forced),
        ])
    }

    /// A popup's or page's text, its bindings and the like put in, with the player as `unitSelf`.
    fn tutorial_text(&self, text: &str) -> String {
        if !text.contains('$') {
            return text.to_string();
        }
        self.format_text(text, &[("unitSelf", self.player_name())])
    }

    /// `FUN_140437a10` without a context: raises tutorial `id` as 0x0179 and the client's own places do.
    pub fn show_tutorial(&self, id: u32) {
        if let Some(args) = self.raise_tutorial(id, false) {
            self.fire("ShowTutorial", args);
        }
    }

    /// The viewed and pending sets as `FUN_140438f60` writes them to `Tutorials.xml`.
    pub fn tutorials_xml(&self) -> String {
        let mut out = String::from("<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n<ViewedTutorials>\n");
        for id in self.viewed_tutorials.borrow().iter() {
            out.push_str(&format!("    <Tutorial ID=\"{id}\"/>\n"));
        }
        out.push_str("</ViewedTutorials>\n\n<PendingTutorials>\n");
        for (character, set) in self.pending_tutorials.borrow().iter() {
            out.push_str(&format!("    <Character ID=\"{character}\">\n"));
            for id in set {
                out.push_str(&format!("        <Tutorial ID=\"{id}\"/>\n"));
            }
            out.push_str("    </Character>\n");
        }
        out.push_str("</PendingTutorials>\n");
        out
    }

    /// Takes the sets from a `Tutorials.xml` (`FUN_140438480`), in place of those there are.
    pub fn load_tutorials_xml(&self, xml: &str) {
        let (mut viewed, mut pending) = (BTreeSet::new(), BTreeMap::<u64, BTreeSet<u32>>::new());
        let mut character = None;
        for tag in xml.split('<').skip(1) {
            let id = || tag.split_once("ID=\"").and_then(|(_, r)| r.split_once('"')).map(|(v, _)| v.trim());
            match tag.split([' ', '>', '/']).next() {
                Some("Character") => {
                    // The id is written signed (`%I64d`).
                    character = id().and_then(|v| v.parse::<i64>().ok()).map(|v| v as u64);
                    if let Some(c) = character {
                        pending.entry(c).or_default();
                    }
                }
                Some("Tutorial") => match (id().and_then(|v| v.parse().ok()), character) {
                    (Some(id), None) => drop(viewed.insert(id)),
                    (Some(id), Some(c)) => drop(pending.entry(c).or_default().insert(id)),
                    (None, _) => {}
                },
                _ => {}
            }
        }
        *self.viewed_tutorials.borrow_mut() = viewed;
        *self.pending_tutorials.borrow_mut() = pending;
        self.tutorials_changed.set(false);
        self.tutorials_loaded.set(true);
    }

    /// Whether [`load_tutorials_xml`](Self::load_tutorials_xml) was called.
    pub fn tutorials_loaded(&self) -> bool {
        self.tutorials_loaded.get()
    }

    /// Whether the sets changed since the last call, for the host to save them.
    pub fn take_tutorials_changed(&self) -> bool {
        self.tutorials_changed.take()
    }
}

/// `Event_ShowTutorial(id[, bInstant[, wnd, x, y[, z]]])` (`FUN_14042e610`): the context's last number is 1 without a
/// sixth argument.
pub(crate) fn event_show_tutorial(lua: &Lua, args: MultiValue) -> mlua::Result<()> {
    let args = args.into_vec();
    let number = |i: usize| match args.get(i) {
        Some(Value::Integer(n)) => *n as i32,
        Some(Value::Number(n)) => *n as i64 as i32,
        _ => 0,
    };
    let Some(u) = units(lua) else { return Ok(()) };
    let instant = !matches!(args.get(1), None | Some(Value::Nil | Value::Boolean(false)));
    let Some(event) = u.raise_tutorial(number(0) as u32, instant) else { return Ok(()) };
    let mut values = event.into_iter().map(|a| a.into_value(lua)).collect::<mlua::Result<Vec<_>>>()?;
    if let Some(wnd) = args.get(2).filter(|v| !v.is_nil()) {
        let last = if args.get(5).is_some_and(|v| !v.is_nil()) { number(5) } else { 1 };
        values.push(wnd.clone());
        values.extend([number(3), number(4), last].map(|n| Value::Integer(n.into())));
    }
    crate::host::host(lua).fire(lua, "ShowTutorial", &MultiValue::from_vec(values));
    Ok(())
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
            u.pending_tutorials.borrow_mut().values_mut().for_each(BTreeSet::clear);
            u.tutorials_changed.set(true);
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
            let Some(set) = u.pending_tutorials() else { return Ok(Value::Nil) };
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
            u.mark_tutorial_viewed(id.unwrap_or(0), !matches!(viewed, Value::Nil | Value::Boolean(false)));
            Ok(())
        })?,
    )?;
    Ok(())
}
