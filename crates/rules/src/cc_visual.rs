//! The visual effects of the crowd-control states (`FUN_14045d440`, `spec/protocol/0x087F-UnitCCStateSet.md`): the
//! stunned animation and the swirl over the head, for one. [`crate::SpellVisuals::effect_on`] says what each plays.

use std::collections::HashMap;

use openstar_tables::format::Tbl;

use crate::{column, Error};

/// `Spell4Effects.effectType` of the effects that put a unit in a state (`CCStateSet`).
const EFFECT_CC_STATE_SET: u32 = 4;

/// The `VisualEffect` ids of each state, and of the spell effects that show others.
#[derive(Debug, Clone, Default)]
pub struct CcVisuals {
    /// `CCStates.visualEffectId00..02` by state.
    states: HashMap<u32, [u32; 3]>,
    /// `Spell4Effects.dataBits04..06` by row id, where any is set.
    overrides: HashMap<u32, [u32; 3]>,
}

impl CcVisuals {
    /// From `CCStates.tbl` and `Spell4Effects.tbl`.
    pub fn from_tbls(states: &Tbl, spell_effects: &Tbl) -> Result<CcVisuals, Error> {
        let (s, e) = (states, spell_effects);
        let id = column(s, "ID")?;
        let ids = [column(s, "visualEffectId00")?, column(s, "visualEffectId01")?, column(s, "visualEffectId02")?];
        let states = (0..s.row_count).map(|r| (s.u32(r, id), ids.map(|c| s.u32(r, c)))).collect();
        let (id, kind) = (column(e, "ID")?, column(e, "effectType")?);
        let ids = [column(e, "dataBits04")?, column(e, "dataBits05")?, column(e, "dataBits06")?];
        let overrides = (0..e.row_count)
            .filter(|&r| e.u32(r, kind) == EFFECT_CC_STATE_SET)
            .map(|r| (e.u32(r, id), ids.map(|c| e.u32(r, c))))
            .filter(|(_, ids)| *ids != [0; 3])
            .collect();
        Ok(CcVisuals { states, overrides })
    }

    /// The `VisualEffect`s to start on a unit that spell effect `spell4_effect_id` (0 for none) puts in `state`. The
    /// effect's own id replaces the state's wherever it is not 0, even by one with no row (0xFFFFFFFF in 36 rows),
    /// which plays nothing.
    pub fn effects(&self, state: u8, spell4_effect_id: u32) -> impl Iterator<Item = u32> {
        let ids = self.states.get(&state.into()).copied().unwrap_or_default();
        let own = self.overrides.get(&spell4_effect_id).copied().unwrap_or_default();
        ids.into_iter().zip(own).map(|(id, own)| if own != 0 { own } else { id }).filter(|&id| id != 0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::spell_visual::tests::tbl;

    #[test]
    fn a_spell_effect_replaces_the_states_effects() {
        let states = tbl(
            "CCStates",
            &["ID", "visualEffectId00", "visualEffectId01", "visualEffectId02"],
            &[&[0, 55, 5372, 0], &[2, 18277, 0, 0], &[5, 0, 0, 0]],
        );
        let effects = tbl(
            "Spell4Effects",
            &["ID", "effectType", "dataBits04", "dataBits05", "dataBits06"],
            &[&[10, 4, 0, 0, 0], &[11, 4, 14909, 0, 7], &[12, 4, u32::MAX, 0, 0], &[13, 8, 9, 9, 9]],
        );
        let v = CcVisuals::from_tbls(&states, &effects).unwrap();
        let of = |state, effect| v.effects(state, effect).collect::<Vec<_>>();
        assert_eq!(of(0, 0), [55, 5372]);
        assert_eq!(of(0, 10), [55, 5372]);
        assert_eq!(of(0, 11), [14909, 5372, 7]);
        assert_eq!(of(0, 12), [u32::MAX, 5372]);
        // Another type's data bits are not effects.
        assert_eq!(of(2, 13), [18277]);
        assert_eq!(of(5, 0), [0u32; 0]);
        assert_eq!(of(27, 0), [0u32; 0]);
    }
}
