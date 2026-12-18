//! The class innate abilities (`world + 0x6d90`), `GameLib.GetClassInnateAbilitySpells` (`FUN_1406f69e0`), the
//! current index 0x019F StanceChanged selects, `GameLib.IsCurrentInnateAbilityActive` (`FUN_1406f6f00`),
//! `GameLib.IsSpellSurgeActive` (`FUN_1406f6f70`) and `GameLib.IsOverdriveActive` (`FUN_1406f6fd0`).
//!
//! When the player's class is set (`FUN_1403c9f30`), `FUN_1405e7330` copies its `Class.tbl` row's tiers into a
//! record: up to three `spell4IdInnateAbilityActive`s, stopping at the first 0, each with its
//! `spell4IdInnateAbilityPassive` and `prerequisiteIdInnateAbility`. `FUN_1403c9f30` picks the record's vtable by
//! the row's `mechanic` (row `+0x18`); the two natives call its `+0x20` and `+0x28`:
//! - `IsSpellSurgeActive` (`+0x20`): for mechanic 4 `FUN_1405e7d10`, whether the player holds the spell
//!   `GameFormula` 0x391 `dataint0` ([`SPELL_SURGE_FORMULA`], 0x863f without the row).
//! - `IsOverdriveActive` (`+0x28`): for mechanic 5 `FUN_1405e7f60`, whether the player holds the spell
//!   `GameFormula` 0x2a0 `dataint02` ([`OVERDRIVE_FORMULA`], 0xb4c9 without the row).
//! - Every other mechanic (1, 2, 6 and the base vtable) answers false in both slots. Both natives answer false
//!   with no record.
//!
//! "Holds the spell" is `FUN_140469920(unit, spell)`, the check `IsCurrentInnateAbilityActive` makes
//! ([`Units::player_holds_spell`]).
//!
//! The record's natives read the world without checking it; outside one they answer as with no record:
//! - `GetNumClassInnateAbilitySpells` (`FUN_1406f6e60`): the tier count (`FUN_1405e73e0`), 0 with no record.
//! - `GetCurrentClassInnateAbilitySpell` (`FUN_1406f6eb0`): a `Game.Spell` of the record's entry at its current
//!   index (a passive before any selection), of spell 0 with no record.
//! - `GetCurrentClassInnateAbilityIndex` (`0x1406f7030`): the current index plus 1, so 5 before any selection;
//!   1 with no record.
//! - `SetCurrentClassInnateAbilityIndex(n)` (`FUN_1406f7080` -> `FUN_1405e7490` with its send flag): `n` (a number,
//!   or a string read as one, else 0) truncated and lowered by 1 when positive, then selected as
//!   [`Units::set_innate_index`] says. The native returns one value without pushing one: Lua gets its argument.

use std::collections::HashMap;

use mlua::{Lua, MultiValue, Table, Value};

use crate::buff::LuaSpell;
use crate::unit::{units, ClientRequest, Units};

/// A class's innate tiers (`FUN_1405e7330`): `+0x08` actives, `+0x14` passives, `+0x20` prerequisites.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct ClassInnate {
    /// `(active, passive, prerequisite)` per tier, the actives non-zero (`+0x38` is the count).
    pub tiers: Vec<(u32, u32, u32)>,
    /// `Class.mechanic` (row `+0x18`), which picks the record's vtable (`FUN_1403c9f30`).
    pub mechanic: u32,
}

impl ClassInnate {
    /// From a `Class.tbl` row's three columns of each: the tiers up to the first active of 0.
    pub fn from_row(active: [u32; 3], passive: [u32; 3], prerequisite: [u32; 3]) -> ClassInnate {
        let tiers = (0..3).take_while(|&i| active[i] != 0).map(|i| (active[i], passive[i], prerequisite[i])).collect();
        ClassInnate { tiers, mechanic: 0 }
    }

    /// The same record with the class's `mechanic`.
    pub fn with_mechanic(self, mechanic: u32) -> ClassInnate {
        ClassInnate { mechanic, ..self }
    }
}

/// `GameFormula` row whose `dataint0` is the Spell Surge spell (`FUN_1405e7d10`), and its value without the row.
pub const SPELL_SURGE_FORMULA: u32 = 0x391;
pub const SPELL_SURGE_DEFAULT: u32 = 0x863f;
/// `GameFormula` row whose `dataint02` (`+0xc`) is the Overdrive spell (`FUN_1405e7f60`), and its value without
/// the row.
pub const OVERDRIVE_FORMULA: u32 = 0x2a0;
pub const OVERDRIVE_DEFAULT: u32 = 0xb4c9;

/// The record's index before any 0x019F: `FUN_1403c9f30` sets `+0x30` to 4 (`spec/protocol/0x019F-StanceChanged.md`).
pub const UNSELECTED: usize = 4;

impl ClassInnate {
    /// The record's `u32` at `+0x08 + index * 4`: the actives (`+0x08`), then the passives (`+0x14`) and
    /// prerequisites (`+0x20`), three of each, 0 past the tiers. An index past them reads 0 here.
    fn slot(&self, index: usize) -> u32 {
        let (tier, column) = (index % 3, index / 3);
        self.tiers.get(tier).map_or(0, |&(a, p, q)| match column {
            0 => a,
            1 => p,
            2 => q,
            _ => 0,
        })
    }
}

impl Units {
    /// The local player's innate record, when there is one (a player whose class has innates).
    fn player_innate(&self) -> Option<&ClassInnate> {
        let class = self.get(self.player()?)?.class_id;
        self.class_innates.get(&class).filter(|i| !i.tiers.is_empty())
    }

    /// 0x019F StanceChanged (`FUN_1403b9530`): with a record, an index below the tier count selects that tier when
    /// it differs from the current one and its active is non-zero (an active of 0 ends the handler), binds the
    /// active onto the innate bar ([`Units::bind_innate_shortcut`]), then `StanceChanged` fires.
    pub(crate) fn stance_changed(&self, index: u8) {
        let Some(innate) = self.player_innate() else { return };
        let index = usize::from(index);
        if index >= self.innate_tier_count(innate) {
            return;
        }
        if index != self.innate_index.get() {
            if innate.slot(index) == 0 {
                return;
            }
            self.innate_index.set(index);
            self.bind_innate_shortcut(innate.slot(index));
        }
        self.fire("StanceChanged", Vec::new());
    }

    /// `FUN_1406f6f00`: whether the player (`world + 0x78`) holds a target node (`unit + 0x15c8`) of a cast whose
    /// spell or root spell (`cast + 0x6c`) is the record's entry at its current index, which before any 0x019F is
    /// past the actives (a passive). False without a record or a player. **PROVISIONAL**: the cast's vtable `+0x08`
    /// is read as its `Spell4` id.
    pub fn is_current_innate_active(&self) -> bool {
        let Some(innate) = self.player_innate() else { return false };
        self.player_holds_spell(innate.slot(self.innate_index.get()))
    }

    /// `FUN_140469920(player, spell)`: whether the player holds a target node of a cast whose spell or root spell
    /// is `spell` (see [`Units::is_current_innate_active`]); false without a player.
    pub(crate) fn player_holds_spell(&self, spell: u32) -> bool {
        let Some(player) = self.player() else { return false };
        self.casts.borrow().values().any(|c| {
            (c.spell4_id == spell || c.root_spell4_id == spell) && c.targets.iter().any(|t| t.unit == player)
        })
    }

    /// `FUN_1406f6f70`: the record's vtable `+0x20`, true only for mechanic 4 (`FUN_1405e7d10`) while the player
    /// holds the Spell Surge spell.
    pub fn is_spell_surge_active(&self) -> bool {
        if self.player_innate().is_none_or(|i| i.mechanic != 4) {
            return false;
        }
        self.player_holds_spell(self.formulas().int(SPELL_SURGE_FORMULA, 0, SPELL_SURGE_DEFAULT))
    }

    /// `FUN_1406f6fd0`: the record's vtable `+0x28`, true only for mechanic 5 (`FUN_1405e7f60`) while the player
    /// holds the Overdrive spell.
    pub fn is_overdrive_active(&self) -> bool {
        if self.player_innate().is_none_or(|i| i.mechanic != 5) {
            return false;
        }
        self.player_holds_spell(self.formulas().int(OVERDRIVE_FORMULA, 2, OVERDRIVE_DEFAULT))
    }

    /// `FUN_1405e7490` with its send flag set: selects tier `index` and sends 0x016F
    /// [`openstar_wire::SetClassInnateAbilityIndex`]. Nothing happens (false) without a record, for an index not
    /// below the tier count (a negative one reads as past it), for a tier whose active is 0, without a player, or
    /// while the global cooldown runs (a kind-0 entry of the player's cooldowns) when the tier's passive spell uses
    /// it (`Spell4.globalCooldownEnum` 0 or 2). The current index answers true and sends nothing. A new index binds
    /// its active onto the innate bar ([`Units::bind_innate_shortcut`]). **PROVISIONAL**: the passive is looked up in
    /// the static spells, not the player's own copies (`FUN_1403acd90` -> `FUN_1405a5b90`); an unknown one skips the
    /// check.
    pub fn set_innate_index(&self, index: i64) -> bool {
        let Some(innate) = self.player_innate() else { return false };
        let Ok(index) = usize::try_from(index) else { return false };
        if index >= self.innate_tier_count(innate) {
            return false;
        }
        if index == self.innate_index.get() {
            return true;
        }
        if innate.slot(index) == 0 || self.player().and_then(|p| self.get(p)).is_none() {
            return false;
        }
        let passive = innate.slot(index + 3);
        if self.spells.get(passive).is_some_and(|s| s.global_cooldown & !2 == 0) {
            let clock = self.clock();
            if self.cooldowns.borrow().iter().any(|c| c.kind == 0 && c.remaining_ms(clock) > 0) {
                return false;
            }
        }
        self.innate_index.set(index);
        self.bind_innate_shortcut(innate.slot(index));
        let innate_index = index as u8;
        self.push_request(ClientRequest::SetInnateIndex(openstar_wire::SetClassInnateAbilityIndex { innate_index }));
        true
    }

    /// `FUN_1405c7960`: binds `spell4_id` onto the innate bar's shortcut (`GCBar 2`, `DAT_140c89d90`) through
    /// `FUN_1405c7620`, which keeps the spell's id (`+0x114`) and its `Spell4Base` id (`+0x118`). A spell of 0, or
    /// one that is not found, leaves the shortcut as it was. **PROVISIONAL**: the spell is looked up in the static
    /// spells (`FUN_1407a0fd0`), not first in the player's own copies (`FUN_1405a5b90`).
    pub(crate) fn bind_innate_shortcut(&self, spell4_id: u32) {
        if spell4_id != 0 && self.spells.get(spell4_id).is_some() {
            self.innate_shortcut.set(spell4_id);
        }
    }

    /// The innate bar shortcut's refresh (vtable `+0x30`, `FUN_14077e040`), which each frame's ActionBarButton
    /// update runs: with no spell bound, it binds the record's entry at its current index when that is non-zero,
    /// which before any 0x019F is past the actives (a passive, as [`Units::is_current_innate_active`] reads it).
    /// Then `FUN_1405c8ec0` ([`Units::innate_shortcut_icon`]).
    pub(crate) fn refresh_innate_shortcut(&self) {
        if self.innate_shortcut.get() != 0 {
            return;
        }
        if let Some(innate) = self.player_innate() {
            self.bind_innate_shortcut(innate.slot(self.innate_index.get()));
        }
    }

    /// The innate bar shortcut's spell and the icon its refresh leaves (`FUN_1405c8ec0`), `None` with no spell
    /// bound: `FUN_1405c8600` copies in the spell's `Spell4Base.icon`, then, for a `Spell4Base` id that is not 0
    /// and not in the ability list (`world + 0xA90`, `FUN_1403c1780`), `FUN_1405cacc0` wipes it again, so the
    /// button shows no icon until the server lists the innate as an ability (`spec/rules/ui-lifecycle.md` §6.1).
    pub(crate) fn innate_shortcut_icon(&self) -> Option<(u32, &str)> {
        let spell4_id = self.innate_shortcut.get();
        let spell = self.spells.get(spell4_id)?;
        let listed = spell.base_id == 0 || self.abilities().iter().any(|a| a.spell4_base_id == spell.base_id);
        Some((spell4_id, if listed { self.spells.icon(spell4_id) } else { "" }))
    }

    /// Sets each class's innate tiers by `Class.tbl` id.
    pub fn with_class_innates(mut self, innates: HashMap<u32, ClassInnate>) -> Units {
        self.class_innates = innates;
        self
    }

    /// `FUN_1405e73e0`: how many tiers the player has: 1 without a player, else the first tier and each next one
    /// whose prerequisite passes, up to the first that fails. **PROVISIONAL**: a prerequisite the checker here
    /// cannot evaluate ([`Units::check_prerequisite`] `None`) counts as failed.
    fn innate_tier_count(&self, innate: &ClassInnate) -> usize {
        let Some(player) = self.player().filter(|&p| self.get(p).is_some()) else { return 1 };
        (1..innate.tiers.len())
            .find(|&i| {
                let prereq = innate.tiers[i].2;
                prereq != 0 && self.check_prerequisite(player, prereq) != Some(true)
            })
            .unwrap_or(innate.tiers.len())
    }
}

/// `{nSpellCount, tSpells}`: each counted tier's active then passive `Game.Spell` (a passive of 0 still gives a
/// spell, as `FUN_1403d3470` pushes any id). With no record (no player class, or a class without innates) the
/// count is 0. The client reads the world without checking it; outside it this answers as with no record.
pub(crate) fn class_innate_spells(lua: &Lua, units: Option<&Units>) -> mlua::Result<Table> {
    let t = lua.create_table()?;
    let spells = lua.create_table()?;
    let innate = units.and_then(|u| u.player_innate().map(|i| (u, i)));
    let mut count = 0;
    if let Some((u, innate)) = innate {
        count = u.innate_tier_count(innate);
        for &(active, passive, _) in &innate.tiers[..count] {
            spells.push(LuaSpell(active))?;
            spells.push(LuaSpell(passive))?;
        }
    }
    t.set("nSpellCount", count)?;
    t.set("tSpells", spells)?;
    Ok(t)
}

/// The record's index and spell natives on `GameLib` (see the module docs).
pub(crate) fn add_innate_natives(lua: &Lua, t: &Table) -> mlua::Result<()> {
    t.set(
        "GetNumClassInnateAbilitySpells",
        lua.create_function(|lua, ()| {
            let u = units(lua);
            Ok(u.as_deref().and_then(|u| u.player_innate().map(|i| u.innate_tier_count(i))).unwrap_or(0))
        })?,
    )?;
    t.set(
        "GetCurrentClassInnateAbilitySpell",
        lua.create_function(|lua, ()| {
            let u = units(lua);
            let spell = u.as_deref().and_then(|u| u.player_innate().map(|i| i.slot(u.innate_index.get())));
            Ok(LuaSpell(spell.unwrap_or(0)))
        })?,
    )?;
    t.set(
        "GetCurrentClassInnateAbilityIndex",
        lua.create_function(|lua, ()| {
            let u = units(lua);
            Ok(u.as_deref().and_then(|u| u.player_innate().map(|_| u.innate_index.get() + 1)).unwrap_or(1))
        })?,
    )?;
    // FUN_1406f6f70 / FUN_1406f6fd0: false outside the world, as with no record.
    t.set(
        "IsSpellSurgeActive",
        lua.create_function(|lua, ()| Ok(units(lua).is_some_and(|u| u.is_spell_surge_active())))?,
    )?;
    t.set(
        "IsOverdriveActive",
        lua.create_function(|lua, ()| Ok(units(lua).is_some_and(|u| u.is_overdrive_active())))?,
    )?;
    t.set(
        "SetCurrentClassInnateAbilityIndex",
        lua.create_function(|lua, args: MultiValue| {
            let n = match args.front() {
                Some(Value::Integer(n)) => *n as f64,
                Some(Value::Number(n)) => *n,
                Some(Value::String(s)) => s.to_str().ok().and_then(|s| s.trim().parse::<f64>().ok()).unwrap_or(0.0),
                _ => 0.0,
            };
            let mut index = n as i32;
            if index > 0 {
                index -= 1;
            }
            if let Some(u) = units(lua) {
                u.set_innate_index(i64::from(index));
            }
            Ok(args.into_iter().last())
        })?,
    )?;
    Ok(())
}
