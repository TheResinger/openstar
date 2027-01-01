//! The local player's pets and the pet natives of `GameLib`.
//!
//! The active pet map (`world + 0x6fa0`, a tree keyed by the pet's unit id):
//! - 0x0068 PetSpawned (`FUN_1403c08d0`) inserts the pet (an id already there keeps its entry) and fires
//!   `PetSpawned(unit)`; 0x077F PetDespawned (`FUN_1403c09b0`) erases a pet it holds and then fires `PetDespawned`
//!   (`spec/protocol/0x0068-PetSpawned.md`, `0x077F-PetDespawned.md`). Both events use the format `"U"`.
//! - `GetPlayerPets()` (`FUN_1406f80e0`): nothing without a world; else a list of the `Unit`s of the map's pets the
//!   client knows (`FUN_1403d90d0`), in unit id order, with no gaps.
//!
//! The pet bars' shortcuts (`world + 0x10e8[bar][slot]`, bars 0..8 of 12 slots), from 0x016C ActionBarShortcutBar
//! (`FUN_1403b9920`, the slots from an `ActionBarShortcutSet.tbl` row: `shortcutType00..11`, `objectId00..11`) and
//! 0x016B ActionBarShortcutDynamic (`FUN_1403b9c60`, the slots from the message). Each slot is built by
//! `FUN_1403c1bf0`; a unit pet command (type 11, `FUN_1405c7de0`) keeps the bar's unit id at `+0x200` and its
//! command (`+0x204`: 0 Attack, 1 Stop, 2 Recharge, any other fails and leaves the slot empty); a unit spell (type 10,
//! `FUN_1405c7d00`) keeps the unit id too; every other type leaves `+0x200` zero (`FUN_1405c7150`).
//! - 0x016C with set 0, or 0x016B with no entries, empties the bar's slots. 0x016C naming a row the table lacks, or
//!   0x016B with a zero object id, only hides the bar: its slots stay as they were.
//! - `GetPetDismissCommand(unit)` (`FUN_1406f8230`): with the player's unit and a unit argument the client knows, walks
//!   bars 2..6 (`PetMiniBar0..4`) slot by slot; a slot whose unit id is set and is not that unit's ends its bar; the
//!   first type-11 slot with command 2 (vtable `+0x18`, `+0x204` for types 11 and 12) gives `bar * 12 + slot`, the
//!   button's content id (`ContextMenuPlayer.lua` `SetContentId`). Otherwise -1.
//!
//! `SummonVanityPet(nPetId)` (`FUN_140705f90`, `spec/protocol/0x082F-SummonVanityPet.md`): reads `nPetId` as an
//! integer (`FUN_140056d60`); its tier-1 `Spell4` (`FUN_1407a1440`) must exist, carry tag 10 in `spell4TagId00..04`
//! (`+0x70 + 0x198`) and the base be known in the Ability Book (`FUN_1403bacc0`, the record's first tier non-zero).
//! Then a send limit of one per 3000 ms (statics `DAT_140dc4c50..60`, set up on the first such call with the window
//! starting 3000 ms before) passes or drops the 0x082F request. Returns whether it was sent.
//!
//! The stances (`spec/protocol/0x0068-PetSpawned.md`, `0x068F-PetStanceChanged.md`): each pet entry keeps 0x0068's
//! valid stance mask (`entry + 0x04`) and stance mask (`entry + 0x08`); 0x068F PetStanceChanged (`FUN_1403c0a80`)
//! sets the stance mask of a pet the map holds, then fires `PetStanceChanged(unit)` either way (format `"U"`).
//! - `Pet_GetValidStances(nPetId)` (`FUN_14050a030`): the pet's valid stance mask, nothing when the map lacks it.
//! - `Pet_GetStance(nPetId)` (`FUN_14050a130`): pet 0 is the map's first entry, else the pet with that id; nothing
//!   without one. Its stance is `DAT_140b6a860[i]` (`{4, 5, 3, 2, 1}`) for `i` the lowest set bit of the stance
//!   mask; a mask with none of bits 0..4 set gives index 0, so 4.
//!
//! - `Pet_SetStance(nPetId, eStance)` (`FUN_14050a270`): with a player, 0x068E PetSetStance with the id as it is (0: all the
//!   player's pets, as Carbine's documentation has it) and the stance's mask (`DAT_140b6a874`), if that is 1 to 31.
//!   **PROVISIONAL**: the table is taken as the other way round of `DAT_140b6a860`, and a stance past it as having none.
//!
//! **PROVISIONAL / not modelled**: the shortcuts' other state (icons, spells); a unit spell slot (type 10) is kept whether or not its spell resolves,
//! which cannot change `GetPetDismissCommand` (the bar's command slots carry the same unit id); the player's own
//! spell copies (`FUN_1405a5b90`), the static spell is used.

use std::collections::{BTreeMap, HashMap};

use mlua::{Lua, MultiValue, Table, Value};
use openstar_wire::{
    ActionBarShortcutBar, ActionBarShortcutDynamic, PetDespawned, PetSetStance, PetSpawned, PetStanceChanged,
    SummonVanityPet,
};

use crate::reward_rotation::SendLimit;
use crate::unit::{units, ClientRequest, LuaUnit, Units};

/// Shortcut bars (`ActionSetLib.CodeEnumShortcutSet` 0..8).
pub const BARS: usize = 9;
/// Slots per bar.
pub const SLOTS: usize = 12;
/// `ActionBarShortcutSet.tbl` row slots: (`shortcutTypeNN`, `objectIdNN`).
pub type ShortcutSetRow = [(u32, u32); SLOTS];
/// The shortcut types of an item (`Item2` id) and a macro.
pub(crate) const ITEM: u32 = 1;
pub(crate) const MACRO: u32 = 2;
/// The shortcut types of a spell: the player's, the ridden vehicle's and a unit's.
pub(crate) const PLAYER_SPELL: u32 = 6;
pub(crate) const VEHICLE_SPELL: u32 = 7;
pub(crate) const UNIT_SPELL: u32 = 10;
/// The unit pet command shortcut type, and the pet command's without a unit.
pub(crate) const UNIT_PET_COMMAND: u32 = 11;
pub(crate) const PET_COMMAND: u32 = 12;
/// The shortcut type of a built-in (`CodeEnumGameCommandType`).
pub(crate) const GAME_COMMAND: u32 = 3;
/// The icons of the pet commands (`FUN_1405c7de0`): attack, stop, dismiss.
const PET_COMMAND_ICONS: [&str; 3] = ["Icon_PowerSlash", "Icon_SkillMisc_UI_misc_dshbck", "Icon_SkillMisc_UI_ss_recharge"];
/// The `LocalizedText` ids of their names (`FUN_1405c6000`).
pub const PET_COMMAND_TEXTS: [u32; 3] = [0x37f82, 0x38acd, 0x38ace];
/// The pet command that dismisses (`Icon_SkillMisc_UI_ss_recharge`).
const DISMISS_COMMAND: u32 = 2;
/// The `Spell4` tag of a vanity pet.
pub const TAG_VANITY_PET: u32 = 10;
/// `SummonVanityPet`'s send window.
const SUMMON_WINDOW_MS: u32 = 3000;

/// An entry of the pet map.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
struct PetEntry {
    /// `+0x00`: 0x0068's 18-bit id, the `Spell4` that summoned the pet.
    id: u32,
    /// `+0x04`: the valid stance mask.
    valid_stances: u32,
    /// `+0x08`: the stance mask.
    stance: u32,
}

/// `DAT_140b6a860`: the stance `Pet_GetStance` gives for each bit of the stance mask.
const STANCES: [u32; 5] = [4, 5, 3, 2, 1];

/// A shortcut in a bar slot: its type, object id and the unit id at `+0x200`.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub(crate) struct Slot {
    pub kind: u32,
    pub object: u32,
    pub unit: u32,
}

impl Slot {
    /// The `Spell4` id of a spell's shortcut.
    pub fn spell(&self) -> Option<u32> {
        matches!(self.kind, PLAYER_SPELL | VEHICLE_SPELL | UNIT_SPELL).then_some(self.object)
    }

    /// The icon of a pet command.
    pub fn command_icon(&self) -> Option<&'static str> {
        let command = matches!(self.kind, UNIT_PET_COMMAND | PET_COMMAND).then_some(self.object as usize)?;
        PET_COMMAND_ICONS.get(command).copied()
    }
}

/// The bar and slot an `SBar` or an `RMSBar` button shows (`FUN_1406c5440`).
pub(crate) fn button_bar(content_type: &str, content_id: i32) -> Option<(usize, usize)> {
    let id = usize::try_from(content_id).ok().filter(|_| matches!(content_type, "SBar" | "RMSBar"))?;
    (id / SLOTS < BARS).then_some((id / SLOTS, id % SLOTS))
}

/// The pet state on [`Units`].
#[derive(Debug, Default)]
pub struct PetState {
    /// `world + 0x6fa0`: each pet by unit id.
    pets: BTreeMap<u32, PetEntry>,
    /// `world + 0x10e8`.
    bars: [[Option<Slot>; SLOTS]; BARS],
    /// `ActionBarShortcutSet.tbl` by `ID`.
    sets: HashMap<u32, ShortcutSetRow>,
    /// `SummonVanityPet`'s limit, once set up.
    summon_limit: Option<SendLimit>,
}

/// `FUN_1403c1bf0` for the fields kept here: `None` for type 0, for the types the client builds no shortcut of in a bar (5,
/// 8 and a context spell's 9), and for a unit pet command past 2. An item without a spell and a macro that is not there have
/// none either, which shows when the button looks for them ([`Units::button_shortcut`]).
fn build_slot(kind: u32, object: u32, unit: u32) -> Option<Slot> {
    match kind {
        0 | 5 | 8 | 9 => None,
        UNIT_PET_COMMAND if object > 2 => None,
        UNIT_SPELL | UNIT_PET_COMMAND => Some(Slot { kind, object, unit }),
        _ => Some(Slot { kind, object, unit: 0 }),
    }
}

impl Units {
    /// `Pet_SetStance` (`FUN_14050a270`).
    pub(crate) fn set_pet_stance(&self, pet_unit_id: u32, stance: u32) {
        let bit = STANCES.iter().position(|&s| s == stance);
        if let (Some(_), Some(bit)) = (self.player(), bit) {
            self.push_request(ClientRequest::PetSetStance(PetSetStance { pet_unit_id, stance_mask: 1 << bit }));
        }
    }

    /// Sets `ActionBarShortcutSet.tbl`'s rows.
    pub fn with_shortcut_sets(self, sets: HashMap<u32, ShortcutSetRow>) -> Units {
        self.pets.borrow_mut().sets = sets;
        self
    }

    /// The local player's pets' unit ids (`world + 0x6fa0`), in id order.
    pub fn player_pets(&self) -> Vec<u32> {
        self.pets.borrow().pets.keys().copied().collect()
    }

    pub(crate) fn pet_spawned(&self, m: &PetSpawned) {
        let entry = PetEntry {
            id: m.pet_spell_or_object_id,
            valid_stances: u32::from(m.valid_stances_mask),
            stance: u32::from(m.stance_mask),
        };
        self.pets.borrow_mut().pets.entry(m.pet_unit_id).or_insert(entry);
        let arg = self.unit_arg(m.pet_unit_id);
        self.fire("PetSpawned", vec![arg]);
    }

    pub(crate) fn pet_despawned(&self, m: &PetDespawned) {
        if self.pets.borrow_mut().pets.remove(&m.pet_unit_id).is_some() {
            let arg = self.unit_arg(m.pet_unit_id);
            self.fire("PetDespawned", vec![arg]);
        }
    }

    /// `FUN_1403c0a80`.
    pub(crate) fn pet_stance_changed(&self, m: &PetStanceChanged) {
        if let Some(e) = self.pets.borrow_mut().pets.get_mut(&m.pet_unit_id) {
            e.stance = u32::from(m.stance_mask);
        }
        let arg = self.unit_arg(m.pet_unit_id);
        self.fire("PetStanceChanged", vec![arg]);
    }

    /// The spell an ability that casts `spell4_id` at its tier casts now (`FUN_1405a4b80` with 1, `FUN_140565020`): while
    /// a pet summoned by that very `Spell4` lives (`FUN_1403a8000`), the ability of `Spell4.spell4IdPetSwitch`'s base at
    /// its tier in the Ability Book. The summon itself when the book lacks that ability.
    pub(crate) fn pet_switched(&self, spell4_id: u32) -> u32 {
        let switch = self.spells.get(spell4_id).map_or(0, |s| s.pet_switch);
        if switch == 0 || !self.pets.borrow().pets.values().any(|p| p.id == spell4_id) {
            return spell4_id;
        }
        let bot_ability = self.spells.get(switch).and_then(|s| {
            let tier = crate::ability_book::record_tier(self, s.base_id)?;
            self.spells.spell4_for(s.base_id, tier)
        });
        bot_ability.unwrap_or(spell4_id)
    }

    /// `FUN_14050a030`: pet `unit`'s valid stance mask.
    pub fn pet_valid_stances(&self, unit: u32) -> Option<u32> {
        self.pets.borrow().pets.get(&unit).map(|e| e.valid_stances)
    }

    /// `FUN_14050a130`: pet `unit`'s stance (the first pet's for 0).
    pub fn pet_stance(&self, unit: u32) -> Option<u32> {
        let p = self.pets.borrow();
        let e = if unit == 0 { p.pets.values().next() } else { p.pets.get(&unit) }?;
        let i = (0..5).find(|i| e.stance >> i & 1 != 0).unwrap_or(0);
        Some(STANCES[i])
    }

    /// `FUN_1403b9920`'s slots: how many the bar has now, `None` for a set without a row.
    pub(crate) fn pet_bar_from_set(&self, m: &ActionBarShortcutBar) -> Option<usize> {
        let mut p = self.pets.borrow_mut();
        let bar = usize::from(m.bar_index);
        if bar >= BARS {
            return None;
        }
        if m.shortcut_set_id == 0 {
            p.bars[bar] = [None; SLOTS];
            return Some(0);
        }
        let row = p.sets.get(&u32::from(m.shortcut_set_id)).copied()?;
        p.bars[bar] = row.map(|(kind, object)| build_slot(kind, object, m.unit_id));
        Some(row.iter().filter(|(kind, _)| *kind != 0).count())
    }

    /// The world's built-in shortcut an ActionBarButton shows (`FUN_1406c5440`): `GCBar`'s `content_id`, or the object of
    /// a shortcut of type 3 in the bar `content_id / 12` of an `SBar` or an `RMSBar` (`FUN_1403c1bf0` takes it from the
    /// same list), or in the action set's slot of a `LASBar` or an `ABar` that shows it ([`Units::builtin_fits`]).
    pub(crate) fn button_builtin(&self, content_type: &str, content_id: i32) -> Option<i32> {
        let id = self.button_builtin_unfiltered(content_type, content_id)?;
        let slot = crate::action_bar::button_slot(content_type, content_id);
        slot.is_none_or(|slot| self.builtin_fits(slot, id)).then_some(id)
    }

    /// [`Units::button_builtin`] also for a slot that does not show it: the client refreshes its built-ins each frame, shown
    /// or not (`FUN_14053a990`), and what a refresh binds decides whether the slot shows it.
    pub(crate) fn button_builtin_unfiltered(&self, content_type: &str, content_id: i32) -> Option<i32> {
        if content_type == "GCBar" {
            return Some(content_id);
        }
        if let Some(slot) = crate::action_bar::button_slot(content_type, content_id) {
            return self.action_set_builtin(self.current_spec(), slot);
        }
        let slot = self.button_bar_slot(content_type, content_id)?;
        i32::try_from(slot.object).ok().filter(|_| slot.kind == GAME_COMMAND)
    }

    /// The shortcut in `slot` of shortcut bar `bar`.
    pub(crate) fn bar_slot(&self, bar: usize, slot: usize) -> Option<Slot> {
        *self.pets.borrow().bars.get(bar)?.get(slot)?
    }

    /// The shortcut an `SBar` or an `RMSBar` button shows.
    pub(crate) fn button_bar_slot(&self, content_type: &str, content_id: i32) -> Option<Slot> {
        let (bar, slot) = button_bar(content_type, content_id)?;
        self.bar_slot(bar, slot)
    }

    /// An emptied shortcut bar takes the reticle of a spell it had with it (`0x1403b999b`, `0x1403b9cdb`). Asked before its
    /// slots go.
    pub(crate) fn bar_emptied(&self, bar: u8) {
        let Some(armed) = self.ground_reticle().map(|r| r.spell4_id) else { return };
        let had = self.pets.borrow().bars.get(usize::from(bar)).is_some_and(|b| b.iter().flatten().any(|s| s.spell() == Some(armed)));
        if had {
            self.cancel_reticle();
        }
    }

    /// `FUN_1403b9c60`'s slots.
    pub(crate) fn pet_bar_dynamic(&self, m: &ActionBarShortcutDynamic) {
        let bar = usize::from(m.bar_index);
        if bar >= BARS || m.object_ids.iter().any(|&id| id == 0) {
            return;
        }
        let mut slots = [None; SLOTS];
        for (slot, (&object, &kind)) in slots.iter_mut().zip(m.object_ids.iter().zip(&m.shortcut_types)) {
            *slot = build_slot(kind, object, m.unit_id);
        }
        self.pets.borrow_mut().bars[bar] = slots;
    }

    /// `FUN_1406f8230`: the dismiss command's content id for pet `unit`, or -1.
    pub fn pet_dismiss_command(&self, unit: u32) -> i64 {
        if self.player().and_then(|p| self.get(p)).is_none() {
            return -1;
        }
        let p = self.pets.borrow();
        for bar in 2..7 {
            for (slot, s) in p.bars[bar].iter().enumerate() {
                let Some(s) = s else { continue };
                if s.unit != 0 && s.unit != unit {
                    break;
                }
                if s.kind == UNIT_PET_COMMAND && s.object == DISMISS_COMMAND {
                    return (slot + bar * SLOTS) as i64;
                }
            }
        }
        -1
    }

    /// `FUN_140705f90`: queues 0x082F for vanity pet `base_id` if it can be summoned and the limit allows.
    pub fn summon_vanity_pet(&self, base_id: u32) -> bool {
        let Some(spell) = self.spells.spell4_for(base_id, 1).and_then(|id| self.spells.get(id)) else { return false };
        if !spell.tags.contains(&TAG_VANITY_PET) {
            return false;
        }
        let known = self.ability_book().iter().find(|(id, _)| *id == base_id).is_some_and(|(_, t)| t[0] != 0);
        if !known {
            return false;
        }
        let now = self.clock();
        let allowed = {
            let mut p = self.pets.borrow_mut();
            let limit = p.summon_limit.get_or_insert(SendLimit {
                start: now.wrapping_sub(SUMMON_WINDOW_MS),
                count: 0,
                reset_ms: SUMMON_WINDOW_MS,
                max: 1,
                window_ms: SUMMON_WINDOW_MS,
            });
            limit.allow(now)
        };
        if allowed {
            self.push_request(ClientRequest::SummonVanityPet(SummonVanityPet { pet_spell4_base_id: base_id }));
        }
        allowed
    }
}

/// Adds the pet natives to `GameLib`.
pub(crate) fn add_pet_natives(lua: &Lua, t: &Table) -> mlua::Result<()> {
    t.set(
        "GetPlayerPets",
        lua.create_function(|lua, ()| {
            let Some(u) = units(lua) else { return Ok(MultiValue::new()) };
            let list = lua.create_table()?;
            for id in u.player_pets().into_iter().filter(|&id| u.get(id).is_some()) {
                list.raw_push(LuaUnit(id))?;
            }
            mlua::IntoLuaMulti::into_lua_multi(list, lua)
        })?,
    )?;
    t.set(
        "GetPetDismissCommand",
        lua.create_function(|lua, v: Value| {
            let Some(u) = units(lua) else { return Ok(-1) };
            let Value::UserData(ud) = v else { return Ok(-1) };
            let Ok(id) = ud.borrow::<LuaUnit>().map(|unit| unit.0) else { return Ok(-1) };
            if u.get(id).is_none() {
                return Ok(-1);
            }
            Ok(u.pet_dismiss_command(id))
        })?,
    )?;
    t.set(
        "SummonVanityPet",
        lua.create_function(|lua, id: f64| Ok(units(lua).is_some_and(|u| u.summon_vanity_pet(id as i64 as u32))))?,
    )?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn unit_pet_commands_past_two_are_not_built() {
        assert_eq!(build_slot(UNIT_PET_COMMAND, 3, 7), None);
        assert_eq!(build_slot(UNIT_PET_COMMAND, 2, 7), Some(Slot { kind: 11, object: 2, unit: 7 }));
        assert_eq!(build_slot(6, 41693, 7), Some(Slot { kind: 6, object: 41693, unit: 0 }));
        assert_eq!(build_slot(0, 5, 7), None);
    }
}
