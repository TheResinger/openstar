//! The Apollo events the client fires when the player's items, money, stats, abilities and quests change and when it
//! enters or changes world (`spec/rules/ui-events.md`), each on its message with its arguments.

use std::collections::HashMap;
use std::rc::Rc;

use openstar_lua::crafting::CraftingTables;
use openstar_lua::openstar_rules::formula::FormulaRow;
use openstar_lua::openstar_rules::unit::prop;
use openstar_lua::openstar_rules::Formulas;
use openstar_lua::openstar_wire::{
    AbilityBook, AbilityPoints, AbilityUpdate, AccountCurrencyUpdate, ActionSetCacheClear, AnyMessage, BuybackItemAdded,
    BuybackItemList, BuybackItemRemoved, CharacterIdentity, CharacterInitialize, ContextSpellShortcut,
    GroupInfo, GroupInstanceDifficultyChanged, GroupJoined, GroupMaxSizeChanged, GroupMember, GroupMemberPlace,
    GroupMemberPrimeLevels, GroupMemberStats, GuildCurrencyAndInfluenceUpdate, GuildIdentity, GuildInfo, GuildJoined,
    ItemAdd, ItemDurability, ItemLocation, ItemMove, ItemRecord, ItemRemove, ItemStackCount, ItemSwap, LeaveWorld,
    PathInitialization, PlayerCounterUpdate, PlayerLevelUpBroadcastRequest, QuestObjectiveProgress, QuestState,
    RegisterWorldUnit, RewardProperties, RewardPropertyEntry, SpellFinish, SpellStart, SpellTargetsRemoved,
    SupplySatchelCount,
    UnitMountLink, UnitProperties, UnitPropertyValue, UnitStatFloat, UnitStatInteger, VendorBuybackItem,
};
use openstar_lua::quest_log::{QuestData, QuestObjectiveRow, QuestRow};
use openstar_lua::tradeskill::TradeskillTables;
use openstar_lua::unit::{ClientRequest, UnitState};
use openstar_lua::{EventArg, Item2Row, ItemData, ItemLib, LuaRuntime, MountData, Units};

const PLAYER: u32 = 0x10;
const SWORD: u32 = 1001;
const POTION: u32 = 2002;

fn with_player(units: Units) -> Units {
    for unit_id in [PLAYER, 0x11] {
        units.apply(&AnyMessage::RegisterWorldUnit(RegisterWorldUnit { unit_id, ..Default::default() }));
    }
    units.set_player(Some(PLAYER));
    units.drain_ui_events();
    units
}

fn store() -> Units {
    with_player(Units::new(Formulas::from_rows([])))
}

fn int(v: u32) -> EventArg {
    EventArg::Int(v.into())
}

/// The events `m` fires at once.
fn fired(units: &Units, m: AnyMessage) -> Vec<(&'static str, Vec<EventArg>)> {
    assert!(units.apply(&m), "{} is not handled", m.name());
    drain(units)
}

fn drain(units: &Units) -> Vec<(&'static str, Vec<EventArg>)> {
    units.drain_ui_events().into_iter().map(|e| (e.name, e.args)).collect()
}

/// The names of the events queued now and of those the throttle's timers still give. The clock ends an interval past
/// the longest of them, so the next request goes out at once.
fn throttled(units: &Units) -> Vec<&'static str> {
    let mut names: Vec<_> = drain(units).into_iter().map(|(name, _)| name).collect();
    units.set_clock(units.clock() + 1000);
    names.extend(drain(units).into_iter().map(|(name, _)| name));
    units.set_clock(units.clock() + 1000);
    assert_eq!(drain(units), []);
    names
}

fn record(guid: u64, item_id: u32, location: u16, slot: u32, stack: u32) -> ItemRecord {
    ItemRecord {
        item_guid: guid,
        item_id,
        location: ItemLocation { location, slot },
        stack_count: stack,
        durability: 1.0,
        ..Default::default()
    }
}

fn add(guid: u64, item_id: u32, location: u16, slot: u32, stack: u32, reason: u8) -> AnyMessage {
    AnyMessage::ItemAdd(ItemAdd { item: record(guid, item_id, location, slot, stack), reason })
}

#[test]
fn an_added_item_says_what_and_why() {
    let units = store();
    let gained = vec![EventArg::Item(POTION), int(5), int(15), EventArg::ItemInstance(7)];
    // Reason 15 is loot, which the loot channel tells of too.
    let told = vec![("itemNew", EventArg::ItemInstance(7)), ("nCount", int(5))];
    let loot = ("ChannelUpdate_Loot", vec![int(1), EventArg::Table(told)]);
    // The first refresh of an interval goes out at once.
    let refresh = ("UpdateInventory", vec![]);
    assert_eq!(fired(&units, add(7, POTION, 1, 0, 5, 15)), [("ItemAdded", gained), loot, refresh]);
    // Many more items in that interval, one more refresh at its end.
    units.apply(&add(8, POTION, 1, 1, 1, 15));
    // Reason 49 is silent but still refreshes; so is the item a new one replaces.
    drain(&units);
    assert_eq!(fired(&units, add(9, SWORD, 1, 1, 1, 49)), []);
    assert_eq!(throttled(&units), ["UpdateInventory"]);
    assert_eq!(units.item(8), None);
}

#[test]
fn an_ability_record_is_no_item() {
    let units = store();
    assert_eq!(fired(&units, add(7, 31, 4, 0, 1, 15)), [("AbilityBookChange", vec![])]);
    assert_eq!(fired(&units, add(8, 32, 4, 1, 1, 49)), []);
    assert_eq!(throttled(&units), Vec::<&str>::new());
}

#[test]
fn a_stack_count_adds_or_removes_the_difference() {
    let units = store();
    units.apply(&add(7, POTION, 1, 0, 5, 49));
    assert_eq!(throttled(&units), ["UpdateInventory"]);
    let count = |item_guid, stack_count, reason| AnyMessage::ItemStackCount(ItemStackCount { item_guid, stack_count, reason });
    let more = vec![EventArg::Item(POTION), int(3), int(7), EventArg::ItemInstance(7)];
    assert_eq!(fired(&units, count(7, 8, 7)), [("ItemAdded", more), ("UpdateInventory", vec![])]);
    assert_eq!(fired(&units, count(7, 6, 1)), [("ItemRemoved", vec![EventArg::Item(POTION), int(2), int(1)])]);
    assert_eq!(fired(&units, count(7, 5, 24)), [("ItemSentToCrate", vec![EventArg::Item(POTION), int(1), int(24)])]);
    assert_eq!(throttled(&units), ["UpdateInventory"]);
    // An unknown guid is ignored.
    assert_eq!(fired(&units, count(99, 5, 1)), []);
    assert_eq!(throttled(&units), Vec::<&str>::new());
}

#[test]
fn a_removed_item_says_how_many() {
    let units = store();
    units.apply(&add(7, POTION, 1, 0, 5, 49));
    units.apply(&add(8, SWORD, 1, 1, 1, 49));
    assert_eq!(throttled(&units), ["UpdateInventory", "UpdateInventory"]);
    let remove = |item_guid, reason| AnyMessage::ItemRemove(ItemRemove { item_guid, reason });
    let removed = ("ItemRemoved", vec![EventArg::Item(POTION), int(5), int(1)]);
    assert_eq!(fired(&units, remove(7, 1)), [removed, ("UpdateInventory", vec![])]);
    assert_eq!(fired(&units, remove(7, 1)), []);
    assert_eq!(fired(&units, remove(8, 24)), [("ItemSentToCrate", vec![EventArg::Item(SWORD), int(1), int(24)])]);
    assert_eq!(throttled(&units), ["UpdateInventory"]);
}

#[test]
fn durability_gives_the_points_before() {
    let mut d = ItemData::from_rows(
        &[Item2Row { id: SWORD, family: 1, power_level: 20, ..Item2Row::default() }],
        HashMap::new(),
        HashMap::new(),
        HashMap::new(),
        HashMap::new(),
    );
    d.durability_bonus = 80;
    let units = Rc::new(store());
    let mut rt = LuaRuntime::new().unwrap();
    rt.attach_units(Rc::clone(&units));
    rt.attach_items(Rc::new(d));
    rt.register(ItemLib).unwrap();
    rt.eval(
        "t",
        "Obj = {} function Obj:On(item, n) Seen = item:GetItemId() .. ':' .. n .. ':' .. item:GetDurability() end \
         Apollo.RegisterEventHandler('ItemDurabilityUpdate', 'On', Obj)",
    )
    .unwrap();
    units.apply(&add(7, SWORD, 0, 0, 1, 15));
    units.apply(&AnyMessage::ItemDurability(ItemDurability { item_guid: 7, durability: 0.25 }));
    rt.fire_unit_events();
    let seen = format!("{:?}", rt.eval("t", "return Seen").unwrap());
    assert!(seen.contains("1001:100:25"), "{seen}");
    // Not for an item the player does not have.
    units.apply(&AnyMessage::ItemDurability(ItemDurability { item_guid: 99, durability: 0.25 }));
    assert_eq!(drain(&units), []);
}

#[test]
fn moving_items_refreshes_the_bags_and_the_character() {
    let units = store();
    units.apply(&add(7, POTION, 1, 0, 5, 49));
    units.apply(&add(8, SWORD, 1, 1, 1, 49));
    assert_eq!(throttled(&units), ["UpdateInventory", "UpdateInventory"]);
    units.apply(&AnyMessage::ItemMove(ItemMove { item_guid: 7, inventory_id: 0x105 }));
    assert_eq!(throttled(&units), ["UpdateInventory", "PersonaUpdateCharacterStats"]);
    let mut swap = ItemSwap::default();
    (swap.placements[0].item_guid, swap.placements[0].inventory_id) = (7, 0x101);
    (swap.placements[1].item_guid, swap.placements[1].inventory_id) = (8, 0x105);
    units.apply(&AnyMessage::ItemSwap(swap));
    assert_eq!(throttled(&units), ["UpdateInventory", "PersonaUpdateCharacterStats"]);
}

#[test]
fn a_supply_satchel_count_refreshes_the_bags() {
    let tradeskill = TradeskillTables { materials: vec![(3, 1)], ..Default::default() };
    let units = Units::new(Formulas::from_rows([])).with_crafting_tables(CraftingTables { tradeskill, ..Default::default() });
    let gained = EventArg::Table(vec![("itemNew", EventArg::Item(1)), ("nCount", int(4))]);
    let four = AnyMessage::SupplySatchelCount(SupplySatchelCount { material_id: 3, count: 4 });
    let loot = ("ChannelUpdate_Loot", vec![int(1), gained]);
    assert_eq!(fired(&units, four), [loot, ("UpdateInventory", vec![])]);
    assert_eq!(throttled(&units), Vec::<&str>::new());
}

#[test]
fn the_buyback_list_changes() {
    let units = store();
    let item = |buyback_id| VendorBuybackItem { buyback_id, item_id: SWORD, quantity: 1, ..Default::default() };
    let updated = [("BuybackItemsUpdated", vec![])];
    let list = BuybackItemList { items: vec![item(1), item(2)] };
    assert_eq!(fired(&units, AnyMessage::BuybackItemList(list)), updated);
    assert_eq!(fired(&units, AnyMessage::BuybackItemAdded(BuybackItemAdded { item: item(3) })), updated);
    let remove = |buyback_id| AnyMessage::BuybackItemRemoved(BuybackItemRemoved { buyback_id });
    assert_eq!(fired(&units, remove(2)), updated);
    // It is gone now.
    assert_eq!(fired(&units, remove(2)), []);
}

#[test]
fn money_changes_are_throttled() {
    let units = store();
    let counter = |r#type, value| AnyMessage::PlayerCounterUpdate(PlayerCounterUpdate { r#type, value, ..Default::default() });
    assert_eq!(fired(&units, counter(0, 0)), [("PlayerCurrencyChanged", vec![])]);
    for n in 1..10 {
        assert_eq!(fired(&units, counter(0, n)), []);
    }
    assert_eq!(throttled(&units), ["PlayerCurrencyChanged"]);
    units.apply(&counter(30, 500));
    assert_eq!(throttled(&units), ["MoneyTradeLimitChanged"]);
    let account = AccountCurrencyUpdate { currency_type: 9, total: 69, ..Default::default() };
    assert_eq!(fired(&units, AnyMessage::AccountCurrencyUpdate(account)), [("AccountCurrencyChanged", vec![])]);
    assert_eq!(throttled(&units), Vec::<&str>::new());
}

#[test]
fn a_known_guilds_money_is_a_currency_change() {
    let units = store();
    let guild = |guild_id| {
        let guild = GuildIdentity { guild_id, ..Default::default() };
        AnyMessage::GuildCurrencyAndInfluenceUpdate(GuildCurrencyAndInfluenceUpdate { guild, ..Default::default() })
    };
    assert_eq!(fired(&units, guild(4)), []);
    assert_eq!(throttled(&units), Vec::<&str>::new());
    let info = GuildInfo { guild_id: 4, ..Default::default() };
    units.apply(&AnyMessage::GuildJoined(GuildJoined { info, ..Default::default() }));
    drain(&units);
    assert_eq!(fired(&units, guild(4)), [("PlayerCurrencyChanged", vec![])]);
}

#[test]
fn the_primary_groups_changes_are_throttled() {
    let units = store();
    let who = |character_id| CharacterIdentity { realm_id: 1, character_id };
    let member = |id| GroupMember { identity: who(id), ..Default::default() };
    let group = GroupInfo { group_id: 7, max_size: 5, members: vec![member(1), member(2)], leader: who(2), ..Default::default() };
    units.apply(&AnyMessage::GroupJoined(GroupJoined { self_identity: who(1), group }));
    units.set_clock(1000);
    throttled(&units);
    let mut prime = GroupMemberPrimeLevels { group_id: 7, ..Default::default() };
    (prime.member.realm_id, prime.member.character_id) = (1, 2);
    for m in [
        AnyMessage::GroupMaxSizeChanged(GroupMaxSizeChanged { group_id: 7, max_size: 10, ..Default::default() }),
        AnyMessage::GroupMemberStats(GroupMemberStats { group_id: 7, member: who(2), ..Default::default() }),
        AnyMessage::GroupMemberPlace(GroupMemberPlace { group_id: 7, member: who(2), ..Default::default() }),
        AnyMessage::GroupMemberPrimeLevels(prime),
        AnyMessage::GroupInstanceDifficultyChanged(GroupInstanceDifficultyChanged {
            group_id: 7,
            difficulty: 1,
            ..Default::default()
        }),
    ] {
        let name = m.name();
        assert!(units.apply(&m), "{name}");
        assert_eq!(throttled(&units), ["Group_Updated"], "{name}");
    }
    // Another group's.
    units.apply(&AnyMessage::GroupMaxSizeChanged(GroupMaxSizeChanged { group_id: 8, max_size: 10, ..Default::default() }));
    assert_eq!(throttled(&units), Vec::<&str>::new());
}

#[test]
fn changed_reward_properties_are_listed_once() {
    let units = store();
    let entry = |property_id, object_id| RewardPropertyEntry { property_id, object_id, ..Default::default() };
    let update = |entries| AnyMessage::RewardProperties(RewardProperties { entries });
    let row = |p, o| EventArg::Table(vec![("eRewardProperty", int(p)), ("nObjectId", int(o))]);
    let listed = |rows| [("UpdateRewardProperties", vec![EventArg::List(rows)])];
    // The first change goes out at once; those within its interval go together at its end.
    assert_eq!(fired(&units, update(vec![entry(11, 0), entry(5, 2)])), listed(vec![row(5, 2), row(11, 0)]));
    assert_eq!(fired(&units, update(vec![entry(11, 0)])), []);
    assert_eq!(fired(&units, update(vec![entry(1, 0), entry(11, 0)])), []);
    units.set_clock(200);
    assert_eq!(drain(&units), listed(vec![row(1, 0), row(11, 0)]));
}

fn stat_int(unit_id: u32, stat: u8, value: u32) -> AnyMessage {
    AnyMessage::UnitStatInteger(UnitStatInteger { unit_id, stat, value })
}

#[test]
fn a_property_of_the_player_refreshes_the_character() {
    let units = store();
    let set = |unit_id| {
        let p = UnitPropertyValue { property: 1, base_value: 5.0, value: 5.0 };
        AnyMessage::UnitProperties(UnitProperties { unit_id, properties: vec![p] })
    };
    units.apply(&set(0x11));
    assert_eq!(throttled(&units), Vec::<&str>::new());
    units.apply(&set(PLAYER));
    assert_eq!(throttled(&units), ["PersonaUpdateCharacterStats"]);
}

#[test]
fn a_level_up_waits_two_seconds() {
    let units = with_player(
        Units::new(Formulas::from_rows([])).with_level_ability_points(HashMap::from([(9, 2), (10, 1)])),
    );
    units.apply(&stat_int(PLAYER, 10, 9));
    units.set_clock(5000);
    drain(&units);
    units.drain_requests();
    assert_eq!(fired(&units, stat_int(PLAYER, 10, 10)), []);
    units.set_clock(6999);
    assert_eq!(drain(&units), []);
    units.set_clock(7000);
    assert_eq!(drain(&units), [("PlayerLevelChange", vec![int(10), int(0), int(1)])]);
    let sent = |level| [ClientRequest::PlayerLevelUpBroadcast(PlayerLevelUpBroadcastRequest { level })];
    assert_eq!(units.drain_requests(), sent(10));
    units.set_clock(20_000);
    assert_eq!(drain(&units), []);
    // A decrease does not wait; the same level is no change.
    assert_eq!(fired(&units, stat_int(PLAYER, 10, 9)), [("PlayerLevelChange", vec![int(9), int(0), int(2)])]);
    assert_eq!(fired(&units, stat_int(PLAYER, 10, 9)), []);
    // Another unit's level is not the player's.
    assert_eq!(fired(&units, stat_int(0x11, 10, 3)), []);
}

#[test]
fn the_effective_level_and_the_energies_are_the_players() {
    let units = store();
    units.update(PLAYER, |u| {
        u.props.set(prop::RESOURCE_MAX[0], 500.0);
        u.props.set(prop::RESOURCE_MAX[7], 200.0);
    });
    assert_eq!(fired(&units, stat_int(PLAYER, 11, 12)), [("UI_EffectiveLevelChanged", vec![int(12)])]);
    let energy = |unit_id, stat, value| AnyMessage::UnitStatFloat(UnitStatFloat { unit_id, stat, value });
    assert_eq!(fired(&units, energy(PLAYER, 2, 450.0)), [("SprintEnergyUpdated", vec![int(450), int(500)])]);
    // Breath is the server's to say, out of the client's own 100.
    assert_eq!(fired(&units, energy(PLAYER, 19, 98.6)), [("BreathChanged", vec![int(98), EventArg::Float(100.0)])]);
    assert_eq!(fired(&units, energy(PLAYER, 9, 100.0)), [("DashEnergyUpdated", vec![int(100), int(200)])]);
    assert_eq!(fired(&units, energy(PLAYER, 3, 1.0)), []);
    assert_eq!(fired(&units, energy(0x11, 2, 1.0)), []);
    assert_eq!(fired(&units, stat_int(0x11, 11, 3)), []);
}

/// `GameFormula` 415 names 70 (on foot), 71 (hoverboard) and 73 (mount), 1227 names 80 and 83.
fn sprint_store() -> Units {
    let combat = FormulaRow { ints: [70, 71, 72, 73, 0], ..Default::default() };
    let peace = FormulaRow { ints: [80, 81, 0, 83, 0], ..Default::default() };
    with_player(Units::new(Formulas::from_rows([(415, combat), (1227, peace)])))
}

/// What starting and then finishing a cast of `spell4_id` by `caster_unit_id` says of the sprint.
fn sprint_events(units: &Units, spell4_id: u32, caster_unit_id: u32) -> Vec<bool> {
    let start = SpellStart { casting_id: 1, spell4_id, root_spell4_id: spell4_id, caster_unit_id, ..Default::default() };
    let mut events = fired(units, AnyMessage::SpellStart(start));
    events.extend(fired(units, AnyMessage::SpellFinish(SpellFinish { casting_id: 1 })));
    events
        .into_iter()
        .map(|(name, args)| match (name, args.as_slice()) {
            ("SprintStateUpdated", [EventArg::Bool(on)]) => *on,
            other => panic!("{other:?}"),
        })
        .collect()
}

#[test]
fn the_players_sprint_spell_turns_the_sprint_state() {
    let units = sprint_store();
    assert_eq!(sprint_events(&units, 70, PLAYER), [true, false]);
    // Not another unit's, another spell, nor another mount state's.
    for (spell, caster) in [(70, 0x11), (78, PLAYER), (73, PLAYER)] {
        assert_eq!(sprint_events(&units, spell, caster), []);
    }
}

#[test]
fn the_out_of_combat_sprint_counts_only_while_the_sprint_key_setting_is_on() {
    let units = sprint_store();
    // `player.moveSpeed` 2, the default: the spell is on the player while standing still.
    assert_eq!(sprint_events(&units, 80, PLAYER), []);
    for (setting, shown) in [(1, vec![true, false]), (0, vec![]), (2, vec![])] {
        units.move_speed_changed(setting);
        drain(&units);
        assert_eq!(sprint_events(&units, 80, PLAYER), shown, "{setting}");
        assert_eq!(sprint_events(&units, 70, PLAYER), [true, false], "{setting}");
    }
}

#[test]
fn the_sprint_spell_follows_what_the_player_rides() {
    const MOUNT: u32 = 0x20;
    const BOARD: u32 = 0x21;
    const BOARD_CREATURE: u32 = 900;
    let mounts = MountData { vehicles: HashMap::from([(BOARD_CREATURE, (4, 0))]), ..Default::default() };
    let units = sprint_store().with_mounts(mounts);
    units.insert(MOUNT, UnitState { kind: 7, ..Default::default() });
    units.insert(BOARD, UnitState { kind: 7, creature_id: BOARD_CREATURE, ..Default::default() });
    for (vehicle, own) in [(MOUNT, 73), (BOARD, 71), (0, 70)] {
        let link = UnitMountLink { unit_id: PLAYER, vehicle_unit_id: vehicle, unknown_8: 0, unknown_c: 0 };
        units.apply(&AnyMessage::UnitMountLink(link));
        drain(&units);
        for spell in [70, 71, 73] {
            let expected = if spell == own { vec![true, false] } else { vec![] };
            assert_eq!(sprint_events(&units, spell, PLAYER), expected, "riding {vehicle}, spell {spell}");
        }
    }
}

#[test]
fn a_sprint_spell_that_loses_its_last_target_ends_the_sprint_state() {
    let units = sprint_store();
    let start = SpellStart { casting_id: 1, spell4_id: 70, caster_unit_id: PLAYER, ..Default::default() };
    assert_eq!(fired(&units, AnyMessage::SpellStart(start)), [("SprintStateUpdated", vec![EventArg::Bool(true)])]);
    let removed = SpellTargetsRemoved { casting_id: 1, unit_ids: vec![PLAYER], ..Default::default() };
    assert_eq!(
        fired(&units, AnyMessage::SpellTargetsRemoved(removed)),
        [("SprintStateUpdated", vec![EventArg::Bool(false)])]
    );
    assert_eq!(fired(&units, AnyMessage::SpellFinish(SpellFinish { casting_id: 1 })), []);
}

#[test]
fn ability_messages_change_the_ability_book() {
    let units = store();
    for m in [
        AnyMessage::AbilityBook(AbilityBook::default()),
        AnyMessage::AbilityUpdate(AbilityUpdate { spell4_base_id: 31, tier: 1, spec_index: 0, known: true }),
        AnyMessage::AbilityPoints(AbilityPoints { available_points: 3, total_points: 9 }),
        AnyMessage::ActionSetCacheClear(ActionSetCacheClear { log_change: false }),
    ] {
        let name = m.name();
        assert_eq!(fired(&units, m), [("AbilityBookChange", vec![])], "{name}");
    }
}

/// Quest 100 with objectives 900 (type 5, needs 3), 901 (type 10, a checklist of 2) and 902 (type 2, in thousandths);
/// quest 101 is a path's; quest 104 a contract.
fn quest_store() -> Units {
    let mut d = QuestData::default();
    d.quests.insert(100, QuestRow { objectives: [900, 901, 902, 0, 0, 0], ..QuestRow::default() });
    let mut path = QuestRow::default();
    path.gates.path = 2;
    d.quests.insert(101, path);
    d.quests.insert(104, QuestRow { flags: 0x8_0000, objectives: [900, 0, 0, 0, 0, 0], ..QuestRow::default() });
    for (id, kind, count) in [(900, 5, 3), (901, 10, 2), (902, 2, 4)] {
        d.objectives.insert(id, QuestObjectiveRow { kind, count, ..Default::default() });
    }
    with_player(Units::new(Formulas::from_rows([])).with_quest_data(d))
}

fn quest_state(quest_id: u16, state: u32) -> AnyMessage {
    AnyMessage::QuestState(QuestState { quest_id, state, dynamic_objective_id: 0 })
}

/// Only the quest's own events, not the communicator's about its calls.
fn quest_fired(units: &Units, m: AnyMessage) -> Vec<(&'static str, Vec<EventArg>)> {
    let mut events = fired(units, m);
    events.retain(|(name, _)| !matches!(*name, "EpisodeStateChanged" | "Communicator_UpdateCallback"));
    events
}

fn changed(name: &'static str, quest: u32, value: u32, path: bool) -> [(&'static str, Vec<EventArg>); 1] {
    [(name, vec![EventArg::Quest(quest), int(value), EventArg::Bool(path)])]
}

#[test]
fn a_quest_says_its_new_state() {
    let units = quest_store();
    assert_eq!(quest_fired(&units, quest_state(100, 1)), changed("QuestStateChanged", 100, 1, false));
    assert_eq!(quest_fired(&units, quest_state(100, 3)), changed("QuestStateChanged", 100, 3, false));
    // A failure has a floater too.
    let events = quest_fired(&units, quest_state(101, 4));
    assert_eq!(events[0].0, "QuestFloater");
    assert_eq!(events[1..], changed("QuestStateChanged", 101, 4, true));
    // A contract has events of its own, and an unknown quest none.
    assert_eq!(quest_fired(&units, quest_state(104, 1)), []);
    assert_eq!(quest_fired(&units, quest_state(999, 1)), []);
}

#[test]
fn objectives_count_and_complete() {
    let units = quest_store();
    let progress = |quest_id, objective_index, count| {
        AnyMessage::QuestObjectiveProgress(QuestObjectiveProgress { quest_id, objective_index, count })
    };
    // Not an active quest yet.
    assert_eq!(quest_fired(&units, progress(100, 0, 1)), []);
    units.apply(&quest_state(100, 1));
    units.apply(&quest_state(104, 1));
    drain(&units);
    let updated = |i| changed("QuestObjectiveUpdated", 100, i, false);
    // Each objective is complete at its count, its bits or 1000 thousandths; then the quest is achieved.
    for (index, count, state) in [(0, 3, 1), (1, 0b101, 1), (2, 100, 1), (2, 999, 1), (2, 1000, 2), (0, 2, 1)] {
        let mut events = quest_fired(&units, progress(100, index, count));
        events.retain(|(name, _)| *name != "QuestFloater");
        assert_eq!(events, updated(index));
        assert_eq!(units.quest_state(100), state, "objective {index} at {count}");
    }
    assert_eq!(quest_fired(&units, progress(100, 3, 1)), []);
    // A contract's has a floater of its own and no event.
    let events = quest_fired(&units, progress(104, 0, 1));
    assert_eq!(events.iter().map(|e| e.0).collect::<Vec<_>>(), ["ContractFloater"]);
}

#[test]
fn a_quest_spell_refreshes_its_quest() {
    let units = quest_store();
    units.apply(&quest_state(100, 1));
    drain(&units);
    let spell = |owner_type, owner_id, add| {
        AnyMessage::ContextSpellShortcut(ContextSpellShortcut { spell4_id: 55, owner_type, owner_id, add })
    };
    assert_eq!(quest_fired(&units, spell(1, 100, true)), changed("QuestStateChanged", 100, 1, false));
    assert_eq!(quest_fired(&units, spell(2, 902, true)), changed("QuestObjectiveUpdated", 100, 2, false));
    assert_eq!(quest_fired(&units, spell(2, 902, false)), changed("QuestObjectiveUpdated", 100, 2, false));
    assert_eq!(quest_fired(&units, spell(2, 999, true)), []);
}

#[test]
fn entering_and_changing_world() {
    let units = Units::new(Formulas::from_rows([]));
    // From the character screen the first world is no change.
    units.change_world(51);
    assert_eq!(drain(&units), []);
    let events = fired(&units, AnyMessage::CharacterInitialize(CharacterInitialize::default()));
    assert_eq!(events.last(), Some(&("CharacterCreated", vec![])));
    assert_eq!(events.iter().filter(|e| e.0 == "CharacterCreated").count(), 1);
    units.apply(&AnyMessage::RegisterWorldUnit(RegisterWorldUnit { unit_id: PLAYER, ..Default::default() }));
    drain(&units);
    units.assign_player(PLAYER);
    assert_eq!(units.player(), Some(PLAYER));
    let events = drain(&units);
    assert_eq!(events.last(), Some(&("PlayerChanged", vec![])));
    units.entered_world();
    assert_eq!(drain(&units), [("PlayerEnteredWorld", vec![])]);
    // A teleport: the old world's units go, the windows hear of it.
    units.change_world(870);
    assert!(units.get(PLAYER).is_none());
    let teleport = [("PendingWorldRemovalCancel", vec![]), ("P2PCancelTrade", vec![int(1)]), ("ChangeWorld", vec![])];
    // The old world's units are announced as destroyed too (`unit_presence`); where among these was not read.
    let mut events = drain(&units);
    events.retain(|e| e.0 != "UnitDestroyed");
    assert_eq!(events, teleport);
}

#[test]
fn logging_out_is_not_losing_the_connection() {
    let units = store();
    let leave = |to_character_select, reason| AnyMessage::LeaveWorld(LeaveWorld { to_character_select, reason });
    units.entered_world();
    drain(&units);
    assert_eq!(fired(&units, leave(false, 0)), []);
    assert_eq!(fired(&units, leave(true, 7)), []);
    assert_eq!(fired(&units, leave(true, 0)), [("LogOut", vec![])]);
    // The next world is entered from the character screen.
    units.change_world(51);
    let mut events = drain(&units);
    events.retain(|e| e.0 != "UnitDestroyed");
    assert_eq!(events, []);
}

#[test]
fn the_move_speed_and_the_path() {
    let units = store();
    units.move_speed_changed(1);
    assert_eq!(drain(&units), [("PlayerMovementSpeedUpdate", vec![int(1)])]);
    let events = fired(&units, AnyMessage::PathInitialization(PathInitialization::default()));
    assert_eq!(events, [("PlayerPathRefresh", vec![]), ("SetPlayerPath", vec![])]);
}
