//! The values the client's texts take from the game (`FUN_1400b8010`): `$(eff=86304.input0pct)`, `$(spell=38779.cd)`,
//! `$(creature=12)`, ... (`spec/rules/text-formatter.md` §4).

use std::rc::Rc;

use mlua::Lua;
use openstar_rules::combat::focus_cost_modifier;
use openstar_rules::spell::tooltip_magnitude;
use openstar_rules::tooltip_data::{item_budget, power_share, EffectRow, TooltipData};
use openstar_rules::unit::CombatUnit;

use crate::item::ItemData;
use crate::unit::Units;
use crate::weasel::{float_text, percent_text, seconds_text, Arg, Tokens};

impl Units {
    /// The same store with the rows the spell texts' tokens read.
    pub fn with_tooltip_data(mut self, data: TooltipData) -> Units {
        self.tooltip_data = data;
        self
    }

    /// Spell text `id` as the client shows it: formatted, with no arguments (`FUN_1400b7660`).
    pub fn spell_text_formatted(&self, id: u32) -> String {
        crate::weasel::format(self.spell_text(id), &[], Some(&GameTokens { units: self, items: None }))
    }

    /// `text` with named variables and the game's values.
    pub(crate) fn format_text(&self, text: &str, vars: &[(&str, String)]) -> String {
        self.format_args(text, &crate::weasel::named_args(vars))
    }

    /// `text` with these arguments and the game's values.
    pub(crate) fn format_args(&self, text: &str, args: &[Arg]) -> String {
        crate::weasel::format(text, args, Some(&GameTokens { units: self, items: None }))
    }
}

/// `String_GetWeaselString` with the game's tokens, where there is a unit store.
pub(crate) fn format(lua: &Lua, text: &str, args: &[Arg]) -> String {
    match crate::unit::units(lua) {
        Some(u) => {
            let tokens = GameTokens { units: &u, items: Some(crate::item::data(lua)) };
            crate::weasel::format(text, args, Some(&tokens))
        }
        None => crate::weasel::format(text, args, None),
    }
}

struct GameTokens<'a> {
    units: &'a Units,
    items: Option<Rc<ItemData>>,
}

impl Tokens for GameTokens<'_> {
    /// **PROVISIONAL**: a creature, item, virtual item or achievement whose row has no text at all prints
    /// "##-- Creature 12 not found -##" and the like in the client, and nothing here; `$?p` finds no group.
    fn token(&self, kind: &str, id: u32, prop: Option<&str>) -> Option<String> {
        let u = self.units;
        let data = &u.tooltip_data;
        let lower = prop.map(str::to_ascii_lowercase);
        let p = lower.as_deref();
        match kind {
            "item" => self.items.as_ref().and_then(|d| Some(d.text(d.items.get(&id)?.name_text).to_string())),
            "vitem" => self.items.as_ref().and_then(|d| Some(d.text(d.virtual_items.get(&id)?.name_text).to_string())),
            "creature" => u.creature_names.get(&id).cloned(),
            "schematic" => self.schematic(id),
            // FUN_1404de340: `localizedTextIdTitle`.
            "achievement" => u.achievement_title(id),
            "keybinding" => u.key_bindings().token_text(id),
            "spell" => self.spell(id, p.unwrap_or("")),
            "eff" => Some(self.effect(data.effects.get(&id)?, p?)),
            "cc" => {
                let (ints, floats) = data.cc.get(&data.effects.get(&id)?.data[7])?;
                Some(ints_and_floats(ints, floats, p?))
            }
            "smod" => Some(modification(data.modifications.get(&id)?, p?)),
            "emod" => Some(modification(data.effect_modifications.get(&id)?, p?)),
            "thrsh" => {
                let &(costs, duration) = data.thresholds.get(&id)?;
                Some(self.threshold(costs, duration, p?))
            }
            "gf" => {
                let row = u.formulas().row(id)?;
                Some(ints_and_floats(&row.ints, &row.floats, p?))
            }
            _ => None,
        }
    }

    fn bind_point(&self) -> Option<String> {
        self.units.bind_point_name().map(str::to_string)
    }
}

/// The number after `name` in `prop` ("data03", "lasData09ms"), below `limit` (vtable `+0xb8`).
fn index(prop: &str, name: &str, limit: usize) -> Option<usize> {
    let rest = &prop[prop.find(name)? + name.len()..];
    let digits = rest.bytes().take_while(u8::is_ascii_digit).count();
    rest[..digits].parse().ok().filter(|&n| n < limit)
}

/// A float as `prop` asks: a percentage added to or taken from 100%, a percentage, or the number.
fn variant(v: f32, prop: &str) -> String {
    let abs = if prop.contains("abs") { v.abs() } else { v };
    if prop.contains("pctadd") {
        percent_text((v * 1000.0 - 1000.0 + 0.5) as i32)
    } else if prop.contains("pctsub") {
        percent_text((1000.0 - v * 1000.0 + 0.5) as i32)
    } else if prop.contains("pct") {
        percent_text((abs * 1000.0) as i32)
    } else {
        float_text(abs)
    }
}

fn seconds(ms: u32) -> String {
    seconds_text(ms as f32 * 0.001)
}

/// `dataIntNN` and `dataFloatNN` (`FUN_1404e01e0`).
fn ints_and_floats(ints: &[u32; 5], floats: &[f32; 5], prop: &str) -> String {
    if let Some(i) = index(prop, "dataint", 5) {
        return if prop.contains("ms") { seconds(ints[i]) } else { (ints[i] as i32).to_string() };
    }
    index(prop, "datafloat", 5).map_or(String::new(), |i| float_value(floats[i], prop))
}

/// `modNN` of a `Spell4Modification` or `Spell4EffectModification` row.
fn modification(data: &[f32; 4], prop: &str) -> String {
    index(prop, "mod", 4).map_or(String::new(), |i| float_value(data[i], prop))
}

fn float_value(v: f32, prop: &str) -> String {
    if prop.contains("ms") {
        seconds_text(v * 0.001)
    } else if prop.contains("rawint") {
        (v as i32).to_string()
    } else {
        variant(v, prop)
    }
}

/// A threat multiplier, a percentage unless `prop` says otherwise.
fn threat(v: f32, prop: &str) -> String {
    if prop.contains("pct") { variant(v, prop) } else { percent_text((v * 1000.0) as i32) }
}

impl GameTokens<'_> {
    /// `FUN_1404de160`: a schematic's own name, else its output item's, when that item exists.
    fn schematic(&self, id: u32) -> Option<String> {
        let tables = self.units.tradeskill_tables();
        let output = tables.schematics.get(&id)?.output;
        let own = tables.schematic_names.get(&id).filter(|n| !n.is_empty());
        let item = self.items.as_ref().and_then(|d| Some(d.text(d.items.get(&output)?.name_text)));
        own.map(String::as_str).or(item).map(str::to_string)
    }

    fn with_player<R>(&self, f: impl FnOnce(Option<&dyn CombatUnit>) -> R) -> R {
        match self.units.player().and_then(|p| self.units.get(p)) {
            Some(p) => f(Some(&*p)),
            None => f(None),
        }
    }

    fn focus_cost(&self, cost: f32) -> f32 {
        cost * self.with_player(|p| p.map_or(1.0, |p| focus_cost_modifier(self.units.formulas(), p)))
    }

    /// `FUN_1404de8d0`. **PROVISIONAL**: the player's modified copy of an effect (`world + 0x7d38`) is not modelled,
    /// nor the factor `FUN_1402479c0` gives the item budget of effect type 11; the `CasterItemLevel` argument is
    /// the player's level.
    fn effect(&self, e: &EffectRow, prop: &str) -> String {
        if index(prop, "input", 4).is_some() {
            let v = self.with_player(|p| {
                let f = self.units.formulas();
                let budget = item_budget(f, p.map_or(1, |p| p.effective_level()));
                tooltip_magnitude(f, p, None, budget, &e.def)
            });
            let v = if prop.contains("abs") { v.abs() } else { v };
            return (v.round() as i32).to_string();
        }
        if let Some(i) = index(prop, "data", 10) {
            let (bits, float) = (e.data[i], f32::from_bits(e.data[i]));
            return if prop.contains("msf") {
                let s = float * 0.001;
                seconds_text(if prop.contains("abs") { s.abs() } else { s })
            } else if prop.contains("ms") {
                seconds(bits)
            } else if prop.contains("rawint") {
                let v = bits as i32;
                (if prop.contains("abs") { v.wrapping_abs() } else { v }).to_string()
            } else {
                variant(float, prop)
            };
        }
        if prop.contains("ticktimems") {
            seconds(e.tick_ms)
        } else if prop.contains("durationms") {
            seconds(e.duration_ms)
        } else if prop.contains("durationm") {
            float_text(e.duration_ms as f32 * 1.666_666_7e-5)
        } else if prop.contains("durationh") {
            float_text(e.duration_ms as f32 * 2.777_778e-7)
        } else if prop.contains("delayms") {
            seconds(e.delay_ms)
        } else if prop.contains("threat") {
            threat(e.threat, prop)
        } else {
            String::new()
        }
    }

    /// `FUN_1404df2c0`: the spell's name when the property prints nothing.
    fn spell(&self, id: u32, prop: &str) -> Option<String> {
        let s = self.units.spells.get(id)?;
        let text = self.spell_property(id, prop);
        Some(if text.is_empty() { self.units.spell_text(s.name_text_id).to_string() } else { text })
    }

    fn spell_property(&self, id: u32, prop: &str) -> String {
        let u = self.units;
        let Some(s) = u.spells.get(id) else { return String::new() };
        let extra = u.tooltip_data.spells.get(&id).cloned().unwrap_or_default();
        let has = |p: &str| prop.contains(p);
        if has("casttime") {
            return seconds(if s.tooltip_cast_time_ms != 0 { s.tooltip_cast_time_ms } else { s.cast_time_ms });
        }
        if has("cd") {
            return seconds(s.cooldown_ms);
        }
        if has("sc") {
            return extra.stack_cap.to_string();
        }
        if has("auraduration") {
            return seconds(s.spell_duration_ms);
        }
        let [charges, recharge_ms, recharge_count] = s.charges;
        if has("chargetotal") {
            return charges.to_string();
        }
        if has("rechargetime") {
            return ((recharge_ms as f32 * 0.001 + 0.5) as i32).to_string();
        }
        if has("rechargeamount") {
            return recharge_count.to_string();
        }
        if has("totalduration") {
            return seconds(s.threshold_time_ms);
        }
        for (name, (_, cost)) in ["cost0", "cost1"].into_iter().zip(s.innate_costs) {
            if has(name) {
                return cost.to_string();
            }
        }
        if has("minrange") {
            return float_text(s.min_range);
        }
        if has("maxrange") {
            return float_text(s.max_range);
        }
        let (delay, max, pulse) = s.channel_record().unwrap_or_default();
        for (name, ms) in [("channelmax", max), ("channelpulse", pulse), ("channeldelay", delay)] {
            if has(name) {
                return seconds(ms);
            }
        }
        if has("lasdata") {
            let row = u.tooltip_data.las_data.get(&s.base_id).copied().unwrap_or_default();
            return index(prop, "lasdata", 10).map_or(String::new(), |i| self.las_data(row[i], prop));
        }
        if has("aoemax") {
            return (extra.aoe.max_range as i32).to_string();
        }
        if has("aoemin") {
            return (extra.aoe.min_range as i32).to_string();
        }
        if has("aoetc") {
            return extra.aoe.target_count.to_string();
        }
        if has("tooltip") {
            let [caster, primary, secondary] = s.icon_text_ids;
            let texts = [("ctooltip", caster), ("pttooltip", primary), ("sttooltip", secondary)];
            let text = texts.into_iter().chain([("abtooltip", s.description_text_id)]).find(|(name, _)| has(name));
            return text.map_or(String::new(), |(_, id)| u.spell_text(id).to_string());
        }
        if has("mpms") {
            return seconds(extra.phase_delays_ms.iter().sum());
        }
        match index(prop, "mp", usize::MAX) {
            Some(i) => seconds(extra.phase_delays_ms.iter().take(i + 1).sum()),
            None => String::new(),
        }
    }

    /// A `lasTierPointTooltipData` value.
    fn las_data(&self, v: f32, prop: &str) -> String {
        let has = |p: &str| prop.contains(p);
        let abs = if has("abs") { v.abs() } else { v };
        let power = |a: f32, s: f32| {
            let v = self.with_player(|p| p.map_or(0.0, |p| power_share(self.units.formulas(), p, a, s)));
            ((v + 0.5) as i32).to_string()
        };
        if has("ms") {
            seconds_text(abs * 0.001)
        } else if has("rawint") {
            (abs as i32).to_string()
        } else if has("asdmg") {
            power(v, v)
        } else if has("admg") {
            power(v, 0.0)
        } else if has("sdmg") {
            power(0.0, v)
        } else if has("cost") {
            ((self.focus_cost(v) + 0.5) as i32).to_string()
        } else {
            variant(v, prop)
        }
    }

    /// `costN` and the duration in ms of a `Spell4Thresholds` row.
    fn threshold(&self, costs: [u32; 2], duration_ms: u32, prop: &str) -> String {
        if let Some(i) = index(prop, "cost", 2) {
            let cost = self.focus_cost(costs[i] as f32);
            return if prop.contains("rawint") { ((cost + 0.5) as i32).to_string() } else { float_text(cost) };
        }
        if prop.contains("ms") { seconds(duration_ms) } else { String::new() }
    }
}

#[cfg(test)]
mod tests {
    use std::collections::HashMap;
    use std::rc::Rc;

    use openstar_rules::Formulas;

    use super::*;
    use crate::crafting::CraftingTables;
    use crate::item::Item2Row;
    use crate::tradeskill::SchematicRow;

    #[test]
    fn a_schematic_is_named_by_itself_or_its_output() {
        let mut crafting = CraftingTables::default();
        let row = |output| SchematicRow { output, ..SchematicRow::default() };
        crafting.tradeskill.index_schematics([(1, row(500)), (2, row(500)), (3, row(501))]);
        crafting.tradeskill.schematic_names.insert(2, "Iron Bar".into());
        let units = Units::new(Formulas::from_rows([])).with_crafting_tables(crafting);
        let rows = [Item2Row { id: 500, name_text: 9, ..Item2Row::default() }];
        let mut items = ItemData::from_rows(&rows, HashMap::new(), HashMap::new(), HashMap::new(), HashMap::new());
        items.texts.insert(9, "Leather Scrap{p:Scraps of Leather}".into());
        let tokens = GameTokens { units: &units, items: Some(Rc::new(items)) };
        let text = "Craft $m(schematic=1), $n(schematic=1) and $m(schematic=2)$(schematic=3).";
        assert_eq!(crate::weasel::format(text, &[], Some(&tokens)), "Craft Scraps of Leather, Leather Scrap and Iron Bars.");
    }
}
