//! The local player's reputations: `GameLib.GetReputationLevels`, `GameLib.GetReputationInfo` and the reputation
//! messages.
//!
//! The world keeps the player's reputation per `Faction2` id (`world + 0x1b90`) and the list `GetReputationInfo`
//! shows (`world + 0x1bd0`, both trees by id). At 0x019B (`FUN_1403b5ad0`) the player's base faction object
//! (`unit + 0x110`) becomes the world's (`world + 0x1bf0`) and gets the reputation callback `FUN_1403cac00`: the
//! override map `world + 0x1bb0`, then the reputations. The overrides are written only by `FUN_1403cb6e0` /
//! `FUN_1403cb770`, referenced from a data table (`0x140e01d7c`) and nowhere else, so they are taken to be a debug
//! command's and stay empty here (**PROVISIONAL**). With the callback the faction object's level and standing
//! ([`openstar_rules::faction`]) ask the reputations first. 0x019B then rebuilds the list for every `Faction2` row
//! (`FUN_1403cacd0`).
//!
//! Rebuilding one faction (`FUN_1403cada0`): nothing for a missing row or one with flag 0x1. Else its entry leaves
//! the list and, when the player's faction object's level toward it ([`openstar_rules::Factions::level_with`]) is
//! above 4, comes back with the standing (vtable `+0x20`) for a row with flag 0x4, else with the reputation, if the
//! callback knows the faction.
//!
//! - 0x025E CharacterInitialize's reputation block (`FUN_1400ab910` -> `FUN_1403cab70`): with no player (`world +
//!   0x78`) nothing; else each `{faction, value}` pair sets the reputation and rebuilds the faction.
//! - 0x01A5 ReputationChange (`FUN_1403cae70`): see [`Units::reputation_change`].
//!
//! `GetReputationInfo` (`FUN_1406fe110`): nil with no world; else, for each listed faction the faction manager
//! knows (`FUN_140717160`), in id order, `{ strName, nOrder, strParent, nParentOrder, bIsLabel, bIgnoresBonuses,
//! artFactionEntry, nLevel, nCurrent }`: the row's `localizedTextIdName` and `orderIndex`, its linked parent's name
//! and `orderIndex` ("" and 0 without one), flags 0x2 and 0x10, the `Game.GalacticArchiveArticle` of its
//! `archiveArticleId` when the archive's definitions (`DAT_140c65998 + 0x10`) have it, and for a row that is not a
//! label the level less 4 (1 Neutral .. 6 Beloved, the index into `GetReputationLevels`) and the value truncated.

use mlua::{Lua, Table, Value};
use openstar_rules::faction::{boundary_warning, reputation_level};
use openstar_wire::ReputationChange;

use crate::galactic_archive::LuaArchiveArticle;
use crate::ui_event::EventArg;
use crate::unit::{units, Units};

pub use openstar_rules::faction::level_threshold;

/// `FUN_140616130`: the name text of each level, 0 (Reviled) to 10 (Beloved).
pub const REPUTATION_LEVEL_TEXTS: [u32; 11] = [
    0x3039, 0x303a, 0x303b, 0x303c, 0x303d, 0x303e, 0x303f, 0x3040, 0x3041, 0x3042, 0x3043,
];

/// The floater text `FactionFloater` passes ("$1n $2n ($3n)": the variables `faction`, `delta` and `total`).
pub const FACTION_FLOATER_TEXT: u32 = 0x2fff0;

/// The levels `GetReputationLevels` lists: Neutral to Beloved.
const LISTED_LEVELS: std::ops::RangeInclusive<u32> = 5..=10;

/// `Faction2.flags`.
const FLAG_HIDDEN: u32 = 0x1;
const FLAG_LABEL: u32 = 0x2;
const FLAG_STANDING: u32 = 0x4;
const FLAG_IGNORES_BONUSES: u32 = 0x10;

impl Units {
    /// The player's reputation with `faction` as the callback `FUN_1403cac00` gives it (the overrides are not
    /// kept, module docs).
    pub fn reputation(&self, faction: u32) -> Option<f32> {
        self.reputations.borrow().get(&faction).copied()
    }

    /// The listed reputations (`world + 0x1bd0`) by `Faction2` id.
    pub fn reputation_list(&self) -> Vec<(u32, f32)> {
        self.reputation_list.borrow().iter().map(|(&f, &v)| (f, v)).collect()
    }

    /// The world's faction object (`world + 0x1bf0`): the player's base faction, when the faction manager has it.
    pub(crate) fn player_faction_object(&self) -> Option<u32> {
        let faction = self.player().and_then(|p| self.get(p)).map(|u| u.initial_faction)?;
        self.factions.as_ref().is_some_and(|f| f.has(faction)).then_some(faction)
    }

    /// Vtable `+0x28` of the world's faction object toward `faction`, with the reputation callback.
    pub(crate) fn player_level_toward(&self, own: u32, faction: u32) -> u32 {
        let Some(f) = self.factions.as_ref() else { return 5 };
        f.level_with(own, faction, &|id| self.reputation(id))
    }

    /// Vtable `+0x20` of the world's faction object (`FUN_140787690`): its standing with `faction`.
    pub(crate) fn player_standing(&self, own: u32, faction: u32) -> f32 {
        let Some(f) = self.factions.as_ref() else { return 0.0 };
        f.standing_with(own, faction, &|id| self.reputation(id))
    }

    /// `FUN_1403cada0`: rebuilds `faction`'s entry in the list.
    fn rebuild_reputation(&self, faction: u32) {
        let Some(row) = self.quest_data.factions.get(&faction) else { return };
        if row.flags & FLAG_HIDDEN != 0 {
            return;
        }
        self.reputation_list.borrow_mut().remove(&faction);
        let Some(own) = self.player_faction_object() else { return };
        if self.player_level_toward(own, faction) <= 4 {
            return;
        }
        let value = if row.flags & FLAG_STANDING != 0 {
            Some(self.player_standing(own, faction))
        } else {
            self.reputation(faction)
        };
        if let Some(v) = value {
            self.reputation_list.borrow_mut().insert(faction, v);
        }
    }

    /// `FUN_1403cacd0` (0x019B): rebuilds every `Faction2` row's entry.
    pub(crate) fn rebuild_reputations(&self) {
        let ids: Vec<u32> = self.quest_data.factions.keys().copied().collect();
        for id in ids {
            self.rebuild_reputation(id);
        }
    }

    /// `FUN_1403cab70`: 0x025E's reputations, as `{14-bit faction, f32 bits}` pairs.
    pub(crate) fn load_reputations(&self, pairs: &[openstar_wire::IdValue32]) {
        if self.player().is_none() {
            return;
        }
        for p in pairs {
            let faction = u32::from(p.id);
            self.reputations.borrow_mut().insert(faction, f32::from_bits(p.value));
            self.rebuild_reputation(faction);
        }
    }

    /// 0x01A5 ReputationChange (`FUN_1403cae70`). Nothing with no player, for the player's own faction (vtable
    /// `+0x18` of `unit + 0x110`, 0 without one) or for a delta of 0. The new value is the kept reputation plus
    /// the delta, or, for a faction not kept yet, the faction object's standing plus the delta. Unless the row is
    /// missing, has flag 0x1 or no name, or the value's integer part is unchanged:
    /// - `FactionFloater(unitPlayer, strMessage, nDelta, strFaction, idFaction)`: text 0x2fff0 with `faction` (the
    ///   name), `delta` (`%.1g` below 1 in size, else `%.0f`) and `total` (`%d` of the new value); `nDelta` the
    ///   delta truncated;
    /// - on a level change `ReputationLevel(strLevel, strFaction)` with the new level's name; else, for a gain that
    ///   crosses the level's boundary warning ([`boundary_warning`]), `ReputationBoundryWarning(strLevel,
    ///   strFaction)` with the next level's name;
    /// - the faction's list entry is rebuilt and `ReputationChanged(strFaction, nTotal, fDelta)` fires. The client
    ///   reads `nTotal` from the tree node it found before the change, which for a new faction is the tree's head
    ///   (**PROVISIONAL**: the new value is given);
    /// - achievement/tutorial trigger 0xc4 (`FUN_140437a10`), not built.
    ///
    /// Then (also after the row checks fail) the communicator's reputation scan (`FUN_14043b4e0` on
    /// `DAT_140c7ccf0`): the rows of the faction whose `reputationMin` was above the old value (`0x14043db00`).
    pub(crate) fn reputation_change(&self, m: &ReputationChange) {
        let Some(player) = self.player() else { return };
        let faction = u32::from(m.faction_id);
        let own = self.get(player).map_or(0, |u| u.initial_faction);
        let own = if self.factions.as_ref().is_some_and(|f| f.has(own)) { own } else { 0 };
        if faction == own || m.delta == 0.0 {
            return;
        }
        let kept = self.reputation(faction);
        let old = kept.unwrap_or_else(|| if own == 0 { 0.0 } else { self.player_standing(own, faction) });
        let new = old + m.delta;
        self.reputations.borrow_mut().insert(faction, new);
        let row = self.quest_data.factions.get(&faction).cloned();
        let shown = row.as_ref().filter(|r| r.flags & FLAG_HIDDEN == 0 && r.name_id != 0);
        if let Some(row) = shown.filter(|_| new as i32 != old as i32) {
            let name = row.name.clone();
            let delta = if m.delta.abs() < 1.0 { format_g1(m.delta) } else { format!("{:.0}", m.delta) };
            let format = self.ui_texts.get(&FACTION_FLOATER_TEXT).cloned().unwrap_or_default();
            // The text ("$1n $2n ($3n)") takes the variables in the order they are added.
            let message = crate::weasel::format_texts(&format, &[name.clone(), delta, (new as i32).to_string()]);
            self.fire(
                "FactionFloater",
                vec![
                    EventArg::Unit(player),
                    EventArg::Str(message),
                    EventArg::Int(m.delta as i32 as i64),
                    EventArg::Str(name.clone()),
                    EventArg::Int(faction.into()),
                ],
            );
            let (new_level, old_level) = (reputation_level(new), reputation_level(old));
            let level_name = |level: u32| {
                let id = REPUTATION_LEVEL_TEXTS.get(level as usize).copied().unwrap_or(0);
                self.ui_texts.get(&id).cloned().unwrap_or_default()
            };
            if new_level != old_level {
                self.fire("ReputationLevel", vec![EventArg::Str(level_name(new_level)), EventArg::Str(name.clone())]);
            } else if m.delta > 0.0 {
                let b = boundary_warning(new_level);
                if old < b && b <= new {
                    let args = vec![EventArg::Str(level_name(new_level + 1)), EventArg::Str(name.clone())];
                    self.fire("ReputationBoundryWarning", args);
                }
            }
            self.rebuild_reputation(faction);
            let total = EventArg::Int(new as i32 as i64);
            self.fire("ReputationChanged", vec![EventArg::Str(name), total, EventArg::Float(m.delta.into())]);
        }
        self.communicator_reputation_changed(faction, old);
    }
}

/// `%.1g` as the C runtime writes it, for a value below 1 in size: one significant digit.
fn format_g1(v: f32) -> String {
    let v = f64::from(v);
    if v == 0.0 {
        return "0".into();
    }
    let exp = v.abs().log10().floor() as i32;
    let rounded = (v / 10f64.powi(exp)).round_ties_even();
    // A value that rounds up to the next power of ten (0.95 -> 1).
    let (digit, exp) = if rounded.abs() >= 10.0 { (rounded / 10.0, exp + 1) } else { (rounded, exp) };
    if exp < -4 {
        return format!("{}e-{:02}", digit as i64, -exp);
    }
    if exp >= 0 {
        return format!("{}", (digit * 10f64.powi(exp)) as i64);
    }
    format!("{:.*}", (-exp) as usize, digit * 10f64.powi(exp))
}

/// Adds `GetReputationLevels` and `GetReputationInfo` to `GameLib`.
pub(crate) fn add_reputation_natives(lua: &Lua, t: &Table) -> mlua::Result<()> {
    // FUN_1406fe760: nil with no world; else `{strName, nMin, nMax}` for the levels 5 (Neutral) to 10 (Beloved),
    // `nMax` the next level's threshold (the last level's own for Beloved), truncated.
    t.set(
        "GetReputationLevels",
        lua.create_function(|lua, ()| {
            let Some(u) = units(lua) else { return Ok(None) };
            let list = lua.create_table()?;
            for level in LISTED_LEVELS {
                let entry = lua.create_table()?;
                let name = u.ui_texts.get(&REPUTATION_LEVEL_TEXTS[level as usize]).cloned().unwrap_or_default();
                entry.set("strName", name)?;
                entry.set("nMin", level_threshold(level) as i32)?;
                entry.set("nMax", level_threshold((level + 1).min(10)) as i32)?;
                list.push(entry)?;
            }
            Ok(Some(list))
        })?,
    )?;
    t.set(
        "GetReputationInfo",
        lua.create_function(|lua, ()| {
            let Some(u) = units(lua) else { return Ok(Value::Nil) };
            let list = lua.create_table()?;
            for (faction, value) in u.reputation_list() {
                let Some(factions) = u.factions.as_ref().filter(|f| f.has(faction)) else { continue };
                let row = u.quest_data.factions.get(&faction).cloned().unwrap_or_default();
                let parent = factions.parent(faction).map(|p| u.quest_data.factions.get(&p).cloned().unwrap_or_default());
                let entry = lua.create_table()?;
                entry.set("strName", row.name.as_str())?;
                entry.set("nOrder", row.order)?;
                entry.set("strParent", parent.as_ref().map_or("", |p| p.name.as_str()))?;
                entry.set("nParentOrder", parent.as_ref().map_or(0, |p| p.order))?;
                let label = row.flags & FLAG_LABEL != 0;
                entry.set("bIsLabel", label)?;
                entry.set("bIgnoresBonuses", row.flags & FLAG_IGNORES_BONUSES != 0)?;
                if u.archive_tables.articles.contains_key(&row.archive_article) {
                    entry.set("artFactionEntry", LuaArchiveArticle(row.archive_article))?;
                }
                if !label {
                    entry.set("nLevel", reputation_level(value) as i32 - 4)?;
                    entry.set("nCurrent", value as i32)?;
                }
                list.push(entry)?;
            }
            Ok(Value::Table(list))
        })?,
    )?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::format_g1;

    #[test]
    fn g1_formats_like_printf() {
        assert_eq!(format_g1(0.5), "0.5");
        assert_eq!(format_g1(-0.25), "-0.2");
        assert_eq!(format_g1(0.04), "0.04");
        assert_eq!(format_g1(0.96), "1");
    }
}
