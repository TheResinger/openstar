//! Combat state around the casts: tagging, health limits, crowd control, threat and the local player's
//! cooldowns. Each handler cites the client function or spec it mirrors (`spec/protocol/_COMBAT.md`).

use openstar_rules::creature::effective_level;
use openstar_rules::screen_effect::{ScreenChange, Wanted, CC_BLIND};
use openstar_rules::CcHold;
use openstar_wire::AnyMessage;

use crate::cast::CombatEvent;
use crate::unit::{CcEntry, ClientRequest, UnitState, Units};

/// `CCStates.tbl` ids run 0..=27 (`0x140c38870`); the bindings refuse anything past them.
pub const CC_STATES: u8 = 28;

/// One entry of the local player's cooldown list (`player + 0x1608`, 0x0804 SpellCooldown).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Cooldown {
    /// `entry + 0x04`: 0 = global cooldown, 1 = one spell, 2 = a cooldown group (`SpellCoolDown.tbl`), 3 = the lock
    /// after an item move ([`Units::lock_moves`]).
    pub kind: u8,
    /// `entry + 0x08`.
    pub spell4_id: u32,
    /// `entry + 0x0c`: the spell for kind 1, the group for kind 2.
    pub cooldown_id: u32,
    /// The client clock when it (re)started, and its length.
    pub started_ms: u32,
    pub duration_ms: u32,
}

impl Cooldown {
    pub fn remaining_ms(&self, clock: u32) -> u32 {
        self.duration_ms.saturating_sub(clock.wrapping_sub(self.started_ms))
    }
}

/// What a button shows of its spell's cooldown ([`Units::shown_cooldown`]).
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct ShownCooldown {
    /// The part of the cooldown that is gone (display `+0x84`), 0 with none. 1 while a channelled spell, or one that
    /// shares a cooldown group with it, is being cast.
    pub fraction: f32,
    /// It is the global cooldown (display `+0x80`).
    pub global: bool,
    /// What is left (display `+0x88`).
    pub remaining_ms: u32,
}

impl Units {
    /// How hard the fight is, which the music goes by (`world + 0x7a10`): `None` while the controlled unit is out of
    /// combat, else the greatest level differential ([`Self::level_differential`], 1 to 9) from the player to the
    /// creatures fighting them, 0 for none. `FUN_140472f70` raises it with each creature's, so the caller keeps the
    /// greatest until the fight is over.
    pub fn combat_difficulty(&self) -> Option<u32> {
        let units = self.units.borrow();
        let controlled = self.controlled_unit()?;
        let player = self.player().unwrap_or(controlled);
        units.get(&controlled).filter(|unit| unit.in_combat)?;
        let level = units.get(&player).map_or(0, |unit| effective_level(unit.level, unit.scaled_level));
        // The kinds of `FUN_140472f70`'s switch that count.
        let fighting = units.values().filter(|unit| {
            matches!(unit.kind, 0 | 13 | 24 | 25) && unit.in_combat && [controlled, player].contains(&unit.target)
        });
        let differential = |unit: &UnitState| {
            self.level_differential(level, effective_level(unit.level, unit.scaled_level))
        };
        Some(fighting.map(differential).max().unwrap_or(0))
    }

    /// Takes the combat-state messages; false for any other.
    pub(crate) fn apply_combat_state(&self, msg: &AnyMessage) -> bool {
        match msg {
            // FUN_14045bcd0: untagging also clears the per-viewer flag. The local player is skipped.
            AnyMessage::UnitTaggerUpdate(m) if Some(m.unit_id) != self.player() => {
                self.update(m.unit_id, |u| {
                    u.tagger_unit_id = m.tagger_unit_id;
                    u.tagger_group_id = m.tagger_group_id;
                    if m.tagger_unit_id == 0 && m.tagger_group_id == 0 {
                        u.tagged_by_me = false;
                    }
                });
            }
            AnyMessage::UnitTaggerUpdate(_) => {}
            AnyMessage::UnitTaggedByMe(m) => {
                self.update(m.unit_id, |u| u.tagged_by_me = m.tagged_by_me);
            }
            AnyMessage::UnitGroupChanged(m) => {
                self.update(m.unit_id, |u| u.group_id = m.group_id);
            }
            AnyMessage::UnitHealthCeiling(m) => {
                self.update(m.unit_id, |u| u.health_ceiling = m.health_ceiling);
            }
            AnyMessage::UnitHealthFloor(m) => {
                self.update(m.unit_id, |u| u.health_floor = m.health_floor);
            }
            AnyMessage::UnitCCStateSet(m) if m.cc_state < CC_STATES => {
                self.set_cc(m.unit_id, m.cc_state, m.effect_instance_id)
            }
            AnyMessage::UnitCCStateRemove(m) if m.cc_state < CC_STATES => {
                self.remove_cc(m.unit_id, m.cc_state, m.casting_id, m.effect_instance_id)
            }
            AnyMessage::UnitCCStateSet(_) | AnyMessage::UnitCCStateRemove(_) => {}
            // FUN_1403db7f0: the aggro map, then the target unless the unit is the one we control.
            AnyMessage::UnitTargetThreat(m) => {
                let ours = Some(m.unit_id) == self.player();
                self.update(m.unit_id, |u| {
                    set_aggro(&mut u.aggro, m.target_unit_id, m.aggro_value);
                    if !ours {
                        u.target = m.target_unit_id;
                    }
                });
            }
            // 0x1403ed698: the aggro map only.
            AnyMessage::UnitThreatEntry(m) => {
                self.update(m.unit_id, |u| set_aggro(&mut u.aggro, m.other_unit_id, m.aggro_value));
            }
            AnyMessage::TargetThreatList(m) => self.threat_list(m.unit_id, &m.threat_unit_ids, &m.threat_values),
            AnyMessage::SpellCooldown(m) => self.set_cooldown(m.r#type, m.spell4_id, m.cooldown_id, m.duration_ms),
            // FUN_14046b440.
            AnyMessage::SpellCooldownsCleared(_) => self.cooldowns.borrow_mut().clear(),
            other => return self.apply_death(other),
        }
        true
    }

    /// 0x087F: the state is active once both its message and its effect have arrived, in either order
    /// (`FUN_14045d310`). The effect is matched by instance id among the casts' targets on the unit.
    fn set_cc(&self, unit: u32, state: u8, instance_id: u32) {
        match self.effect_cast(unit, instance_id) {
            Some(casting_id) => self.activate_cc(unit, CcEntry { state, instance_id, casting_id }),
            // FUN_14045d890: remembered until the effect arrives.
            None => {
                self.update(unit, |u| {
                    if !u.cc_pending.contains(&(state, instance_id)) {
                        u.cc_pending.push((state, instance_id));
                    }
                });
            }
        }
    }

    /// FUN_14045d440: adds the entry and fires `ApplyCCState`.
    fn activate_cc(&self, unit: u32, entry: CcEntry) {
        let added = self.update(unit, |u| {
            u.cc_pending.retain(|&p| p != (entry.state, entry.instance_id));
            u.cc.push(entry);
        });
        if added {
            self.note_knockdown(unit, &entry);
            self.events.borrow_mut().push(CombatEvent::CcApplied { unit, state: entry.state });
        }
    }

    /// Called as a cast's effects land on `unit`: activates the states waiting for them.
    pub(crate) fn effects_landed(&self, unit: u32, casting_id: u32, instance_ids: &[u32]) {
        let Some(waiting) = self.get(unit).map(|u| u.cc_pending.clone()) else { return };
        for (state, instance_id) in waiting {
            if instance_ids.contains(&instance_id) {
                self.activate_cc(unit, CcEntry { state, instance_id, casting_id });
            }
        }
    }

    /// 0x0880: an effect instance removes its own entry, a cast its entries, and neither every cause of the
    /// state. **PROVISIONAL**: entries whose effect has `Spell4Effects.dataBits02 & 0x04` are kept when
    /// `unknown_10` is set; the store does not read that table, so they are removed too.
    fn remove_cc(&self, unit: u32, state: u8, casting_id: u32, instance_id: u32) {
        let mut removed = false;
        self.update(unit, |u| {
            let before = u.cc.len();
            u.cc.retain(|e| {
                e.state != state
                    || (instance_id != 0 && e.instance_id != instance_id)
                    || (casting_id != 0 && e.casting_id != casting_id)
            });
            u.cc_pending.retain(|&(s, i)| s != state || (instance_id != 0 && i != instance_id));
            removed = u.cc.len() != before;
        });
        if removed {
            self.events.borrow_mut().push(CombatEvent::CcRemoved { unit, state });
        }
    }

    /// The cast whose effect instance `instance_id` is on `unit`.
    fn effect_cast(&self, unit: u32, instance_id: u32) -> Option<u32> {
        self.casts.borrow().values().find_map(|c| {
            c.targets
                .iter()
                .any(|t| t.unit == unit && t.effects.iter().any(|e| e.instance_id == instance_id))
                .then_some(c.casting_id)
        })
    }

    /// The full screen effects the spells on the player, or on the unit they control, ask for now: those of the
    /// effects of type 95 between their delay and their end (`FUN_1405da300`, `FUN_1405da220`) and that of the last one
    /// that blinds them (`FUN_14045de60`).
    pub fn wanted_screen_effects(&self) -> Vec<Wanted> {
        let (player, controlled) = (self.player(), self.controlled_unit());
        let ours = |unit: u32| Some(unit) == player || Some(unit) == controlled;
        let (spells, clock) = (&self.spell_screen_effects, self.clock());
        let casts = self.casts.borrow();
        let mut wanted = Vec::new();
        for (casting_id, cast) in casts.iter() {
            for t in cast.targets.iter().filter(|t| ours(t.unit)) {
                for e in &t.effects {
                    let Some(id) = spells.of_effect(e.effect_id) else { continue };
                    let age = clock.wrapping_sub(e.started_ms);
                    if age >= e.delay_ms && age < e.end_ms {
                        wanted.push(Wanted { id, duration_ms: e.end_ms, source: (*casting_id, t.unit) });
                    }
                }
            }
        }
        let units = self.units.borrow();
        let last_blind = |c: u32| units.get(&c)?.cc.iter().rev().find(|e| e.state == CC_BLIND).map(|e| (c, *e));
        let blind = controlled.and_then(last_blind);
        if let Some((unit, blind)) = blind {
            let effect = casts.get(&blind.casting_id).and_then(|c| {
                let mut effects = c.targets.iter().filter(|t| t.unit == unit).flat_map(|t| &t.effects);
                effects.find(|e| e.instance_id == blind.instance_id).copied()
            });
            let id = spells.of_blind(effect.map_or(0, |e| e.effect_id), self.formulas());
            wanted.push(Wanted { id, duration_ms: effect.map_or(0, |e| e.end_ms), source: (0, 0) });
        }
        wanted
    }

    /// Keep what changed of [`Units::wanted_screen_effects`]: after each message, so that the changes stay in the order the
    /// client makes them.
    pub(crate) fn note_screen_effects(&self) {
        let wanted = self.wanted_screen_effects();
        let mut before = self.screen_wanted.borrow_mut();
        if wanted.is_empty() && before.is_empty() {
            return;
        }
        let in_list = |list: &[Wanted], a: &Wanted| list.iter().any(|b| (a.id, a.source) == (b.id, b.source));
        let mut changes = self.screen_changes.borrow_mut();
        changes.extend(wanted.iter().filter(|w| !in_list(&before, w)).map(|&w| ScreenChange::Start(w)));
        changes.extend(before.iter().filter(|w| !in_list(&wanted, w)).map(|&w| ScreenChange::Stop(w)));
        *before = wanted;
    }

    /// The full screen effects the spells started and stopped since the last call, in order. With `anew`, all that they
    /// ask for now, as started.
    pub fn screen_changes(&self, anew: bool) -> Vec<ScreenChange> {
        if anew {
            self.screen_wanted.borrow_mut().clear();
            self.screen_changes.borrow_mut().clear();
        }
        self.note_screen_effects();
        std::mem::take(&mut *self.screen_changes.borrow_mut())
    }

    /// Whether `unit` is in crowd-control state `state` (`Unit:IsInCCState`, `0x140653e20`).
    pub fn in_cc_state(&self, unit: u32, state: u8) -> bool {
        state < CC_STATES && self.get(unit).is_some_and(|u| u.cc.iter().any(|e| e.state == state))
    }

    /// Whether any crowd-control state on `unit` has `flag` in its `CCStates.flags` (`FUN_14045e630` and its like).
    pub fn has_cc_flag(&self, unit: u32, flag: u32) -> bool {
        self.get(unit).is_some_and(|u| self.cc_flags.any(u.cc.iter().map(|e| e.state), flag))
    }

    /// What the crowd control on `unit` keeps it from.
    pub fn cc_hold(&self, unit: u32) -> CcHold {
        self.get(unit).map_or(CcHold::default(), |u| self.cc_flags.hold(u.cc.iter().map(|e| e.state)))
    }

    /// The ms left on state `state` (`FUN_14045e3d0`): the timer of the first entry whose effect is still on the
    /// unit, 0 when none is. **PROVISIONAL**: the effect's timer is taken to run from its arrival for its
    /// `duration_ms`; an effect whose duration is the table's (0 on the wire) reads 0.
    pub fn cc_time_remaining_ms(&self, unit: u32, state: u8) -> u32 {
        let Some(u) = self.get(unit) else { return 0 };
        let clock = self.clock();
        let casts = self.casts.borrow();
        for entry in u.cc.iter().filter(|e| e.state == state) {
            let effect = casts.values().flat_map(|c| &c.targets).filter(|t| t.unit == unit).find_map(|t| {
                t.effects.iter().find(|e| e.instance_id == entry.instance_id)
            });
            if let Some(e) = effect {
                return e.duration_ms.saturating_sub(clock.wrapping_sub(e.started_ms));
            }
        }
        0
    }

    /// `FUN_1403a8420` (`GameLib.GetCCStateStunTimeRemaining`): the ms left on the local player's first Stun (state
    /// 0) entry. Its effect is looked for among the player's effects (`unit + 0x15d0` / `+0x15d8`) by the entry's
    /// cast (`+0x18`, against the effect's cast `+0x50 -> +0x5c`) and instance (`+0x1c`, against `+0x64`), a zero in
    /// the entry matching any; the first match's timer (`+0xc0`, `FUN_140195f70`) gives the time, 0 when it is
    /// unarmed (`+0xd0`) or no effect matches. Unlike `FUN_14045e3d0` ([`Units::cc_time_remaining_ms`]) only the
    /// first entry is tried. **PROVISIONAL**: the timer as there, the effect's `duration_ms` from its arrival.
    pub fn stun_time_remaining_ms(&self) -> u32 {
        let Some(unit) = self.player() else { return 0 };
        let Some(u) = self.get(unit) else { return 0 };
        let Some(entry) = u.cc.iter().find(|e| e.state == 0).copied() else { return 0 };
        let clock = self.clock();
        let casts = self.casts.borrow();
        let effect = casts
            .values()
            .filter(|c| entry.casting_id == 0 || c.casting_id == entry.casting_id)
            .flat_map(|c| &c.targets)
            .filter(|t| t.unit == unit)
            .find_map(|t| t.effects.iter().find(|e| entry.instance_id == 0 || e.instance_id == entry.instance_id));
        effect.map_or(0, |e| e.duration_ms.saturating_sub(clock.wrapping_sub(e.started_ms)))
    }

    /// FUN_14055c0f0: only for the unit the local player targets. Its own target is pinned first; the wire's
    /// entries follow up to the first empty one, at most five in all.
    fn threat_list(&self, unit: u32, ids: &[u32; 5], values: &[u32; 5]) {
        let Some(player) = self.player() else { return };
        if self.get(player).map(|p| p.target) != Some(unit) {
            return;
        }
        let Some(primary) = self.get(unit).map(|u| u.target) else { return };
        let mut list = Vec::with_capacity(5);
        if primary != 0 {
            let v = ids.iter().position(|&i| i == primary).map_or(0, |k| values[k]);
            list.push((primary, v as i32));
        }
        for (&id, &v) in ids.iter().zip(values) {
            if id == 0 {
                break;
            }
            if id != primary {
                list.push((id, v as i32));
            }
        }
        list.truncate(5);
        self.events.borrow_mut().push(CombatEvent::ThreatList { unit, entries: list.clone() });
        *self.threat.borrow_mut() = list;
    }

    /// The threat list of the local player's target, as `TargetThreatListUpdated` gives it.
    pub fn threat(&self) -> Vec<(u32, i32)> {
        self.threat.borrow().clone()
    }

    /// The player's weapon is drawn or sheathed by its key (`FUN_1404da9d0`): the server is asked, and it is done as if it
    /// had said so already (`FUN_140470650`).
    pub fn toggle_weapon(&self, sheathe: bool) {
        let Some(player) = self.player() else { return };
        self.push_request(ClientRequest::SetWeaponSheathed(openstar_wire::SetWeaponSheathed { sheathed: sheathe }));
        self.update(player, |u| u.told_sheathed(sheathe));
    }

    /// The local player picks a target (`FUN_14055b0e0`): it becomes the player's `unit + 0x108` and the threat
    /// list is emptied until the server sends the new target's, and a player target joins the last targeted players
    /// (`incident_report`). The host also sends 0x0185 TargetUnitChanged.
    pub fn set_player_target(&self, target: u32) {
        if let Some(player) = self.player() {
            self.update(player, |u| u.target = target);
        }
        self.note_targeted_player(target);
        self.threat.borrow_mut().clear();
        self.events.borrow_mut().push(CombatEvent::ThreatList { unit: target, entries: Vec::new() });
    }

    /// `FUN_14046a3d0` (0x0804, and [`Units::start_global_cooldown`]): matches on kind and (but for the global cooldown)
    /// the cooldown id; restarts it unless a shorter global cooldown would cut the running one; 0 removes it; a new one
    /// is added.
    pub(crate) fn set_cooldown(&self, kind: u8, spell4_id: u32, cooldown_id: u32, duration_ms: u32) {
        let clock = self.clock();
        let mut list = self.cooldowns.borrow_mut();
        list.retain(|c| c.remaining_ms(clock) > 0);
        let at = list.iter().position(|c| c.kind == kind && (kind == 0 || c.cooldown_id == cooldown_id));
        match at {
            Some(i) if duration_ms == 0 => {
                list.remove(i);
            }
            Some(i) => {
                let c = &mut list[i];
                if !(kind == 0 && duration_ms < c.remaining_ms(clock)) {
                    *c = Cooldown { kind, spell4_id, cooldown_id, started_ms: clock, duration_ms };
                }
            }
            None if duration_ms != 0 => {
                list.push(Cooldown { kind, spell4_id, cooldown_id, started_ms: clock, duration_ms });
            }
            None => {}
        }
    }

    /// `FUN_14046afc0`: the client starts the global cooldown of `row` ([`openstar_rules::global_cooldown`]) itself. One
    /// that has more left stays.
    pub(crate) fn start_global_cooldown(&self, row: Option<u32>) {
        let Some((row, ms)) = row.and_then(|row| Some((row, self.spells.cooldown_row_ms(row)?))) else { return };
        // The player's cooldown modifiers (`unit + 0x1610`) are not tracked.
        let ms = openstar_rules::global_cooldown::modified_ms(row, ms, &[]);
        self.set_cooldown(0, 0, row, ms);
        log::debug!(target: "action_bar", "global cooldown {row}: {ms} ms");
    }

    /// `FUN_14046aa00(player, 0, 0)`: the global cooldown goes.
    pub(crate) fn drop_global_cooldown(&self) {
        self.cooldowns.borrow_mut().retain(|c| c.kind != 0);
    }

    /// What the start of the player's own cast of `spell4_id` does to their cooldowns (`FUN_1405a4e60` on 0x07FD,
    /// `FUN_1405a51a0` on 0x07FF): the global one starts, and when an entry was made for this spell (`entry + 0x08`)
    /// the spell's own and its groups' go. The server's 0x0804 that follow start them again.
    pub(crate) fn own_cast_started(&self, spell4_id: u32) {
        let Some(spell) = self.spells.get(spell4_id) else { return };
        self.start_global_cooldown(spell.starts_global_cooldown());
        let mut list = self.cooldowns.borrow_mut();
        if list.iter().any(|c| c.spell4_id == spell4_id) {
            list.retain(|c| match c.kind {
                1 => c.cooldown_id != spell4_id,
                2 => c.cooldown_id == 0 || !spell.cooldown_ids.contains(&c.cooldown_id),
                _ => true,
            });
        }
    }

    /// The local player's running cooldowns.
    pub fn cooldowns(&self) -> Vec<Cooldown> {
        let clock = self.clock();
        self.cooldowns.borrow().iter().filter(|c| c.remaining_ms(clock) > 0).copied().collect()
    }

    /// `Spell:GetCooldownRemaining` (`FUN_1405ea720`) in ms: the longest running spell (kind 1) or group (kind 2)
    /// cooldown on `spell4_id`, a group counting when it is one of the spell's `spellCoolDownId00..02`.
    pub fn cooldown_remaining_ms(&self, spell4_id: u32) -> u32 {
        let clock = self.clock();
        let groups = self.spells.get(spell4_id).map(|s| s.cooldown_ids).unwrap_or_default();
        let in_groups = |id: u32| groups.iter().take_while(|&&g| g != 0).any(|&g| g == id);
        self.cooldowns
            .borrow()
            .iter()
            .filter(|c| matches!(c.kind, 1 | 2))
            .filter(|c| c.spell4_id == spell4_id || (c.kind == 2 && in_groups(c.cooldown_id)))
            .map(|c| c.remaining_ms(clock))
            .max()
            .unwrap_or(0)
    }

    /// `FUN_1405650e0`: what a button shows of `spell4_id`'s cooldown. The global cooldown, when it holds the spell
    /// back, gives way to the spell's own or a group's only when that has longer left.
    ///
    /// **PROVISIONAL**: `FUN_1403bd2f0` leaves the global cooldown out for a press-hold or charge-release spell listed at
    /// `world + 0x1588`, which the button-down path (`FUN_1403bdb90`, not built) fills; nothing is taken to be listed.
    /// The Medic's spell swap (`world + 0x6d90` vtable `+0x18`, `0x1405e7e50`) is not modelled.
    pub fn shown_cooldown(&self, spell4_id: u32) -> ShownCooldown {
        let Some(spell) = self.spells.get(spell4_id) else { return ShownCooldown::default() };
        let shares = |other: &[u32; 3]| spell.cooldown_ids.iter().any(|id| *id != 0 && other.contains(id));
        let channelled = spell.channel_record().is_some();
        if channelled
            && self.current_cast().is_some_and(|c| {
                c.spell4_id == spell4_id || self.spells.get(c.spell4_id).is_some_and(|s| shares(&s.cooldown_ids))
            })
        {
            return ShownCooldown { fraction: 1.0, ..Default::default() };
        }
        let clock = self.clock();
        let list = self.cooldowns.borrow();
        let running = |kind, id| {
            let c = list.iter().find(|c| c.kind == kind && (kind == 0 || c.cooldown_id == id))?;
            Some((c.remaining_ms(clock), c.duration_ms)).filter(|c| c.0 != 0)
        };
        let global = spell.on_global_cooldown().then(|| running(0, 0)).flatten();
        let (mut left, mut whole) = global.unwrap_or_default();
        let mut is_global = left != 0;
        if let Some(own) = running(1, spell4_id).filter(|c| c.0 > left) {
            ((left, whole), is_global) = (own, false);
        }
        for id in spell.cooldown_ids.into_iter().filter(|&id| id != 0) {
            if let Some((ms, entry)) = running(2, id).filter(|c| c.0 > left) {
                // A group goes by its row's length, not the entry's, and a row without one by the spell's cooldown. The
                // client skips a group without a row; here its entry stands in, for a store without the table.
                let row = self.spells.cooldown_row_ms(id).map(|ms| if ms != 0 { ms } else { spell.cooldown_ms });
                (left, whole, is_global) = (ms, row.unwrap_or(entry), false);
            }
        }
        if left == 0 {
            return ShownCooldown::default();
        }
        ShownCooldown { fraction: 1.0 - left as f32 / whole as f32, global: is_global, remaining_ms: left }
    }

    /// The remaining time of the local player's kind-1 cooldown whose id is `cooldown_id` (`entry + 0x0c`), 0
    /// without one.
    pub fn cooldown_by_id_ms(&self, cooldown_id: u32) -> u32 {
        let clock = self.clock();
        self.cooldowns
            .borrow()
            .iter()
            .filter(|c| c.kind == 1 && c.cooldown_id == cooldown_id)
            .map(|c| c.remaining_ms(clock))
            .find(|&r| r > 0)
            .unwrap_or(0)
    }

    /// `Spell:GetCooldownTime` (`FUN_1405ea630`) in ms: the spell's cooldown with the local player's cooldown
    /// reduction (property 136), 0 without a player or for an unknown spell.
    pub fn cooldown_time_ms(&self, spell4_id: u32) -> u32 {
        let Some(player) = self.player().and_then(|p| self.get(p)) else { return 0 };
        let cdr = player.props.get(openstar_rules::unit::prop::COOLDOWN_REDUCTION_MODIFIER);
        self.spells.get(spell4_id).map_or(0, |s| s.cooldown_time_ms(cdr))
    }

    /// `Unit:IsTagged` (`FUN_1406612c0`): a tagger unit or group, unless the creature tags openly.
    pub fn is_tagged(&self, unit: u32) -> bool {
        self.get(unit).is_some_and(|u| {
            !self.open_tag.contains(&u.creature_id) && (u.tagger_unit_id != 0 || u.tagger_group_id != 0)
        })
    }

    /// `Unit:IsTaggedByMe` (`FUN_140661360`): the per-viewer flag, the local player as tagger, or its group.
    pub fn is_tagged_by_me(&self, unit: u32) -> bool {
        let Some(u) = self.get(unit) else { return false };
        if u.tagged_by_me {
            return true;
        }
        let Some(player) = self.player() else { return false };
        if u.tagger_unit_id == player {
            return true;
        }
        u.tagger_group_id != 0 && self.get(player).is_some_and(|p| p.group_id == u.tagger_group_id)
    }
}

/// FUN_14045bdc0: a non-zero value sets the entry, zero erases it.
fn set_aggro(aggro: &mut std::collections::BTreeMap<u32, u32>, unit: u32, value: u32) {
    if value != 0 {
        aggro.insert(unit, value);
    } else {
        aggro.remove(&unit);
    }
}
