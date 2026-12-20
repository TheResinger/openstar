//! `GameLib.RequestRewardUpdate` and the reward rotation manager's per-type send limit, the rotations of 0x07CA and
//! the grants of 0x07C7..0x07CB, and `GameLib.GetRewardRotation` / `GetRewardRotations` (`FUN_140636c40`,
//! `FUN_140636d10`).

use std::collections::HashMap;
use std::rc::Rc;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::Arc;

use openstar_lua::openstar_rules::Formulas;
use openstar_lua::openstar_wire::{
    AnyMessage, RewardRotationEntry, RewardRotationGrant, RewardRotationGrantAdd, RewardRotationGrantRemove,
    RewardRotationGrantUpdate, RewardRotationGrantsSnapshot, RewardRotationsUpdate,
};
use openstar_lua::reward_rotation::{
    ContentLinks, EssenceRow, ItemRow, ModifierRow, RewardRotationTables, content_type, expiry, reward_kind,
};
use openstar_lua::unit::UnitState;
use openstar_lua::wall_clock::{CivilTime, WallClock};
use openstar_lua::{
    ClientRequest, CurrencyData, CurrencyRow, GameInfo, GameLib, Item2Row, ItemData, LuaRuntime, Units,
};

fn runtime() -> (LuaRuntime, Rc<Units>) {
    let units = Rc::new(Units::new(Formulas::from_rows([])));
    let mut rt = LuaRuntime::new().unwrap();
    rt.attach_units(Rc::clone(&units));
    rt.register(GameLib::new(Rc::new(GameInfo::default()))).unwrap();
    rt.eval("t", "GameLib = require 'GameLib'").unwrap();
    (rt, units)
}

fn sent(units: &Units) -> Vec<u32> {
    units
        .drain_requests()
        .into_iter()
        .map(|r| match r {
            ClientRequest::RequestRewardUpdate(m) => m.content_type,
            other => panic!("unexpected request {other:?}"),
        })
        .collect()
}

#[test]
fn each_content_type_sends_once_a_second() {
    let (rt, units) = runtime();
    units.set_clock(500);
    // The MatchMaker's loop over every content type: each sends, the first time at once.
    rt.eval("t", "for i = 0, 6 do GameLib.RequestRewardUpdate(i) end").unwrap();
    assert_eq!(sent(&units), [0, 1, 2, 3, 4, 5, 6]);
    // Again within the second: dropped.
    units.set_clock(1499);
    rt.eval("t", "GameLib.RequestRewardUpdate(2) GameLib.RequestRewardUpdate('3')").unwrap();
    assert!(sent(&units).is_empty());
    // A second after the window began, a new one starts.
    units.set_clock(1500);
    rt.eval("t", "GameLib.RequestRewardUpdate(2) GameLib.RequestRewardUpdate(2)").unwrap();
    assert_eq!(sent(&units), [2]);
}

#[test]
fn out_of_range_types_send_nothing_and_non_numbers_raise() {
    let (rt, units) = runtime();
    rt.eval("t", "GameLib.RequestRewardUpdate(7) GameLib.RequestRewardUpdate(-1)").unwrap();
    assert!(sent(&units).is_empty());
    assert!(rt.eval("t", "GameLib.RequestRewardUpdate('dungeon')").is_err());
    assert!(rt.eval("t", "GameLib.RequestRewardUpdate()").is_err());
}

const START: u64 = 133_000_000_000_000_000;
const SECOND: u64 = 10_000_000;
const DAY: u64 = 86_400 * SECOND;
const PLAYER: u32 = 1;

const DUNGEON: u32 = 10;
const QUEST: u32 = 20;
const BOSS: u32 = 30;
const PVP: u32 = 40;

#[derive(Debug)]
struct Clock(Arc<AtomicU64>);

impl WallClock for Clock {
    fn local_now(&self) -> CivilTime {
        CivilTime::default()
    }
    fn utc_now(&self) -> u64 {
        self.0.load(Ordering::Relaxed)
    }
    fn format_time(&self, _: &CivilTime) -> Option<String> {
        None
    }
}

fn tables() -> RewardRotationTables {
    let contents = HashMap::from([
        (DUNGEON, content_type::DUNGEON as u32),
        (QUEST, content_type::PERIODIC_QUEST as u32),
        (BOSS, content_type::WORLD_BOSS as u32),
        (PVP, content_type::PVP as u32),
    ]);
    let items = HashMap::from([
        // 500 copper, both difficulties.
        (1, ItemRow { kind: 1, object: 1, count: 500, icon: "Icon_Gold".into(), min_level: 0, difficulty_flags: 3 }),
        // Three of item 9000, veteran only.
        (2, ItemRow { kind: 2, object: 9000, count: 3, icon: String::new(), min_level: 0, difficulty_flags: 2 }),
        // Ten of account currency 6 from level 50.
        (3, ItemRow { kind: 3, object: 6, count: 10, icon: String::new(), min_level: 50, difficulty_flags: 3 }),
        // An item the item data does not know: left out.
        (4, ItemRow { kind: 2, object: 9999, count: 1, icon: String::new(), min_level: 0, difficulty_flags: 3 }),
    ]);
    let essences = HashMap::from([(5, EssenceRow { currency: 7, min_level: 0, difficulty_flags: 3 })]);
    let modifiers = HashMap::from([
        (6, ModifierRow { property: 38, data: 0, value: 2.0, min_level: 0, difficulty_flags: 3 }),
        (8, ModifierRow { property: 38, data: 0, value: 1.5, min_level: 0, difficulty_flags: 3 }),
        (7, ModifierRow { property: 12, data: 4, value: 0.25, min_level: 0, difficulty_flags: 3 }),
    ]);
    let links = HashMap::from([
        (
            DUNGEON,
            ContentLinks {
                worlds: vec![(100, "Stormtalon's Lair".into())],
                normal_match_types: vec![3],
                veteran_match_types: vec![4],
                ..Default::default()
            },
        ),
        (QUEST, ContentLinks { zones: vec![(5, "Algoroc".into())], ..Default::default() }),
        (BOSS, ContentLinks { public_events: vec![77], ..Default::default() }),
        (PVP, ContentLinks { worlds: vec![(200, "Walatiki Temple".into())], normal_match_types: vec![6], ..Default::default() }),
    ]);
    RewardRotationTables { contents, items, essences, modifiers, links }
}

fn rotation_runtime() -> (LuaRuntime, Rc<Units>, Arc<AtomicU64>) {
    let units = Rc::new(Units::new(Formulas::from_rows([])).with_reward_rotation_tables(tables()));
    units.insert(PLAYER, UnitState { kind: 20, level: 20, ..Default::default() });
    units.set_player(Some(PLAYER));
    let now = Arc::new(AtomicU64::new(START));
    units.set_wall_clock(Arc::new(Clock(Arc::clone(&now))));
    let mut rt = LuaRuntime::new().unwrap();
    rt.attach_units(Rc::clone(&units));
    let rows = [Item2Row { id: 9000, max_stack: 20, ..Item2Row::default() }];
    let items = ItemData::from_rows(&rows, HashMap::new(), HashMap::new(), HashMap::new(), HashMap::new());
    rt.attach_items(Rc::new(items));
    let account_currencies = HashMap::from([(7, CurrencyRow { icon: "Icon_Essence".into(), ..Default::default() })]);
    rt.attach_currencies(Rc::new(CurrencyData { account_currencies, ..Default::default() }));
    rt.register(GameLib::new(Rc::new(GameInfo::default()))).unwrap();
    rt.eval("t", "GameLib = require 'GameLib'").unwrap();
    (rt, units, now)
}

fn entry(entry_id: u32, content_id: u32, days: f32, kind: u8, reward_id: u32) -> RewardRotationEntry {
    RewardRotationEntry { entry_id, content_id: content_id as u16, days_remaining: days, reward_kind: kind, reward_id }
}

fn update(units: &Units, entries: Vec<RewardRotationEntry>) {
    units.apply(&AnyMessage::RewardRotationsUpdate(RewardRotationsUpdate { entries }));
}

fn grant(content_type: usize, content_id: u32, kind: u8, reward_id: u32, flags: u32) -> RewardRotationGrant {
    RewardRotationGrant { content_type: content_type as u8, content_id, reward_id, reward_kind: kind, granted_flags: flags }
}

fn eval(rt: &LuaRuntime, code: &str) -> Vec<String> {
    rt.eval("t", code).unwrap().iter().map(|v| format!("{v:?}")).collect()
}

/// The dungeon's whole rotation: every reward row, a day and a half left.
fn dungeon_rotation(units: &Units) {
    update(
        units,
        vec![
            entry(1, DUNGEON, 1.5, reward_kind::ITEM, 1),
            entry(2, DUNGEON, 1.5, reward_kind::ITEM, 2),
            entry(3, DUNGEON, 1.5, reward_kind::ITEM, 3),
            entry(4, DUNGEON, 1.5, reward_kind::ITEM, 4),
            entry(5, DUNGEON, 1.5, reward_kind::ESSENCE, 5),
            entry(6, DUNGEON, 1.5, reward_kind::MODIFIER, 6),
            entry(7, DUNGEON, 1.5, reward_kind::MODIFIER, 7),
            entry(8, DUNGEON, 1.5, reward_kind::MODIFIER, 8),
        ],
    );
}

#[test]
fn rotations_add_once_per_entry_fire_their_type_and_expire() {
    let (rt, units, now) = rotation_runtime();
    rt.eval("t", "seen = {} H = {} function H:U(e) seen[#seen + 1] = e end \
                  Apollo.RegisterEventHandler('RewardRotationsUpdated', 'U', H)").unwrap();
    update(&units, vec![entry(1, DUNGEON, 1.5, reward_kind::ITEM, 1), entry(9, PVP, 0.5, reward_kind::ITEM, 1)]);
    rt.fire_unit_events();
    assert_eq!(eval(&rt, "return #seen, seen[1], seen[2]"), ["Integer(2)", "Integer(1)", "Integer(5)"]);
    {
        let r = units.reward_rotations();
        let item = &r.rotation(content_type::DUNGEON, DUNGEON).unwrap().items[0];
        // The fraction of a day goes through an f32 multiply, as in the client.
        assert_eq!(item.expiry, expiry(START, 1.5));
        assert!(item.expiry.abs_diff(START + DAY + DAY / 2) < SECOND);
        assert_eq!(r.refresh[content_type::DUNGEON], item.expiry);
    }
    // The same entry again changes nothing and fires nothing; an unknown content id is dropped.
    update(&units, vec![entry(1, DUNGEON, 3.0, reward_kind::ITEM, 1), entry(2, 99, 1.0, reward_kind::ITEM, 1)]);
    rt.fire_unit_events();
    assert_eq!(eval(&rt, "return #seen"), ["Integer(2)"]);
    assert_eq!(units.reward_rotations().rotation(content_type::DUNGEON, DUNGEON).unwrap().items.len(), 1);
    // Past the PvP reward's expiry the next update sweeps it, and its type fires.
    now.store(START + DAY, Ordering::Relaxed);
    update(&units, vec![]);
    rt.fire_unit_events();
    assert_eq!(eval(&rt, "return #seen, seen[3]"), ["Integer(3)", "Integer(5)"]);
    assert!(units.reward_rotations().rotation(content_type::PVP, PVP).unwrap().items.is_empty());
}

#[test]
fn grants_mark_rewards_by_their_kinds_flag() {
    let (_rt, units, _) = rotation_runtime();
    // A grant known before the rotation marks the reward as it arrives.
    let snapshot = vec![grant(content_type::DUNGEON, DUNGEON, reward_kind::ITEM, 1, 1)];
    units.apply(&AnyMessage::RewardRotationGrantsSnapshot(RewardRotationGrantsSnapshot { grants: snapshot }));
    dungeon_rotation(&units);
    let granted = |units: &Units, kind: u8, row: u32| {
        let r = units.reward_rotations();
        let rot = r.rotation(content_type::DUNGEON, DUNGEON).unwrap();
        let list = match kind {
            reward_kind::ITEM => &rot.items,
            reward_kind::ESSENCE => &rot.essences,
            _ => &rot.modifiers,
        };
        list.iter().find(|x| x.row == row).unwrap().granted
    };
    assert!(granted(&units, reward_kind::ITEM, 1));
    assert!(!granted(&units, reward_kind::ITEM, 2));
    // An essence needs bit 31: bit 0 alone leaves it unmarked.
    let add = |g| units.apply(&AnyMessage::RewardRotationGrantAdd(RewardRotationGrantAdd { grant: g }));
    add(grant(content_type::DUNGEON, DUNGEON, reward_kind::ESSENCE, 5, 1));
    assert!(!granted(&units, reward_kind::ESSENCE, 5));
    // 0x07C9 updates the stored grant's flags and marks it.
    let g = grant(content_type::DUNGEON, DUNGEON, reward_kind::ESSENCE, 5, 0x8000_0000);
    units.apply(&AnyMessage::RewardRotationGrantUpdate(RewardRotationGrantUpdate { grant: g }));
    assert!(granted(&units, reward_kind::ESSENCE, 5));
    // An update for a grant not held does nothing.
    let g = grant(content_type::DUNGEON, DUNGEON, reward_kind::ITEM, 2, 1);
    units.apply(&AnyMessage::RewardRotationGrantUpdate(RewardRotationGrantUpdate { grant: g }));
    assert!(!granted(&units, reward_kind::ITEM, 2));
    // The grants stay sorted by (type, content, kind, reward).
    add(grant(content_type::DUNGEON, DUNGEON, reward_kind::MODIFIER, 7, 1));
    add(grant(content_type::DUNGEON, DUNGEON, reward_kind::ITEM, 3, 1));
    let keys: Vec<_> = units.reward_rotations().grants.iter().map(|g| (g.reward_kind, g.reward_id)).collect();
    assert_eq!(keys, [(1, 1), (1, 3), (2, 5), (3, 7)]);
    assert!(granted(&units, reward_kind::MODIFIER, 7));
    // 0x07C7 drops the grant and unmarks its reward.
    let g = grant(content_type::DUNGEON, DUNGEON, reward_kind::ITEM, 1, 0);
    units.apply(&AnyMessage::RewardRotationGrantRemove(RewardRotationGrantRemove { grant: g }));
    assert!(!granted(&units, reward_kind::ITEM, 1));
    assert_eq!(units.reward_rotations().grants.len(), 3);
}

#[test]
fn a_rotation_lists_the_rewards_the_player_qualifies_for() {
    let (rt, units, now) = rotation_runtime();
    // No content row, or no rotation yet: nil.
    assert_eq!(eval(&rt, "return GameLib.GetRewardRotation(99, false)"), ["Nil"]);
    assert_eq!(eval(&rt, "return GameLib.GetRewardRotation(10, false)"), ["Nil"]);
    // With the refresh time past, the type asks for an update.
    assert_eq!(sent(&units), [content_type::DUNGEON as u32]);
    dungeon_rotation(&units);
    now.store(START + DAY, Ordering::Relaxed);
    // Normal, level 20: the copper (row 3 needs level 50, row 2 is veteran only, row 4's item is unknown), the
    // essence and the non-multiplier modifier.
    let code = "local r = GameLib.GetRewardRotation(10, false) \
                local c, e, m = r[1], r[2], r[3] \
                return #r, c.nRewardType, c.nRewardItemType, c.strIcon, c.monReward:GetAmount(), \
                       c.monReward:GetMoneyType(), c.nSecondsRemaining, c.bGranted, \
                       e.nRewardType, e.strIcon, e.monReward:GetAccountCurrencyType(), e.monReward:GetAmount(), \
                       e.nMultiplier, m.nRewardType, m.eRewardProperty, m.nObjectId, m.eValueType, m.nValue";
    assert_eq!(
        eval(&rt, code),
        [
            "Integer(3)",
            "Integer(1)",
            "Integer(1)",
            "String(\"Icon_Gold\")",
            "Integer(500)",
            "Integer(1)",
            "Integer(43200)",
            "Boolean(false)",
            "Integer(2)",
            "String(\"Icon_Essence\")",
            "Integer(7)",
            "Integer(1)",
            "Integer(3)",
            "Integer(3)",
            "Integer(12)",
            "Integer(4)",
            "Integer(2)",
            "Number(0.25)",
        ]
    );
    // Veteran: the item reward joins, with its count.
    let code = "local r = GameLib.GetRewardRotation(10, true) \
                return #r, r[2].nRewardItemType, r[2].itemReward:GetItemId(), r[2].nCount";
    assert_eq!(eval(&rt, code), ["Integer(4)", "Integer(2)", "Integer(9000)", "Integer(3)"]);
    // At level 50 the account currency reward joins too.
    units.update(PLAYER, |u| u.level = 50);
    let code = "local r = GameLib.GetRewardRotation(10, false) \
                return #r, r[2].nRewardItemType, r[2].monReward:GetAccountCurrencyType(), r[2].monReward:GetAmount()";
    assert_eq!(eval(&rt, code), ["Integer(4)", "Integer(3)", "Integer(6)", "Integer(10)"]);
}

#[test]
fn the_rotations_list_one_entry_per_linked_row() {
    let (rt, units, _) = rotation_runtime();
    dungeon_rotation(&units);
    update(
        &units,
        vec![
            entry(20, QUEST, 2.0, reward_kind::ITEM, 1),
            entry(30, BOSS, 2.0, reward_kind::ITEM, 1),
            entry(40, PVP, 2.0, reward_kind::ITEM, 1),
            // Veteran only: the PvP entries are normal, so it alone would list nothing.
            entry(41, PVP, 2.0, reward_kind::ITEM, 2),
        ],
    );
    let code = "local out = {} \
                for _, e in ipairs(GameLib.GetRewardRotations()) do \
                  out[#out + 1] = string.format('%d:%d:%s:%s:%s:%s:%s:%d:%s', e.nContentType, e.nContentId, \
                    tostring(e.strWorld or e.strZoneName), tostring(e.eMatchType), tostring(e.bIsVeteran), \
                    tostring(e.peWorldBoss), tostring(e.arRewards[1].bGranted), #e.arRewards, \
                    tostring(e.arRewards[1].nRewardType)) \
                end \
                return table.concat(out, '|')";
    let out = eval(&rt, code);
    let lines: Vec<&str> = out[0].trim_start_matches("String(\"").trim_end_matches("\")").split('|').collect();
    assert_eq!(
        lines,
        [
            // The dungeon: its world normal and veteran, then the normal and veteran match types.
            "1:10:Stormtalon's Lair:nil:false:nil:false:3:1",
            "1:10:Stormtalon's Lair:nil:true:nil:false:4:1",
            "1:10:nil:3:false:nil:false:3:1",
            "1:10:nil:4:true:nil:false:4:1",
            // The periodic quest's zone, marked granted (no contract quest is known).
            "2:20:Algoroc:nil:nil:nil:true:1:1",
            // The world boss: no public event row, so no event object.
            "4:30:nil:nil:nil:nil:false:1:1",
            // PvP: the world and the normal match type.
            "5:40:Walatiki Temple:nil:nil:nil:false:1:1",
            "5:40:nil:6:false:nil:false:1:1",
        ]
    );
    // Every type asked for an update.
    assert_eq!(sent(&units), [0, 1, 2, 3, 4, 5, 6]);
}
