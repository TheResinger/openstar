//! What the server's loot messages tell the addons, the loot units they make, and the requests for loot
//! (`openstar_lua::loot`, `spec/rules/ui-events.md` §7).

use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;

use openstar_lua::crafting::CraftingTables;
use openstar_lua::openstar_rules::Formulas;
use openstar_lua::openstar_ui::input::MouseButton;
use openstar_lua::openstar_ui::{UiFiles, UiResources, WindowTree};
use openstar_lua::openstar_wire::*;
use openstar_lua::tradeskill::TradeskillTables;
use openstar_lua::{ClientRequest, EventArg, GameInfo, GameLib, Item2Row, ItemData, ItemLib, LuaRuntime, UnitState, Units};

const ME: u32 = 1;
const ALLY: u32 = 2;
const CORPSE: u32 = 50;
const SWORD: u32 = 7001;
const ORE: u32 = 7002;
const MINE: CharacterIdentity = CharacterIdentity { realm_id: 3, character_id: 42 };
const ALLYS: CharacterIdentity = CharacterIdentity { realm_id: 3, character_id: 7 };
const PLAYER_KIND: u32 = 20;

fn item_data() -> ItemData {
    let rows = [(SWORD, 1), (ORE, 2)].map(|(id, name_text)| Item2Row { id, name_text, ..Item2Row::default() });
    let texts = HashMap::from([(1, "Sword".to_owned()), (2, "Ore".to_owned())]);
    let mut d = ItemData::from_rows(&rows, HashMap::new(), HashMap::new(), HashMap::new(), HashMap::new());
    d.texts = texts;
    d
}

/// The player at the origin, an ally and a corpse 10 m away.
fn store() -> Rc<Units> {
    let tables = TradeskillTables { materials: vec![(6, ORE)], ..TradeskillTables::default() };
    let units = Units::new(Formulas::from_rows([]))
        .with_crafting_tables(CraftingTables { tradeskill: tables, ..CraftingTables::default() });
    let player = |name: &str, who: CharacterIdentity| UnitState {
        name: name.into(),
        kind: PLAYER_KIND,
        character: Some((who.realm_id, who.character_id)),
        ..UnitState::default()
    };
    units.insert(ME, player("Me", MINE));
    units.insert(ALLY, player("Ally", ALLYS));
    units.insert(CORPSE, UnitState::default());
    units.set_player(Some(ME));
    units.set_unit_positions([(ALLY, [1.0, 0.0, 0.0]), (CORPSE, [10.0, 0.0, 0.0])].into_iter());
    units.set_clock(1_000);
    drain(&units);
    Rc::new(units)
}

fn drain(units: &Units) -> Vec<(&'static str, Vec<EventArg>)> {
    units.drain_ui_events().into_iter().map(|e| (e.name, e.args)).collect()
}

/// The events `m` fires at once.
fn fired(units: &Units, m: AnyMessage) -> Vec<(&'static str, Vec<EventArg>)> {
    assert!(units.apply(&m), "{} is not handled", m.name());
    drain(units)
}

/// The next frame's `CanVacuumChange`s.
fn ticked(units: &Units) -> Vec<(&'static str, Vec<EventArg>)> {
    units.set_clock(units.clock() + 16);
    drain(units).into_iter().filter(|(name, _)| *name == "CanVacuumChange").collect()
}

fn int(v: i64) -> EventArg {
    EventArg::Int(v)
}

fn text(s: &str) -> EventArg {
    EventArg::Str(s.into())
}

fn table(fields: Vec<(&'static str, EventArg)>) -> Vec<EventArg> {
    vec![EventArg::Table(fields)]
}

fn drop(loot_id: u32, r#type: u32, static_id: u32) -> LootItem {
    LootItem { loot_id, r#type, static_id, count: 1, can_loot: true, time_left_ms: 60_000, ..LootItem::default() }
}

fn list(items: Vec<LootItem>) -> AnyMessage {
    AnyMessage::LootList(LootList { owner_unit_id: CORPSE, items, ..LootList::default() })
}

#[test]
fn a_drop_is_a_unit_where_its_owner_lay_until_taken() {
    let units = store();
    let made = fired(&units, list(vec![drop(10, 0, SWORD)]));
    assert_eq!(made, [("UnitCreated", vec![EventArg::Unit(10)])]);
    assert_eq!(units.distance_to(10), Some(10.0));
    // The positions of a frame do not list it, nor need the corpse be there still.
    units.set_unit_positions([].into_iter());
    assert_eq!(units.distance_to(10), Some(10.0));

    let info = DestroyEventInfo { removed_unit_id: 10, ..Default::default() };
    let taken = UnitDestroyedByEvent { fallback_unit_id: CORPSE, source_unit_id: ALLY, info };
    let events = fired(&units, AnyMessage::UnitDestroyedByEvent(taken));
    let what = vec![("nLootId", int(10)), ("itemLoot", EventArg::ItemStack(SWORD, 1)), ("unitLooter", EventArg::Unit(ALLY))];
    assert_eq!(events[0], ("LootTakenBy", table(what)));
    assert_eq!(events[1].0, "UnitDestroyed");
    assert!(units.get(10).is_none());
    assert_eq!(units.distance_to(10), None);
    // It flies to who took it, once.
    assert_eq!(units.take_taken_loot(), [(10, ALLY)]);
    assert_eq!(units.take_taken_loot(), []);
}

/// Moves the clock on by `ms` and drops the events.
fn wait(units: &Units, ms: u32) {
    units.set_clock(units.clock() + ms);
    drain(units);
}

fn unit_ids(units: &Units) -> Vec<u32> {
    units.loot_units().iter().map(|(id, _)| *id).collect()
}

#[test]
fn a_client_side_list_gets_ids_of_its_own_and_goes_by_itself() {
    let units = store();
    let given = |static_id| LootItem { loot_id: 0, explicit_only: true, ..drop(0, 0, static_id) };
    let items = vec![given(SWORD), given(ORE)];
    units.apply(&AnyMessage::LootList(LootList { owner_unit_id: ME, local_ids: true, items, ..Default::default() }));
    // One leaves at once, the other 50 ms later.
    assert_eq!(unit_ids(&units).len(), 1);
    wait(&units, 50);
    assert_eq!(unit_ids(&units), [0xc000_0001, 0xc000_0002]);
    // Nothing takes them: they are the player's already.
    assert_eq!(ticked(&units), []);
    wait(&units, 1_000);
    assert_eq!(unit_ids(&units), []);
    assert!(units.loot_drops().is_empty());
}

#[test]
fn an_unknown_owner_makes_no_units() {
    let units = store();
    let far = LootList { owner_unit_id: 99, items: vec![drop(11, 0, SWORD)], ..Default::default() };
    units.apply(&AnyMessage::LootList(far));
    assert!(units.get(11).is_none());
}

#[test]
fn drops_leave_their_owner_when_it_bursts_and_go_with_it() {
    let units = store();
    units.wait_for_bursts();
    units.apply(&list(vec![drop(10, 0, SWORD), drop(11, 2, 1)]));
    units.apply(&list(vec![drop(10, 0, SWORD)]));
    wait(&units, 5_000);
    assert_eq!((unit_ids(&units), units.loot_waiting()), (vec![], vec![CORPSE]));
    units.burst_loot(CORPSE);
    wait(&units, 50);
    assert_eq!((unit_ids(&units), units.loot_waiting()), (vec![10, 11], vec![]));
    for (_, d) in units.loot_units() {
        let fall = d.fall.unwrap();
        assert!((700..=1000).contains(&fall.duration_ms) && (0.0..1.0).contains(&fall.reach), "{fall:?}");
    }
    // What it drops from then on leaves at once.
    units.apply(&list(vec![drop(12, 0, ORE)]));
    assert_eq!(unit_ids(&units), [10, 11, 12]);

    units.apply(&AnyMessage::UnitDestroy(UnitDestroy { unit_id: CORPSE, ..Default::default() }));
    assert_eq!(unit_ids(&units), []);
}

#[test]
fn a_unit_the_server_makes_for_a_drop_is_the_only_one() {
    let units = store();
    let made = |unit_id| {
        let kind_body_08 = RegisterUnitKindBody::PinataLoot(Default::default());
        AnyMessage::RegisterWorldUnit(RegisterWorldUnit { unit_id, kind_body_08, ..Default::default() })
    };
    // Before its list or after it; one the client has made already stays as it is.
    assert_eq!(fired(&units, made(10)), [("UnitCreated", vec![EventArg::Unit(10)])]);
    let events = fired(&units, list(vec![drop(10, 0, SWORD), drop(11, 0, SWORD)]));
    assert_eq!(events, [("UnitCreated", vec![EventArg::Unit(11)])]);
    assert_eq!(fired(&units, made(11)), []);
    let falls: Vec<_> = units.loot_units().iter().map(|(id, d)| (*id, d.fall.unwrap().angle.is_some())).collect();
    assert_eq!(falls, [(10, false), (11, true)]);
}

#[test]
fn a_drop_taken_before_it_left_makes_no_unit() {
    let units = store();
    units.wait_for_bursts();
    units.apply(&list(vec![drop(10, 0, SWORD)]));
    let info = DestroyEventInfo { removed_unit_id: 10, ..Default::default() };
    units.apply(&AnyMessage::UnitDestroyedByEvent(UnitDestroyedByEvent { info, ..Default::default() }));
    units.burst_loot(CORPSE);
    assert_eq!(unit_ids(&units), []);
}

/// The drops asked for since the last call.
fn asked(units: &Units) -> Vec<u32> {
    let loot = |r| match r {
        ClientRequest::Loot(m) => {
            assert_eq!((m.owner_unit_id, m.confirmed), (CORPSE, false));
            m.loot_unit_id
        }
        other => panic!("{other:?}"),
    };
    units.drain_requests().into_iter().map(loot).collect()
}

#[test]
fn money_is_picked_up_by_walking_over_it() {
    let units = store();
    let empty = LootItem { count: 0, ..drop(13, 2, 1) };
    // The item is not, nor the empty one, nor the one being rolled for.
    let rolled = LootItem { unknown_14: true, ..drop(14, 2, 1) };
    units.apply(&list(vec![drop(10, 2, 1), drop(11, 0, SWORD), empty, rolled]));
    wait(&units, 200);
    assert_eq!(asked(&units), []);
    // Twice the player's hit radius of 1.2 m, from middle to middle.
    units.set_player_position([7.55, 0.0, 0.0]);
    wait(&units, 16);
    assert_eq!(asked(&units), []);
    units.set_player_position([7.65, 0.0, 0.0]);
    wait(&units, 16);
    assert_eq!(asked(&units), [10]);
    // Again a while later, while it lies there.
    wait(&units, 16);
    assert_eq!(asked(&units), []);
    wait(&units, 250);
    assert_eq!(asked(&units), [10]);
    // The dead pick nothing up.
    units.update(ME, |u| u.dead = true);
    wait(&units, 250);
    assert_eq!(asked(&units), []);
}

#[test]
fn loot_in_reach_can_be_vacuumed() {
    let units = store();
    assert!(!units.vacuum_loot());
    // Not ours, and not for the vacuum.
    let locked = LootItem { can_loot: false, ..drop(10, 0, SWORD) };
    let explicit = LootItem { explicit_only: true, ..drop(11, 0, SWORD) };
    units.apply(&list(vec![locked, explicit]));
    wait(&units, 50);
    assert_eq!(ticked(&units), []);

    units.apply(&AnyMessage::LootItemLootable(LootItemLootable { loot_id: 10 }));
    let change = |can| [("CanVacuumChange", vec![EventArg::Bool(can)])];
    assert_eq!(ticked(&units), change(true));
    assert_eq!(ticked(&units), []);
    assert!(units.vacuum_loot());
    assert_eq!(drain(&units), [("Vacuum", vec![])]);
    assert_eq!(units.drain_requests(), [ClientRequest::LootVacuum(LootVacuumRequest {})]);

    // 30 m are from edge to edge: 32 m from middle to middle are in reach, 33 are not. Money is at any distance.
    units.set_player_position([42.0, 0.0, 0.0]);
    assert_eq!(ticked(&units), []);
    units.set_player_position([43.0, 0.0, 0.0]);
    assert_eq!(ticked(&units), change(false));
    units.apply(&AnyMessage::LootList(LootList {
        owner_unit_id: CORPSE,
        items: vec![drop(12, 2, 1)],
        ..LootList::default()
    }));
    drain(&units);
    assert_eq!(ticked(&units), change(true));

    // The dead vacuum nothing.
    units.update(ME, |u| u.dead = true);
    assert!(!units.vacuum_loot());
    assert_eq!(units.drain_requests(), []);
}

#[test]
fn choices_are_told_with_the_rollers_name() {
    let units = store();
    units.apply(&list(vec![LootItem { unknown_14: true, ..drop(10, 0, SWORD) }]));
    drain(&units);
    let choice = |loot_id, roller, choice| {
        AnyMessage::LootRollChoiceNotice(LootRollChoiceNotice { loot_id, roller, choice, ..Default::default() })
    };
    let base = |who| vec![("nLootId", int(10)), ("strPlayer", text(who)), ("itemLoot", EventArg::ItemStack(SWORD, 1))];
    let with_need = |who, need| {
        let mut t = base(who);
        t.push(("bNeed", EventArg::Bool(need)));
        table(t)
    };
    assert_eq!(fired(&units, choice(10, ALLYS, 0)), [("LootRollSelected", with_need("Ally", true))]);
    assert_eq!(fired(&units, choice(10, ALLYS, 1)), [("LootRollSelected", with_need("Ally", false))]);
    assert_eq!(fired(&units, choice(10, ALLYS, 2)), [("LootRollPassed", table(base("Ally")))]);
    assert_eq!(fired(&units, choice(0, ALLYS, 2)), []);

    // One out of sight has no name until the server gives it.
    let far = CharacterIdentity { realm_id: 3, character_id: 9 };
    assert_eq!(fired(&units, choice(10, far.clone(), 2)), []);
    let name = "Afar".encode_utf16().collect();
    let character = ChatCharacterIdentity { realm_id: 3, character_id: 9 };
    units.apply(&AnyMessage::CharacterNameReply(CharacterNameReply { character, name, ..Default::default() }));
    assert_eq!(fired(&units, choice(10, far, 2)), [("LootRollPassed", table(base("Afar")))]);
}

#[test]
fn a_result_tells_every_roll_and_who_won() {
    let units = store();
    let result = |winner, winner_roll, rolls| {
        units.apply(&list(vec![LootItem { unknown_14: true, ..drop(10, 0, SWORD) }]));
        drain(&units);
        let m = LootRollResult { loot_id: 10, winner, winner_roll, rolls, ..Default::default() };
        fired(&units, AnyMessage::LootRollResult(m))
    };
    let who = |name| vec![("nLootId", int(10)), ("strPlayer", text(name)), ("itemLoot", EventArg::ItemStack(SWORD, 1))];
    let more = |name, extra: &[(&'static str, EventArg)]| {
        let mut t = who(name);
        t.extend_from_slice(extra);
        table(t)
    };
    let need = |b| ("bNeed", EventArg::Bool(b));

    // A need roll is told less its 100.
    let rolls =
        vec![LootRollEntry { roller: MINE, roll: 57 }, LootRollEntry { roller: ALLYS, roll: 112 }];
    let events = result(ALLYS, 112, rolls);
    assert_eq!(
        events,
        [
            ("LootRoll", more("Me", &[need(false), ("nRoll", int(57))])),
            ("LootRoll", more("Ally", &[need(true), ("nRoll", int(12))])),
            ("LootRollWon", more("Ally", &[need(true)])),
            ("LootRollUpdate", vec![]),
        ]
    );

    let all_passed = table(vec![("nLootId", int(10)), ("itemLoot", EventArg::ItemStack(SWORD, 1))]);
    let events = result(CharacterIdentity::default(), 0, Vec::new());
    assert_eq!(events, [("LootRollAllPassed", all_passed), ("LootRollUpdate", vec![])]);

    let events = result(ALLYS, u32::MAX, Vec::new());
    assert_eq!(events, [("LootAssigned", table(who("Ally"))), ("LootRollUpdate", vec![])]);
}

#[test]
fn the_loot_channel_tells_what_was_gained() {
    let units = store();
    let loot = |kind, fields| [("ChannelUpdate_Loot", vec![int(kind), EventArg::Table(fields)])];

    let money = |amount, signature_bonus| {
        AnyMessage::LootCurrencyNotice(LootCurrencyNotice { currency_type: 1, amount, signature_bonus })
    };
    let told = fired(&units, money(250, 50));
    let [("ChannelUpdate_Loot", args)] = told.as_slice() else { panic!("{told:?}") };
    let [EventArg::Int(2), EventArg::Table(t)] = args.as_slice() else { panic!("{args:?}") };
    let amounts: Vec<_> = t
        .iter()
        .map(|(k, v)| match v {
            EventArg::Money(m) => (*k, m.money_type, m.amount),
            other => panic!("{other:?}"),
        })
        .collect();
    assert_eq!(amounts, [("monNew", 1, 250), ("monSignatureBonus", 1, 50), ("monEssenceBonus", 1, 0)]);
    assert_eq!(fired(&units, money(0, 50)), []);

    // Someone else's item; the player's own is told by its 0x0111.
    let notice = |looter_unit_id| {
        AnyMessage::LootItemNotice(LootItemNotice { static_id: SWORD, count: 2, looter_unit_id, ..Default::default() })
    };
    let theirs =
        vec![("itemNew", EventArg::Item(SWORD)), ("nCount", int(2)), ("unitLooter", EventArg::Unit(ALLY))];
    assert_eq!(fired(&units, notice(ALLY)), loot(1, theirs));
    assert_eq!(fired(&units, notice(ME)), []);

    // More of a material in the satchel, not less.
    let satchel = |count| AnyMessage::SupplySatchelCount(SupplySatchelCount { material_id: 6, count });
    let ore = |n| vec![("itemNew", EventArg::Item(ORE)), ("nCount", int(n))];
    // The first satchel count also refreshes the bags at once.
    let [told] = loot(1, ore(5));
    assert_eq!(fired(&units, satchel(5)), [told, ("UpdateInventory", vec![])]);
    assert_eq!(fired(&units, satchel(7)), loot(1, ore(2)));
    assert_eq!(fired(&units, satchel(3)), []);

    let gone = CombatLogBody::ItemDestroyed(CombatLogItem { unit_id: ME, item_id: SWORD, ..Default::default() });
    let log = AnyMessage::CombatLog(CombatLog { body: gone });
    assert_eq!(fired(&units, log), loot(3, vec![("itemDestroyed", EventArg::Item(SWORD))]));
}

#[test]
fn an_item_says_which_channel_it_came_by() {
    let units = store();
    let add = |item_guid, reason| {
        let location = ItemLocation { location: 1, slot: item_guid as u32 };
        let item = ItemRecord { item_guid, item_id: SWORD, location, stack_count: 1, ..Default::default() };
        fired(&units, AnyMessage::ItemAdd(ItemAdd { item, reason }))
    };
    let names = |events: &[(&'static str, Vec<EventArg>)]| events.iter().map(|e| e.0).collect::<Vec<_>>();
    let looted = add(1, 4);
    assert_eq!(names(&looted), ["ItemAdded", "ChannelUpdate_Loot", "UpdateInventory"]);
    let gained = |guid| EventArg::Table(vec![("itemNew", EventArg::ItemInstance(guid)), ("nCount", int(1))]);
    assert_eq!(looted[1].1, [int(1), gained(1)]);
    let crafted = add(2, 17);
    assert_eq!(names(&crafted), ["ItemAdded", "ChannelUpdate_Crafting"]);
    assert_eq!(crafted[1].1, [int(1), gained(2)]);
    assert_eq!(names(&add(3, 7)), ["ItemAdded"]);
}

struct Files(HashMap<String, String>);

impl UiFiles for Files {
    fn read(&self, path: &str) -> Option<Vec<u8>> {
        self.0.iter().find(|(k, _)| k.eq_ignore_ascii_case(path)).map(|(_, v)| v.as_bytes().to_vec())
    }
    fn list(&self, _dir: &str) -> Vec<String> {
        Vec::new()
    }
}

const FORMS: &str = r#"<Forms>
  <Form Class="Window" Name="Main" LAnchorPoint="0" TAnchorPoint="0" RAnchorPoint="1" BAnchorPoint="1">
    <Control Class="ActionConfirmButton" Name="Take" ButtonType="PushButton" LAnchorOffset="10"
             TAnchorOffset="10" RAnchorOffset="50" BAnchorOffset="50">
      <Event Name="LootItemRequested" Function="OnRequested"/>
    </Control>
  </Form>
</Forms>"#;

#[test]
fn a_binding_drop_is_asked_for_again_once_confirmed() {
    let units = store();
    let mut rt = LuaRuntime::new().unwrap();
    rt.attach_units(units.clone());
    rt.attach_items(Rc::new(item_data()));
    rt.register(GameLib::new(Rc::new(GameInfo::default()))).unwrap();
    rt.register(ItemLib).unwrap();
    let tree = Rc::new(RefCell::new(WindowTree::new(&["DefaultStratum"])));
    let res = Rc::new(RefCell::new(UiResources::empty()));
    let files = Files(HashMap::from([("UI/Test/Test.xml".to_owned(), FORMS.to_owned())]));
    rt.attach_ui(tree.clone(), res.clone(), Rc::new(files));
    let script = br#"
        require 'GameLib'
        require 'Item'
        Log = {}
        H = {}
        local xml = XmlDoc.CreateFromFile("UI/Test/Test.xml")
        W = Apollo.LoadForm(xml, "Main", nil, H)
        function H:OnRequested() Log[#Log + 1] = 'asked' end
        function H:OnBind(t)
            Log[#Log + 1] = t.nLootId .. ':' .. t.itemDrop:GetItemId() .. 'x' .. t.itemDrop:GetStackCount()
            W:FindChild("Take"):SetActionData(GameLib.CodeEnumConfirmButtonType.LootItem, t.nLootId)
        end
        Apollo.RegisterEventHandler("LootBindcheck", "OnBind", H)
    "#;
    rt.exec("Test", "t.lua", script).unwrap();
    units.apply(&list(vec![LootItem { count: 3, ..drop(10, 0, SWORD) }]));
    units.apply(&AnyMessage::LootBindCheck(LootBindCheck { loot_id: 10, ..Default::default() }));
    rt.fire_unit_events();
    tree.borrow_mut().set_screen_size(800.0, 600.0);
    tree.borrow_mut().layout(&res.borrow());
    tree.borrow_mut().mouse_move(20.0, 20.0);
    tree.borrow_mut().mouse_button(MouseButton::Left, true);
    tree.borrow_mut().mouse_button(MouseButton::Left, false);
    rt.dispatch_ui_events();
    let request = LootRequest { owner_unit_id: CORPSE, loot_unit_id: 10, confirmed: true };
    assert_eq!(units.drain_requests(), [ClientRequest::Loot(request)]);
    // The channel's items are named in brackets; none is in the satchel yet.
    let ask = "local i = Item.GetDataFromId(7002) \
               return i:GetChatLinkString(), i:CanTakeFromSupplySatchel() or i:GetGivenQuest() ~= nil";
    let get = || format!("{:?}", rt.eval("t", ask).unwrap());
    assert_eq!(get(), r#"MultiValue([String("[Ore]"), Boolean(false)])"#);
    units.apply(&AnyMessage::SupplySatchelCount(SupplySatchelCount { material_id: 6, count: 1 }));
    assert_eq!(get(), r#"MultiValue([String("[Ore]"), Boolean(true)])"#);
    let log = rt.eval("t", "return table.concat(Log, '|')").unwrap();
    assert_eq!(format!("{log:?}"), r#"MultiValue([String("10:7001x3|asked")])"#);
}
