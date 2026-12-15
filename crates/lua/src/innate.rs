//! The class innate abilities (`world + 0x6d90`) and `GameLib.GetClassInnateAbilitySpells` (`FUN_1406f69e0`).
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

impl Units {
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
    let innate = units.and_then(|u| {
        let class = u.get(u.player()?)?.class_id;
        u.class_innates.get(&class).filter(|i| !i.tiers.is_empty()).map(|i| (u, i))
    });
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
