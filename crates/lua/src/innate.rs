//! The class innate abilities (`world + 0x6d90`), `GameLib.GetClassInnateAbilitySpells` (`FUN_1406f69e0`), the
//! current index 0x019F StanceChanged selects and `GameLib.IsCurrentInnateAbilityActive` (`FUN_1406f6f00`).
//!
//! When the player's class is set (`FUN_1403c9f30`), `FUN_1405e7330` copies its `Class.tbl` row's tiers into a
//! record: up to three `spell4IdInnateAbilityActive`s, stopping at the first 0, each with its
//! `spell4IdInnateAbilityPassive` and `prerequisiteIdInnateAbility`. The record's vtable depends on the class's
//! `mechanic`, which nothing here reads.

use std::collections::HashMap;

use mlua::{Lua, Table};

use crate::buff::LuaSpell;
use crate::unit::Units;

/// A class's innate tiers (`FUN_1405e7330`): `+0x08` actives, `+0x14` passives, `+0x20` prerequisites.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct ClassInnate {
    /// `(active, passive, prerequisite)` per tier, the actives non-zero (`+0x38` is the count).
    pub tiers: Vec<(u32, u32, u32)>,
}

impl ClassInnate {
    /// From a `Class.tbl` row's three columns of each: the tiers up to the first active of 0.
    pub fn from_row(active: [u32; 3], passive: [u32; 3], prerequisite: [u32; 3]) -> ClassInnate {
        let tiers = (0..3).take_while(|&i| active[i] != 0).map(|i| (active[i], passive[i], prerequisite[i])).collect();
        ClassInnate { tiers }
    }
}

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
    /// it differs from the current one and its active is non-zero (an active of 0 ends the handler), then
    /// `StanceChanged` fires. Binding the active onto the innate bar (`FUN_1405c7960`) is not modelled.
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
        }
        self.fire("StanceChanged", Vec::new());
    }

    /// `FUN_1406f6f00`: whether the player (`world + 0x78`) holds a target node (`unit + 0x15c8`) of a cast whose
    /// spell or root spell (`cast + 0x6c`) is the record's entry at its current index, which before any 0x019F is
    /// past the actives (a passive). False without a record or a player. **PROVISIONAL**: the cast's vtable `+0x08`
    /// is read as its `Spell4` id.
    pub fn is_current_innate_active(&self) -> bool {
        let (Some(innate), Some(player)) = (self.player_innate(), self.player()) else { return false };
        let spell = innate.slot(self.innate_index.get());
        self.casts.borrow().values().any(|c| {
            (c.spell4_id == spell || c.root_spell4_id == spell) && c.targets.iter().any(|t| t.unit == player)
        })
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
