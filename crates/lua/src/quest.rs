//! `Quest` (preloaded, `FUN_1406625d0`): the library beside the `Game.Quest` class, with `Quest.is`,
//! `Quest.GetActiveQuest`, `Quest.GetCallbackList` and the quest constants the addons index (`Quest.QuestState_Accepted`,
//! `Quest.QuestRepeatPeriod.Daily`, ...).
//!
//! The quest log is kept (`quest_log`), with the highlighted ("active") quest the `Quest` natives set
//! (`GetActiveQuest`, `IsActiveQuest`, `SetActiveQuest`, `ToggleActiveQuest`) and the tracked flag they change
//! (`SetTracked`, `ToggleTracked`, which send 0x0364); `Abandon` sends 0x035A when `CanAbandon` holds.
//! `GetCallbackList` gives the calls the player can still take ([`Units::quest_callbacks`]).
//! **PROVISIONAL**: the class's `__gc`
//! (`FUN_1406630c0`), which clears the highlight when its quest is collected untracked, done or without a visible
//! objective, is not modelled.
//! [`LuaQuest`] is the class's handle, with the getters the quest log window reads.

use std::collections::HashMap;

use mlua::{Lua, MultiValue, Table, UserData, UserDataMethods, Value};

use openstar_wire::{QuestShare, QuestShareResponse};

use crate::module::ApiModule;
use crate::quest_log::{QuestRewardRow, QuestRow};
use crate::unit::{units, ClientRequest, Units};
use crate::weasel::Arg;

/// `Quest2.flags` 0x800000: hidden from the quest log (`Quest:ShouldHideFromQuestLog`).
const QUEST_HIDE_FROM_LOG: u32 = 0x80_0000;
/// `Quest2.type` 3: PvP (`Quest:GetTitle`, `Quest:IsPvPQuest`).
pub(crate) const QUEST_TYPE_PVP: u32 = 3;
/// `Quest2.type` 6: a breadcrumb (`Quest:IsBreadcrumb`).
const QUEST_TYPE_BREADCRUMB: u32 = 6;
/// `Quest2.flags` 0x4: the communicator offers it.
const QUEST_COMM_OFFER: u32 = 0x4;
/// The mask `Quest:GetContactInfo` passes `FUN_140552550` (all but the quest cap, bit 13).
const CONTACT_CHECK_MASK: u32 = 0xffff_dfff;

/// The text a quest without a `localizedTextIdCompletionOverride` shows for its turn-in: "Talk to $^$1n".
pub const TALK_TO_TEXT: u32 = 0x4c3;

/// The other texts of objectives without one of their own (`FUN_140551d40`): "Kill $^$1# ", "Collect $^$1# ",
/// "Use $^$1n" and "Visit $^$1n".
pub const OBJECTIVE_TEXTS: [u32; 4] = [KILL_TEXT, COLLECT_TEXT, USE_TEXT, VISIT_TEXT];
const KILL_TEXT: u32 = 0x4c2;
const COLLECT_TEXT: u32 = 0x4c4;
const USE_TEXT: u32 = 0x4230;
const VISIT_TEXT: u32 = 0xad94;

/// `player_path`'s texts (`FUN_1404db7e0`): Soldier, Settler, Scientist, Explorer.
pub const PATH_TEXTS: [u32; 4] = [0x1b150, 0x1b151, 0x1b152, 0x1b153];

fn text(lua: &Lua, quest: u32, pick: impl Fn(&crate::quest_log::QuestText) -> &str) -> String {
    units(lua).and_then(|u| u.quest_data.texts.get(&quest).map(|t| pick(t).to_owned())).unwrap_or_default()
}

impl Units {
    /// The same store with these `Creature2.factionId` values.
    pub fn with_creature_factions(mut self, factions: HashMap<u32, u32>) -> Units {
        self.creature_factions = factions;
        self
    }

    /// `Creature2.factionId` of a creature, 0 without its row.
    pub fn creature_faction(&self, creature: u32) -> u32 {
        self.creature_factions.get(&creature).copied().unwrap_or(0)
    }

    /// Sets the `Race.tbl` name text ids by `ID`; their texts belong in `ui_texts`.
    pub fn with_race_names(mut self, names: HashMap<u32, crate::player_info::ClassNames>) -> Units {
        self.race_names = names;
        self
    }

    fn faction_props(&self, faction: u32) -> Vec<(String, String)> {
        let name = self.quest_data.factions.get(&faction).map(|f| ("faction".to_owned(), f.name.clone()));
        name.into_iter().collect()
    }

    /// `FUN_1404dc400`: a creature as an argument; a blank one without its row. PROVISIONAL: its sex and `race` come
    /// from the record's `+0x15b` and `+0x15a`, which are not kept.
    fn creature_arg(&self, creature: u32) -> Arg {
        let Some(name) = self.creature_names.get(&creature) else { return Arg::default() };
        let faction = self.creature_faction(creature);
        Arg { faction, props: self.faction_props(faction), ..Arg::text(name) }
    }

    /// `FUN_1404db7e0`: the local player as an argument, which is also called `player`. PROVISIONAL: without its
    /// `title` (`FUN_1403ca5f0`) and the properties named after the paths and races.
    pub(crate) fn player_arg(&self) -> Option<Arg> {
        let p = self.player().and_then(|p| self.get(p))?;
        let mut props = self.faction_props(p.initial_faction);
        let level = if p.scaled_level != 0 { p.scaled_level } else { p.level };
        props.push(("level".into(), level.to_string()));
        let form = |n: &crate::player_info::ClassNames| if p.sex == 1 { n.female } else { n.name };
        let path = self.paths().and_then(|p| PATH_TEXTS.get(p.active as usize).copied());
        for (name, id) in [
            ("race", self.race_names.get(&p.race).map(form)),
            ("class", self.class_names.get(&p.class_id).map(form)),
            ("path", path),
        ] {
            if let Some(text) = id.and_then(|id| self.ui_texts.get(&id)) {
                props.push((name.into(), text.clone()));
            }
        }
        props.push(("fulltitle".into(), p.title_text.clone().unwrap_or_default()));
        Some(Arg { keys: vec!["player".into()], sex: p.sex as usize, faction: p.initial_faction, props, ..Arg::text(&p.name) })
    }

    /// `FUN_14054f9e0`'s first two arguments: the creature as `self` and, when there is one, the player as `target`.
    fn quest_text_args(&self, creature: u32) -> Vec<Arg> {
        let keyed = |mut a: Arg, key: &str| {
            a.keys.push(key.into());
            a
        };
        let mut args = vec![keyed(self.creature_arg(creature), "self")];
        args.extend(self.player_arg().map(|p| keyed(p, "target")));
        args
    }

    /// `FUN_14054f9e0` for a text with no quest: with the creature as `self` and the player as `target`.
    pub(crate) fn quest_text(&self, text: &str, creature: u32) -> String {
        self.format_args(text, &self.quest_text_args(creature))
    }

    /// The first creature that gives (`quest + 0x78`) or receives (`+ 0x88`) the quest, 0 for none.
    fn first_contact(&self, quest: u32, receiver: bool) -> u32 {
        let data = self.communicator_data();
        let list = if receiver { &data.receivers } else { &data.givers };
        list.get(&quest).and_then(|l| l.first().copied()).unwrap_or(0)
    }

    /// The first of these creatures the player's faction object is not hostile to (its vtable `+0x30`); `None` when the
    /// player has no faction or its tables are not there.
    pub(crate) fn first_not_hostile(&self, list: Option<&Vec<u32>>) -> Option<Option<u32>> {
        let own = self.player().and_then(|p| self.get(p)).map_or(0, |p| p.faction);
        let factions = self.factions.as_ref().filter(|_| own != 0)?;
        Some(list.into_iter().flatten().copied().find(|c| {
            let Some(&faction) = self.creature_factions.get(c) else { return false };
            let regards = if self.player_faction_object() == Some(own) {
                factions.disposition_with(own, faction, &|id| self.reputation(id))
            } else {
                factions.disposition(own, faction)
            };
            regards != openstar_rules::faction::HOSTILE
        }))
    }

    /// `Quest:GetContactInfo` (`FUN_140663eb0`): the creature the quest's "Call Now" panel shows, and its sprite: the
    /// first receiver the player's faction is not hostile to while the quest can be turned in by communicator, else
    /// the first such giver of a quest the communicator offers. `None` for no contact.
    pub fn quest_contact(&self, quest: u32) -> Option<(u32, &'static str)> {
        let first = |list: Option<&Vec<u32>>| self.first_not_hostile(list).flatten();
        let data = self.communicator_data();
        if self.can_turn_in(quest, true) {
            if let Some(c) = first(data.receivers.get(&quest)) {
                return Some((c, "Icon_QuestComplete"));
            }
        }
        let state = self.quest_state(quest);
        let offered = self.quest_data.quests.get(&quest).is_some_and(|r| r.flags & QUEST_COMM_OFFER != 0);
        if !offered || state == 0 || (state != 1 && self.quest_accept_check(quest, CONTACT_CHECK_MASK) != 0) {
            return None;
        }
        let sprite = if state == 1 { "Icon_QuestIncomplete" } else { "Icon_QuestNewEpisode" };
        first(data.givers.get(&quest)).map(|c| (c, sprite))
    }
}

/// A quest text with the creature as `self` and the player as `target` (`FUN_14054f9e0`).
fn quest_text(lua: &Lua, units: &Units, text: &str, creature: u32) -> String {
    crate::spell_tokens::format(lua, text, &units.quest_text_args(creature))
}

/// A summary (`FUN_1406636b0` / `FUN_140663840`), with the quest's first receiver as `self`.
fn summary(lua: &Lua, quest: u32, pick: impl Fn(&crate::quest_log::QuestText) -> &str) -> String {
    let Some(u) = units(lua) else { return String::new() };
    quest_text(lua, &u, &text(lua, quest, pick), u.first_contact(quest, true))
}

/// `FUN_140550860`: the quest's own completion text, formatted with no arguments; without one, "Talk to" its first
/// receiver, and nothing without receivers.
fn completion_text(lua: &Lua, quest: u32, pick: impl Fn(&crate::quest_log::QuestText) -> &str) -> String {
    let own = text(lua, quest, pick);
    if !own.is_empty() {
        return crate::spell_tokens::format(lua, &own, &[]);
    }
    let Some(u) = units(lua) else { return String::new() };
    let receiver = u.first_contact(quest, true);
    if receiver == 0 {
        return String::new();
    }
    let mut args = u.quest_text_args(receiver);
    if !u.creature_names.contains_key(&receiver) {
        args.remove(0);
    }
    let text = u.ui_texts.get(&TALK_TO_TEXT).cloned().unwrap_or_default();
    crate::spell_tokens::format(lua, &text, &args)
}

/// `FUN_1404dd130`: the quest as the argument `quest`. PROVISIONAL: without the properties that name its rewards
/// (`choice...`, `given...`, `FUN_1404dc7f0`).
fn quest_arg(u: &Units, quest: u32) -> Arg {
    let data = &u.quest_data;
    let title = data.texts.get(&quest).map_or("", |t| t.title.as_str());
    let mut props = vec![("cash".to_owned(), data.quests.get(&quest).map_or(0, |r| quest_cash(u, r)).to_string())];
    let contacts = u.communicator_data();
    for (kind, list) in [("giver", contacts.givers.get(&quest)), ("receiver", contacts.receivers.get(&quest))] {
        for (i, c) in list.into_iter().flatten().enumerate() {
            props.extend(u.creature_names.get(c).map(|n| (format!("{kind}{i}"), n.clone())));
        }
    }
    Arg { keys: vec!["quest".into()], props, ..Arg::text(title) }
}

/// `FUN_1404dd4c0`: the quest's objective in slot `index` as the argument `objective<index>`, which counts what it needs.
fn objective_arg(lua: &Lua, u: &Units, quest: u32, index: u32) -> Option<Arg> {
    let (id, o) = u.quest_objective(quest, index)?;
    let (needed, completed) = u.quest_objective_count(quest, index)?;
    let title = u.quest_data.texts.get(&quest).map_or("", |t| t.title.as_str());
    let mut props = vec![
        ("questname".to_owned(), title.to_owned()),
        ("needed".to_owned(), needed.to_string()),
        ("completed".to_owned(), completed.to_string()),
    ];
    // The types whose `data` it names; 8 and 18 as creatures too, though theirs is a group.
    let (key, name) = match o.kind {
        2 | 3 | 9 | 12 | 18 => ("creature", u.creature_names.get(&o.data).cloned()),
        4 | 32 | 33 => ("item", collected_name(lua, u, o.kind, o.data)),
        _ => ("", None),
    };
    props.extend(name.map(|n| (key.to_owned(), n)));
    let text = u.quest_data.objective_texts.get(&id).map_or("", String::as_str);
    Some(Arg { keys: vec![format!("objective{index}")], count: needed as i32, props, ..Arg::text(text) })
}

/// The name of what an objective of type 4, 32 or 33 collects: an item, a virtual item or a schematic's output.
fn collected_name(lua: &Lua, u: &Units, kind: u32, data: u32) -> Option<String> {
    let items = crate::item::data(lua);
    let item = |id: u32| items.items.get(&id).map(|r| items.text(r.name_text).to_owned());
    match kind {
        4 => item(data),
        32 => items.virtual_items.get(&data).map(|r| items.text(r.name_text).to_owned()),
        33 => u.tradeskill_tables().schematics.get(&data).and_then(|s| item(s.output)),
        _ => None,
    }
}

/// `FUN_140551d40`: the text of the quest's objective in slot `index`: its `localizedTextIdFull`, or with `short` its
/// `localizedTextIdShort`, formatted with a blank first argument, the player as `target`, the quest as `quest`, its
/// objectives as `objective0`.. and this one as `objective` too. Without that text, one by its type with the name of its
/// `data` as an argument that counts `count`: a short text that is missing does not fall back to the full one. The slot
/// past the objectives is the turn-in ([`completion_text`]).
pub(crate) fn objective_text(lua: &Lua, quest: u32, index: u32, short: bool) -> String {
    let Some(u) = units(lua) else { return String::new() };
    let Some((id, o)) = u.quest_objective(quest, index) else {
        if index != u.quest_objective_slots(quest) {
            return String::new();
        }
        return completion_text(lua, quest, |t| if short { &t.completed_objective_short } else { &t.completion_override });
    };
    let texts = if short { &u.quest_data.objective_short_texts } else { &u.quest_data.objective_texts };
    if let Some(text) = texts.get(&id).filter(|t| !t.is_empty()) {
        if !text.contains('$') {
            return crate::spell_tokens::format(lua, text, &[]);
        }
        let keyed = |mut a: Arg, key: &str| {
            a.keys.push(key.into());
            a
        };
        let mut args = vec![Arg::default()];
        args.extend(u.player_arg().map(|p| keyed(p, "target")));
        args.push(quest_arg(&u, quest));
        args.extend((0..u.quest_objective_slots(quest)).map_while(|i| objective_arg(lua, &u, quest, i)));
        args.extend(objective_arg(lua, &u, quest, index).map(|o| keyed(o, "objective")));
        return crate::spell_tokens::format(lua, text, &args);
    }
    let (text, name) = match o.kind {
        2 => (KILL_TEXT, u.creature_names.get(&o.data).cloned()),
        3 => (TALK_TO_TEXT, u.creature_names.get(&o.data).cloned()),
        8 | 16 => (KILL_TEXT, u.quest_data.target_group_names.get(&o.data).cloned()),
        12 => (USE_TEXT, u.creature_names.get(&o.data).cloned()),
        17 => (VISIT_TEXT, u.world_zones.get(&o.data).map(|z| z.name.clone())),
        4 | 32 | 33 => (COLLECT_TEXT, collected_name(lua, &u, o.kind, o.data)),
        34 => (COLLECT_TEXT, None),
        _ => return String::new(),
    };
    let args: Vec<Arg> = name.map(|n| Arg { count: o.count as i32, ..Arg::text(n) }).into_iter().collect();
    crate::spell_tokens::format(lua, u.ui_texts.get(&text).map_or("", String::as_str), &args)
}

/// The quest and the objective's slot (from 0) in a native's arguments, when the quest has that slot.
fn objective_of(lua: &Lua, this: &Value, idx: Option<f64>) -> Option<(u32, u32)> {
    let quest = quest_of(this)?;
    let idx = idx.filter(|i| *i >= 0.0)? as u32;
    (idx < units(lua)?.quest_objective_slots(quest)).then_some((quest, idx))
}

/// `Quest:GetVisibleObjectiveData` (`FUN_1406652e0`): [`Units::quest_visible_objectives`] as `{ nIndex, strDescription,
/// nNeeded, nCompleted, bIsReward, bIsRequired }`, 1-based; 0 for anything but a quest. The decompilation loses the
/// name of the string between `nIndex` and `nNeeded`; `strDescription` is what `QuestTracker.lua`, `QuestLog.lua` and
/// `ZoneMap.lua` read.
fn visible_objective_data(lua: &Lua, this: &Value) -> mlua::Result<Value> {
    let Some(q) = quest_of(this) else { return Ok(Value::Integer(0)) };
    let out = lua.create_table()?;
    for o in units(lua).map(|u| u.quest_visible_objectives(q)).unwrap_or_default() {
        let t = lua.create_table()?;
        t.set("nIndex", o.index)?;
        t.set("strDescription", objective_text(lua, q, o.index, false))?;
        t.set("nNeeded", o.needed)?;
        t.set("nCompleted", o.completed)?;
        t.set("bIsReward", o.is_reward)?;
        t.set("bIsRequired", o.is_required)?;
        out.raw_push(t)?;
    }
    Ok(Value::Table(out))
}

/// `Quest:GetMapRegions` (`FUN_140669350`): `{ tRegions, tIndicator, nWorldZoneId, nWorldId }` for each of
/// [`Units::quest_map_locations`], in order: the hexes and the position as `PathMission:GetMapRegions` gives them
/// (`path_episode::map_region`) and the location's `worldZoneId` and `worldId`. Empty for anything but a quest.
/// PROVISIONAL: the decompilation loses the last field's name and value; `ZoneMap.lua` reads `nWorldId` beside
/// `nWorldZoneId`.
fn map_regions(lua: &Lua, this: &Value) -> mlua::Result<Table> {
    let out = lua.create_table()?;
    let (Some(q), Some(u)) = (quest_of(this), units(lua)) else { return Ok(out) };
    let world = crate::gamelib::game_info(lua).map_or(0, |i| i.world_id.get());
    for id in u.quest_map_locations(q, world) {
        let Some(l) = u.path_data().world_locations.get(&id) else { continue };
        let Some(region) = crate::path_episode::map_region(lua, l, "tRegions")? else { continue };
        region.set("nWorldZoneId", l.zone)?;
        region.set("nWorldId", l.world)?;
        out.raw_push(region)?;
    }
    Ok(out)
}

/// The text of the quest's objective or turn-in in slot `index`, for the minimap's indicators. **PROVISIONAL**: taken
/// as `GetVisibleObjectiveData`'s; "" for one the player cannot see.
pub(crate) fn objective_name(lua: &Lua, u: &Units, quest: u32, index: u32) -> String {
    let visible = u.quest_visible_objectives(quest).iter().any(|o| o.index == index);
    if visible { objective_text(lua, quest, index, false) } else { String::new() }
}

fn inactive(lua: &Lua, quest: u32) -> Option<u32> {
    units(lua).and_then(|u| u.quest_inactive_state(quest))
}

fn row(lua: &Lua, quest: u32) -> Option<QuestRow> {
    units(lua).and_then(|u| u.quest_data.quests.get(&quest).copied())
}

/// The quest a Lua value holds, if it is a `Game.Quest`.
pub(crate) fn quest_of(v: &Value) -> Option<u32> {
    v.as_userdata().and_then(|u| u.borrow::<LuaQuest>().ok()).map(|q| q.0)
}

/// A Lua value as the client's boolean test (`nil` and `false` are false).
fn truthy(v: &Value) -> bool {
    !matches!(v, Value::Nil | Value::Boolean(false))
}

/// The character's name (`world + 0x88`), which owns the quest highlight; "" without a session.
fn character(lua: &Lua) -> String {
    crate::gamelib::game_info(lua).map(|i| i.character_name.borrow().clone()).unwrap_or_default()
}

/// A `Game.Quest`: the client pushes a pointer to the quest's record (`FUN_140663030`); here, its `Quest2` id.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LuaQuest(pub u32);

impl UserData for LuaQuest {
    fn add_methods<M: UserDataMethods<Self>>(m: &mut M) {
        // 0x14066a3e0: the same quest.
        m.add_meta_method("__eq", |_, a, b: Value| {
            Ok(b.as_userdata().and_then(|u| u.borrow::<LuaQuest>().ok()).is_some_and(|b| b.0 == a.0))
        });
        // 0x1406632c0.
        m.add_method("GetId", |_, q, ()| Ok(q.0));
        // FUN_140663320: the state (`FUN_1405fbc40`).
        m.add_method("GetState", |lua, q, ()| Ok(units(lua).map_or(0, |u| u.quest_state(q.0))));
        // FUN_140664200: whether it has a state.
        m.add_method("IsKnown", |lua, q, ()| Ok(units(lua).is_some_and(|u| u.quest_state(q.0) != 0)));
        // FUN_1406650d0: whether the state is Accepted, Achieved or Botched (1, 2, 4).
        m.add_method("IsInLog", |lua, q, ()| {
            Ok(units(lua).is_some_and(|u| matches!(u.quest_state(q.0), 1 | 2 | 4)))
        });
        // FUN_140664290 -> FUN_14054f410: whether the inactive map holds it as Ignored (7).
        m.add_method("IsIgnored", |lua, q, ()| Ok(inactive(lua, q.0) == Some(7)));
        // FUN_140664300 -> FUN_14054f3a0: whether the inactive map holds it as anything but Ignored.
        m.add_method("IsMentioned", |lua, q, ()| Ok(inactive(lua, q.0).is_some_and(|s| s != 7)));
        // FUN_140664560 -> FUN_140552fd0: whether the inactive map holds it.
        m.add_method("IsInactive", |lua, q, ()| Ok(inactive(lua, q.0).is_some()));
        // FUN_140665060 -> FUN_140552930 (`Units::quest_can_abandon`).
        m.add_method("CanAbandon", |lua, q, ()| Ok(units(lua).is_some_and(|u| u.quest_can_abandon(q.0))));
        // FUN_140665210: nothing for anything but a `Game.Quest` (`FUN_140056ab0(L, 1, "Game.Quest")`); else 0x035A
        // with the quest's ID when `FUN_140552930` holds. No results.
        m.add_function("Abandon", |lua, this: Value| {
            if let (Some(q), Some(u)) = (quest_of(&this), units(lua)) {
                u.abandon_quest(q);
            }
            Ok(())
        });
        // FUN_140664370 -> FUN_14054f480: whether its active entry is tracked.
        m.add_method("IsTracked", |lua, q, ()| Ok(units(lua).is_some_and(|u| u.quest_tracked(q.0))));
        // FUN_14066a250: `Quest2.flags` bit 0x800000.
        m.add_method("ShouldHideFromQuestLog", |lua, q, ()| {
            Ok(row(lua, q.0).is_some_and(|r| r.flags & QUEST_HIDE_FROM_LOG != 0))
        });
        // FUN_140665b00: `conLevel`.
        m.add_method("GetConLevel", |lua, q, ()| Ok(row(lua, q.0).map_or(0, |r| r.con_level)));
        // FUN_140665be0: the level differential of the player's level against `conLevel` (`Units::colored_difficulty`);
        // nil without a player or for anything but a quest.
        m.add_function("GetColoredDifficulty", |lua, this: Value| {
            let (Some(q), Some(u)) = (quest_of(&this), units(lua)) else { return Ok(None) };
            Ok(u.colored_difficulty(u.quest_data.quests.get(&q).map_or(0, |r| r.con_level)))
        });
        // FUN_140667ea0: whether `maxTimeAllowedMS` (`+0x120`) is set; false for anything but a quest.
        m.add_function("IsQuestTimed", |lua, this: Value| {
            Ok(quest_of(&this).and_then(|q| row(lua, q)).is_some_and(|r| r.max_time != 0))
        });
        m.add_function("GetVisibleObjectiveData", |lua, this: Value| visible_objective_data(lua, &this));
        m.add_function("GetMapRegions", |lua, this: Value| map_regions(lua, &this));
        // FUN_1406691b0: whether objective `idx` (from 0) shows a progress bar: it needs two or more
        // (`FUN_140551840`) and does not have flag 0x400. False for the turn-in and anything out of range.
        m.add_function("DisplayObjectiveProgressBar", |lua, (this, idx): (Value, Option<f64>)| {
            let (Some(q), Some(u), Some(idx)) = (quest_of(&this), units(lua), idx.filter(|i| *i >= 0.0)) else {
                return Ok(false);
            };
            Ok(u.quest_objective(q, idx as u32).is_some_and(|(_, o)| o.needed() >= 2 && o.flags & 0x400 == 0))
        });
        // FUN_1406689f0: objective `idx`'s short text; "" out of range, the turn-in's slot included.
        m.add_function("GetObjectiveShortDescription", |lua, (this, idx): (Value, Option<f64>)| {
            Ok(objective_of(lua, &this, idx).map_or_else(String::new, |(q, i)| objective_text(lua, q, i, true)))
        });
        // FUN_140667f70: whether objective `idx` has a time limit (`maxTimeAllowedMS`).
        m.add_function("IsObjectiveTimed", |lua, (this, idx): (Value, Option<f64>)| {
            let timed = |(q, i)| units(lua).and_then(|u| u.quest_objective(q, i)).is_some_and(|(_, o)| o.max_time != 0);
            Ok(objective_of(lua, &this, idx).is_some_and(timed))
        });
        // FUN_140668040 / FUN_140667f00: the milliseconds left of an objective's or the quest's; the first gives 0 for
        // anything but a quest's objective, the second nil for anything but a quest.
        m.add_function("GetObjectiveTimeRemaining", |lua, (this, idx): (Value, Option<f64>)| {
            let left = |(q, i)| units(lua).map_or(0, |u| u.quest_objective_time_left(q, i));
            Ok(objective_of(lua, &this, idx).map_or(0, left))
        });
        m.add_function("GetQuestTimeRemaining", |lua, this: Value| {
            Ok(quest_of(&this).map(|q| units(lua).map_or(0, |u| u.quest_time_left(q))))
        });
        // FUN_14066a040: how far the player is from where the quest leads (`Units::quest_location`), and the largest
        // float when that is nowhere or in another world.
        m.add_function("GetDistance", |lua, this: Value| {
            let far = || units(lua)?.quest_distance(quest_of(&this)?);
            Ok(f64::from(far().unwrap_or(f32::MAX)))
        });
        // FUN_140665b70: `preq_level`.
        m.add_method("GetMinLevel", |lua, q, ()| Ok(row(lua, q.0).map_or(0, |r| r.min_level)));
        // FUN_1406682f0 / FUN_140668360: `type` and `quest2SubTypeId`.
        m.add_method("GetType", |lua, q, ()| Ok(row(lua, q.0).map_or(0, |r| r.kind)));
        m.add_method("GetSubType", |lua, q, ()| Ok(row(lua, q.0).map_or(0, |r| r.sub_type)));
        // FUN_140669fe0: `questRepeatPeriodEnum`.
        m.add_method("GetRepeatPeriod", |lua, q, ()| Ok(row(lua, q.0).map_or(0, |r| r.repeat_period)));
        // FUN_140669ea0: `Quest2.flags` bit 0x80000. FUN_14066a200 / FUN_140669f40: `type` 3 / 6.
        m.add_method("IsContract", |lua, q, ()| Ok(row(lua, q.0).is_some_and(|r| r.flags & 0x8_0000 != 0)));
        m.add_method("IsPvPQuest", |lua, q, ()| Ok(row(lua, q.0).is_some_and(|r| r.kind == QUEST_TYPE_PVP)));
        m.add_method("IsBreadcrumb", |lua, q, ()| Ok(row(lua, q.0).is_some_and(|r| r.kind == QUEST_TYPE_BREADCRUMB)));
        // FUN_140663eb0: [`Units::quest_contact`] as `{idUnit, strName, strSprite}` (`idUnit` is the creature's id),
        // nil for none.
        m.add_method("GetContactInfo", |lua, q, ()| {
            let Some(u) = units(lua) else { return Ok(None) };
            let Some((creature, sprite)) = u.quest_contact(q.0) else { return Ok(None) };
            let t = lua.create_table()?;
            t.set("idUnit", creature)?;
            t.set("strName", u.creature_names.get(&creature).map_or("", String::as_str))?;
            t.set("strSprite", sprite)?;
            Ok(Some(t))
        });
        // FUN_1406644b0: false for anything but a quest; else tracked, highlighted and owned by this character.
        m.add_function("IsActiveQuest", |lua, this: Value| {
            let Some(q) = quest_of(&this) else { return Ok(false) };
            let name = character(lua);
            Ok(units(lua).is_some_and(|u| u.is_active_quest(q, &name)))
        });
        // FUN_1406646c0 / FUN_140664ad0 / FUN_140664c70 / FUN_140664d80: no results; nothing for anything but a
        // quest. Argument 2 is tested for truth (`SetTracked` tracks unless it is nil or false).
        m.add_function("SetActiveQuest", |lua, (this, active): (Value, Value)| {
            if let (Some(q), Some(u)) = (quest_of(&this), units(lua)) {
                u.set_active_quest(q, truthy(&active), &character(lua));
            }
            Ok(())
        });
        m.add_function("ToggleActiveQuest", |lua, this: Value| {
            if let (Some(q), Some(u)) = (quest_of(&this), units(lua)) {
                u.toggle_active_quest(q, &character(lua));
            }
            Ok(())
        });
        m.add_function("SetTracked", |lua, (this, tracked): (Value, Value)| {
            if let (Some(q), Some(u)) = (quest_of(&this), units(lua)) {
                u.set_tracked(q, truthy(&tracked), &character(lua));
            }
            Ok(())
        });
        m.add_function("ToggleTracked", |lua, this: Value| {
            if let (Some(q), Some(u)) = (quest_of(&this), units(lua)) {
                u.toggle_tracked(q);
            }
            Ok(())
        });
        // FUN_1406643e0: false for anything but a quest; else whether an `ItemImbuement.tbl` row names it.
        m.add_function("IsImbuementQuest", |lua, this: Value| {
            Ok(quest_of(&this).is_some_and(|q| units(lua).is_some_and(|u| u.is_imbuement_quest(q))))
        });
        // FUN_1406645d0 / FUN_140664620 / FUN_140669f90: `Quest2.flags` bits 0x8, 0x10000 and 0x200000; false for
        // anything but a quest.
        for (name, flag) in [
            ("IsCommunicatorReceived", 0x8),
            ("IsCommunicatorReceivedFromRec", 0x1_0000),
            ("IgnoreProximityFilter", 0x20_0000),
        ] {
            m.add_function(name, move |lua, this: Value| {
                Ok(quest_of(&this).and_then(|q| row(lua, q)).is_some_and(|r| r.flags & flag != 0))
            });
        }
        // FUN_140664ea0: no results.
        m.add_function("ToggleIgnored", |lua, this: Value| {
            if let (Some(q), Some(u)) = (quest_of(&this), units(lua)) {
                u.toggle_quest_ignored(q);
            }
            Ok(())
        });
        // FUN_140668c10: false for the turn-in and anything out of range.
        m.add_function("CanCompleteObjective", |lua, (this, idx): (Value, Option<f64>)| {
            let (Some(q), Some(u), Some(idx)) = (quest_of(&this), units(lua), idx.filter(|i| *i >= 0.0)) else {
                return Ok(false);
            };
            Ok(u.quest_objective_unlocked(q, idx as u32))
        });
        // FUN_140668e00: without an objective, or with a negative one, where the quest leads. No results.
        m.add_function("ShowHintArrow", |lua, (this, idx): (Value, Option<f64>)| {
            if let (Some(q), Some(u)) = (quest_of(&this), units(lua)) {
                crate::ui_event::fire_now(lua, &u, || u.show_quest_hint_arrow(q, idx.filter(|i| *i >= 0.0).map(|i| i as u32)));
            }
            Ok(())
        });
        // FUN_140668520: 0x045F with the quest, whether or not it can be shared. FUN_1406683d0 / FUN_140668420: 0x045E,
        // which leaves the quest 0. No results.
        m.add_function("Share", |lua, this: Value| {
            if let (Some(q), Some(u)) = (quest_of(&this), units(lua)) {
                u.push_request(ClientRequest::QuestShare(QuestShare { quest_id: q as u16 }));
            }
            Ok(())
        });
        for (name, accept) in [("AcceptShare", true), ("RejectShare", false)] {
            m.add_function(name, move |lua, this: Value| {
                if let (Some(_), Some(u)) = (quest_of(&this), units(lua)) {
                    u.push_request(ClientRequest::QuestShareResponse(QuestShareResponse { quest_id: 0, accept }));
                }
                Ok(())
            });
        }
        // FUN_140669290: "<Q%x>" with the id; nil for anything but a quest.
        m.add_function("GetChatLinkString", |_, this: Value| Ok(quest_of(&this).map(|q| format!("<Q{q:x}>"))));
        for &(name, addr) in QUEST_NOT_BUILT {
            m.add_function(name, move |_, _: MultiValue| -> mlua::Result<()> {
                Err(mlua::Error::runtime(format!("Quest:{name} is not implemented (client FUN_{addr:x})")))
            });
        }
        // FUN_140663470: "$1n$2n$3n" with text 0xb8529 ("[PvP] ") for a quest of `type` 3, then the title.
        m.add_method("GetTitle", |lua, q, ()| {
            let Some(u) = units(lua) else { return Ok(String::new()) };
            let data = &u.quest_data;
            let title = data.texts.get(&q.0).map(|t| t.title.as_str()).unwrap_or_default();
            let pvp = data.quests.get(&q.0).is_some_and(|r| r.kind == QUEST_TYPE_PVP);
            Ok(if pvp { format!("{}{title}", data.pvp_prefix) } else { title.to_owned() })
        });
        // FUN_1406636b0 / FUN_140663840 -> FUN_14054f9e0: the `localizedTextIdText` and
        // `localizedTextIdCompletedSummary` texts.
        m.add_method("GetSummary", |lua, q, ()| Ok(summary(lua, q.0, |t| &t.summary)));
        m.add_method("GetCompletedSummary", |lua, q, ()| Ok(summary(lua, q.0, |t| &t.completed_summary)));
        // FUN_1406639f0 -> FUN_140550680: with an active entry or Completed, the `MoreInfoSay` / `MoreInfoText`
        // pairs in order as `{strSay, strResponse}`, up to the first pair with either text empty; else `{}`. The
        // quest's first giver is `self`.
        m.add_method("GetMoreInfoText", |lua, q, ()| {
            let t = lua.create_table()?;
            let Some(u) = units(lua) else { return Ok(t) };
            if !u.quest_active(q.0) && u.quest_state(q.0) != 3 {
                return Ok(t);
            }
            let Some(texts) = u.quest_data.texts.get(&q.0) else { return Ok(t) };
            let giver = u.first_contact(q.0, false);
            for (say, response) in &texts.more_info {
                let [say, response] = [say, response].map(|s| quest_text(lua, &u, s, giver));
                if say.is_empty() || response.is_empty() {
                    break;
                }
                let e = lua.create_table()?;
                e.set("strSay", say)?;
                e.set("strResponse", response)?;
                t.raw_push(e)?;
            }
            Ok(t)
        });
        // FUN_140663db0 / FUN_140663cb0 -> FUN_140550860: the `localizedTextIdCompletionOverride` /
        // `localizedTextIdCompletedObjectiveShort` text, or "Talk to" the quest's receiver.
        m.add_method("GetCompletionObjectiveText", |lua, q, ()| Ok(completion_text(lua, q.0, |t| &t.completion_override)));
        m.add_method("GetCompletionObjectiveShortText", |lua, q, ()| {
            Ok(completion_text(lua, q.0, |t| &t.completed_objective_short))
        });
        // FUN_140668e70: the first of its episodes, nothing without one.
        m.add_method("GetEpisode", |lua, q, ()| {
            Ok(units(lua).and_then(|u| u.quest_episode(q.0)).map(crate::quest_log::LuaEpisode))
        });
        // FUN_140668ed0: argument 1 as an episode ID (a numeric string converts, else 0).
        m.add_method("IsOptionalForEpisode", |lua, q, episode: Value| {
            let episode = crate::quest_log::number_arg(&episode);
            Ok(units(lua).is_some_and(|u| u.quest_optional_for(q.0, episode)))
        });
        m.add_method("GetRewardData", |lua, q, ()| reward_data(lua, q.0));
        // FUN_140668470: in a primary group (`world + 0x6c50`), `questShareEnum` set and the state Accepted,
        // Achieved or Completed (1..3).
        m.add_method("CanShare", |lua, q, ()| {
            let Some(u) = units(lua) else { return Ok(false) };
            let shareable = u.quest_data.quests.get(&q.0).is_some_and(|r| r.share != 0);
            Ok(u.groups().primary.is_some() && shareable && matches!(u.quest_state(q.0), 1..=3))
        });
        // FUN_140668cc0: argument 2, when given and not negative, is the objective's slot (see `Units::quest_spell`);
        // the spell as a `Game.Spell`, nil for none.
        m.add_method("GetSpell", |lua, q, objective: Value| {
            let objective = match objective {
                Value::Nil => None,
                v => Some(crate::quest_log::number_arg(&v) as i32).filter(|&i| i >= 0).map(|i| i as u32),
            };
            let spell = units(lua).map_or(0, |u| u.quest_spell(q.0, objective));
            Ok((spell != 0).then_some(crate::buff::LuaSpell(spell)))
        });
        // FUN_140665a90 -> FUN_1405534b0.
        m.add_method("CalcRewardXP", |lua, q, ()| Ok(units(lua).map_or(0, |u| u.quest_reward_xp(q.0))));
        // FUN_140668ff0: `questCategoryId` (1 for 0) looked up in the manager's categories (`FUN_1405a9420`).
        m.add_method("GetCategory", |lua, q, ()| {
            let Some(u) = units(lua) else { return Ok(None) };
            let category = match u.quest_data.quests.get(&q.0).map_or(0, |r| r.category) {
                0 => 1,
                c => c,
            };
            Ok(u.quest_data.categories.contains_key(&category).then_some(crate::quest_log::LuaQuestCategory(category)))
        });
    }
}

/// `GameFormula` row 0x212: `datafloat0` is the exponent of the quests' cash curve (`FUN_1405542b0`).
const CASH_FORMULA: u32 = 0x212;
/// `Quest2Reward.flags` 0x1: one of the rewards to choose from.
const REWARD_CHOICE: u32 = 0x1;
/// `Quest2Reward.flags` 0x2: offered whatever the player's class and race.
const REWARD_ANYONE: u32 = 0x2;

/// The quest's money reward (`FUN_140665c80` around `FUN_1405542b0`): `reward_cashOverride` when positive, else
/// `pow(conLevel, GameFormula[0x212].datafloat0) * Quest2Difficulty.cashRewardMultiplier + 0.5`, truncated; the
/// override as it is when the difficulty has no row.
pub fn quest_cash(units: &crate::unit::Units, quest: &QuestRow) -> i64 {
    let over = quest.cash_override as i32;
    if over > 0 {
        return over.into();
    }
    match units.quest_data.difficulties.get(&quest.difficulty) {
        Some(d) => {
            let exponent = units.formulas().float(CASH_FORMULA, 0, 0.0);
            ((quest.con_level as f32).powf(exponent) * d.cash + 0.5) as i64
        }
        None => over.into(),
    }
}

/// `FUN_140551c60`: whether a reward is offered to the player. Rewards that are not choices, choices flagged 0x2 and
/// choices that are not items are; an item is when it exists and its `classRequired` / `raceRequired` masks are 0
/// or hold the player's class / race. PROVISIONAL: the client first checks the item category's proficiency against
/// the player's (world `+0x1b40`, from 0x025E); that mask is not kept, so every item passes it.
fn reward_offered(lua: &Lua, units: &crate::unit::Units, r: &QuestRewardRow) -> bool {
    if r.flags & REWARD_CHOICE == 0 || r.flags & REWARD_ANYONE != 0 || r.kind != 1 {
        return true;
    }
    let items = crate::item::data(lua);
    let Some(def) = items.items.get(&r.object) else { return false };
    let player = units.player().and_then(|p| units.get(p));
    let (class, race) = player.map_or((0, 0), |p| (p.class_id, p.race));
    let has = |mask: u32, id: u32| mask == 0 || ((1..=32).contains(&id) && mask & (1 << (id - 1)) != 0);
    has(def.class_required, class) && has(def.race_required, race)
}

/// `Quest:GetRewardData` (`FUN_140665c80`): `{arRewardChoices, arFixedRewards}`.
///
/// `FUN_140551ac0` splits the quest's `Quest2Reward` rows: the choices (flag 0x1) the player is offered
/// ([`reward_offered`]), or the first choice when there were some and none is, and the rest. Each entry is
/// `{idReward, eType}` and by type: 1 `itemReward` (the item, when it exists) and `nAmount`; 2 `strFactionName` and
/// `nAmount` (a choice whose faction has no row is left out); 3 `eCurrencyType` (when under 15, fixed only) and
/// `nAmount`; 7 `eAccountCurrencyType` (when under 19, fixed only) and `nAmount`; otherwise `idObject` and `nAmount`.
/// The fixed list starts with the money (`{idReward = 0, eType = 3, eCurrencyType = 1, nAmount}`, see
/// [`quest_cash`], left out when 0), and ends with the fixed reputation rows summed by faction in faction order,
/// `{idObject, strFactionName, eType = 2, nAmount}`, for factions with a row and without flag 0x1.
///
/// PROVISIONAL, as the client does without the data: types 4 and 5 (tradeskill XP and tradeskills) need the
/// tradeskill manager's entry (`DAT_140c65b90 + 0x10`, `FUN_1405be150`), and 8 / 9 (unlocks) the unlock table at
/// `DAT_140c65910`. Neither is kept, so those rewards are left out. Type 10 is moved to a bonus list, as are the
/// zone's bonus account currencies (`FUN_140667790`) and the quest's own reputation (`faction2IdRewardReputation00`
/// / `01`, through the player's faction object at `+0x118`), none of which is built.
fn reward_data(lua: &Lua, quest: u32) -> mlua::Result<Table> {
    let out = lua.create_table()?;
    let choices = lua.create_table()?;
    let fixed = lua.create_table()?;
    out.set("arRewardChoices", choices.clone())?;
    out.set("arFixedRewards", fixed.clone())?;
    let Some(u) = units(lua) else { return Ok(out) };
    let data = &u.quest_data;
    let Some(row) = data.quests.get(&quest) else { return Ok(out) };
    let rows = data.rewards.get(&quest).map(Vec::as_slice).unwrap_or_default();
    let mut offered: Vec<&QuestRewardRow> =
        rows.iter().filter(|r| r.flags & REWARD_CHOICE != 0 && reward_offered(lua, &u, r)).collect();
    if offered.is_empty() {
        offered.extend(rows.iter().find(|r| r.flags & REWARD_CHOICE != 0));
    }
    let items = crate::item::data(lua);
    let entry = |r: &QuestRewardRow, is_choice: bool| -> mlua::Result<Option<Table>> {
        let e = lua.create_table()?;
        e.set("idReward", r.id)?;
        e.set("eType", r.kind)?;
        match r.kind {
            1 => {
                if items.items.contains_key(&r.object) {
                    e.set("itemReward", crate::item::LuaItem::Data(r.object))?;
                }
            }
            2 => match data.factions.get(&r.object) {
                Some(f) => e.set("strFactionName", f.name.as_str())?,
                None => return Ok(None),
            },
            _ => e.set("idObject", r.object)?,
        }
        match r.kind {
            4 | 5 | 8 | 9 | 10 => return Ok(None),
            3 if !is_choice && r.object < 15 => e.set("eCurrencyType", r.object)?,
            7 if !is_choice && r.object < 19 => e.set("eAccountCurrencyType", r.object)?,
            _ => {}
        }
        e.set("nAmount", r.amount)?;
        Ok(Some(e))
    };
    for r in offered {
        if let Some(e) = entry(r, true)? {
            choices.raw_push(e)?;
        }
    }
    let cash = quest_cash(&u, row);
    if cash != 0 {
        let e = lua.create_table()?;
        e.set("idReward", 0)?;
        e.set("eType", 3)?;
        e.set("eCurrencyType", 1)?;
        e.set("nAmount", cash)?;
        fixed.raw_push(e)?;
    }
    let mut reputation = std::collections::BTreeMap::<u32, u32>::new();
    for r in rows.iter().filter(|r| r.flags & REWARD_CHOICE == 0) {
        if r.kind == 2 {
            *reputation.entry(r.object).or_default() += r.amount;
        } else if let Some(e) = entry(r, false)? {
            fixed.raw_push(e)?;
        }
    }
    for (faction, amount) in reputation {
        let Some(f) = data.factions.get(&faction).filter(|f| f.flags & 1 == 0) else { continue };
        let e = lua.create_table()?;
        e.set("idObject", faction)?;
        e.set("strFactionName", f.name.as_str())?;
        e.set("eType", 2)?;
        e.set("nAmount", amount)?;
        fixed.raw_push(e)?;
    }
    Ok(out)
}

/// The `Game.Quest` methods the client registers (table `0x140c5b8c0`) that are not built here.
const QUEST_NOT_BUILT: &[(&str, u64)] = &[
    ("GetGroup", 0x1406633a0),
    ("GetIntroductionText", 0x140663930),
    ("IsMoreInfoNonSequential", 0x140663c50),
    ("IsAbleToAdvanceInRaid", 0x140664670),
    ("GetTrackBlinkTime", 0x140664f30),
    ("PulseTrackBlinkTime", 0x140664fb0),
    ("IsSelectedInLog", 0x140665170),
    ("GetObjectiveCount", 0x140665270),
    ("GetObjectiveDescription", 0x140668890),
    ("GetObjectiveNeeded", 0x1406687a0),
    ("GetObjectiveCompleted", 0x140665900),
    ("ObjectiveIsReward", 0x1406659f0),
    ("ObjectiveIsVisible", 0x140668b50),
    ("GetQuestItemCount", 0x140668570),
    ("GetQuestItemData", 0x140668600),
    ("SetSelectedInLog", 0x1406681b0),
    ("IsPathQuest", 0x140668200),
    ("GetPathQuestType", 0x140668270),
    ("GetObjectiveMaxTime", 0x1406680f0),
    ("GetTradeskillSchematicsRequired", 0x140669050),
    ("GetZoneId", 0x140669e30),
    ("IsOnlyAdvanceInPvp", 0x140669ef0),
];

/// `Quest`.
#[derive(Default)]
pub struct QuestLib;

impl ApiModule for QuestLib {
    fn name(&self) -> &'static str {
        "Quest"
    }

    /// `Quest` is among the libraries `FUN_14050b520` puts in `package.preload`.
    fn preload(&self) -> bool {
        true
    }

    fn build(&self, lua: &Lua) -> mlua::Result<Table> {
        let t = lua.create_table()?;
        // FUN_14066a2a0: true for a userdata whose metatable is the registry's `Game.Quest`, false otherwise.
        t.set(
            "is",
            lua.create_function(|_, v: Value| Ok(v.as_userdata().is_some_and(|u| u.is::<LuaQuest>())))?,
        )?;
        // FUN_140664840: nil without an active quest (`DAT_140c65c38`), else the quest, or nothing when the
        // client has no record for its id.
        t.set(
            "GetActiveQuest",
            lua.create_function(|lua, _: MultiValue| {
                let Some(u) = units(lua) else { return Ok(MultiValue::from_vec(vec![Value::Nil])) };
                let q = u.active_quest();
                if q == 0 {
                    return Ok(MultiValue::from_vec(vec![Value::Nil]));
                }
                if !u.quest_data.quests.contains_key(&q) {
                    return Ok(MultiValue::new());
                }
                Ok(MultiValue::from_vec(vec![Value::UserData(lua.create_userdata(LuaQuest(q))?)]))
            })?,
        )?;
        // FUN_140664880: `GetCallbackList(bShowAll)`, a list of the quests in the communicator's callback map
        // ([`Units::quest_callbacks`]); without `bShowAll` only those whose `conLevel` is at most 10 below the player's
        // level. The addons also call it as a method, whose first argument is then the library: true.
        t.set(
            "GetCallbackList",
            lua.create_function(|lua, all: Value| {
                let out = lua.create_table()?;
                let Some(u) = units(lua) else { return Ok(out) };
                let player = u.player().and_then(|p| u.get(p));
                let level = player.map(|p| if p.scaled_level != 0 { p.scaled_level } else { p.level });
                let least = level.filter(|_| !truthy(&all)).map_or(0, |l| i64::from(l) - 10);
                for q in u.quest_callbacks() {
                    if u.quest_data.quests.get(&q).is_some_and(|r| i64::from(r.con_level) >= least) {
                        out.raw_push(LuaQuest(q))?;
                    }
                }
                Ok(out)
            })?,
        )?;
        crate::catalog::set_library_constants(lua, &t, "Quest")?;
        Ok(t)
    }
}
