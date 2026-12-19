//! The local player's death state (0x01B3, 0x01AB, 0x015B, 0x0555, 0x088C) and the 0x015A requests.

use std::rc::Rc;

use openstar_lua::openstar_rules::formula::FormulaRow;
use openstar_lua::openstar_rules::Formulas;
use openstar_lua::openstar_wire::{
    AccountCurrencyUpdate, AnyMessage, CasterResurrectedPlayer, InstanceSetBusy, PlayerControlState, RegisterUnitCreature,
    RegisterUnitKindBody, RegisterWorldUnit, ResurrectOptions, ResurrectRequest, UnitDeathState,
};
use openstar_lua::openstar_wire::{RegisterUnitEntries88, RegisterUnitEntries88Body, RegisterUnitEntries88Tag0};
use openstar_lua::{rez_type, ClientRequest, CombatEvent, LuaRuntime, Units};

const PLAYER: u32 = 1;
const ALLY: u32 = 2;

/// A 0x0262 stat list of full health: a unit registered with none is dead.
fn alive() -> Vec<RegisterUnitEntries88> {
    vec![RegisterUnitEntries88 { stat: 0, body: RegisterUnitEntries88Body::Tag0(RegisterUnitEntries88Tag0 { value_0: 100 }) }]
}

fn store() -> Rc<Units> {
    let token_cost = FormulaRow { ints: [10, 0, 0, 0, 0], floats: [0.0; 5] };
    let units = Rc::new(Units::new(Formulas::from_rows([(1315, token_cost)])));
    for id in [PLAYER, ALLY] {
        units.apply(&AnyMessage::RegisterWorldUnit(RegisterWorldUnit {
            unit_id: id,
            kind_body_08: RegisterUnitKindBody::NonPlayer(RegisterUnitCreature::default()),
            entries_88: alive(),
            ..Default::default()
        }));
    }
    units.set_player(Some(PLAYER));
    units
}

fn control(dead: bool, options: u8, penalty: u32, wake_here: u32, force: u32) -> AnyMessage {
    AnyMessage::PlayerControlState(PlayerControlState {
        unit_id: PLAYER,
        unknown_4: 250,
        delay_8_ms: penalty,
        control_flag: dead as u8,
        unknown_10: options,
        unknown_14: 0,
        delay_18_ms: wake_here,
        delay_1c_ms: force,
    })
}

fn death(dead: bool, health: u32) -> AnyMessage {
    AnyMessage::UnitDeathState(UnitDeathState { unit_id: PLAYER, dead, unknown_8: 0, unknown_c: health })
}

#[test]
fn dying_and_coming_back() {
    let units = store();
    units.set_clock(1_000);
    assert!(units.apply(&death(true, 0)));
    assert!(units.apply(&control(true, 0x47, 3_000, 60_000, 360_000)));
    assert!(units.get(PLAYER).unwrap().dead);

    units.set_clock(2_000);
    let d = units.death_state();
    assert!(d.is_dead);
    assert_eq!((d.death_penalty_ms, d.wake_here_cooldown_ms, d.force_rez_ms), (2_000, 59_000, 359_000));
    assert!(d.offers(rez_type::WAKE_HERE) && d.offers(rez_type::HOLOCRYPT) && !d.offers(rez_type::EXIT_INSTANCE));
    assert_eq!((d.rez_cost, d.service_token_cost), (250, 10));
    assert_eq!(d.camera_unit, Some(PLAYER));

    // The timers run out without a message.
    units.set_clock(10_000);
    assert_eq!(units.death_state().death_penalty_ms, 0);

    assert_eq!(
        units.resurrect(rez_type::HOLOCRYPT, 0),
        Some(ResurrectRequest { unit_id: PLAYER, rez_type: rez_type::HOLOCRYPT, value: 0 })
    );
    // Only the confirm button sends the Service Token wake-up.
    assert_eq!(units.resurrect(rez_type::WAKE_HERE_SERVICE_TOKEN, 0), None);
    // ... and only when the account holds the price.
    assert_eq!(units.resurrect_with_service_tokens(), None);
    units.apply(&AnyMessage::AccountCurrencyUpdate(AccountCurrencyUpdate {
        currency_type: 9,
        total: 10,
        ..Default::default()
    }));
    assert_eq!(units.resurrect_with_service_tokens().unwrap().rez_type, rez_type::WAKE_HERE_SERVICE_TOKEN);

    units.apply(&death(false, 1_234));
    units.apply(&control(false, 0x04, 0, 0, 0));
    let u = units.get(PLAYER).unwrap();
    assert!(!u.dead);
    assert_eq!(u.health, 1_234);
    drop(u);
    let d = units.death_state();
    assert!(!d.is_dead);
    assert_eq!(d.options, 0x04);
    assert_eq!(d.camera_unit, None);
    assert_eq!(
        units.drain_events(),
        [CombatEvent::Died { unit: PLAYER }, CombatEvent::Resurrected { unit: PLAYER, health: Some(1_234) }]
    );

    // A repeated message logs nothing; another unit's revive health is not applied.
    units.apply(&death(false, 0));
    units.apply(&AnyMessage::UnitDeathState(UnitDeathState { unit_id: ALLY, dead: false, unknown_8: 0, unknown_c: 9 }));
    assert!(units.drain_events().is_empty());
    assert_eq!(units.get(ALLY).unwrap().health, 100);
}

#[test]
fn caster_offer_and_instance_lock() {
    let units = store();
    units.apply(&control(true, 0x22, 0, 0, 0));
    units.apply(&AnyMessage::InstanceSetBusy(InstanceSetBusy { is_busy: true }));
    let d = units.death_state();
    assert!(d.instance_busy && !d.has_caster_rez_request);

    units.apply(&AnyMessage::CasterResurrectedPlayer(CasterResurrectedPlayer {
        caster_unit_id: ALLY,
        ..Default::default()
    }));
    units.apply(&AnyMessage::ResurrectOptions(ResurrectOptions { option_flags: 0x26, unknown_4: true }));
    let d = units.death_state();
    assert!(d.has_caster_rez_request && d.offers(rez_type::SPELL_CASTER_LOCATION));
    assert_eq!(d.caster, Some(ALLY));
    assert_eq!(units.drain_events(), [CombatEvent::ResurrectOffered { caster: ALLY }]);
}

#[test]
fn player_control_state_without_a_player_keeps_no_timers() {
    let units = Rc::new(Units::new(Formulas::from_rows([])));
    units.apply(&control(true, 0x02, 5_000, 0, 0));
    let d = units.death_state();
    assert!(d.is_dead && d.offers(rez_type::HOLOCRYPT));
    assert_eq!(d.death_penalty_ms, 0);
    assert_eq!(units.resurrect(rez_type::HOLOCRYPT, 0), None);
}

#[test]
fn lua_resurrect() {
    let units = store();
    let mut rt = LuaRuntime::new().unwrap();
    rt.attach_units(units.clone());
    rt.lua().globals().set("me", rt.unit(PLAYER).unwrap()).unwrap();
    rt.lua().globals().set("gone", rt.unit(999).unwrap()).unwrap();
    rt.eval("t", "me:Resurrect(4, 0); me:Resurrect(64, 0); me:Resurrect(2, 5)").unwrap();
    assert_eq!(
        units.drain_requests(),
        [
            ClientRequest::Resurrect(ResurrectRequest { unit_id: PLAYER, rez_type: 4, value: 0 }),
            ClientRequest::Resurrect(ResurrectRequest { unit_id: PLAYER, rez_type: 2, value: 5 }),
        ]
    );
    assert!(rt.eval("t", "gone:Resurrect(2, 0)").is_err());
}
