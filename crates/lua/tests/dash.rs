//! The player asking to dash (`FUN_14039eff0`, `FUN_14039f600`).

use openstar_lua::openstar_rules::dash::{Asked, Direction, Kind};
use openstar_lua::openstar_rules::{CcFlags, FormulaRow, Formulas, SpellCast, SpellCasts};
use openstar_lua::{ClientRequest, Units};
use openstar_wire::{AnyMessage, RegisterWorldUnit, UnitCCStateRemove};

const PLAYER: u32 = 1;
const QUEUE: u32 = 500;
const KNOCKDOWN: u8 = 8;
const ROOT: u8 = 2;

fn units() -> Units {
    let int = |id, ints: [u32; 2]| (id, FormulaRow { ints: [ints[0], ints[1], 0, 0, 0], ..Default::default() });
    let formulas = Formulas::from_rows([int(421, [25295, 45650]), int(479, [28772, 0]), int(614, [900, 0])]);
    let spell = SpellCast {
        innate_costs: [(16, 100), (0, 0)],
        global_cooldown: 1,
        global_cooldown_id: 114,
        cooldown_ids: [114, 0, 0],
        property_flags: 0x80001,
        ..Default::default()
    };
    let mut spells = SpellCasts::from_spells([(25295, spell), (28772, spell)]);
    spells.add_cooldown_row(114, 250);
    let flags = CcFlags::from_flags([(ROOT.into(), 0xc3), (KNOCKDOWN.into(), 0x1e)]);
    let units = Units::new(formulas).with_spells(spells).with_cc_flags(flags);
    units.apply(&AnyMessage::RegisterWorldUnit(RegisterWorldUnit { unit_id: PLAYER, ..Default::default() }));
    units.set_player(Some(PLAYER));
    units.update(PLAYER, |u| u.resources[7] = 200.0);
    units.drain_ui_events();
    units.drain_requests();
    units
}

fn ask(units: &Units, grounded: bool) -> Option<Kind> {
    units.ask_dash(Asked::straight(Direction::Forward), grounded, QUEUE)
}

/// What was sent, and the dash events fired.
fn out(units: &Units) -> (Vec<&'static str>, Vec<&'static str>) {
    let sent = units.drain_requests().into_iter().map(|r| match r {
        ClientRequest::Dash(m) if m.direction == 1 => "00DE",
        ClientRequest::KnockdownBreak(m) if m.direction == 1 => "015C",
        _ => "?",
    });
    let events = units.drain_ui_events().into_iter().map(|e| e.name).filter(|n| n.starts_with("DashCast"));
    (sent.collect(), events.collect())
}

/// Puts the player in `state`, by its effect and its message.
fn hold(units: &Units, state: u8) {
    use openstar_wire::{SpellEffectInfo, SpellGo, SpellStart, SpellTargetInfo, UnitCCStateSet};
    units.apply(&AnyMessage::SpellStart(SpellStart { casting_id: 5, caster_unit_id: PLAYER, ..Default::default() }));
    let effect = SpellEffectInfo { spell4_effect_id: 70, effect_instance_id: 9, ..Default::default() };
    let target = SpellTargetInfo { unit_id: PLAYER, effects: vec![effect], ..Default::default() };
    units.apply(&AnyMessage::SpellGo(SpellGo { casting_id: 5, targets: vec![target], ..Default::default() }));
    units.apply(&AnyMessage::UnitCCStateSet(UnitCCStateSet { unit_id: PLAYER, cc_state: state, effect_instance_id: 9 }));
    assert!(units.in_cc_state(PLAYER, state));
}

#[test]
fn a_dash_is_sent_with_its_event_and_starts_the_global_cooldown() {
    let units = units();
    units.set_clock(1000);
    assert_eq!(ask(&units, true), Some(Kind::Evade));
    assert_eq!(out(&units), (vec!["00DE"], vec!["DashCastSuccess"]));
    let cooldowns = units.cooldowns();
    assert_eq!(cooldowns.iter().map(|c| (c.kind, c.duration_ms)).collect::<Vec<_>>(), [(0, 250)]);
}

#[test]
fn a_dash_needs_the_ground_and_its_energy() {
    let units = units();
    assert_eq!(ask(&units, false), None);
    assert_eq!(out(&units), (vec![], vec![]));
    units.update(PLAYER, |u| u.resources[7] = 99.0);
    assert_eq!(ask(&units, true), None);
    assert_eq!(out(&units), (vec![], vec!["DashCastFail"]));
}

#[test]
fn a_dash_does_not_queue_behind_its_cooldown() {
    let units = units();
    let cooldown = openstar_wire::SpellCooldown { r#type: 2, cooldown_id: 114, duration_ms: 100, ..Default::default() };
    units.apply(&AnyMessage::SpellCooldown(cooldown));
    assert_eq!(ask(&units, true), None);
    assert_eq!(out(&units), (vec![], vec!["DashCastFail"]));
}

#[test]
fn a_knockdown_is_broken_once_its_wait_is_over() {
    let units = units();
    units.set_clock(5000);
    hold(&units, KNOCKDOWN);
    out(&units);
    units.set_clock(5899);
    assert_eq!((units.knockdown_lockout_left_ms(), ask(&units, true)), (1, None));
    // Off the ground too, and with nothing said of a refusal.
    units.set_clock(5900);
    units.update(PLAYER, |u| u.resources[7] = 0.0);
    assert_eq!((ask(&units, false), out(&units)), (None, (vec![], vec![])));
    units.update(PLAYER, |u| u.resources[7] = 100.0);
    assert_eq!(ask(&units, false), Some(Kind::KnockdownBreak));
    assert_eq!(out(&units), (vec!["015C"], vec![]));
    let over = UnitCCStateRemove { unit_id: PLAYER, cc_state: KNOCKDOWN, ..Default::default() };
    units.apply(&AnyMessage::UnitCCStateRemove(over));
    units.set_clock(7000);
    assert_eq!(ask(&units, true), Some(Kind::Evade));
}

#[test]
fn a_root_is_not_dashed_out_of() {
    let units = units();
    hold(&units, ROOT);
    out(&units);
    units.set_clock(9000);
    assert_eq!((ask(&units, true), out(&units)), (None, (vec![], vec![])));
}
