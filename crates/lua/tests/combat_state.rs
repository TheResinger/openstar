//! Tagging, health limits, crowd control, threat and cooldowns applied to the unit store, and their Lua getters.

use std::rc::Rc;

use openstar_lua::openstar_rules::{CcFlags, CcHold, Formulas, SpellCast, SpellCasts};
use openstar_lua::openstar_wire::{
    AnyMessage, RegisterUnitCreature, RegisterUnitKindBody, RegisterWorldUnit, SpellCooldown, SpellCooldownsCleared,
    SpellEffectInfo, SpellGo, SpellStart, SpellTargetInfo, SpellTargetsRemoved, TargetThreatList, UnitCCStateRemove, UnitCCStateSet,
    UnitCombatState, UnitGroupChanged, UnitHealthCeiling, UnitHealthFloor, UnitTaggedByMe, UnitTaggerUpdate,
    UnitTargetThreat, UnitThreatEntry,
};
use openstar_lua::{CombatEvent, LuaRuntime, Units};

const PLAYER: u32 = 1;
const MOB: u32 = 2;
const OTHER: u32 = 3;
const BOSS: u32 = 4;
const BOSS_CREATURE: u32 = 900;
const SPELL: u32 = 100;
const GROUP_CD: u32 = 77;

fn register(id: u32, creature: u32) -> AnyMessage {
    AnyMessage::RegisterWorldUnit(RegisterWorldUnit {
        unit_id: id,
        kind_body_08: RegisterUnitKindBody::NonPlayer(RegisterUnitCreature {
            creature_record_id: creature,
            quest_objective_index: -1,
        }),
        ..Default::default()
    })
}

fn store() -> Rc<Units> {
    let spells = SpellCasts::from_spells([(SPELL, SpellCast { cooldown_ids: [GROUP_CD, 0, 0], ..Default::default() })]);
    let units = Rc::new(
        Units::new(Formulas::from_rows([])).with_spells(spells).with_open_tag_creatures([BOSS_CREATURE]),
    );
    for (id, creature) in [(PLAYER, 0), (MOB, 50), (OTHER, 51), (BOSS, BOSS_CREATURE)] {
        units.apply(&register(id, creature));
    }
    units.set_player(Some(PLAYER));
    units
}

fn tagger(unit_id: u32, tagger_unit_id: u32, tagger_group_id: u64) -> AnyMessage {
    AnyMessage::UnitTaggerUpdate(UnitTaggerUpdate { unit_id, tagger_unit_id, tagger_group_id })
}

#[test]
fn tagging() {
    let units = store();
    assert!(!units.is_tagged(MOB));
    units.apply(&tagger(MOB, OTHER, 0));
    assert!(units.is_tagged(MOB) && !units.is_tagged_by_me(MOB));
    units.apply(&tagger(MOB, PLAYER, 0));
    assert!(units.is_tagged_by_me(MOB));

    // By group: ours matches.
    units.apply(&AnyMessage::UnitGroupChanged(UnitGroupChanged { unit_id: PLAYER, group_id: 9 }));
    units.apply(&tagger(MOB, OTHER, 9));
    assert!(units.is_tagged_by_me(MOB));

    // The per-viewer flag, cleared by untagging.
    units.apply(&tagger(MOB, OTHER, 5));
    units.apply(&AnyMessage::UnitTaggedByMe(UnitTaggedByMe { unit_id: MOB, tagged_by_me: true }));
    assert!(units.is_tagged_by_me(MOB));
    units.apply(&tagger(MOB, 0, 0));
    assert!(!units.is_tagged(MOB) && !units.is_tagged_by_me(MOB));

    // Open-tag creatures never read as tagged; the local player ignores 0x093E.
    units.apply(&tagger(BOSS, OTHER, 0));
    assert!(!units.is_tagged(BOSS));
    units.apply(&tagger(PLAYER, OTHER, 0));
    assert_eq!(units.get(PLAYER).unwrap().tagger_unit_id, 0);
}

fn go_with_effect(casting_id: u32, target: u32, instance: u32, duration_ms: u32) -> [AnyMessage; 2] {
    [
        AnyMessage::SpellStart(SpellStart {
            casting_id,
            spell4_id: SPELL,
            caster_unit_id: PLAYER,
            target_unit_id: target,
            ..Default::default()
        }),
        AnyMessage::SpellGo(SpellGo {
            casting_id,
            targets: vec![SpellTargetInfo {
                unit_id: target,
                effects: vec![SpellEffectInfo {
                    spell4_effect_id: 5,
                    effect_instance_id: instance,
                    duration_ms,
                    ..Default::default()
                }],
                ..Default::default()
            }],
            ..Default::default()
        }),
    ]
}

fn cc_set(unit_id: u32, cc_state: u8, effect_instance_id: u32) -> AnyMessage {
    AnyMessage::UnitCCStateSet(UnitCCStateSet { unit_id, cc_state, effect_instance_id })
}

#[test]
fn the_spells_on_the_player_ask_for_full_screen_effects() {
    use openstar_lua::openstar_rules::screen_effect::{ScreenChange, SpellScreenEffects, Wanted, CC_BLIND};
    let with = |effects: &[(u32, u32)], blinds: &[(u32, u32)]| {
        let rows = SpellScreenEffects::from_rows(effects.iter().copied(), blinds.iter().copied());
        let units = Units::new(Formulas::from_rows([])).with_spell_screen_effects(rows);
        units.apply(&register(PLAYER, 0));
        units.apply(&register(MOB, 50));
        units.set_player(Some(PLAYER));
        units
    };
    // One of type 95 while it lasts, on the player alone.
    let units = with(&[(5, 6)], &[]);
    for m in go_with_effect(10, PLAYER, 70, 3000).into_iter().chain(go_with_effect(11, MOB, 71, 3000)) {
        units.apply(&m);
    }
    assert_eq!(units.wanted_screen_effects(), [Wanted { id: 6, duration_ms: 3000, source: (10, PLAYER) }]);
    units.set_clock(3000);
    assert!(units.wanted_screen_effects().is_empty());

    // The level-up: the second cast lands before the first is taken away, so its start finds the first one's there.
    let units = with(&[(5, 10)], &[]);
    let wanted = |cast| Wanted { id: 10, duration_ms: 5000, source: (cast, PLAYER) };
    go_with_effect(20, PLAYER, 80, 5000).iter().for_each(|m| { units.apply(m); });
    assert_eq!(units.screen_changes(false), [ScreenChange::Start(wanted(20))]);
    units.set_clock(2000);
    go_with_effect(21, PLAYER, 81, 5000).iter().for_each(|m| { units.apply(m); });
    units.apply(&AnyMessage::SpellTargetsRemoved(SpellTargetsRemoved { casting_id: 20, unit_ids: vec![PLAYER] }));
    assert_eq!(units.screen_changes(false), [ScreenChange::Start(wanted(21)), ScreenChange::Stop(wanted(20))]);
    assert_eq!(units.screen_changes(true), [ScreenChange::Start(wanted(21))]);

    // Blind while the state holds: the effect's own, or `GameFormula` 615's (2 without the row).
    for (blinds, id) in [(&[(5, 7)][..], 7), (&[], 2)] {
        let units = with(&[], blinds);
        for m in go_with_effect(12, PLAYER, 72, 3000) {
            units.apply(&m);
        }
        assert!(units.wanted_screen_effects().is_empty());
        units.apply(&cc_set(PLAYER, CC_BLIND, 72));
        assert_eq!(units.wanted_screen_effects(), [Wanted { id, duration_ms: 3000, source: (0, 0) }]);
        let gone = UnitCCStateRemove { unit_id: PLAYER, cc_state: CC_BLIND, ..Default::default() };
        units.apply(&AnyMessage::UnitCCStateRemove(gone));
        assert!(units.wanted_screen_effects().is_empty());
    }
}

#[test]
fn cc_state_needs_its_effect_in_either_order() {
    let units = store();
    // Message first: pending until the effect lands.
    units.apply(&cc_set(MOB, 0, 70));
    assert!(!units.in_cc_state(MOB, 0));
    units.set_clock(1000);
    for m in go_with_effect(10, MOB, 70, 3000) {
        units.apply(&m);
    }
    assert!(units.in_cc_state(MOB, 0));
    units.set_clock(2500);
    assert_eq!(units.cc_time_remaining_ms(MOB, 0), 1500);

    // Effect first, then the message.
    for m in go_with_effect(11, MOB, 71, 2000) {
        units.apply(&m);
    }
    units.apply(&cc_set(MOB, 2, 71));
    assert!(units.in_cc_state(MOB, 2));
    assert!(units.drain_events().iter().any(|e| matches!(e, CombatEvent::CcApplied { unit: MOB, state: 2 })));

    // Removing by cast leaves the other cast's entry; removing with no filter clears the state.
    units.apply(&AnyMessage::UnitCCStateRemove(UnitCCStateRemove {
        unit_id: MOB,
        cc_state: 0,
        casting_id: 99,
        ..Default::default()
    }));
    assert!(units.in_cc_state(MOB, 0));
    units.apply(&AnyMessage::UnitCCStateRemove(UnitCCStateRemove { unit_id: MOB, cc_state: 0, ..Default::default() }));
    assert!(!units.in_cc_state(MOB, 0));
    assert!(!units.in_cc_state(MOB, 40), "past the last state");
}

#[test]
fn a_states_flags_hold_the_unit_until_its_last_cause_goes() {
    let flags = CcFlags::from_flags([(0, 0x1e), (2, 0xc3)]);
    let units = Units::new(Formulas::from_rows([])).with_cc_flags(flags);
    units.apply(&register(MOB, 50));
    let hold = |no_move, no_turn| CcHold { no_move, no_turn };
    units.apply(&cc_set(MOB, 0, 70));
    assert_eq!(units.cc_hold(MOB), hold(false, false), "waiting for its effect");
    for (cast, instance, state) in [(10, 70, 0), (11, 71, 0), (12, 72, 2)] {
        go_with_effect(cast, MOB, instance, 3000).iter().for_each(|m| {
            units.apply(m);
        });
        if instance != 70 {
            units.apply(&cc_set(MOB, state, instance));
        }
    }
    assert_eq!(units.cc_hold(MOB), hold(true, true));
    assert!(units.has_cc_flag(MOB, 0x04) && !units.has_cc_flag(OTHER, 0x04));
    let remove = |cc_state, effect_instance_id| {
        let gone = UnitCCStateRemove { unit_id: MOB, cc_state, effect_instance_id, ..Default::default() };
        units.apply(&AnyMessage::UnitCCStateRemove(gone));
    };
    remove(0, 70);
    assert_eq!(units.cc_hold(MOB), hold(true, true), "the other stun still holds it");
    remove(0, 71);
    assert_eq!(units.cc_hold(MOB), hold(true, false), "the root alone");
    remove(2, 72);
    assert_eq!(units.cc_hold(MOB), hold(false, false));
}

#[test]
fn threat_and_targets() {
    let units = store();
    let threat = |unit_id, target_unit_id, aggro_value| {
        AnyMessage::UnitTargetThreat(UnitTargetThreat { unit_id, target_unit_id, aggro_value })
    };
    units.apply(&threat(MOB, PLAYER, 1));
    units.apply(&AnyMessage::UnitThreatEntry(UnitThreatEntry { unit_id: MOB, other_unit_id: OTHER, aggro_value: 1 }));
    let mob = units.get(MOB).unwrap();
    assert_eq!(mob.target, PLAYER, "0x090A does not change the target");
    assert_eq!(mob.aggro.keys().copied().collect::<Vec<_>>(), [PLAYER, OTHER]);
    drop(mob);
    // 0x0908 on the unit we control keeps its target.
    units.apply(&threat(PLAYER, MOB, 1));
    assert_eq!(units.get(PLAYER).unwrap().target, 0);

    let list = AnyMessage::TargetThreatList(TargetThreatList {
        unit_id: MOB,
        threat_unit_ids: [OTHER, PLAYER, 0, 8, 0],
        threat_values: [50, 70, 0, 9, 0],
    });
    units.apply(&list);
    assert!(units.threat().is_empty(), "only for our target");
    units.set_player_target(MOB);
    units.drain_events();
    units.apply(&list);
    // Our target's target first, then the wire's order up to the first empty slot.
    assert_eq!(units.threat(), [(PLAYER, 70), (OTHER, 50)]);

    // Leaving combat wipes the aggro map.
    units.apply(&AnyMessage::UnitCombatState(UnitCombatState { unit_id: MOB, in_combat: false }));
    assert!(units.get(MOB).unwrap().aggro.is_empty());
}

fn cooldown(r#type: u8, spell4_id: u32, cooldown_id: u32, duration_ms: u32) -> AnyMessage {
    AnyMessage::SpellCooldown(SpellCooldown { r#type, spell4_id, cooldown_id, duration_ms })
}

#[test]
fn cooldowns() {
    let units = store();
    units.set_clock(0);
    units.apply(&cooldown(1, SPELL, SPELL, 4000));
    units.apply(&cooldown(2, 0, GROUP_CD, 6000));
    units.apply(&cooldown(2, 0, 12345, 9000));
    assert_eq!(units.cooldown_remaining_ms(SPELL), 6000, "its own group, not another");
    units.set_clock(5000);
    assert_eq!(units.cooldown_remaining_ms(SPELL), 1000);

    // A shorter global cooldown does not cut a running one; 0 removes.
    units.apply(&cooldown(0, 0, 1, 1500));
    units.apply(&cooldown(0, 0, 2, 500));
    assert_eq!(units.cooldowns().iter().find(|c| c.kind == 0).unwrap().duration_ms, 1500);
    units.apply(&cooldown(2, 0, GROUP_CD, 0));
    assert_eq!(units.cooldown_remaining_ms(SPELL), 0);
    units.apply(&AnyMessage::SpellCooldownsCleared(SpellCooldownsCleared::default()));
    assert!(units.cooldowns().is_empty());
}

#[test]
fn lua_getters() {
    let units = store();
    units.apply(&AnyMessage::UnitHealthCeiling(UnitHealthCeiling { unit_id: MOB, health_ceiling: 300 }));
    units.apply(&AnyMessage::UnitHealthFloor(UnitHealthFloor { unit_id: MOB, health_floor: 20 }));
    units.apply(&AnyMessage::UnitTargetThreat(UnitTargetThreat { unit_id: MOB, target_unit_id: OTHER, aggro_value: 1 }));
    units.apply(&AnyMessage::UnitTargetThreat(UnitTargetThreat { unit_id: OTHER, target_unit_id: PLAYER, aggro_value: 1 }));
    units.apply(&tagger(MOB, PLAYER, 0));
    let mut rt = LuaRuntime::new().unwrap();
    rt.attach_units(units.clone());
    rt.lua().globals().set("mob", rt.unit(MOB).unwrap()).unwrap();
    rt.lua().globals().set("gone", rt.unit(999).unwrap()).unwrap();
    let v = rt
        .eval(
            "t",
            "return mob:GetHealthCeiling(), mob:GetHealthFloor(), mob:IsTagged(), mob:IsTaggedByMe(), \
             mob:GetTarget() == nil, mob:GetTargetOfTarget() ~= nil, mob:IsInCCState(0), \
             mob:GetCCStateTimeRemaining(0), gone:GetCCStateTimeRemaining(0) == nil, gone:IsTagged()",
        )
        .unwrap();
    let got: Vec<String> = v.iter().map(|x| format!("{x:?}")).collect();
    assert_eq!(
        got,
        [
            "Integer(300)", "Integer(20)", "Boolean(true)", "Boolean(true)", "Boolean(false)", "Boolean(true)",
            "Boolean(false)", "Integer(0)", "Boolean(true)", "Boolean(false)"
        ]
    );
}

#[test]
fn alternate_target() {
    let units = store();
    let mut rt = LuaRuntime::new().unwrap();
    rt.attach_units(units.clone());
    for (name, id) in [("me", PLAYER), ("mob", MOB), ("gone", 999)] {
        rt.lua().globals().set(name, rt.unit(id).unwrap()).unwrap();
    }
    drop(units.drain_ui_events());
    let v = rt
        .eval(
            "t",
            "local before = mob:GetAlternateTarget() == nil \
             local bad = gone:SetAlternateTarget(mob) \
             me:SetAlternateTarget(mob) \
             return before, bad, mob:GetAlternateTarget() == mob, me:GetAlternateTarget() == mob",
        )
        .unwrap();
    let got: Vec<String> = v.iter().map(|x| format!("{x:?}")).collect();
    assert_eq!(got, ["Boolean(true)", "Boolean(false)", "Boolean(true)", "Boolean(true)"]);
    let names = |units: &Units| units.drain_ui_events().iter().map(|e| e.name).collect::<Vec<_>>();
    assert_eq!(names(&units), ["AlternateTargetUnitChanged"]);

    // The same unit again: no event. Anything not a known unit clears it.
    rt.eval("t", "me:SetAlternateTarget(mob)").unwrap();
    assert!(names(&units).is_empty());
    rt.eval("t", "me:SetAlternateTarget(gone)").unwrap();
    assert_eq!(names(&units), ["AlternateTargetUnitChanged"]);
    let v = rt.eval("t", "return me:GetAlternateTarget() == nil").unwrap();
    assert_eq!(format!("{:?}", v[0]), "Boolean(true)");
}

#[test]
fn the_players_stun_time_is_its_first_stun_effects_timer() {
    let units = store();
    assert_eq!(units.stun_time_remaining_ms(), 0);
    // A stun on another unit does not count.
    units.set_clock(1000);
    for m in go_with_effect(20, MOB, 80, 3000) {
        units.apply(&m);
    }
    units.apply(&cc_set(MOB, 0, 80));
    assert_eq!(units.stun_time_remaining_ms(), 0);
    for m in go_with_effect(21, PLAYER, 81, 4000) {
        units.apply(&m);
    }
    // Another state is not a stun.
    units.apply(&cc_set(PLAYER, 2, 81));
    assert_eq!(units.stun_time_remaining_ms(), 0);
    units.apply(&cc_set(PLAYER, 0, 81));
    units.set_clock(2500);
    assert_eq!(units.stun_time_remaining_ms(), 2500);
    units.set_clock(9000);
    assert_eq!(units.stun_time_remaining_ms(), 0);
}

#[test]
fn a_fight_is_as_hard_as_the_highest_creature_on_the_player() {
    use openstar_lua::quest_log::{LevelDifferentialRow, QuestData};

    let row = |id: u32| LevelDifferentialRow { id, value: id as i32 - 5, quest_xp: 1.0 };
    let quests = QuestData { level_differentials: (1..=9).map(row).collect(), ..Default::default() };
    let units = Units::new(Formulas::from_rows([])).with_quest_data(quests);
    for (id, level) in [(PLAYER, 10), (MOB, 10), (OTHER, 12), (BOSS, 50)] {
        units.apply(&register(id, 50));
        units.update(id, |u| u.level = level);
    }
    units.update(PLAYER, |u| u.kind = 20);
    units.set_player(Some(PLAYER));
    let fight = |unit, target| units.update(unit, |u| (u.in_combat, u.target) = (true, target));

    fight(MOB, PLAYER);
    assert_eq!(units.combat_difficulty(), None, "the player is not in combat");
    units.update(PLAYER, |u| u.in_combat = true);
    assert_eq!(units.combat_difficulty(), Some(5));
    // What fights somebody else does not count, nor what only targets the player.
    fight(BOSS, MOB);
    units.update(OTHER, |u| u.target = PLAYER);
    assert_eq!(units.combat_difficulty(), Some(5));
    fight(OTHER, PLAYER);
    assert_eq!(units.combat_difficulty(), Some(7));
    fight(BOSS, PLAYER);
    assert_eq!(units.combat_difficulty(), Some(9), "clamped to the table");
    for unit in [MOB, OTHER, BOSS] {
        units.update(unit, |u| u.target = 0);
    }
    assert_eq!(units.combat_difficulty(), Some(0));
}
