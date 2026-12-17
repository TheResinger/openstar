//! The player's pets from 0x0068 / 0x077F, the pet bars from 0x016C / 0x016B, and `GameLib.GetPlayerPets`,
//! `GetPetDismissCommand` and `SummonVanityPet` (`pet.rs`).

use std::collections::HashMap;
use std::rc::Rc;

use openstar_lua::openstar_rules::{Formulas, SpellCast, SpellCasts};
use openstar_lua::openstar_wire::{
    AbilityBook, AbilityBookEntry, ActionBarShortcutBar, ActionBarShortcutDynamic, AnyMessage, PetDespawned,
    PetSpawned, PetStanceChanged, SummonVanityPet,
};
use openstar_lua::{ClientRequest, GameInfo, GameLib, LuaRuntime, UnitState, Units};

const ME: u32 = 1;
const BOT: u32 = 10;
const OTHER_BOT: u32 = 5;
const GONE: u32 = 99;

fn runtime(units: Units) -> (LuaRuntime, Rc<Units>) {
    let units = Rc::new(units);
    for id in [ME, BOT, OTHER_BOT] {
        units.insert(id, UnitState::default());
    }
    units.set_player(Some(ME));
    let mut rt = LuaRuntime::new().unwrap();
    rt.attach_units(Rc::clone(&units));
    rt.register(GameLib::new(Rc::new(GameInfo::default()))).unwrap();
    rt.eval(
        "t",
        "require 'GameLib' Log = {} Obj = {} \
         function Id(u) for _, id in ipairs({ 1, 5, 10 }) do \
           if u == GameLib.GetUnitById(id) then return tostring(id) end end return 'nil' end \
         local function rec(name) return function(self, u) Log[#Log + 1] = name .. ' ' .. Id(u) end end \
         for _, e in ipairs({ 'PetSpawned', 'PetDespawned', 'PetStanceChanged' }) do \
           Obj['On' .. e] = rec(e) Apollo.RegisterEventHandler(e, 'On' .. e, Obj) end",
    )
    .unwrap();
    (rt, units)
}

fn ask(rt: &LuaRuntime, e: &str) -> String {
    format!("{:?}", rt.eval("t", &format!("return {e}")).unwrap())
}

fn log(rt: &LuaRuntime) -> String {
    rt.fire_unit_events();
    let v = rt.eval("t", "local l = Log Log = {} return table.concat(l, '; ')").unwrap();
    v[0].as_string().map(|s| s.to_string_lossy()).unwrap_or_default()
}

fn spawned(id: u32) -> AnyMessage {
    let m = PetSpawned { pet_unit_id: id, pet_spell_or_object_id: 7, valid_stances_mask: 3, stance_mask: 1 };
    AnyMessage::PetSpawned(m)
}

#[test]
fn player_pets_follow_spawn_and_despawn() {
    let (rt, units) = runtime(Units::new(Formulas::from_rows([])));
    assert_eq!(ask(&rt, "#GameLib.GetPlayerPets()"), "MultiValue([Integer(0)])");
    for id in [BOT, GONE, OTHER_BOT, BOT] {
        units.apply(&spawned(id));
    }
    // Every message fires, a unit the client lacks as nil.
    assert_eq!(log(&rt), "PetSpawned 10; PetSpawned nil; PetSpawned 5; PetSpawned 10");
    // In id order; the unknown unit is left out with no gap.
    assert_eq!(
        ask(&rt, "(function() local p = GameLib.GetPlayerPets() return #p, Id(p[1]), Id(p[2]) end)()"),
        "MultiValue([Integer(2), String(\"5\"), String(\"10\")])"
    );
    units.apply(&AnyMessage::PetDespawned(PetDespawned { pet_unit_id: BOT }));
    units.apply(&AnyMessage::PetDespawned(PetDespawned { pet_unit_id: BOT }));
    assert_eq!(log(&rt), "PetDespawned 10");
    assert_eq!(units.player_pets(), [OTHER_BOT, GONE]);
}

/// 0x016C on bar 2 (`PetMiniBar0`).
fn set_bar(shortcut_set_id: u16, unit_id: u32) -> AnyMessage {
    AnyMessage::ActionBarShortcutBar(ActionBarShortcutBar { bar_index: 2, shortcut_set_id, unit_id })
}

#[test]
fn dismiss_command_from_the_pet_mini_bars() {
    // ActionBarShortcutSet row 258's shape: Attack, Stop, three unit spells, Recharge in slot 5.
    let mut row = [(0, 0); 12];
    row[..6].copy_from_slice(&[(11, 0), (11, 1), (10, 30166), (10, 30196), (10, 30199), (11, 2)]);
    let mut bad = [(0, 0); 12];
    bad[0] = (11, 3);
    let units = Units::new(Formulas::from_rows([])).with_shortcut_sets(HashMap::from([(258, row), (9, bad)]));
    let (rt, units) = runtime(units);
    let dismiss = |who: u32| ask(&rt, &format!("GameLib.GetPetDismissCommand(GameLib.GetUnitById({who}))"));
    assert_eq!(dismiss(BOT), "MultiValue([Integer(-1)])");
    units.apply(&set_bar(258, BOT));
    assert_eq!(dismiss(BOT), "MultiValue([Integer(29)])");
    // Another unit: the bar's unit id ends the walk.
    assert_eq!(dismiss(OTHER_BOT), "MultiValue([Integer(-1)])");
    assert_eq!(
        ask(&rt, "GameLib.GetPetDismissCommand(), GameLib.GetPetDismissCommand(3)"),
        "MultiValue([Integer(-1), Integer(-1)])"
    );
    // A dynamic bar with no unit matches any unit.
    let dynamic = |bar_index, object_ids: Vec<u32>, shortcut_types: Vec<u32>| {
        let m = ActionBarShortcutDynamic { bar_index, unit_id: 0, object_ids, shortcut_types };
        AnyMessage::ActionBarShortcutDynamic(m)
    };
    units.apply(&dynamic(4, vec![1, 2], vec![11, 11]));
    assert_eq!(dismiss(OTHER_BOT), "MultiValue([Integer(49)])");
    // A zero object id hides the bar but keeps its slots.
    units.apply(&dynamic(4, vec![0], vec![11]));
    assert_eq!(dismiss(OTHER_BOT), "MultiValue([Integer(49)])");
    units.apply(&dynamic(4, vec![], vec![]));
    assert_eq!(dismiss(OTHER_BOT), "MultiValue([Integer(-1)])");
    // A row the table lacks keeps the slots; a command past 2 is not built; set 0 empties the bar.
    units.apply(&set_bar(77, 0));
    assert_eq!(dismiss(BOT), "MultiValue([Integer(29)])");
    units.apply(&set_bar(0, 0));
    assert_eq!(dismiss(BOT), "MultiValue([Integer(-1)])");
    // Bars outside 2..6 do not count.
    units.apply(&dynamic(1, vec![2], vec![11]));
    units.apply(&dynamic(7, vec![2], vec![11]));
    assert_eq!(dismiss(BOT), "MultiValue([Integer(-1)])");
    // No player unit: -1.
    units.apply(&dynamic(6, vec![2], vec![11]));
    assert_eq!(dismiss(BOT), "MultiValue([Integer(72)])");
    units.set_player(None);
    assert_eq!(dismiss(BOT), "MultiValue([Integer(-1)])");
}

#[test]
fn summon_vanity_pet_is_checked_and_limited() {
    let pet = |base_id, tags| SpellCast { base_id, tier: 1, tags, ..Default::default() };
    let mut spells = SpellCasts::from_spells([
        (5001, pet(500, [3, 10, 0, 0, 0])),
        (6001, pet(600, [10, 0, 0, 0, 0])),
        (7001, pet(700, [5, 0, 0, 0, 0])),
    ]);
    for (base, id) in [(500, 5001), (600, 6001), (700, 7001)] {
        spells.add_tier(base, 1, id);
    }
    let (rt, units) = runtime(Units::new(Formulas::from_rows([])).with_spells(spells));
    units.apply(&AnyMessage::AbilityBook(AbilityBook {
        entries: [500, 700].iter().map(|&b| AbilityBookEntry { spell4_base_id: b, tier: 1, spec_index: 0 }).collect(),
    }));
    units.set_clock(10_000);
    // Unknown, not a vanity pet, no such base: false and nothing sent.
    assert_eq!(
        ask(&rt, "GameLib.SummonVanityPet(600), GameLib.SummonVanityPet(700), GameLib.SummonVanityPet(800)"),
        "MultiValue([Boolean(false), Boolean(false), Boolean(false)])"
    );
    assert!(units.drain_requests().is_empty());
    // One send per 3000 ms.
    assert_eq!(
        ask(&rt, "GameLib.SummonVanityPet(500), GameLib.SummonVanityPet(500)"),
        "MultiValue([Boolean(true), Boolean(false)])"
    );
    units.set_clock(12_999);
    assert_eq!(ask(&rt, "GameLib.SummonVanityPet(500)"), "MultiValue([Boolean(false)])");
    units.set_clock(13_000);
    assert_eq!(ask(&rt, "GameLib.SummonVanityPet('500')"), "MultiValue([Boolean(true)])");
    let sent = ClientRequest::SummonVanityPet(SummonVanityPet { pet_spell4_base_id: 500 });
    assert_eq!(units.drain_requests(), [sent.clone(), sent]);
}

#[test]
fn stances_come_from_spawn_and_change() {
    let (rt, units) = runtime(Units::new(Formulas::from_rows([])));
    openstar_lua::ingame::install_ingame_globals(rt.lua()).unwrap();
    // No pet: nothing at all.
    assert_eq!(ask(&rt, "select('#', Pet_GetStance(0)), select('#', Pet_GetValidStances(10))"), "MultiValue([Integer(0), Integer(0)])");
    // BOT spawns with valid mask 3 and stance bit 0 (stance 4); OTHER_BOT with stance bits 1 and 2 (bit 1: 5).
    units.apply(&spawned(BOT));
    let m = PetSpawned { pet_unit_id: OTHER_BOT, pet_spell_or_object_id: 8, valid_stances_mask: 0b110, stance_mask: 0b110 };
    units.apply(&AnyMessage::PetSpawned(m));
    log(&rt);
    assert_eq!(
        ask(&rt, "Pet_GetStance(10), Pet_GetStance(5), Pet_GetStance(0), Pet_GetValidStances(5), Pet_GetStance(99)"),
        "MultiValue([Integer(4), Integer(5), Integer(5), Integer(6)])"
    );
    // 0x068F sets the stance; bit 4 is stance 1, a mask of 0 reads as bit 0's. An unknown pet still fires.
    units.apply(&AnyMessage::PetStanceChanged(PetStanceChanged { pet_unit_id: BOT, stance_mask: 0b10000 }));
    units.apply(&AnyMessage::PetStanceChanged(PetStanceChanged { pet_unit_id: OTHER_BOT, stance_mask: 0 }));
    units.apply(&AnyMessage::PetStanceChanged(PetStanceChanged { pet_unit_id: GONE, stance_mask: 1 }));
    assert_eq!(log(&rt), "PetStanceChanged 10; PetStanceChanged 5; PetStanceChanged nil");
    assert_eq!(ask(&rt, "Pet_GetStance(10), Pet_GetStance(5)"), "MultiValue([Integer(1), Integer(4)])");
}
