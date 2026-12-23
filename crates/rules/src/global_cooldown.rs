//! The global cooldown a cast of the player's starts (`spec/rules/global-cooldown.md`).
//!
//! The client starts it itself (`FUN_14046afc0`), from the spell's `Spell4.spellCoolDownIdGlobal` row of
//! `SpellCoolDown.tbl`, and drops it again when the cast is refused or stops before it has executed. The server's 0x0804
//! can only lengthen or clear it.

use openstar_tables::format::Tbl;

use crate::cast::{method, SpellCasts};
use crate::{column, Error, SpellCast};

/// One of a unit's cooldown modifiers (`unit + 0x1610`): the data bits of an active `ModifySpellCooldown` effect
/// (`Spell4Effects.effectType` 73).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct CooldownModifier {
    /// `dataBits00`: what `id` names. Only [`CooldownModifier::COOLDOWN_ROW`] changes the global cooldown.
    pub target: u32,
    /// `dataBits01`.
    pub id: u32,
    /// `dataBits02`: 0 times `value` but never longer than unmodified, 1 times it, 2 plus it, 3 `value` itself.
    pub op: u32,
    /// `dataBits03`, a float.
    pub value: f32,
}

impl CooldownModifier {
    /// `dataBits00` of a modifier on a `SpellCoolDown.tbl` row.
    pub const COOLDOWN_ROW: u32 = 3;
}

/// `FUN_14046a760`: the length of `SpellCoolDown` row `id`, `ms` in the table, under `modifiers` in their order.
pub fn modified_ms(id: u32, ms: u32, modifiers: &[CooldownModifier]) -> u32 {
    let ours = modifiers.iter().filter(|m| m.target == CooldownModifier::COOLDOWN_ROW && m.id == id);
    ours.fold(ms, |now, m| match m.op {
        // The client multiplies the table's length here, not what the modifiers before made of it.
        0 => ((ms as f32 * m.value) as u32).min(ms),
        1 => (now as f32 * m.value) as u32,
        2 => now.wrapping_add(m.value as i32 as u32),
        3 => m.value as u32,
        _ => now,
    })
}

impl SpellCast {
    /// The `SpellCoolDown.tbl` row of the global cooldown a cast of this spell starts (`FUN_14046afc0`):
    /// `Spell4.globalCooldownEnum` 0 or 1, and a `spellCoolDownIdGlobal`.
    pub fn starts_global_cooldown(&self) -> Option<u32> {
        (self.global_cooldown < 2 && self.global_cooldown_id != 0).then_some(self.global_cooldown_id)
    }

    /// The same as the request for the cast is sent: a press-hold or charge-release spell with no `thresholdTime`
    /// starts none then, only when the server starts the cast. **PROVISIONAL**: a charge-release one does start it with
    /// `spell.useButtonDownForAbilities` on (`FUN_1403bf9d0`), whose path is not built.
    pub fn starts_global_cooldown_when_sent(&self) -> Option<u32> {
        let held = matches!(self.cast_method, method::PRESS_HOLD | method::CHARGE_RELEASE);
        self.starts_global_cooldown().filter(|_| !held || self.threshold_time_ms != 0)
    }

    /// Whether a cast of this spell that stops (0x07F9, 0x07FA) after `executions` drops the global cooldown
    /// (`FUN_14053fca0`): one that starts it and has not executed, but not a charge-release one with no `thresholdTime`.
    /// **PROVISIONAL**: a multiphase cast goes by two more fields (`cast + 0x148`, `+ 0x14c`), not read.
    pub fn stop_drops_global_cooldown(&self, executions: u32) -> bool {
        let charge = self.cast_method == method::CHARGE_RELEASE && self.threshold_time_ms == 0;
        self.global_cooldown < 2 && !charge && executions == 0
    }
}

impl SpellCasts {
    /// Reads `SpellCoolDown.tbl`.
    pub fn read_cooldown_rows(&mut self, tbl: &Tbl) -> Result<(), Error> {
        let id = column(tbl, "ID")?;
        let time = column(tbl, "cooldownTime")?;
        self.cooldown_rows = (0..tbl.row_count).map(|r| (tbl.u32(r, id), tbl.u32(r, time))).collect();
        Ok(())
    }

    /// Adds a `SpellCoolDown` row.
    pub fn add_cooldown_row(&mut self, id: u32, cooldown_ms: u32) {
        self.cooldown_rows.insert(id, cooldown_ms);
    }

    /// `SpellCoolDown.cooldownTime` of row `id` (`FUN_14023dc80`), `None` without the row.
    pub fn cooldown_row_ms(&self, id: u32) -> Option<u32> {
        self.cooldown_rows.get(&id).copied()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_enum_and_the_row_decide_what_starts_it() {
        let spell = |global_cooldown, global_cooldown_id| SpellCast {
            global_cooldown,
            global_cooldown_id,
            ..Default::default()
        };
        assert_eq!([0, 1, 2, 3].map(|e| spell(e, 100).starts_global_cooldown()), [Some(100), Some(100), None, None]);
        assert_eq!(spell(0, 0).starts_global_cooldown(), None);
    }

    #[test]
    fn a_held_spell_waits_for_the_server() {
        let spell = |cast_method, threshold_time_ms| SpellCast {
            cast_method,
            threshold_time_ms,
            global_cooldown_id: 100,
            ..Default::default()
        };
        for method in [2, 7] {
            assert_eq!(spell(method, 0).starts_global_cooldown_when_sent(), None);
            assert_eq!(spell(method, 0).starts_global_cooldown(), Some(100));
            assert_eq!(spell(method, 800).starts_global_cooldown_when_sent(), Some(100));
        }
        assert_eq!(spell(0, 0).starts_global_cooldown_when_sent(), Some(100));
    }

    #[test]
    fn only_a_cast_that_did_nothing_drops_it() {
        let spell = |cast_method, global_cooldown| SpellCast { cast_method, global_cooldown, ..Default::default() };
        assert!(spell(0, 0).stop_drops_global_cooldown(0));
        assert!(spell(0, 1).stop_drops_global_cooldown(0));
        assert!(!spell(0, 0).stop_drops_global_cooldown(1));
        assert!(!spell(0, 2).stop_drops_global_cooldown(0));
        assert!(!spell(7, 0).stop_drops_global_cooldown(0));
        assert!(SpellCast { threshold_time_ms: 800, ..spell(7, 0) }.stop_drops_global_cooldown(0));
    }

    #[test]
    fn modifiers_change_its_length_in_order() {
        let m = |op, value| CooldownModifier { target: CooldownModifier::COOLDOWN_ROW, id: 127, op, value };
        let ms = |mods: &[CooldownModifier]| modified_ms(127, 1250, mods);
        assert_eq!(ms(&[]), 1250);
        assert_eq!(ms(&[m(0, 0.5)]), 625);
        assert_eq!(ms(&[m(0, 1.5)]), 1250, "never longer than the row");
        assert_eq!(ms(&[m(1, 1.5)]), 1875);
        assert_eq!(ms(&[m(2, -250.0)]), 1000);
        assert_eq!(ms(&[m(3, 900.0)]), 900);
        assert_eq!(ms(&[m(1, 2.0), m(2, 100.0)]), 2600);
        assert_eq!(ms(&[m(3, 900.0), m(0, 0.5)]), 625, "the first kind starts from the row again");
        let other = [CooldownModifier { id: 100, ..m(3, 1.0) }, CooldownModifier { target: 1, ..m(3, 1.0) }];
        assert_eq!(ms(&other), 1250);
    }
}
