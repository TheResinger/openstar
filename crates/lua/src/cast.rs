//! Casts in flight and what they do to units, from the server's spell messages (`spec/protocol/_COMBAT.md`).
//!
//! A cast is created by 0x07FF SpellStart (any caster) or 0x07FD SpellStartOwn (one the local player asked for),
//! executes on 0x07F4 SpellGo (its targets and their effects, with damage), and ends with 0x07F9 / 0x07FA (stopped)
//! and 0x07FE SpellFinish (removed). Each handler cites the client function it mirrors. Visuals, animation and
//! cooldowns belong to their own systems; what is kept here is what the `Unit` methods and the combat log read.
//!
//! Damage, misses and cast results also go to [`Units::drain_events`] as [`CombatEvent`]s, from which
//! [`crate::ui_event`] queues `DamageOrHealingDone`, `AttackMissed` and `SpellCastFailed`.

use openstar_rules::buff::effect_end_ms;
use openstar_rules::cast::BarOnGo;
use openstar_rules::{EffectTimings, SpellCast};
use openstar_wire::{AnyMessage, DamageDescription, SpellEffectBody, SpellTargetInfo};

use crate::ui_event::EventArg;
use crate::unit::Units;

/// The `GameFormula` row whose `dataint0..3` are the in-combat sprint spells (tier 1, at a sprint energy cost).
pub(crate) const SPRINT_FORMULA: u32 = 415;
/// The row of the out-of-combat sprint spells (tier 2, free).
pub(crate) const SPRINT_FORMULA_PEACE: u32 = 1227;

/// `cast + 0x150`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CastState {
    /// Started, not executed (2).
    Casting,
    /// Executed at least once (3).
    Executing,
    /// Stopped or finished (5).
    Finished,
}

/// A cast in flight (the client's cast object, keyed by `casting_id`).
#[derive(Debug, Clone)]
pub struct Cast {
    pub casting_id: u32,
    /// `cast + 0x130`.
    pub spell4_id: u32,
    /// `cast + 0x6c`.
    pub root_spell4_id: u32,
    /// `cast + 0x70`.
    pub parent_spell4_id: u32,
    /// `cast + 0x154`.
    pub caster: u32,
    /// `cast + 0x158`.
    pub target: u32,
    /// `cast + 0xbc`: the times and the reach are the target creature's where it has its own.
    pub use_target_cast_info: bool,
    /// `cast + 0x160` / `+ 0x170`.
    pub position: [f32; 3],
    pub yaw: f32,
    pub state: CastState,
    /// The client clock when the cast started (`cast + 0x194`).
    pub started_ms: u32,
    /// `cast + 0x50` ([`SpellCast::duration_ms`]).
    pub duration_ms: u32,
    /// `cast + 0x348`: the target creature's own `Spell4VisualGroup`, 0 for the spell's.
    pub visual_group: u32,
    /// `cast + 0x198`: the target creature's text for the bar, `None` for the spell's name.
    pub bar_text: Option<u32>,
    /// SpellGo count (`cast + 0x190`).
    pub executions: u32,
    /// The last SpellGo's phase (`cast + 0x1b0`).
    pub phase: u8,
    /// The `Spell4CastResult` it stopped with (`cast + 0x34c`), 0 while running.
    pub result: u16,
    /// The units it affects (`cast + 0x48`).
    pub targets: Vec<CastTarget>,
}

/// One unit a cast affects (the client's target node).
#[derive(Debug, Clone, PartialEq)]
pub struct CastTarget {
    /// `node + 0x40`.
    pub unit: u32,
    /// `node + 0x54`.
    pub flags: u8,
    /// `node + 0x50`: the buff's stack count.
    pub stacks: u16,
    /// `node + 0x58` (`Spell4HitResults`).
    pub hit_kind: u8,
    pub effects: Vec<CastEffect>,
    /// `node + 0x48`: how long its longest effect lasts from its arrival ([`openstar_rules::buff::FOREVER`] for
    /// one that never runs out; `FUN_140718120`).
    pub effect_end_ms: u32,
    /// `node + 0x30`: the client clock when its buff's timer last started.
    pub started_ms: u32,
    /// `node + 0x60`: the id of the unit's buff it holds ([`crate::buff::Buff`]).
    pub buff: Option<u32>,
}

/// One effect of a cast on one unit.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CastEffect {
    /// `Spell4Effects` row.
    pub effect_id: u32,
    /// The server's id for this instance (`effect + 0x64`).
    pub instance_id: u32,
    pub delay_ms: u32,
    /// 0 = the table's duration.
    pub duration_ms: u32,
    /// The client clock when it arrived.
    pub started_ms: u32,
    /// How long it lasts from its arrival (`effect + 0xbc`, [`effect_end_ms`]).
    pub end_ms: u32,
}

/// A cast the local player asked for, until the server starts or refuses it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PendingCast {
    pub spell4_id: u32,
    pub target_unit_id: u32,
    /// The cast params' `+0x54`: 1 for an activation's (`FUN_14039c430`).
    pub use_target_cast_info: bool,
}

/// What a fight produced, in arrival order.
#[derive(Debug, Clone, PartialEq)]
pub enum CombatEvent {
    /// A cast started (0x07FF / 0x07FD).
    CastStarted { casting_id: u32, spell4_id: u32, caster: u32, target: u32, shows_bar: bool },
    /// A cast stopped before finishing (0x07F9 / 0x07FA) with this `Spell4CastResult`.
    CastStopped { casting_id: u32, spell4_id: u32, caster: u32, reason: u16 },
    /// One of our casts was refused, by the server (0x07FC) or by the client's own check before anything was sent
    /// (`client_cast_id` 0, [`crate::action_bar`]): `SpellCastFailed`.
    CastRefused { client_cast_id: u32, spell4_id: u32, reason: u16 },
    /// Damage or healing on a unit: on a SpellGo or SpellTargetAdded effect (`tick` false), a 0x07F8 tick (`tick`
    /// true), or reflected (0x07F6).
    Damage {
        casting_id: u32,
        spell4_id: u32,
        effect_id: u32,
        caster: u32,
        target: u32,
        tick: bool,
        reflected: bool,
        damage: DamageDescription,
    },
    /// The cast missed a unit (0x07FB with result 0: the miss floater).
    Missed { casting_id: u32, spell4_id: u32, caster: u32, target: u32 },
    /// A crowd-control state became active on a unit (`ApplyCCState`, 0x087F with its effect).
    CcApplied { unit: u32, state: u8 },
    /// A crowd-control state lost a cause (`RemoveCCState`, 0x0880).
    CcRemoved { unit: u32, state: u8 },
    /// The threat list of the local player's target (`TargetThreatListUpdated`, 0x0909), empty when cleared.
    ThreatList { unit: u32, entries: Vec<(u32, i32)> },
    /// The local player died (0x088C; the client's combat-log record 0x16).
    Died { unit: u32 },
    /// The local player came back to life (0x088C; combat-log record 0x17), with the health the server gave, if any.
    Resurrected { unit: u32, health: Option<u32> },
    /// Someone offered to resurrect the local player (0x015B, the `CasterResurrectedPlayer` event).
    ResurrectOffered { caster: u32 },
    /// A unit got a buff entry (`FUN_140717990` -> `FUN_1405bbc70`, which fires `BuffAdded`).
    BuffAdded { unit: u32, buff_id: u32, spell4_id: u32 },
    /// A buff's stack count changed (`FUN_1405bc0d0`).
    BuffUpdated { unit: u32, buff_id: u32, count: i32 },
    /// A buff entry went (`FUN_1405bbef0`).
    BuffRemoved { unit: u32, buff_id: u32, spell4_id: u32 },
}

impl Units {
    /// Applies `msg` if it is a spell message; returns whether it was one.
    pub(crate) fn apply_spell(&self, msg: &AnyMessage) -> bool {
        match msg {
            // FUN_14053d1f0 + FUN_14053dd00 (a known `casting_id` restarts in place).
            AnyMessage::SpellStart(m) => {
                self.start_cast(Cast {
                    casting_id: m.casting_id,
                    spell4_id: m.spell4_id,
                    root_spell4_id: m.root_spell4_id,
                    parent_spell4_id: m.parent_spell4_id,
                    caster: m.caster_unit_id,
                    target: m.target_unit_id,
                    use_target_cast_info: m.use_target_cast_info,
                    position: [m.position.x, m.position.y, m.position.z],
                    yaw: m.yaw,
                    ..self.new_cast()
                });
                // FUN_1405a51a0: a cast of the unit the player controls.
                if self.controlled_unit() == Some(m.caster_unit_id) {
                    self.own_cast_started(m.spell4_id);
                }
            }
            // FUN_14055de80: binds the pending cast; an unknown client cast id is ignored.
            AnyMessage::SpellStartOwn(m) => {
                let pending = self.pending.borrow_mut().remove(&m.client_cast_id);
                if let (Some(p), Some(player)) = (pending, self.player()) {
                    self.start_cast(Cast {
                        casting_id: m.casting_id,
                        spell4_id: p.spell4_id,
                        caster: player,
                        target: m.target_unit_id,
                        use_target_cast_info: p.use_target_cast_info,
                        position: [m.position.x, m.position.y, m.position.z],
                        yaw: m.yaw,
                        ..self.new_cast()
                    });
                    // FUN_1405a4e60.
                    self.own_cast_started(p.spell4_id);
                }
            }
            // FUN_1403a12a0 / FUN_140561ad0: the pending cast is dropped.
            AnyMessage::SpellCastResult(m) => {
                self.pending.borrow_mut().remove(&m.client_cast_id);
                self.push(CombatEvent::CastRefused {
                    client_cast_id: m.client_cast_id,
                    spell4_id: m.spell4_id,
                    reason: m.reason,
                });
                // FUN_1405a5010: whatever cast it was, except on 13 with hold-to-continue on.
                let hold = self.action_bar.borrow().settings.hold_to_continue;
                if !(hold && m.reason == openstar_rules::ability_queue::ALREADY_CASTING) {
                    self.drop_global_cooldown();
                }
            }
            AnyMessage::SpellGo(m) => self.spell_go(m.casting_id, m.phase, &m.targets),
            // FUN_14053e1b0(cast, reason, ...): stops, clears the caster's bar and drops the targets; the cast object
            // stays until 0x07FE.
            AnyMessage::SpellFinishWithReason(m) => self.stop_cast(m.casting_id, m.reason),
            AnyMessage::SpellFailed(m) => self.stop_cast(m.casting_id, m.reason),
            // FUN_14053e1b0(cast, 8) then FUN_140561ad0: erased.
            AnyMessage::SpellFinish(m) => {
                let removed = self.casts.borrow_mut().remove(&m.casting_id);
                if let Some(cast) = removed {
                    self.clear_bar(cast.caster, m.casting_id);
                    self.end_csi(m.casting_id);
                    self.sprint_state(&cast, false);
                    self.detach_nodes(m.casting_id, cast.targets);
                }
            }
            // FUN_14053d680 for one more target.
            AnyMessage::SpellTargetAdded(m) => {
                let landed = self.casts.borrow_mut().get_mut(&m.casting_id).map(|cast| {
                    let clock = self.clock();
                    let spell = self.spell(cast.spell4_id);
                    let (events, old_stacks) = add_target(cast, &m.target, clock, &spell, &self.effect_timings);
                    self.events.borrow_mut().extend(events);
                    (instance_ids(&m.target), old_stacks)
                });
                if let Some((ids, old_stacks)) = landed {
                    self.attach_buff(m.casting_id, m.target.unit_id, old_stacks);
                    self.effects_landed(m.target.unit_id, m.casting_id, &ids);
                }
            }
            // FUN_1405a5aa0: when the last target goes, casts that are not channelled, 3, multiphase or 10 end.
            AnyMessage::SpellTargetsRemoved(m) => {
                let mut casts = self.casts.borrow_mut();
                let mut gone = Vec::new();
                let mut ended = None;
                if let Some(cast) = casts.get_mut(&m.casting_id) {
                    let (removed, kept) = std::mem::take(&mut cast.targets)
                        .into_iter()
                        .partition(|t| m.unit_ids.contains(&t.unit));
                    cast.targets = kept;
                    gone = removed;
                    let method = self.spell(cast.spell4_id).cast_method;
                    if cast.targets.is_empty() && !matches!(method, 1 | 3 | 8 | 10) {
                        ended = casts.remove(&m.casting_id);
                    }
                }
                drop(casts);
                // It goes through FUN_140561ad0 like a finished one: the server ends a sprint spell this way.
                if let Some(cast) = ended {
                    self.end_csi(m.casting_id);
                    self.sprint_state(&cast, false);
                }
                self.detach_nodes(m.casting_id, gone);
            }
            // FUN_140717df0: the node's stack count, and its buff's.
            AnyMessage::SpellTargetStacks(m) => {
                for e in &m.entries {
                    self.set_stacks(e.casting_id, e.target_unit_id, e.value as u16);
                }
            }
            // FUN_140717df0(node, node + 0x50 - 1).
            AnyMessage::SpellTargetStackRemoved(m) => {
                let stacks = self.cast(m.casting_id).and_then(|c| {
                    c.targets.iter().find(|t| t.unit == m.target_unit_id).map(|t| t.stacks.wrapping_sub(1))
                });
                if let Some(stacks) = stacks {
                    self.set_stacks(m.casting_id, m.target_unit_id, stacks);
                }
            }
            AnyMessage::SpellEffectDuration(m) => {
                self.set_effect_duration(m.casting_id, m.target_unit_id, m.effect_instance_id, m.duration_ms);
            }
            AnyMessage::SpellEffectRemoved(m) => {
                self.with_target(m.casting_id, m.target_unit_id, |t| {
                    t.effects.retain(|e| e.instance_id != m.effect_instance_id)
                });
            }
            // Ignored unless the cast, its target node and the effect exist (`FUN_1405da910`).
            AnyMessage::SpellEffectDamageList(m) => {
                let casts = self.casts.borrow();
                let Some(cast) = casts.get(&m.casting_id) else { return true };
                let Some(node) = cast.targets.iter().find(|t| t.unit == m.target_unit_id) else { return true };
                if !node.effects.iter().any(|e| e.effect_id == m.spell4_effect_id) {
                    return true;
                }
                let mut events = self.events.borrow_mut();
                for d in &m.damages {
                    events.push(CombatEvent::Damage {
                        casting_id: m.casting_id,
                        spell4_id: cast.spell4_id,
                        effect_id: m.spell4_effect_id,
                        caster: cast.caster,
                        target: m.target_unit_id,
                        tick: true,
                        reflected: false,
                        damage: d.clone(),
                    });
                }
            }
            AnyMessage::SpellReflectedDamage(m) => {
                let spell4_id = self.casts.borrow().get(&m.casting_id).map_or(0, |c| c.spell4_id);
                self.push(CombatEvent::Damage {
                    casting_id: m.casting_id,
                    spell4_id,
                    effect_id: m.spell4_effect_id,
                    caster: m.caster_unit_id,
                    target: m.target_unit_id,
                    tick: false,
                    reflected: true,
                    damage: m.damage.clone(),
                });
            }
            // FUN_140542a30: result 0 is the miss floater.
            AnyMessage::SpellTargetResults(m) => {
                let Some((spell4_id, caster)) = self.casts.borrow().get(&m.casting_id).map(|c| (c.spell4_id, c.caster))
                else {
                    return true;
                };
                for e in &m.entries {
                    if e.result == 0 {
                        self.push(CombatEvent::Missed { casting_id: m.casting_id, spell4_id, caster, target: e.unit_id });
                    }
                    self.target_from_miss(caster, e.unit_id);
                }
            }
            other => return self.apply_ability(other),
        }
        true
    }

    fn new_cast(&self) -> Cast {
        Cast {
            casting_id: 0,
            spell4_id: 0,
            root_spell4_id: 0,
            parent_spell4_id: 0,
            caster: 0,
            target: 0,
            use_target_cast_info: false,
            position: [0.0; 3],
            yaw: 0.0,
            state: CastState::Casting,
            started_ms: self.clock(),
            duration_ms: 0,
            visual_group: 0,
            bar_text: None,
            executions: 0,
            phase: 0,
            result: 0,
            targets: Vec::new(),
        }
    }

    /// The cast rules of `spell4_id`; a spell the tables do not have reads as all zero.
    pub(crate) fn spell(&self, spell4_id: u32) -> SpellCast {
        self.spells.get(spell4_id).copied().unwrap_or_default()
    }

    fn push(&self, e: CombatEvent) {
        self.events.borrow_mut().push(e);
    }

    /// FUN_14053d1f0 (duration) and FUN_14053dd00 (state 2; the caster's bar when FUN_1407a1820 says so). A caster
    /// the client does not know gets no bar.
    fn start_cast(&self, mut cast: Cast) {
        let spell = self.spell(cast.spell4_id);
        cast.duration_ms = spell.duration_ms();
        if cast.use_target_cast_info && self.get(cast.target).is_some_and(|u| u.creature_id != 0) {
            self.take_target_cast_info(&mut cast, &spell);
        }
        let own_time = cast.use_target_cast_info && cast.duration_ms != 0;
        let shows_bar = own_time || spell.shows_cast_bar(cast.spell4_id, cast.root_spell4_id);
        if shows_bar {
            self.update(cast.caster, |u| u.casting_id = cast.casting_id);
        }
        self.push(CombatEvent::CastStarted {
            casting_id: cast.casting_id,
            spell4_id: cast.spell4_id,
            caster: cast.caster,
            target: cast.target,
            shows_bar,
        });
        self.sprint_state(&cast, true);
        let casting_id = cast.casting_id;
        self.casts.borrow_mut().insert(casting_id, cast);
        self.start_csi(casting_id);
    }

    /// What a cast at a creature that is activated has of the creature (`FUN_14053d1f0` at `0x14053d2d4`): how long it
    /// takes (`FUN_14054e340`) and what it shows when the spell is one of the creature's four, and the bar's text.
    fn take_target_cast_info(&self, cast: &mut Cast, spell: &SpellCast) {
        let creature = self.creature_activation(cast.target);
        let listed = creature.spells.iter().any(|&(id, _)| id == cast.spell4_id);
        cast.duration_ms = Some(creature.cast_time_ms).filter(|&ms| listed && ms != 0).unwrap_or(spell.cast_time_ms);
        cast.visual_group = if listed { creature.cast_visuals } else { 0 };
        let has_text = self.activation_tables.prompts.get(&creature.cast_text).is_some_and(|text| !text.is_empty());
        cast.bar_text = has_text.then_some(creature.cast_text);
    }

    /// What the bar of `cast` says (`cast + 0x198`).
    pub(crate) fn cast_name(&self, cast: &Cast) -> String {
        match cast.bar_text.and_then(|id| self.activation_tables.prompts.get(&id)) {
            Some(text) => text.clone(),
            None => self.spell_name(cast.spell4_id),
        }
    }

    /// `SprintStateUpdated(bEnabled)` when the player's own sprint spell starts (`FUN_14053dd00`) or its cast is
    /// erased (`FUN_140561ad0`, by 0x07FE or a 0x0811 that leaves it no target): for the spell `GameFormula` 415 names at the player's mount state, and for the one 1227
    /// names only while `player.moveSpeed` is 1. At the default 2 the test server keeps 80529, 1227's on-foot spell,
    /// on a player out of combat, moving or not (seen live 2026-12-23).
    fn sprint_state(&self, cast: &Cast, on: bool) {
        let f = self.formulas();
        let state = self.sprint_state_index();
        let is = |row| f.int(row, state, 0) == cast.spell4_id;
        let sprint = cast.spell4_id != 0
            && (is(SPRINT_FORMULA) || (is(SPRINT_FORMULA_PEACE) && self.move_speed_setting.get() == 1));
        if sprint && Some(cast.caster) == self.player() {
            self.fire("SprintStateUpdated", vec![EventArg::Bool(on)]);
        }
    }

    /// FUN_14053e5a0.
    fn spell_go(&self, casting_id: u32, phase: u8, targets: &[SpellTargetInfo]) {
        let clock = self.clock();
        let mut casts = self.casts.borrow_mut();
        let Some(cast) = casts.get_mut(&casting_id) else { return };
        cast.executions += 1;
        cast.state = CastState::Executing;
        cast.phase = phase;
        match self.spell(cast.spell4_id).bar_on_go(cast.parent_spell4_id) {
            BarOnGo::Clear => {
                self.update(cast.caster, |u| u.casting_id = 0);
            }
            BarOnGo::ClearIfThis => self.clear_bar(cast.caster, casting_id),
            BarOnGo::Keep => {}
        }
        let spell = self.spell(cast.spell4_id);
        let mut events = Vec::new();
        let mut landed = Vec::new();
        for t in targets {
            // FUN_14053d680 only for units the client knows.
            if self.get(t.unit_id).is_some() {
                let (e, old_stacks) = add_target(cast, t, clock, &spell, &self.effect_timings);
                events.extend(e);
                landed.push((t.unit_id, instance_ids(t), old_stacks));
            }
        }
        let (spell4_id, caster) = (cast.spell4_id, cast.caster);
        drop(casts);
        self.events.borrow_mut().extend(events);
        let hit: Vec<u32> = landed.iter().map(|l| l.0).collect();
        for (unit, ids, old_stacks) in landed {
            self.attach_buff(casting_id, unit, old_stacks);
            self.effects_landed(unit, casting_id, &ids);
        }
        self.target_from_hits(spell4_id, caster, &hit);
    }

    /// FUN_14053e1b0 / FUN_14053df40 with a reason.
    fn stop_cast(&self, casting_id: u32, reason: u16) {
        let mut casts = self.casts.borrow_mut();
        let Some(cast) = casts.get_mut(&casting_id) else { return };
        // FUN_1405a5550, FUN_1405a56b0: neither asks whose cast it is.
        if self.spells.get(cast.spell4_id).is_some_and(|s| s.stop_drops_global_cooldown(cast.executions)) {
            self.drop_global_cooldown();
        }
        cast.state = CastState::Finished;
        cast.result = reason;
        let gone = std::mem::take(&mut cast.targets);
        let (spell4_id, caster) = (cast.spell4_id, cast.caster);
        drop(casts);
        self.clear_bar(caster, casting_id);
        self.end_csi(casting_id);
        if self.player() == Some(caster) {
            self.note_cast_end(spell4_id, reason);
        }
        self.push(CombatEvent::CastStopped { casting_id, spell4_id, caster, reason });
        self.detach_nodes(casting_id, gone);
    }

    /// Clears `caster`'s cast bar if it shows `casting_id` (`FUN_1404698a0`).
    fn clear_bar(&self, caster: u32, casting_id: u32) {
        self.update(caster, |u| {
            if u.casting_id == casting_id {
                u.casting_id = 0;
            }
        });
    }

    fn with_target(&self, casting_id: u32, unit: u32, f: impl FnOnce(&mut CastTarget)) {
        if let Some(t) =
            self.casts.borrow_mut().get_mut(&casting_id).and_then(|c| c.targets.iter_mut().find(|t| t.unit == unit))
        {
            f(t);
        }
    }
}

/// The effect instances a target info carries.
fn instance_ids(t: &SpellTargetInfo) -> Vec<u32> {
    t.effects.iter().map(|e| e.effect_instance_id).collect()
}

/// `FUN_14053d680`: finds or creates the cast's node for the target, sets its stack count, flags and hit kind, and
/// adds its effects, each lengthening the node's effect time (`FUN_140718120`). Returns the damage the effects
/// carry and the node's stack count before.
fn add_target(
    cast: &mut Cast,
    t: &SpellTargetInfo,
    clock: u32,
    spell: &SpellCast,
    timings: &EffectTimings,
) -> (Vec<CombatEvent>, u16) {
    let at = match cast.targets.iter().position(|n| n.unit == t.unit_id) {
        Some(i) => i,
        None => {
            cast.targets.push(CastTarget {
                unit: t.unit_id,
                flags: 0,
                stacks: 0,
                hit_kind: 0,
                effects: Vec::new(),
                effect_end_ms: 0,
                started_ms: clock,
                buff: None,
            });
            cast.targets.len() - 1
        }
    };
    let node = &mut cast.targets[at];
    let old_stacks = node.stacks;
    node.flags = t.flags;
    node.stacks = t.stack_count;
    node.hit_kind = t.hit_kind;
    let mut events = Vec::new();
    for e in &t.effects {
        node.effects.retain(|x| x.instance_id != e.effect_instance_id);
        let end_ms = effect_end_ms(spell, timings.get(e.spell4_effect_id), e.delay_ms, e.duration_ms);
        node.effect_end_ms = node.effect_end_ms.max(end_ms);
        node.effects.push(CastEffect {
            effect_id: e.spell4_effect_id,
            instance_id: e.effect_instance_id,
            delay_ms: e.delay_ms,
            duration_ms: e.duration_ms,
            started_ms: clock,
            end_ms,
        });
        if let SpellEffectBody::Damage(d) = &e.body {
            events.push(CombatEvent::Damage {
                casting_id: cast.casting_id,
                spell4_id: cast.spell4_id,
                effect_id: e.spell4_effect_id,
                caster: cast.caster,
                target: t.unit_id,
                tick: false,
                reflected: false,
                damage: d.clone(),
            });
        }
    }
    (events, old_stacks)
}
