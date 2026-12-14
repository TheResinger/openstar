//! The ability list and Ability Book, and the cast requests built from them.

use std::rc::Rc;

use openstar_lua::openstar_rules::{Formulas, SpellCast, SpellCasts};
use openstar_lua::openstar_wire::{
    AbilityBook, AbilityBookEntry, AbilityItemRemove, AbilityUpdate, AnyMessage, CharacterInitialize,
    CharacterInitializeItem, ItemAdd, ItemLocation, ItemRecord, RegisterWorldUnit, SpecChanged, SpellStartOwn,
};
use openstar_lua::{CombatEvent, Units};

const PLAYER: u32 = 1;
const TARGET: u32 = 2;
const STRIKE_BASE: u32 = 500;
const STRIKE_T1: u32 = 5001;
const STRIKE_T4: u32 = 5004;
const DASH_BASE: u32 = 600;

fn store() -> Rc<Units> {
    let mut spells = SpellCasts::from_spells([
        (STRIKE_T1, SpellCast::default()),
        (STRIKE_T4, SpellCast::default()),
    ]);
    spells.add_tier(STRIKE_BASE, 1, STRIKE_T1);
    spells.add_tier(STRIKE_BASE, 4, STRIKE_T4);
    let units = Rc::new(Units::new(Formulas::from_rows([])).with_spells(spells));
    for id in [PLAYER, TARGET] {
        units.apply(&AnyMessage::RegisterWorldUnit(RegisterWorldUnit { unit_id: id, ..Default::default() }));
    }
    units.set_player(Some(PLAYER));
    units
}

fn record(location: u16, slot: u32, item_id: u32) -> ItemRecord {
    ItemRecord { item_id, location: ItemLocation { location, slot }, ..Default::default() }
}

fn init(records: Vec<ItemRecord>) -> AnyMessage {
    AnyMessage::CharacterInitialize(CharacterInitialize {
        items: records.into_iter().map(|record| CharacterInitializeItem { record, reason: 0 }).collect(),
        ..Default::default()
    })
}

fn book(entries: &[(u32, u8, u8)]) -> AnyMessage {
    AnyMessage::AbilityBook(AbilityBook {
        entries: entries
            .iter()
            .map(|&(spell4_base_id, tier, spec_index)| AbilityBookEntry { spell4_base_id, tier, spec_index })
            .collect(),
    })
}

#[test]
fn location_four_records_fill_the_list() {
    let units = store();
    // An equipped item (location 0) is not an ability.
    assert!(units.apply(&init(vec![record(4, 0, STRIKE_BASE), record(0, 3, 77), record(4, 2, DASH_BASE)])));
    let list = units.abilities();
    assert_eq!(list.iter().map(|a| (a.index, a.spell4_base_id)).collect::<Vec<_>>(), [(0, STRIKE_BASE), (2, DASH_BASE)]);
    assert_eq!(units.ability_index(DASH_BASE), Some(2));

    units.apply(&AnyMessage::ItemAdd(ItemAdd { item: record(4, 5, 700), reason: 0 }));
    assert_eq!(units.ability_index(700), Some(5));

    units.apply(&AnyMessage::AbilityItemRemove(AbilityItemRemove { location: 4, slot: 2 }));
    assert_eq!(units.ability_index(DASH_BASE), None);

    units.clear();
    assert!(units.abilities().is_empty());
}

#[test]
fn the_book_picks_the_tier_of_the_current_spec() {
    let units = store();
    units.apply(&init(vec![record(4, 0, STRIKE_BASE)]));
    // Known but inactive: the tier 1 row, as the Ability Book's preview resolves it.
    assert_eq!(units.ability(0).unwrap().spell4_id, Some(STRIKE_T1));

    units.apply(&book(&[(STRIKE_BASE, 4, 1)]));
    assert_eq!(units.ability(0).unwrap().tier, 0, "tier 4 is in spec 1, not the current spec 0");
    units.apply(&AnyMessage::SpecChanged(SpecChanged { spec_index: 1, result: 0 }));
    assert_eq!(units.ability(0).unwrap().spell4_id, Some(STRIKE_T4));
    // A refused spec change keeps the spec.
    units.apply(&AnyMessage::SpecChanged(SpecChanged { spec_index: 2, result: 1 }));
    assert_eq!(units.spec(), 1);
}

#[test]
fn ability_update_activates_and_deactivates() {
    let units = store();
    units.apply(&init(vec![record(4, 0, STRIKE_BASE)]));
    units.apply(&AnyMessage::AbilityUpdate(AbilityUpdate { spell4_base_id: STRIKE_BASE, tier: 0, spec_index: 4, known: true }));
    assert_eq!(units.ability(0).unwrap().tier, 1, "activation without a tier starts at tier 1");
    units.apply(&AnyMessage::AbilityUpdate(AbilityUpdate { spell4_base_id: STRIKE_BASE, tier: 4, spec_index: 0, known: true }));
    assert_eq!(units.ability(0).unwrap().tier, 4);
    units.apply(&AnyMessage::AbilityUpdate(AbilityUpdate { spell4_base_id: STRIKE_BASE, tier: 0, spec_index: 0, known: true }));
    assert_eq!(units.ability(0).unwrap().tier, 4, "tier 0 leaves an active ability's tier alone");
    units.apply(&AnyMessage::AbilityUpdate(AbilityUpdate { spell4_base_id: STRIKE_BASE, tier: 0, spec_index: 0, known: false }));
    assert_eq!(units.ability(0).unwrap().tier, 0);
}

#[test]
fn a_cast_request_binds_to_the_servers_start() {
    let units = store();
    units.apply(&init(vec![record(4, 3, STRIKE_BASE)]));
    units.apply(&book(&[(STRIKE_BASE, 4, 0)]));
    assert!(units.request_cast(9, TARGET).is_none(), "no ability at index 9");

    let first = units.request_cast(3, TARGET).unwrap();
    let second = units.request_cast(3, TARGET).unwrap();
    assert_eq!((first.slot, first.target_unit_id), (3, TARGET));
    assert_eq!(second.client_cast_id, first.client_cast_id + 1);

    units.apply(&AnyMessage::SpellStartOwn(SpellStartOwn {
        client_cast_id: first.client_cast_id,
        casting_id: 42,
        target_unit_id: TARGET,
        ..Default::default()
    }));
    let cast = units.cast(42).expect("the cast started");
    assert_eq!((cast.spell4_id, cast.caster), (STRIKE_T4, PLAYER));
    drop(cast);
    assert!(matches!(
        units.drain_events().as_slice(),
        [CombatEvent::CastStarted { casting_id: 42, spell4_id: STRIKE_T4, caster: PLAYER, .. }]
    ));
}

#[test]
fn a_button_needs_an_ability() {
    let units = store();
    units.apply(&init(vec![record(4, 1, STRIKE_BASE)]));
    let press = units.ability_button(1, TARGET, true).unwrap();
    assert_eq!((press.ability_index, press.target_unit_id, press.pressed), (1, TARGET, true));
    assert!(units.ability_button(0, TARGET, true).is_none());
}
