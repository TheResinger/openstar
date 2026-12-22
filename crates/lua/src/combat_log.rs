//! 0x0247 CombatLog: one entry, one `CombatLog*` Apollo event with a table (`spec/protocol/0x0247-CombatLog.md`).
//!
//! `FUN_1403c3190` switches on the entry's kind. Most kinds first pass the option gate `FUN_1403c2ee0` (needs the
//! local player; a set `cmbtlog.disable*` bit drops the kind; kinds without a bit pass only for the local player's
//! own unit) and the "player involved" test `FUN_14060b170`, then the kind's emitter (`FUN_14060b510` ..
//! `FUN_140610e70`) builds the table and fires the event. The table keys are the ones the emitters push, listed per
//! body in `spec/protocol/_STRUCTS.md`. A headered kind's gate tests the header's caster (R8 = the caster at every
//! call site, e.g. `0x1403c33c6`).
//!
//! Not modelled (**PROVISIONAL**): `cmbtlog.disableOtherPlayers` (world + 0x7ba4, off by default, and its unit +
//! 0xd50 test); unit owners (unit + 0x2b0), so `unitCasterOwner` / `unitTargetOwner` are never set and a pet counts
//! as involved only through its own kind; `strTriggerCapCategory` (`CCStateDiminishingReturns`); kind 30, whose
//! emitter fires `ChannelUpdate_Loot` with a loot record; `floattext.disableOtherPlayers` (off by default).

use openstar_rules::unit::kind;
use openstar_wire::{
    CombatLog, CombatLogAmount, CombatLogBody as B, CombatLogDamage, CombatLogHeal, CombatLogSpellHeader,
};

use crate::ui_event::EventArg;
use crate::unit::Units;

type Fields = Vec<(&'static str, EventArg)>;

/// `GameLib.CodeEnumCombatResult` "not set" (8): what kind 3 reports when a player is involved.
const RESULT_UNSET: u32 = 8;

fn int(v: impl Into<i64>) -> EventArg {
    EventArg::Int(v.into())
}

impl Units {
    /// `FUN_1403c3190`.
    pub(crate) fn apply_combat_log(&self, m: &CombatLog) {
        match &m.body {
            B::Absorption(b) => self.log_amount(0, "CombatLogAbsorption", b),
            B::CCState(b) => {
                let h = &b.header;
                if self.log_gate(1, h.caster_unit_id) && self.involved(h) {
                    self.log_cc_state(b);
                }
            }
            B::CCStateBreak(b) => {
                if self.log_gate(2, b.unit_id) && self.player_kind(b.unit_id) {
                    // FUN_14060bbc0. PROVISIONAL: the name lookup is taken to be the CCState emitter's.
                    let mut t = self.caster_fields(b.unit_id);
                    t.push(("eState", int(b.cc_state)));
                    t.push(("strState", EventArg::Str(self.cc_state_name(b.cc_state.into()))));
                    self.fire("CombatLogCCStateBreak", vec![EventArg::Table(t)]);
                }
            }
            B::Damage(b) => {
                let h = &b.header;
                if self.log_gate(3, h.caster_unit_id) {
                    // The header's spell and result are copied only when no player is involved (JNZ at
                    // 0x1403c3435); else the event keeps spell 0 and result 8.
                    let (spell, result) =
                        if self.involved(h) { (0, RESULT_UNSET) } else { (h.spell_id, h.combat_result.into()) };
                    self.log_damage("CombatLogDamage", b, spell, result, true);
                }
            }
            B::DamageShields(b) => {
                let h = &b.header;
                self.log_damage("CombatLogDamageShields", b, h.spell_id, h.combat_result.into(), true);
            }
            B::Reflect(b) => {
                // FUN_14060c810.
                let h = &b.header;
                let mut t = self.header_fields(h, h.spell_id, h.combat_result.into());
                t.extend([
                    ("nDamageAmount", int(b.damage)),
                    ("nRawDamage", int(b.raw_damage)),
                    ("nShield", int(b.shield)),
                    ("nAbsorption", int(b.absorption)),
                    ("nOverKill", int(b.overkill)),
                    ("nGlanceAmount", int(b.glance)),
                    ("bTargetKilled", EventArg::Bool(b.target_killed)),
                    ("eDamageType", int(b.damage_type)),
                    ("eEffectType", int(b.effect_type)),
                ]);
                self.fire("CombatLogReflect", vec![EventArg::Table(t)]);
            }
            B::MultiHit(b) => {
                let h = &b.header;
                if let Some(t) = self.damage_table(b, h.spell_id, h.combat_result.into(), false) {
                    self.fire_with_floater("CombatLogMultiHit", "FloaterMultiHit", h, t);
                }
            }
            B::MultiHitShields(b) => {
                let h = &b.header;
                self.log_damage("CombatLogMultiHitShields", b, h.spell_id, h.combat_result.into(), false);
            }
            B::FallingDamage(b) => {
                if self.log_gate(8, b.unit_id) && self.player_kind(b.unit_id) {
                    // FUN_14060d630 adds `bTargetKilled` from the unit's own state.
                    let dead = self.get(b.unit_id).is_some_and(|u| u.dead);
                    let mut t = self.caster_fields(b.unit_id);
                    t.push(("nDamageAmount", int(b.damage)));
                    t.push(("bTargetKilled", EventArg::Bool(dead)));
                    self.fire("CombatLogFallingDamage", vec![EventArg::Table(t)]);
                }
            }
            B::LifeSteal(b) => {
                if self.log_gate(9, b.unit_id) && self.player_kind(b.unit_id) {
                    let mut t = self.caster_fields(b.unit_id);
                    t.push(("nHealthStolen", int(b.health_stolen)));
                    t.push(("nAbsorption", int(b.absorption)));
                    self.fire("CombatLogLifeSteal", vec![EventArg::Table(t)]);
                }
            }
            B::DelayDeath(h) => self.log_header(10, "CombatLogDelayDeath", h, Vec::new()),
            B::Dispel(b) => self.log_header(
                11,
                "CombatLogDispel",
                &b.header,
                vec![
                    ("bRemovesSingleInstance", EventArg::Bool(b.removes_single_instance)),
                    ("nInstancesRemoved", int(b.instances_removed)),
                    ("splRemovedSpell", self.spell_arg(b.removed_spell_id)),
                ],
            ),
            B::Heal(b) => {
                let h = &b.header;
                if self.log_gate(12, h.caster_unit_id) && self.involved(h) {
                    // The kind 12 handler does not copy `absorption`: the event always says 0.
                    if let Some(t) = self.heal_table(b, 0) {
                        self.fire("CombatLogHeal", vec![EventArg::Table(t)]);
                    }
                }
            }
            B::MultiHeal(b) => {
                if let Some(t) = self.heal_table(b, b.absorption) {
                    self.fire_with_floater("CombatLogMultiHeal", "FloaterMultiHeal", &b.header, t);
                }
            }
            B::ModifyInterruptArmor(b) => self.log_amount(14, "CombatLogModifyInterruptArmor", b),
            B::Transference(b) => {
                // FUN_14060e330 -> FUN_14060e4e0; the handler tests no involvement for this kind.
                let h = &b.header;
                if self.log_gate(15, h.caster_unit_id) {
                    let heals = b
                        .heals
                        .iter()
                        .map(|e| {
                            EventArg::Table(vec![
                                ("unitHealed", self.unit_arg(e.unit_id)),
                                ("nHealAmount", int(e.heal)),
                                ("eVitalType", int(e.vital)),
                                ("nOverheal", int(e.overheal)),
                                ("nAbsorption", int(e.absorption)),
                            ])
                        })
                        .collect();
                    let mut t = self.header_fields(h, h.spell_id, h.combat_result.into());
                    t.extend([
                        ("nDamageAmount", int(b.damage)),
                        ("eDamageType", int(b.damage_type)),
                        ("nShield", int(b.shield)),
                        ("nAbsorption", int(b.absorption)),
                        ("nOverkill", int(b.overkill)),
                        ("nGlanceAmount", int(b.glance)),
                        ("bTargetVulnerable", EventArg::Bool(b.target_vulnerable)),
                        ("tHealData", EventArg::List(heals)),
                    ]);
                    self.fire_with_floater("CombatLogTransference", "FloaterTransference", h, t);
                }
            }
            B::VitalModifier(b) => self.log_header(
                16,
                "CombatLogVitalModifier",
                &b.header,
                vec![
                    // CVTTSS2SI in FUN_14060f170.
                    ("nAmount", int(b.amount as i32)),
                    ("eVitalType", int(b.vital)),
                    ("bShowCombatLog", EventArg::Bool(b.show_combat_log)),
                ],
            ),
            B::Deflect(b) => {
                self.log_header(17, "CombatLogDeflect", &b.header, vec![("bMultiHit", EventArg::Bool(b.flag))])
            }
            B::Immunity(h) => self.log_header(18, "CombatLogImmunity", h, Vec::new()),
            B::Interrupted(b) => {
                let text = self.cast_results.get(&u32::from(b.cast_result)).map(|r| r.text.clone()).unwrap_or_default();
                self.log_header(
                    19,
                    "CombatLogInterrupted",
                    &b.header,
                    vec![
                        ("splInterruptingSpell", self.spell_arg(b.interrupting_spell_id)),
                        ("eCastResult", int(b.cast_result)),
                        ("strCastResult", EventArg::Str(text)),
                    ],
                )
            }
            B::KillStreak(b) => self.log_unit(
                20,
                "CombatLogKillStreak",
                b.unit_id,
                vec![("eStatType", int(b.stat_type)), ("nStreakAmount", int(b.streak))],
            ),
            B::KillPvp(h) => self.log_header(21, "CombatLogKillPVP", h, Vec::new()),
            B::Death(b) => self.log_unit_record(22, b.unit_id),
            B::Resurrect(b) => self.log_unit_record(23, b.unit_id),
            B::Stealth(b) => {
                self.log_unit(24, "CombatLogStealth", b.unit_id, vec![("bExiting", EventArg::Bool(b.exiting))])
            }
            B::Mount(b) => {
                self.log_header(25, "CombatLogMount", &b.header, vec![("bDismounted", EventArg::Bool(b.flag))])
            }
            B::Pet(b) => self.log_header(
                26,
                "CombatLogPet",
                &b.header,
                vec![("bDismissed", EventArg::Bool(b.dismissed)), ("bKilled", EventArg::Bool(b.killed))],
            ),
            B::Experience(b) => {
                // FUN_1406102d0 fires only when one of the amounts is not 0.
                if b.xp != 0 || b.rest_xp != 0 || b.elder_points != 0 || b.rest_elder_points != 0 {
                    self.log_unit(
                        27,
                        "CombatLogExperience",
                        b.unit_id,
                        vec![
                            ("nXP", int(b.xp)),
                            ("nRestXP", int(b.rest_xp)),
                            ("nElderPoints", int(b.elder_points)),
                            ("nRestEP", int(b.rest_elder_points)),
                        ],
                    );
                }
            }
            B::Modifying(b) => {
                let item = |id: u32| if id != 0 { EventArg::Item(id) } else { EventArg::Nil };
                self.log_unit(
                    28,
                    "CombatLogModifying",
                    b.unit_id,
                    vec![
                        ("itemHost", item(b.host_item_id)),
                        ("itemAdded", item(b.added_item_id)),
                        ("itemRemoved", item(b.removed_item_id)),
                    ],
                )
            }
            B::DurabilityLoss(b) => self.log_unit(
                29,
                "CombatLogDurabilityLoss",
                b.unit_id,
                vec![("nAmount", EventArg::Float(b.amount.into()))],
            ),
            B::ItemDestroyed(b) => {
                log::debug!("CombatLog kind 30 (item {} destroyed): ChannelUpdate_Loot is not modelled", b.item_id)
            }
            B::ActionSetChanged(b) => self.log_unit(31, "CombatLogLAS", b.unit_id, Vec::new()),
            B::BuildSwitch(b) => {
                self.log_unit(32, "CombatLogBuildSwitch", b.unit_id, vec![("nNewSpecIndex", int(b.spec_index))])
            }
            B::Datacube(b) => self.log_unit(
                33,
                "CombatLogDatacube",
                b.unit_id,
                vec![("eDatacubeType", int(b.datacube_type)), ("bHasPieces", EventArg::Bool(b.has_pieces))],
            ),
            // The handler's jump table sends 34 to its exit.
            B::Unused34(_) => {}
            B::HealingAbsorption(b) => self.log_amount(35, "CombatLogHealingAbsorption", b),
        }
    }

    /// The death (22) and resurrect (23) records, from 0x0247 or made by the client itself (`FUN_14045ec90`):
    /// `CombatLogDeath` / `CombatLogResurrect` `{ unitCaster }`.
    pub(crate) fn log_unit_record(&self, kind: u8, unit: u32) {
        let name = if kind == 22 { "CombatLogDeath" } else { "CombatLogResurrect" };
        self.log_unit(kind, name, unit, Vec::new());
    }

    /// The record 0x18 the client makes when the local player goes into or out of stealth (`FUN_14047dcf0` ->
    /// `FUN_14060fcc0`).
    pub(crate) fn log_stealth(&self, unit: u32, exiting: bool) {
        self.log_unit(24, "CombatLogStealth", unit, vec![("bExiting", EventArg::Bool(exiting))]);
    }

    /// `FUN_1403c2ee0`: whether the options let a kind through for `unit`.
    fn log_gate(&self, kind: u8, unit: u32) -> bool {
        let Some(player) = self.player() else { return false };
        let bit = match kind {
            0 => 0x1,
            1 => 0x2,
            3..=7 => 0x4,
            17 => 0x8,
            10 => 0x10,
            11 => 0x20,
            8 => 0x40,
            9 | 12 | 13 => 0x80,
            18 => 0x100,
            19 => 0x200,
            14 => 0x400,
            15 => 0x800,
            16 => 0x1000,
            22 => 0x2000,
            _ => return unit == player,
        };
        self.combat_log_filter.get() & bit == 0
    }

    /// The kind test of `FUN_14060b170` for one unit: a player (0x14) or ghost (0x17). PROVISIONAL: the client
    /// also accepts a unit whose owner (unit + 0x2b0) passes; owners are not kept.
    fn player_kind(&self, unit: u32) -> bool {
        self.get(unit).is_some_and(|u| u.kind == kind::PLAYER || u.kind == kind::GHOST)
    }

    /// `FUN_14060b170`: the caster or the target is a player.
    fn involved(&self, h: &CombatLogSpellHeader) -> bool {
        self.player_kind(h.caster_unit_id) || self.player_kind(h.target_unit_id)
    }

    /// `FUN_14060b380`: `unitCaster`, `unitTarget`, `eCombatResult`, `splCallingSpell`.
    fn header_fields(&self, h: &CombatLogSpellHeader, spell: u32, result: u32) -> Fields {
        vec![
            ("unitCaster", self.unit_arg(h.caster_unit_id)),
            ("unitTarget", self.unit_arg(h.target_unit_id)),
            ("eCombatResult", int(result)),
            ("splCallingSpell", self.spell_arg(spell)),
        ]
    }

    /// `FUN_14060b0c0`: `unitCaster` of a header-less body.
    fn caster_fields(&self, unit: u32) -> Fields {
        vec![("unitCaster", self.unit_arg(unit))]
    }

    /// A headered kind with the usual tests: the gate on the caster and a player involved.
    fn log_header(&self, kind: u8, name: &'static str, h: &CombatLogSpellHeader, body: Fields) {
        if self.log_gate(kind, h.caster_unit_id) && self.involved(h) {
            let mut t = self.header_fields(h, h.spell_id, h.combat_result.into());
            t.extend(body);
            self.fire(name, vec![EventArg::Table(t)]);
        }
    }

    /// A header-less kind with the usual tests: the gate and a player unit.
    fn log_unit(&self, kind: u8, name: &'static str, unit: u32, body: Fields) {
        if self.log_gate(kind, unit) && self.player_kind(unit) {
            let mut t = self.caster_fields(unit);
            t.extend(body);
            self.fire(name, vec![EventArg::Table(t)]);
        }
    }

    /// Kinds 0, 14 and 35: `nAmount`.
    fn log_amount(&self, kind: u8, name: &'static str, b: &CombatLogAmount) {
        self.log_header(kind, name, &b.header, vec![("nAmount", int(b.amount))]);
    }

    /// FUN_14060b750: nothing for a state past 27 or one the state table lacks. `bHideFloater` is set when the
    /// caster is not the unit the player controls and the result is `Target_Immune` (3) or
    /// `Target_InfiniteInterruptArmor` (4).
    fn log_cc_state(&self, b: &openstar_wire::CombatLogCCState) {
        let state = u32::from(b.cc_state);
        if state > 27 || (!self.cc_state_names.is_empty() && !self.cc_state_names.contains_key(&state)) {
            return;
        }
        let h = &b.header;
        let mut t = self.header_fields(h, h.spell_id, h.combat_result.into());
        t.extend([
            ("eState", int(b.cc_state)),
            ("nInterruptArmorHit", int(b.interrupt_armor_hit)),
            ("eResult", int(b.cc_result)),
            ("bRemoved", EventArg::Bool(b.removed)),
            ("strState", EventArg::Str(self.cc_state_name(state))),
        ]);
        if Some(h.caster_unit_id) != self.player() && matches!(b.cc_result, 3 | 4) {
            t.push(("bHideFloater", EventArg::Bool(true)));
        }
        self.fire("CombatLogCCState", vec![EventArg::Table(t)]);
    }

    fn cc_state_name(&self, state: u32) -> String {
        self.cc_state_names.get(&state).cloned().unwrap_or_default()
    }

    /// The damage body's table (FUN_14060bd50 for kinds 3 / 4; FUN_14060cbd0 / FUN_14060d120 for 6 / 7, which
    /// spell `nOverKill` / `btargetVulnerable` and leave out `eEffectType`); none for result 0 (`Avoid`).
    fn damage_table(&self, b: &CombatLogDamage, spell: u32, result: u32, single: bool) -> Option<Fields> {
        if result == 0 {
            return None;
        }
        let mut t = self.header_fields(&b.header, spell, result);
        t.extend([
            ("nDamageAmount", int(b.damage)),
            ("nRawDamage", int(b.raw_damage)),
            ("nShield", int(b.shield)),
            ("nAbsorption", int(b.absorption)),
            (if single { "nOverkill" } else { "nOverKill" }, int(b.overkill)),
            ("nGlanceAmount", int(b.glance)),
            (if single { "bTargetVulnerable" } else { "btargetVulnerable" }, EventArg::Bool(b.target_vulnerable)),
            ("bTargetKilled", EventArg::Bool(b.target_killed)),
            ("bPeriodic", EventArg::Bool(b.periodic)),
            ("eDamageType", int(b.damage_type)),
        ]);
        if single {
            t.push(("eEffectType", int(b.effect_type)));
        }
        Some(t)
    }

    fn log_damage(&self, name: &'static str, b: &CombatLogDamage, spell: u32, result: u32, single: bool) {
        if let Some(t) = self.damage_table(b, spell, result, single) {
            self.fire(name, vec![EventArg::Table(t)]);
        }
    }

    /// The combat-log entry the client makes itself for a damage or heal effect (`FUN_1405d79f0` / `FUN_1405d8350`
    /// -> `FUN_140563a00` -> `FUN_140563dc0`): kind 12 (`CombatLogHeal`) for effects 10 and 118, kind 4
    /// (`CombatLogDamageShields`) for 138, else kind 3 (`CombatLogDamage`). Unlike 0x0247's kind 3 it always
    /// carries the spell and the combat result. `FUN_14060b2b0` then needs a player involved (`FUN_14060b170`) and
    /// the gate on the caster (`FUN_14060b250`), and fires it (`FUN_14060afe0`) for the caster's or the target's
    /// player when that is the local player or in the local player's group.
    ///
    /// **PROVISIONAL**: `bTargetVulnerable` comes from state on the target the client keeps (unit + 0x368 /
    /// 0x378), not kept here, so it is always false; `bPeriodic` comes from a field of the effect's row (`+ 0x24 >
    /// 0`, `0x1405d7e6b`), taken to be a non-zero `Spell4Effects.tickTime`; the client fires after the effect's
    /// delay, and skips spells whose descriptor has bit 31 at + 0x108 (`FUN_14060b250`); the multi-hit component (`DamageDescription.components[0]`: `CombatLogMultiHit`, `CombatLogMultiHeal`, or
    /// `CombatLogDeflect` with `bMultiHit`) is not built.
    pub(crate) fn log_effect(
        &self,
        spell4_id: u32,
        effect_type: u32,
        caster: u32,
        target: u32,
        d: &openstar_wire::DamageDescription,
        periodic: bool,
    ) {
        let heal = matches!(effect_type, 10 | 118);
        if !heal && !matches!(effect_type, 8 | 12 | 33 | 138) {
            return;
        }
        let kind = if heal { 12 } else if effect_type == 138 { 4 } else { 3 };
        let header = CombatLogSpellHeader {
            caster_unit_id: caster,
            target_unit_id: target,
            spell_id: spell4_id,
            combat_result: d.combat_result,
        };
        if !self.involved(&header) || !self.log_gate(kind, caster) {
            return;
        }
        let ours = |unit: u32| self.log_side(unit);
        if !ours(caster) && !ours(target) {
            return;
        }
        let effect = u8::try_from(effect_type).unwrap_or(0);
        if heal {
            let b = CombatLogHeal {
                heal: d.adjusted_damage,
                overheal: d.overkill_amount,
                absorption: d.absorbed_amount,
                effect_type: effect,
                header,
            };
            if let Some(t) = self.heal_table(&b, b.absorption) {
                self.fire("CombatLogHeal", vec![EventArg::Table(t)]);
            }
            return;
        }
        // FUN_1405d79f0 zeroes the health damage of effect 138 before it builds the record.
        let adjusted = if effect_type == 138 { 0 } else { d.adjusted_damage };
        let b = CombatLogDamage {
            // Kind 3 reports the damage done to health, without the overkill; kind 4 the amount as is.
            damage: if kind == 3 { adjusted.saturating_sub(d.overkill_amount) } else { adjusted },
            raw_damage: d.raw_damage,
            shield: d.shield_absorbed_amount,
            absorption: d.absorbed_amount,
            overkill: d.overkill_amount,
            glance: d.glance_amount,
            target_vulnerable: false,
            target_killed: d.killed_target,
            periodic,
            damage_type: d.damage_type,
            effect_type: effect,
            header,
        };
        let name = if kind == 3 { "CombatLogDamage" } else { "CombatLogDamageShields" };
        self.log_damage(name, &b, spell4_id, d.combat_result.into(), true);
    }

    /// `FUN_14060afe0`'s test for one side of an entry: the unit is a player (the client also takes a player that
    /// owns it) and is the local player or in the local player's group (`unit + 0x18a0`, not 0).
    fn log_side(&self, unit: u32) -> bool {
        let Some(player) = self.player() else { return false };
        if unit == player {
            return true;
        }
        if !self.player_kind(unit) {
            return false;
        }
        let group = |id: u32| self.get(id).map_or(0, |u| u.group_id);
        let g = group(player);
        g != 0 && group(unit) == g
    }

    /// FUN_14060dd20 / FUN_14060df10; none for result 0.
    fn heal_table(&self, b: &CombatLogHeal, absorption: u32) -> Option<Fields> {
        let h = &b.header;
        if h.combat_result == 0 {
            return None;
        }
        let mut t = self.header_fields(h, h.spell_id, h.combat_result.into());
        t.extend([
            ("nHealAmount", int(b.heal)),
            ("nOverheal", int(b.overheal)),
            ("nAbsorption", int(absorption)),
            ("eEffectType", int(b.effect_type)),
        ]);
        Some(t)
    }

    /// Kinds 6, 13 and 15 fire the floater with the same table when the local player is the caster or the target
    /// (`FUN_14060cbd0`, `FUN_14060df10`, `FUN_14060e4e0`).
    fn fire_with_floater(&self, name: &'static str, floater: &'static str, h: &CombatLogSpellHeader, t: Fields) {
        let ours = self.player().is_some_and(|p| p == h.caster_unit_id || p == h.target_unit_id);
        if ours {
            self.fire(name, vec![EventArg::Table(t.clone())]);
            self.fire(floater, vec![EventArg::Table(t)]);
        } else {
            self.fire(name, vec![EventArg::Table(t)]);
        }
    }
}
