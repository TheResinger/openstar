//! `GameLib.GetLootRolls` (`FUN_1406ff290`): the drops 0x07F2 LootList marks for a roll, until 0x08A3 settles
//! them or the local player rolls (0x08A2).

use std::collections::HashMap;
use std::rc::Rc;

use openstar_lua::openstar_rules::Formulas;
use openstar_lua::openstar_wire::{
    AnyMessage, CharacterIdentity, LootItem, LootList, LootOwnerCleared, LootRollChoiceNotice, LootRollResult,
};
use openstar_lua::{GameInfo, GameLib, Item2Row, ItemData, LuaRuntime, UnitState, Units};

const SWORD: u32 = 7001;
const ME: CharacterIdentity = CharacterIdentity { realm_id: 3, character_id: 42 };

fn runtime() -> (LuaRuntime, Rc<Units>) {
    let rows = [Item2Row { id: SWORD, ..Item2Row::default() }];
    let data = ItemData::from_rows(&rows, HashMap::new(), HashMap::new(), HashMap::new(), HashMap::new());
    let units = Rc::new(Units::new(Formulas::from_rows([])));
    units.insert(1, UnitState { character: Some((ME.realm_id, ME.character_id)), ..UnitState::default() });
    units.set_player(Some(1));
    let mut rt = LuaRuntime::new().unwrap();
    rt.attach_units(Rc::clone(&units));
    rt.attach_items(Rc::new(data));
    rt.register(GameLib::new(Rc::new(GameInfo::default()))).unwrap();
    rt.eval("t", "GameLib = require 'GameLib'").unwrap();
    (rt, units)
}

fn drop(loot_id: u32, r#type: u32, static_id: u32, roll: bool) -> LootItem {
    LootItem { loot_id, r#type, static_id, count: 1, unknown_14: roll, time_left_ms: 60_000, ..LootItem::default() }
}

fn rolls(rt: &LuaRuntime) -> String {
    let v = rt
        .eval(
            "t",
            "local s = '' for _, r in ipairs(GameLib.GetLootRolls()) do \
             s = s .. r.nLootId .. ':' .. r.nTimeLeft .. ':' .. r.itemDrop:GetItemId() .. ' ' end return s",
        )
        .unwrap();
    format!("{v:?}")
}

#[test]
fn drops_needing_a_roll_are_listed_until_settled() {
    let (rt, units) = runtime();
    assert_eq!(rolls(&rt), r#"MultiValue([String("")])"#);
    units.set_clock(1_000);
    // A rolled sword, an unrolled one, rolled money (not an item) and a rolled unknown item.
    let items = vec![drop(10, 0, SWORD, true), drop(11, 0, SWORD, false), drop(12, 2, 1, true), drop(13, 0, 9, true)];
    assert!(units.apply(&AnyMessage::LootList(LootList { owner_unit_id: 50, items, ..LootList::default() })));
    units.set_clock(11_000);
    assert_eq!(rolls(&rt), r#"MultiValue([String("10:50000:7001 ")])"#);

    // Someone else's choice leaves it; the player's own removes it.
    let other = CharacterIdentity { realm_id: 3, character_id: 7 };
    units.apply(&AnyMessage::LootRollChoiceNotice(LootRollChoiceNotice { loot_id: 10, roller: other, ..Default::default() }));
    assert_eq!(rolls(&rt), r#"MultiValue([String("10:50000:7001 ")])"#);
    units.apply(&AnyMessage::LootRollChoiceNotice(LootRollChoiceNotice { loot_id: 10, roller: ME, ..Default::default() }));
    assert_eq!(rolls(&rt), r#"MultiValue([String("")])"#);

    // A later list marks drop 11 for a roll; the result settles it.
    let items = vec![drop(11, 0, SWORD, true)];
    units.apply(&AnyMessage::LootList(LootList { owner_unit_id: 50, items, ..LootList::default() }));
    assert_eq!(rolls(&rt), r#"MultiValue([String("11:60000:7001 ")])"#);
    units.apply(&AnyMessage::LootRollResult(LootRollResult { loot_id: 11, ..Default::default() }));
    assert_eq!(rolls(&rt), r#"MultiValue([String("")])"#);

    // Clearing the owner drops its rolls.
    let items = vec![drop(14, 0, SWORD, true)];
    units.apply(&AnyMessage::LootList(LootList { owner_unit_id: 51, items, ..LootList::default() }));
    units.apply(&AnyMessage::LootOwnerCleared(LootOwnerCleared { owner_unit_id: 51 }));
    assert_eq!(rolls(&rt), r#"MultiValue([String("")])"#);
}

#[test]
fn can_vacuum_is_false_without_loot_units() {
    let (rt, _units) = runtime();
    let v = rt.eval("t", "return GameLib.CanVacuum()").unwrap();
    assert_eq!(format!("{v:?}"), "MultiValue([Boolean(false)])");
}

#[test]
fn rolling_and_passing_send_the_choice_for_an_open_roll() {
    use openstar_lua::openstar_wire::LootRollChoice;
    use openstar_lua::ClientRequest;
    let (rt, units) = runtime();
    let items = vec![drop(10, 0, SWORD, true), drop(11, 0, SWORD, false)];
    assert!(units.apply(&AnyMessage::LootList(LootList { owner_unit_id: 50, items, ..LootList::default() })));
    rt.eval("t", "GameLib.RollOnLoot(10, true) GameLib.RollOnLoot(10) GameLib.PassOnLoot(10)").unwrap();
    // Drop 11 needs no roll and 12 is unknown: nothing is sent for them.
    rt.eval("t", "GameLib.RollOnLoot(11, true) GameLib.PassOnLoot(12)").unwrap();
    let choice = |choice| ClientRequest::LootRollChoice(LootRollChoice { owner_unit_id: 50, loot_id: 10, choice });
    assert_eq!(units.drain_requests(), [choice(0), choice(1), choice(2)]);
}

#[test]
fn a_looter_out_of_sight_is_listed_by_name() {
    use openstar_lua::openstar_wire::{CharacterNameReply, ChatCharacterIdentity, ItemCharacterIdentity};
    let (rt, units) = runtime();
    let looter = |character_id| ItemCharacterIdentity { realm_id: 3, character_id };
    let items = vec![LootItem { eligible: vec![looter(98), looter(99)], ..drop(20, 0, SWORD, false) }];
    units.apply(&AnyMessage::LootList(LootList { owner_unit_id: 50, items, ..LootList::default() }));
    let name = "Afar".encode_utf16().collect();
    let character = ChatCharacterIdentity { realm_id: 3, character_id: 99 };
    units.apply(&AnyMessage::CharacterNameReply(CharacterNameReply { character, name, ..Default::default() }));
    let names = rt.eval("t", "return table.concat(GameLib.GetMasterLoot()[1].tLootersOutOfRange, ',')").unwrap();
    assert_eq!(format!("{names:?}"), r#"MultiValue([String("Afar")])"#);
}

fn master_loot(rt: &LuaRuntime) -> String {
    let v = rt
        .eval(
            "t",
            "local s = '' for _, r in ipairs(GameLib.GetMasterLoot()) do \
             s = s .. r.nLootId .. ':' .. r.itemDrop:GetItemId() .. ':' .. tostring(r.bIsMaster) .. ':' \
             for _, u in ipairs(r.tLooters) do s = s .. u:GetName() .. ',' end \
             s = s .. tostring(r.tLootersOutOfRange) .. ' ' end return s",
        )
        .unwrap();
    format!("{v:?}")
}

#[test]
fn master_loot_lists_the_drops_with_looters_until_assigned() {
    use openstar_lua::openstar_wire::{ItemCharacterIdentity, LootMasterAssign};
    use openstar_lua::ClientRequest;
    let (rt, units) = runtime();
    units.update(1, |u| u.name = "Me".into());
    let other = (3, 7);
    units.insert(2, UnitState { name: "Ally".into(), character: Some(other), ..UnitState::default() });
    let looter = |(realm_id, character_id): (u16, u64)| ItemCharacterIdentity { realm_id, character_id };
    let eligible = vec![looter((3, 42)), looter((3, 99)), looter(other)];
    let items = vec![
        LootItem { unknown_18: true, eligible: eligible.clone(), ..drop(20, 0, SWORD, false) },
        drop(21, 0, SWORD, false),
        LootItem { eligible: eligible.clone(), ..drop(22, 2, 1, false) },
    ];
    let _ = units.drain_ui_events();
    units.apply(&AnyMessage::LootList(LootList { owner_unit_id: 50, items, ..LootList::default() }));
    let names: Vec<_> = units.drain_ui_events().into_iter().map(|e| e.name).collect();
    assert_eq!(names, ["MasterLootUpdate"]);
    // Money (22) is not listed; the looter with no unit is left out.
    assert_eq!(master_loot(&rt), r#"MultiValue([String("20:7001:true:Me,Ally,nil ")])"#);

    // Assigning sends the drop's owner and the unit's character; unknown drops and non-units send nothing.
    let ally = "GameLib.GetUnitById(2)";
    rt.eval("t", &format!("GameLib.AssignMasterLoot(20, {ally}) GameLib.AssignMasterLoot(99, {ally})")).unwrap();
    rt.eval("t", "GameLib.AssignMasterLoot(20, 2)").unwrap();
    let sent = LootMasterAssign { owner_unit_id: 50, loot_id: 20, target: looter(other) };
    assert_eq!(units.drain_requests(), [ClientRequest::LootMasterAssign(sent)]);

    // The result settles it.
    units.apply(&AnyMessage::LootRollResult(LootRollResult { loot_id: 20, ..Default::default() }));
    assert_eq!(master_loot(&rt), r#"MultiValue([String("")])"#);
    let names: Vec<_> = units.drain_ui_events().into_iter().map(|e| e.name).collect();
    assert_eq!(names, ["LootRollAllPassed", "MasterLootUpdate"]);
}
