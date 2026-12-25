//! Buffs on units and `Unit:GetBuffs` (`spec/rules/spell-effects.md` §4, `openstar_rules::buff`).
//!
//! A buff is a cast's target node seen from the unit: [`Units`] keeps each unit's buff entries (the client's
//! `CBuff` list at `unit + 0x15f0`, newest first) as the spell messages attach, restack and detach target nodes.
//! Each function cites the client function it mirrors:
//!
//! - attaching a node (0x07F4 / 0x0818): `FUN_140717990` creates the entry, or joins an entry of the same spell from
//!   the same caster and adds the node's stacks to it;
//! - 0x0810 / 0x0813 set a node's stacks (`FUN_140717df0`); an entry whose count drops below 1 goes;
//! - 0x0812 restarts a buff's timer (`FUN_14053f620`);
//! - a node that goes (0x0811, a stopped or finished cast) leaves its entry (`FUN_140717fa0`); the entry goes with
//!   its last node.

use mlua::{Lua, MetaMethod, UserData, UserDataMethods, Value};
use openstar_rules::buff::{self, class};
use openstar_rules::SpellCast;

use crate::cast::{CastTarget, CombatEvent};
use crate::ui_event::EventArg;
use crate::unit::{units, LuaUnit, Units};

/// One buff entry on a unit (`CBuff`, 0x60 bytes).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Buff {
    /// `buff + 0x10`: a client-wide counter (`DAT_140c1e664`, starting at 1), `idBuff`.
    pub id: u32,
    /// `buff + 0x50`.
    pub spell4_id: u32,
    /// `buff + 0x54`.
    pub target: u32,
    /// `buff + 0x58`.
    pub caster: u32,
    /// `buff + 0x1c`: the stacks of its nodes, `nCount`.
    pub count: i32,
    /// `buff + 0x20`: when its timer started, on the client clock.
    pub started_ms: u32,
    /// `buff + 0x24`, [`buff::FOREVER`] for one that never runs out.
    pub duration_ms: u32,
    /// `buff + 0x18`: the tooltip's text id.
    pub text_id: u32,
    /// `buff + 0x14` (`openstar_rules::buff::class`).
    pub class: u32,
    /// `buff + 0x40`: the casts whose nodes hold it, oldest first.
    pub casting_ids: Vec<u32>,
}

impl Units {
    /// Unit `unit`'s buffs, newest first.
    pub fn buffs(&self, unit: u32) -> Vec<Buff> {
        self.buffs.borrow().get(&unit).cloned().unwrap_or_default()
    }

    /// A buff's time remaining in ms (`FUN_140453ee0`).
    pub fn buff_time_remaining_ms(&self, b: &Buff) -> u32 {
        buff::time_remaining_ms(self.spells.get(b.spell4_id), b.started_ms, b.duration_ms, self.clock())
    }

    /// The text of a spell's text id (`en-US.bin`), empty when unknown.
    pub fn spell_text(&self, id: u32) -> &str {
        self.spell_texts.get(&id).map_or("", String::as_str)
    }

    /// `FUN_1404693c0`: unit `unit`'s buff of `spell4_id` whose first cast is still known and was cast by `caster`.
    fn find_buff(&self, unit: u32, spell4_id: u32, caster: u32) -> Option<u32> {
        let casts = self.casts.borrow();
        let buffs = self.buffs.borrow();
        buffs.get(&unit)?.iter().find_map(|b| {
            let first = casts.get(b.casting_ids.first()?)?;
            (b.spell4_id == spell4_id && first.caster == caster).then_some(b.id)
        })
    }

    fn with_buff<R>(&self, unit: u32, id: u32, f: impl FnOnce(&mut Buff) -> R) -> Option<R> {
        self.buffs.borrow_mut().get_mut(&unit)?.iter_mut().find(|b| b.id == id).map(f)
    }

    /// The buff part of `FUN_140717990`, after the node for `unit` of cast `casting_id` has its effects;
    /// `old_stacks` is the node's stack count before.
    pub(crate) fn attach_buff(&self, casting_id: u32, unit: u32, old_stacks: u16) {
        let now = self.clock();
        let (spell4_id, caster, target, cast_started, stacks, node_ms) = {
            let casts = self.casts.borrow();
            let Some(cast) = casts.get(&casting_id) else { return };
            let Some(node) = cast.targets.iter().find(|n| n.unit == unit) else { return };
            (cast.spell4_id, cast.caster, cast.target, cast.started_ms, node.stacks, node.effect_end_ms)
        };
        let spell = self.spell(spell4_id);
        if spell.hides_buff_on(unit, caster, target) {
            return;
        }
        // PROVISIONAL: the client tests the spell object's `+0x50` (not traced) with the node's `+0x48 + +0x4c`; it
        // is taken as `Spell4.spellDuration`, and the node's start delay (`+0x4c`) as 0.
        if spell.spell_duration_ms == 0 && node_ms == 0 {
            return;
        }
        if let Some(id) = self.find_buff(unit, spell4_id, caster) {
            // PROVISIONAL: the client appends the cast again when a node re-attaches; it is kept once here, so the
            // entry still goes when the node does.
            self.with_buff(unit, id, |b| {
                if !b.casting_ids.contains(&casting_id) {
                    b.casting_ids.push(casting_id);
                }
            });
            self.with_node(casting_id, unit, |n| n.buff = Some(id));
            // FUN_140717f00.
            self.add_stacks(unit, id, i32::from(stacks) - i32::from(old_stacks));
            return;
        }
        let id = self.next_buff_id.get();
        self.next_buff_id.set(id.wrapping_add(1));
        let text_id = spell.buff_text_id(unit, caster, target, |t| !self.spell_text(t).is_empty());
        let b = Buff {
            id,
            spell4_id,
            target: unit,
            caster,
            count: i32::from(stacks),
            started_ms: now,
            // FUN_1407180c0.
            duration_ms: spell.buff_duration_ms(node_ms, cast_started, now),
            text_id,
            class: spell.buff_class(),
            casting_ids: vec![casting_id],
        };
        self.buffs.borrow_mut().entry(unit).or_default().insert(0, b);
        self.with_node(casting_id, unit, |n| {
            n.buff = Some(id);
            n.started_ms = now;
        });
        self.events.borrow_mut().push(CombatEvent::BuffAdded { unit, buff_id: id, spell4_id });
        self.queue_buff("BuffAdded", unit, id);
    }

    /// Queues buff event `name` for buff `id` of `unit` as it is now.
    fn queue_buff(&self, name: &'static str, unit: u32, id: u32) {
        let b = self.buffs.borrow().get(&unit).and_then(|l| l.iter().find(|b| b.id == id).cloned());
        if let Some(b) = b {
            self.queue_buff_event(name, unit, &b);
        }
    }

    /// `FUN_140717f00` / the tail of `FUN_140717df0`: adds `delta` stacks to buff `id`; one whose count drops
    /// below 1 goes.
    fn add_stacks(&self, unit: u32, id: u32, delta: i32) {
        if delta == 0 {
            return;
        }
        let Some(count) = self.with_buff(unit, id, |b| {
            b.count += delta;
            b.count
        }) else {
            return;
        };
        if count > 0 {
            self.events.borrow_mut().push(CombatEvent::BuffUpdated { unit, buff_id: id, count });
            self.queue_buff("BuffUpdated", unit, id);
        } else {
            self.remove_buff(unit, id);
        }
    }

    /// `FUN_1404694a0`: detaches every node holding buff `id`, which takes the buff with the last.
    fn remove_buff(&self, unit: u32, id: u32) {
        let mut casts = self.casts.borrow_mut();
        for cast in casts.values_mut() {
            for n in cast.targets.iter_mut().filter(|n| n.unit == unit && n.buff == Some(id)) {
                n.buff = None;
            }
        }
        drop(casts);
        let removed = {
            let mut buffs = self.buffs.borrow_mut();
            let list = buffs.entry(unit).or_default();
            let at = list.iter().position(|b| b.id == id);
            at.map(|i| list.remove(i))
        };
        if let Some(b) = removed {
            // FUN_1405bbef0 builds the table before the entry is freed.
            self.queue_buff_event("BuffRemoved", unit, &b);
            self.events.borrow_mut().push(CombatEvent::BuffRemoved { unit, buff_id: id, spell4_id: b.spell4_id });
        }
    }

    /// `FUN_140717df0`: sets the stack count of `unit`'s node of cast `casting_id` (0x0810, and 0x0813 with one
    /// less). A node without a buff finds the one its spell and caster already have; none is created.
    pub(crate) fn set_stacks(&self, casting_id: u32, unit: u32, stacks: u16) {
        if self.get(unit).is_none() {
            return;
        }
        let Some((spell4_id, caster, delta, linked)) = ({
            let mut casts = self.casts.borrow_mut();
            casts.get_mut(&casting_id).and_then(|cast| {
                let (spell4_id, caster) = (cast.spell4_id, cast.caster);
                let node = cast.targets.iter_mut().find(|n| n.unit == unit)?;
                let delta = i32::from(stacks) - i32::from(node.stacks);
                node.stacks = stacks;
                Some((spell4_id, caster, delta, node.buff))
            })
        }) else {
            return;
        };
        let linked = match linked {
            None if stacks != 0 => {
                let found = self.find_buff(unit, spell4_id, caster);
                self.with_node(casting_id, unit, |n| n.buff = found);
                found
            }
            l => l,
        };
        if let Some(id) = linked {
            self.add_stacks(unit, id, delta);
        }
    }

    /// `FUN_14053f620` (0x0812): effect `instance_id` of `unit`'s node of cast `casting_id` now lasts `duration_ms`
    /// from now; the node's buff restarts its timer, lasting at least that long.
    pub(crate) fn set_effect_duration(&self, casting_id: u32, unit: u32, instance_id: u32, duration_ms: u32) {
        let now = self.clock();
        let Some((spell4_id, cast_started, node_ms, linked)) = ({
            let mut casts = self.casts.borrow_mut();
            casts.get_mut(&casting_id).and_then(|cast| {
                let (spell4_id, started) = (cast.spell4_id, cast.started_ms);
                let node = cast.targets.iter_mut().find(|n| n.unit == unit)?;
                node.effects.iter_mut().find(|e| e.instance_id == instance_id)?.end_ms = duration_ms;
                Some((spell4_id, started, node.effect_end_ms, node.buff))
            })
        }) else {
            return;
        };
        let Some(id) = linked else { return };
        let Some(started) = self.with_buff(unit, id, |b| b.started_ms) else { return };
        let node_ms =
            if started.wrapping_sub(now).wrapping_add(node_ms) < duration_ms { duration_ms } else { node_ms };
        self.with_node(casting_id, unit, |n| {
            n.effect_end_ms = node_ms;
            n.started_ms = now;
        });
        let duration = self.spell(spell4_id).buff_duration_ms(node_ms, cast_started, now);
        self.with_buff(unit, id, |b| {
            b.started_ms = now;
            b.duration_ms = duration;
        });
    }

    /// `FUN_140717fa0`: a node of cast `casting_id` on `unit` that held buff `id` is gone. The buff goes with its
    /// last cast; otherwise its timer is the start of its first remaining cast's node on the unit.
    pub(crate) fn detach_buff(&self, casting_id: u32, unit: u32, id: u32) {
        let first = self.with_buff(unit, id, |b| {
            if let Some(i) = b.casting_ids.iter().position(|&c| c == casting_id) {
                b.casting_ids.remove(i);
            }
            b.casting_ids.first().copied()
        });
        match first {
            None => {}
            Some(None) => self.remove_buff(unit, id),
            Some(Some(first)) => {
                let started = self
                    .casts
                    .borrow()
                    .get(&first)
                    .and_then(|c| c.targets.iter().find(|n| n.unit == unit).map(|n| n.started_ms));
                if let Some(started) = started {
                    self.with_buff(unit, id, |b| b.started_ms = started);
                }
            }
        }
    }

    /// Detaches the buffs of nodes that went.
    pub(crate) fn detach_nodes(&self, casting_id: u32, nodes: impl IntoIterator<Item = CastTarget>) {
        for n in nodes {
            if let Some(id) = n.buff {
                self.detach_buff(casting_id, n.unit, id);
            }
        }
    }

    fn with_node(&self, casting_id: u32, unit: u32, f: impl FnOnce(&mut CastTarget)) {
        if let Some(n) =
            self.casts.borrow_mut().get_mut(&casting_id).and_then(|c| c.targets.iter_mut().find(|n| n.unit == unit))
        {
            f(n);
        }
    }
}

/// A Lua `Spell` (`Game.Spell`, methods table `0x140c5a480`): a handle on a `Spell4` id (`FUN_1403d3470`). Each
/// getter resolves the spell (`FUN_1403acd90`) and answers nil (or its default) when the tables do not have it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LuaSpell(pub u32);

/// Runs `f` on the spell a handle names, or returns `missing`.
fn with_spell<R: mlua::IntoLua>(
    lua: &Lua,
    id: u32,
    missing: R,
    f: impl FnOnce(&Units, &SpellCast) -> R,
) -> mlua::Result<Value> {
    let v = match units(lua) {
        Some(u) => match u.spells.get(id) {
            Some(s) => f(&u, s),
            None => missing,
        },
        None => missing,
    };
    mlua::IntoLua::into_lua(v, lua)
}

impl UserData for LuaSpell {
    fn add_methods<M: UserDataMethods<Self>>(m: &mut M) {
        // `__eq` (0x1405e7fd0): the same spell id.
        m.add_meta_method(MetaMethod::Eq, |_, this, other: mlua::AnyUserData| {
            Ok(other.borrow::<LuaSpell>().map(|o| *o == *this).unwrap_or(false))
        });
        // 0x1405e95f0: descriptor `+0x00`.
        m.add_method("GetId", |lua, this, ()| with_spell(lua, this.0, None, |_, _| Some(this.0 as f64)));
        // 0x1405e96a0: `+0x04`.
        m.add_method("GetBaseSpellId", |lua, this, ()| with_spell(lua, this.0, None, |_, s| Some(s.base_id as f64)));
        // 0x1405e9840: `+0x08`, 0 for an unknown spell.
        m.add_method("GetTier", |lua, this, ()| with_spell(lua, this.0, 0.0, |_, s| f64::from(s.tier)));
        // 0x1405ec060: `+0x18`.
        m.add_method("GetCastMethod", |lua, this, ()| {
            with_spell(lua, this.0, None, |_, s| Some(s.cast_method as f64))
        });
        // 0x1405ec110: `+0xf4`.
        m.add_method("GetSchool", |lua, this, ()| with_spell(lua, this.0, None, |_, s| Some(s.school as f64)));
        // 0x1405ec1c0: `+0xf8`.
        m.add_method("GetClass", |lua, this, ()| with_spell(lua, this.0, None, |_, s| Some(s.spell_class as f64)));
        // 0x1405eb710: `+0x10c` bit 0x4000000, false for an unknown spell.
        m.add_method("IsBeneficial", |lua, this, ()| with_spell(lua, this.0, false, |_, s| s.beneficial));
        // 0x1405e9750: the text of the spell record's `+0x10` (`Spell4Base.localizedTextIdName`).
        m.add_method("GetName", |lua, this, ()| {
            with_spell(lua, this.0, None, |u, s| Some(u.spell_text(s.name_text_id).to_string()))
        });
        // 0x1405e9900: `{ strName, eTier, bCanLearn, bIsKnown }` of the schematic it teaches, nil for a spell that
        // teaches none: its tradeskill's name, its tier, whether the player's active tradeskill has that tier, and
        // whether they know it.
        m.add_method("GetTradeskillRequirements", |lua, this, ()| {
            let Some(u) = units(lua) else { return Ok(None) };
            let tables = u.tradeskill_tables();
            let Some((id, row)) = tables.taught.get(&this.0).and_then(|id| Some((id, tables.schematics.get(id)?))) else {
                return Ok(None);
            };
            let Some(def) = tables.tradeskills.get(&row.tradeskill) else { return Ok(None) };
            let profession = u.profession(row.tradeskill);
            let t = lua.create_table()?;
            t.set("strName", def.name.as_str())?;
            t.set("eTier", row.tier)?;
            t.set("bCanLearn", profession.as_ref().is_some_and(|p| if p.active { p.tier } else { 0 } >= row.tier))?;
            t.set("bIsKnown", profession.is_some_and(|p| p.known.contains(id)))?;
            Ok(Some(t))
        });
        // 0x1405edef0: `Spell4Base.icon` (`FUN_1405645b0`).
        m.add_method("GetIcon", |lua, this, ()| {
            with_spell(lua, this.0, None, |u, _| Some(u.spells.icon(this.0).to_string()))
        });
        // 0x1405ea630 / 0x1405ea720: seconds; 0 without a player or for an unknown spell.
        m.add_method("GetCooldownTime", |lua, this, ()| {
            Ok(units(lua).map_or(0.0, |u| u.cooldown_time_ms(this.0) as f32 as f64 * 0.001))
        });
        m.add_method("GetCooldownRemaining", |lua, this, ()| {
            Ok(units(lua).map_or(0.0, |u| {
                if u.player().is_none() { 0.0 } else { u.cooldown_remaining_ms(this.0) as f32 as f64 * 0.001 }
            }))
        });
        add_tooltip_methods(m);
    }
}

/// Milliseconds as the client gives them to Lua: `float(ms) * 0.001`.
fn secs(ms: u32) -> f64 {
    ms as f32 as f64 * 0.001
}

/// The spell a `ChargeRelease` (method 7) spell's flags come from (`FUN_1405ee640` / `FUN_1405ee4a0`): its first
/// threshold's spell when that is known, else the spell itself.
fn flag_spell<'a>(u: &'a Units, id: u32, s: &'a SpellCast) -> &'a SpellCast {
    if s.cast_method != crate::openstar_rules::cast::method::CHARGE_RELEASE {
        return s;
    }
    u.spells.thresholds(id).first().and_then(|&(c, _)| u.spells.get(c)).unwrap_or(s)
}

/// The `Spell` tooltip getters `ToolTips.lua` reads. Their texts go through the formatter with no arguments
/// (`FUN_1400b7660`, [`Units::spell_text_formatted`]).
fn add_tooltip_methods<M: UserDataMethods<LuaSpell>>(m: &mut M) {
    // 0x1405e9d50: `Spell4.castTime`. PROVISIONAL: the Creature2 activate override (`spellMgr + 0x598`) for a unit
    // with an activate record is not modelled; the player has none.
    m.add_method("GetCastTime", |lua, this, ()| with_spell(lua, this.0, 0.0, |_, s| secs(s.cast_time_ms)));
    // 0x1405e9e30: `Spell4.tooltipCastTime`.
    m.add_method("GetCastTimeOverride", |lua, this, ()| {
        with_spell(lua, this.0, 0.0, |_, s| secs(s.tooltip_cast_time_ms))
    });
    // 0x1405e9f00 / 0x1405ea130: the cast and cost info texts, "" without one; the number 0 for an unknown spell.
    m.add_method("GetCastInfoString", |lua, this, ()| match units(lua).filter(|u| u.spells.get(this.0).is_some()) {
        Some(u) => mlua::IntoLua::into_lua(u.spell_text_formatted(u.spells.get(this.0).unwrap().cast_info_text_id), lua),
        None => Ok(Value::Integer(0)),
    });
    m.add_method("GetCostInfoString", |lua, this, ()| match units(lua).filter(|u| u.spells.get(this.0).is_some()) {
        Some(u) => mlua::IntoLua::into_lua(u.spell_text_formatted(u.spells.get(this.0).unwrap().cost_info_text_id), lua),
        None => Ok(Value::Integer(0)),
    });
    // 0x1405ea360: `Spell4.thresholdTime`, or for `ChargeRelease` the sum of its `Spell4Thresholds` durations.
    m.add_method("GetThresholdTime", |lua, this, ()| {
        with_spell(lua, this.0, 0.0, |u, s| {
            if s.cast_method == crate::openstar_rules::cast::method::CHARGE_RELEASE {
                secs(u.spells.thresholds(this.0).iter().map(|&(_, d)| d).sum())
            } else {
                secs(s.threshold_time_ms)
            }
        })
    });
    // 0x1405ea490 / 0x1405ea560: `Spell4.targetMinRange` / `targetMaxRange` (the activate override as above).
    m.add_method("GetMinimumRange", |lua, this, ()| with_spell(lua, this.0, 0.0, |_, s| f64::from(s.min_range)));
    m.add_method("GetMaximumRange", |lua, this, ()| with_spell(lua, this.0, 0.0, |_, s| f64::from(s.max_range)));
    // 0x1405ea980: `{ eVital, nValue }` per innate cost with a type in 1..31 and a cost; a Focus (15) cost times
    // the player's focus cost modifier (`FUN_140462a90`), truncated.
    m.add_method("GetCasterInnateCosts", |lua, this, ()| {
        let Some(u) = units(lua) else { return Ok(Value::Nil) };
        let Some(s) = u.spells.get(this.0) else { return Ok(Value::Nil) };
        let t = lua.create_table()?;
        for &(vital, cost) in &s.innate_costs {
            if vital == 0 || vital >= 31 || cost == 0 {
                continue;
            }
            let value = if vital == 15 {
                let modifier = u
                    .player()
                    .and_then(|p| u.get(p))
                    .map_or(1.0, |p| crate::openstar_rules::combat::focus_cost_modifier(u.formulas(), &*p));
                (cost as f32 * modifier) as i32 as i64
            } else {
                cost.into()
            };
            let e = lua.create_table()?;
            e.set("eVital", vital)?;
            e.set("nValue", value)?;
            t.push(e)?;
        }
        Ok(Value::Table(t))
    });
    // 0x1405eb7d0: `{ eVital, nValue, eEval }` per caster innate requirement with a value above 0.
    m.add_method("GetCasterInnateRequirements", |lua, this, ()| {
        let Some(u) = units(lua) else { return Ok(Value::Nil) };
        let Some(s) = u.spells.get(this.0) else { return Ok(Value::Nil) };
        let t = lua.create_table()?;
        for &(vital, value, eval) in &s.innate_requirements {
            if value as i32 <= 0 {
                continue;
            }
            let e = lua.create_table()?;
            e.set("eVital", vital)?;
            e.set("nValue", value)?;
            e.set("eEval", eval)?;
            t.push(e)?;
        }
        Ok(Value::Table(t))
    });
    // 0x1405ed640: the channel record, for cast methods 1 and 3 only.
    m.add_method("GetChannelData", |lua, this, ()| {
        let Some(u) = units(lua) else { return Ok(Value::Nil) };
        let Some((delay, max, pulse)) = u.spells.get(this.0).and_then(SpellCast::channel_record) else {
            return Ok(Value::Nil);
        };
        let t = lua.create_table()?;
        t.set("fMaxTime", secs(max))?;
        t.set("fInitialDelay", secs(delay))?;
        t.set("fPulseTime", secs(pulse))?;
        Ok(Value::Table(t))
    });
    // 0x1405eb3c0: the player's class's `SpellLevel.characterLevel` for the spell; nil without a player or row.
    m.add_method("GetRequiredLevel", |lua, this, ()| {
        let Some(u) = units(lua) else { return Ok(None) };
        let Some(class) = u.player().and_then(|p| u.get(p)).map(|p| p.class_id) else { return Ok(None) };
        if class >= 23 || u.spells.get(this.0).is_none() {
            return Ok(None);
        }
        Ok(u.spells.required_level(class, this.0))
    });
    // 0x1405eedb0: with `propertyFlags` bit 31, the `Spell4ServiceTokenCost` row's cost in service tokens.
    m.add_method("GetSpellServiceTokenCost", |lua, this, ()| {
        let Some(u) = units(lua) else { return Ok(None) };
        if !u.spells.get(this.0).is_some_and(|s| s.property_flags & 0x8000_0000 != 0) {
            return Ok(None);
        }
        Ok(Some(crate::money::Money::account(
            crate::death::SERVICE_TOKENS,
            u.spells.service_token_cost(this.0).into(),
        )))
    });
    // 0x1405eaec0: the four tooltip texts, always all present.
    m.add_method("GetTooltips", |lua, this, ()| {
        let Some(u) = units(lua) else { return Ok(Value::Nil) };
        let Some(s) = u.spells.get(this.0) else { return Ok(Value::Nil) };
        let t = lua.create_table()?;
        t.set("strLASTooltip", u.spell_text_formatted(s.description_text_id))?;
        t.set("strCasterTooltip", u.spell_text_formatted(s.icon_text_ids[0]))?;
        t.set("strPrimaryTargetTooltip", u.spell_text_formatted(s.icon_text_ids[1]))?;
        t.set("strSecondaryTargetTooltip", u.spell_text_formatted(s.icon_text_ids[2]))?;
        Ok(Value::Table(t))
    });
    // 0x1405ee640: `propertyFlags` bit 26 (of the first threshold spell for `ChargeRelease`).
    m.add_method("IsFreeformTarget", |lua, this, ()| {
        with_spell(lua, this.0, false, |u, s| flag_spell(u, this.0, s).property_flags & 0x400_0000 != 0)
    });
    // 0x1405ee7b0: `propertyFlags` bit 9.
    m.add_method("IsMovingInterrupted", |lua, this, ()| {
        with_spell(lua, this.0, false, |_, s| s.property_flags & 0x200 != 0)
    });
    // 0x1405ee4a0: `FUN_1403b4ec0` on the spell (or its first threshold spell).
    m.add_method("IsSelfSpell", |lua, this, ()| with_spell(lua, this.0, false, |u, s| flag_spell(u, this.0, s).is_self()));
    // 0x1405eecf0: `uiFlags` bit 11.
    m.add_method("ShouldHideCooldownInTooltip", |lua, this, ()| {
        with_spell(lua, this.0, false, |_, s| s.ui_flags & 0x800 != 0)
    });
    // 0x1405edff0: the charge record, nil without a player or charges. PROVISIONAL: the bonus charges
    // (`world + 0x6db8`, effect 90) are not tracked, so the spell's own count is the maximum.
    m.add_method("GetAbilityCharges", |lua, this, ()| {
        let Some(u) = units(lua) else { return Ok(Value::Nil) };
        let Some(s) = u.spells.get(this.0) else { return Ok(Value::Nil) };
        let Some(player) = u.player().and_then(|p| u.get(p)) else { return Ok(Value::Nil) };
        let [count, recharge_ms, recharge_count] = s.charges;
        if count == 0 {
            return Ok(Value::Nil);
        }
        let cdr = player.props.get(crate::openstar_rules::unit::prop::COOLDOWN_REDUCTION_MODIFIER);
        let t = lua.create_table()?;
        // FUN_1405a6c30 and FUN_1405a6f40, which is 100 for an ability the server told no charges of.
        let (left, recharge) = u.charges_told(s.base_id).unwrap_or((0, 100.0));
        t.set("nChargesRemaining", left)?;
        t.set("nChargesMax", count)?;
        t.set("fRechargeTime", secs((recharge_ms as f32 * cdr) as u32))?;
        t.set("nRechargeCount", recharge_count)?;
        t.set("fRechargePercentRemaining", recharge)?;
        Ok(Value::Table(t))
    });
    // 0x1405ee870 / 0x1405eeab0: the LAS tier and per-tier-point texts; nil for an unknown spell.
    m.add_method("GetLasTierDesc", |lua, this, ()| {
        with_spell(lua, this.0, None, |u, s| Some(u.spell_text_formatted(s.las_tier_text_id)))
    });
    m.add_method("GetLasBonusEachTierDesc", |lua, this, ()| {
        with_spell(lua, this.0, None, |u, s| Some(u.spell_text_formatted(s.las_tier_point_text_id)))
    });
}

/// One buff as `FUN_1405bc680` builds its table: `idBuff`, `unitCaster` and `unitTarget` (when the client knows
/// them), `splEffect`, `strTooltip`, `fTimeRemaining` (seconds) and `nCount`. **PROVISIONAL**: `strTooltip` is
/// formatted without the arguments the client adds (`CasterItemLevel` and the rest).
fn buff_table(lua: &Lua, u: &Units, b: &Buff) -> mlua::Result<Value> {
    EventArg::Table(u.buff_fields(b)).into_value(lua)
}

impl Units {
    /// The keys of a buff's Lua table (`FUN_1405bc680`), shared by `GetBuffs` and the buff events.
    pub(crate) fn buff_fields(&self, b: &Buff) -> Vec<(&'static str, EventArg)> {
        vec![
            ("idBuff", EventArg::Int(b.id.into())),
            ("unitCaster", self.unit_arg(b.caster)),
            ("unitTarget", self.unit_arg(b.target)),
            ("splEffect", self.spell_arg(b.spell4_id)),
            ("strTooltip", EventArg::Str(self.spell_text_formatted(b.text_id))),
            ("fTimeRemaining", EventArg::Float(self.buff_time_remaining_ms(b) as f32 as f64 * 0.001)),
            ("nCount", EventArg::Int(b.count.into())),
        ]
    }
}

/// `Unit:GetBuffs` (`FUN_1406538a0`): `{ arHarmful = {...}, arBeneficial = {...} }`, each newest first; nil for a
/// unit the client does not know.
pub(crate) fn add_buff_methods<M: UserDataMethods<LuaUnit>>(m: &mut M) {
    m.add_method("GetBuffs", |lua, this, ()| {
        let Some(u) = units(lua) else { return Ok(Value::Nil) };
        if u.get(this.0).is_none() {
            return Ok(Value::Nil);
        }
        let buffs = u.buffs(this.0);
        let out = lua.create_table()?;
        for (key, side) in [("arHarmful", class::HARMFUL), ("arBeneficial", class::BENEFICIAL)] {
            let list = lua.create_table()?;
            // FUN_1404692d0 with only a side bit asked for.
            for (i, b) in buffs.iter().filter(|b| b.class & side != 0).enumerate() {
                list.set(i + 1, buff_table(lua, &u, b)?)?;
            }
            out.set(key, list)?;
        }
        Ok(Value::Table(out))
    });
}
