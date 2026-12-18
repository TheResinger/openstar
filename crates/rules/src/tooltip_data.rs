//! What the values in a spell's tooltip text read beyond [`crate::cast::SpellCasts`]: the `$(eff=...)`,
//! `$(spell=...)`, `$(cc=...)`, `$(smod=...)`, `$(emod=...)` and `$(thrsh=...)` tokens
//! (`spec/rules/text-formatter.md` §4).

use std::collections::{HashMap, HashSet};

use openstar_tables::format::Tbl;

use crate::combat::{assault_power, support_power};
use crate::formula::Formulas;
use crate::spell::EffectDef;
use crate::unit::CombatUnit;
use crate::{column, Error};

/// A `Spell4Effects` row as the `eff` token reads it (`FUN_1404de8d0`).
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct EffectRow {
    pub def: EffectDef,
    /// `dataBits00..09`, integers or floats as the token says.
    pub data: [u32; 10],
    pub delay_ms: u32,
    pub tick_ms: u32,
    pub duration_ms: u32,
    pub threat: f32,
}

/// `Spell4AoeTargetConstraints` as the `aoe...` tokens read it (`FUN_1405698c0`'s record).
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct AoeRow {
    pub min_range: f32,
    pub max_range: f32,
    pub target_count: u32,
}

/// What a spell's tokens read that [`crate::cast::SpellCast`] does not hold.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct SpellExtra {
    pub stack_cap: u32,
    pub aoe: AoeRow,
    /// `SpellPhase.phaseDelay` in `orderIndex` order.
    pub phase_delays_ms: Vec<u32>,
}

/// The parsed tables [`TooltipData::from_tbls`] reads; any may be missing.
#[derive(Default, Clone, Copy)]
pub struct TooltipTbls<'a> {
    pub spell4: Option<&'a Tbl>,
    pub base: Option<&'a Tbl>,
    pub effects: Option<&'a Tbl>,
    pub aoe: Option<&'a Tbl>,
    pub stack_groups: Option<&'a Tbl>,
    pub phases: Option<&'a Tbl>,
    pub cc: Option<&'a Tbl>,
    pub modifications: Option<&'a Tbl>,
    pub effect_modifications: Option<&'a Tbl>,
    pub thresholds: Option<&'a Tbl>,
}

/// The rows the tokens read, by id.
#[derive(Debug, Clone, Default)]
pub struct TooltipData {
    pub effects: HashMap<u32, EffectRow>,
    /// By `Spell4` id; a spell with none of it is absent.
    pub spells: HashMap<u32, SpellExtra>,
    /// `Spell4Base.lasTierPointTooltipData00..09` by base spell id, where any is set.
    pub las_data: HashMap<u32, [f32; 10]>,
    /// `CCStateAdditionalData`: `dataInt00..04`, `dataFloat00..04`.
    pub cc: HashMap<u32, ([u32; 5], [f32; 5])>,
    /// `Spell4Modification.data00..03`.
    pub modifications: HashMap<u32, [f32; 4]>,
    /// `Spell4EffectModification.data00..03`.
    pub effect_modifications: HashMap<u32, [f32; 4]>,
    /// `Spell4Thresholds`: `vitalCostValue00`/`01` and `thresholdDuration` in ms.
    pub thresholds: HashMap<u32, ([u32; 2], u32)>,
}

/// Adds the `Spell4Effects` ids that `text`'s `eff=<id>` and `cc=<id>` tokens name to `ids`.
pub fn effect_ids(text: &str, ids: &mut HashSet<u32>) {
    for (i, _) in text.match_indices('=') {
        let before = &text.as_bytes()[..i];
        let is = |p: &[u8]| before.len() >= p.len() && before[before.len() - p.len()..].eq_ignore_ascii_case(p);
        if is(b"eff") || is(b"cc") {
            let digits = text[i + 1..].bytes().take_while(u8::is_ascii_digit).count();
            if let Ok(id) = text[i + 1..i + 1 + digits].parse() {
                ids.insert(id);
            }
        }
    }
}

fn columns<const N: usize>(t: &Tbl, names: [&'static str; N]) -> Result<[usize; N], Error> {
    let mut out = [0; N];
    for (c, name) in out.iter_mut().zip(names) {
        *c = column(t, name)?;
    }
    Ok(out)
}

/// `<prefix>00`, `<prefix>01`, ... for the listed suffixes.
macro_rules! numbered {
    ($prefix:literal: $($n:literal)*) => { [$(concat!($prefix, $n)),*] };
}

fn float_rows(t: Option<&Tbl>) -> Result<HashMap<u32, [f32; 4]>, Error> {
    let Some(t) = t else { return Ok(HashMap::new()) };
    let id = column(t, "ID")?;
    let data = columns(t, numbered!("data": "00" "01" "02" "03"))?;
    Ok((0..t.row_count).map(|r| (t.u32(r, id), data.map(|c| t.f32(r, c)))).collect())
}

impl TooltipData {
    /// Reads the tables, keeping only the `Spell4Effects` rows in `effects` (131,010 rows are too many to hold for the
    /// few the texts name).
    pub fn from_tbls(t: TooltipTbls, effects: &HashSet<u32>) -> Result<TooltipData, Error> {
        let mut out = TooltipData {
            modifications: float_rows(t.modifications)?,
            effect_modifications: float_rows(t.effect_modifications)?,
            ..Default::default()
        };
        if let Some(e) = t.effects {
            let data = columns(e, numbered!("dataBits": "00" "01" "02" "03" "04" "05" "06" "07" "08" "09"))?;
            let (delay, tick) = (column(e, "delayTime")?, column(e, "tickTime")?);
            let (duration, threat) = (column(e, "durationTime")?, column(e, "threatMultiplier")?);
            for (r, def) in EffectDef::all_from_tbl(e)?.into_iter().enumerate() {
                if effects.contains(&def.id) {
                    let row = EffectRow {
                        def,
                        data: data.map(|c| e.u32(r, c)),
                        delay_ms: e.u32(r, delay),
                        tick_ms: e.u32(r, tick),
                        duration_ms: e.u32(r, duration),
                        threat: e.f32(r, threat),
                    };
                    out.effects.insert(def.id, row);
                }
            }
        }
        let mut aoe = HashMap::new();
        if let Some(a) = t.aoe {
            let (id, count) = (column(a, "ID")?, column(a, "targetCount")?);
            let (min, max) = (column(a, "minRange")?, column(a, "maxRange")?);
            for r in 0..a.row_count {
                let row = AoeRow { min_range: a.f32(r, min), max_range: a.f32(r, max), target_count: a.u32(r, count) };
                aoe.insert(a.u32(r, id), row);
            }
        }
        let mut caps = HashMap::new();
        if let Some(s) = t.stack_groups {
            let (id, cap) = (column(s, "ID")?, column(s, "stackCap")?);
            caps.extend((0..s.row_count).map(|r| (s.u32(r, id), s.u32(r, cap))));
        }
        if let Some(s) = t.spell4 {
            let id = column(s, "ID")?;
            let (constraint, group) = (column(s, "spell4AoeTargetConstraintsId")?, column(s, "spell4StackGroupId")?);
            for r in 0..s.row_count {
                let extra = SpellExtra {
                    stack_cap: caps.get(&s.u32(r, group)).copied().unwrap_or(0),
                    aoe: aoe.get(&s.u32(r, constraint)).copied().unwrap_or_default(),
                    phase_delays_ms: Vec::new(),
                };
                if extra != SpellExtra::default() {
                    out.spells.insert(s.u32(r, id), extra);
                }
            }
        }
        if let Some(p) = t.phases {
            let (owner, order) = (column(p, "spell4IdOwner")?, column(p, "orderIndex")?);
            let delay = column(p, "phaseDelay")?;
            let mut by_owner: HashMap<u32, Vec<(u32, u32)>> = HashMap::new();
            for r in 0..p.row_count {
                by_owner.entry(p.u32(r, owner)).or_default().push((p.u32(r, order), p.u32(r, delay)));
            }
            for (spell, mut rows) in by_owner {
                rows.sort_by_key(|&(o, _)| o);
                out.spells.entry(spell).or_default().phase_delays_ms = rows.into_iter().map(|(_, d)| d).collect();
            }
        }
        if let Some(b) = t.base {
            let id = column(b, "ID")?;
            let names = numbered!("lasTierPointTooltipData": "00" "01" "02" "03" "04" "05" "06" "07" "08" "09");
            let data = columns(b, names)?;
            for r in 0..b.row_count {
                let row = data.map(|c| b.f32(r, c));
                if row.iter().any(|&v| v != 0.0) {
                    out.las_data.insert(b.u32(r, id), row);
                }
            }
        }
        if let Some(c) = t.cc {
            let id = column(c, "ID")?;
            let ints = columns(c, numbered!("dataInt": "00" "01" "02" "03" "04"))?;
            let floats = columns(c, numbered!("dataFloat": "00" "01" "02" "03" "04"))?;
            for r in 0..c.row_count {
                out.cc.insert(c.u32(r, id), (ints.map(|x| c.u32(r, x)), floats.map(|x| c.f32(r, x))));
            }
        }
        if let Some(h) = t.thresholds {
            let (id, duration) = (column(h, "ID")?, column(h, "thresholdDuration")?);
            let costs = columns(h, numbered!("vitalCostValue": "00" "01"))?;
            for r in 0..h.row_count {
                out.thresholds.insert(h.u32(r, id), (costs.map(|c| h.u32(r, c)), h.u32(r, duration)));
            }
        }
        Ok(out)
    }
}

/// `GameFormula` rows of [`item_budget`], for low, middle and high item levels.
const BUDGET_LOW: u32 = 0x3df;
const BUDGET_MID: u32 = 0x41;
const BUDGET_HIGH: u32 = 0xfd;

/// The item budget at `level` (`FUN_14041f1b0`), which a tooltip magnitude's parameter type 18 reads:
/// `e^(x × f1) × f0 + x^f3 × f2` with `x = level - dataint0` of the row whose levels `level` is in.
pub fn item_budget(f: &Formulas, level: u32) -> f32 {
    let row = if level < f.int(BUDGET_MID, 0, 0) {
        BUDGET_LOW
    } else if level < f.int(BUDGET_HIGH, 0, 0) {
        BUDGET_MID
    } else {
        BUDGET_HIGH
    };
    if f.row(row).is_none() {
        return 0.0;
    }
    let x = level as f32 - f.int(row, 0, 0) as f32;
    let c = |i| f.float(row, i, 0.0);
    (x * c(1)).exp() * c(0) + x.powf(c(3)) * c(2)
}

/// `FUN_140565aa0`: `assault` of the unit's Assault Power plus `support` of its Support Power. **PROVISIONAL**: the
/// softcap the client applies to units that are not players is left out; tooltips are the player's.
pub fn power_share(f: &Formulas, unit: &dyn CombatUnit, assault: f32, support: f32) -> f32 {
    assault_power(f, unit) * assault + support_power(f, unit) * support
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn texts_name_effects() {
        let mut ids = HashSet::new();
        effect_ids("$(eff=86304.input0pct) $(CC=12.dataInt00) $(spell=38779.cd) $(eff=x)", &mut ids);
        assert_eq!(ids, HashSet::from([86304, 12]));
    }
}
