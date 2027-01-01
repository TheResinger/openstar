//! `Apollo.BagWindow` over the player's items (`spec/rules/bag-window.md`): its cells, sorting, tooltips, clicks,
//! drags and drops, and the messages they send.

use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;

use openstar_lua::activation::{ActivationTables, CreatureActivation};
use openstar_lua::item::ItemSpecialRow;
use openstar_lua::openstar_rules::{Formulas, SpellCast, SpellCasts, UnitVehicle, Vehicles};
use openstar_lua::openstar_ui::{MouseButton, UiFiles, UiResources, WindowId, WindowTree};
use openstar_lua::openstar_wire::{
    AnyMessage, BankQuickMoveRequest, ItemAdd, ItemDeleteRequest, ItemFlags, ItemLocation, ItemMove, ItemMoveRequest, ItemOperationError,
    ItemPlacement, ItemRecord, ItemSalvageRequest, ItemSplitRequest, ItemSwap, P2PTradeAddItem, P2PTradeResult,
    RewardProperties, RewardPropertyEntry, SpellCooldown, SpellStart, VehiclePassenger, VehiclePassengerAdded,
    VehiclePassengerRemoved, VendorSell,
};
use openstar_lua::unit::{ClientRequest, UnitState};
use openstar_lua::{GameInfo, GameLib, Item2Row, ItemData, ItemKindRow, LuaRuntime, Units};

/// A supply crate: used, it is salvaged.
const CRATE: u32 = 4;
/// A stackable potion, gear for equipped slot 2, and gear for it that binds when equipped.
const POTION: u32 = 1;
const HELMET: u32 = 2;
const BINDING: u32 = 3;
/// A potion whose spell the global cooldown holds back.
const MEDISHOT: u32 = 5;
const HEALING: u32 = 50;
/// A bag of two slots, for equipped slots 17 to 20.
const POUCH: u32 = 6;
/// A grenade for level 5, thrown at a place, and its spell.
const GRENADE: u32 = 7;
const THROW: u32 = 51;
/// It cannot be deleted.
const KEEPSAKE: u32 = 8;

struct Files(HashMap<String, String>);

impl UiFiles for Files {
    fn read(&self, path: &str) -> Option<Vec<u8>> {
        self.0.iter().find(|(k, _)| k.eq_ignore_ascii_case(path)).map(|(_, v)| v.as_bytes().to_vec())
    }
    fn list(&self, _dir: &str) -> Vec<String> {
        Vec::new()
    }
}

/// With 20-pixel squares in 200 pixels there are nine columns, the first at x = 6, 21 pixels apart.
const FORMS: &str = r#"<Forms>
  <Form Class="Window" Name="Main" LAnchorPoint="0" TAnchorPoint="0" RAnchorPoint="1" BAnchorPoint="1">
    <Control Class="BagWindow" Name="Bag" RAnchorOffset="200" BAnchorOffset="100" IgnoreMouse="1">
      <Event Name="GenerateTooltip" Function="OnTooltip"/>
      <Event Name="ItemClick" Function="OnItemClick"/>
      <Event Name="DragDropCancel" Function="OnCancel"/>
    </Control>
    <Control Class="ActionConfirmButton" Name="Delete" LAnchorOffset="300" RAnchorOffset="400" BAnchorOffset="50"/>
  </Form>
</Forms>"#;

const SCRIPT: &[u8] = br#"
    GameLib = require "GameLib"
    Log = {}
    local function log(s) Log[#Log + 1] = s end
    local function id(item) return item and item:GetInventoryId() or "nil" end
    H = {}
    function H:OnTooltip(wndHandler, wndControl, eType, item) log("tip " .. eType .. " " .. id(item)) end
    function H:OnItemClick(wndHandler, wndControl, eButton, item)
        log("click " .. eButton .. " " .. id(item))
        return Swallow
    end
    function H:OnCancel(wndHandler, wndControl, strType, iData, eReason) log("cancel " .. strType) end
    for _, name in ipairs({"SplitItemStack", "ItemLink", "ToggleItemContextMenu"}) do
        H[name] = function(self, item) log(name .. " " .. id(item)) end
        Apollo.RegisterEventHandler(name, name, H)
    end
    function H:Confirm(eSlot, nItem, nTo) log("confirm " .. eSlot .. " " .. nItem .. " " .. nTo) end
    Apollo.RegisterEventHandler("ItemConfirmSoulboundOnEquip", "Confirm", H)
    function H:Restock(eSlot, nItem, nTo) log("restock " .. eSlot .. " " .. nItem .. " " .. nTo) end
    Apollo.RegisterEventHandler("ItemConfirmClearRestockOnEquip", "Restock", H)
    function H:Error(eError, strMessage) log("error " .. eError .. " " .. strMessage) end
    Apollo.RegisterEventHandler("GenericError", "Error", H)
    function H:Mail(nData) log("mail " .. nData) end
    Apollo.RegisterEventHandler("MailAddAttachment", "Mail", H)
    function H:Unlock(item) log("unlock " .. id(item)) end
    Apollo.RegisterEventHandler("UnlockCostumeItem", "Unlock", H)
    function H:Equipped(eSlot, itemNew, itemOld) log("equipped " .. eSlot .. " " .. id(itemNew) .. " " .. id(itemOld)) end
    Apollo.RegisterEventHandler("PlayerEquippedItemChanged", "Equipped", H)
    W = Apollo.LoadForm(XmlDoc.CreateFromFile("UI/Test/Test.xml"), "Main", nil, H)
    B = W:FindChild("Bag")
    B:SetSquareSize(20, 20)
"#;

struct Setup {
    rt: LuaRuntime,
    units: Rc<Units>,
    tree: Rc<RefCell<WindowTree>>,
    bag: WindowId,
}

impl Setup {
    fn new() -> Setup {
        let gear = |id, bind_flags| Item2Row { id, item_type: 11, equipped_slot_flags: 4, bind_flags, ..Item2Row::default() };
        let rows = [
            Item2Row { id: POTION, item_type: 10, max_stack: 20, ..Item2Row::default() },
            gear(HELMET, 0),
            gear(BINDING, 0x10),
            Item2Row { id: CRATE, item_type: 12, ..Item2Row::default() },
            Item2Row { id: KEEPSAKE, item_type: 12, flags: 0x1_0000, ..Item2Row::default() },
            Item2Row { id: POUCH, item_type: 13, max_stack: 2, equipped_slot_flags: 0x1e_0000, ..Item2Row::default() },
            Item2Row { id: GRENADE, item_type: 10, special: 2, required_level: 5, ..Item2Row::default() },
            Item2Row { id: MEDISHOT, item_type: 10, special: 1, ..Item2Row::default() },
        ];
        let types = HashMap::from([
            (10, ItemKindRow { flags: 0xa4, ..Default::default() }),
            (13, ItemKindRow { flags: 0x5a0, ..Default::default() }),
            (11, ItemKindRow { flags: 0x4a0, item_slot: 3, ..Default::default() }),
        ]);
        // The item slot row that lets gear keep its slots.
        let mut data = ItemData::from_rows(&rows, types, HashMap::new(), HashMap::new(), HashMap::from([(0, 0), (3, 4)]));
        data.specials.insert(1, ItemSpecialRow { spell_on_activate: HEALING, ..ItemSpecialRow::default() });
        data.specials.insert(2, ItemSpecialRow { spell_on_activate: THROW, ..ItemSpecialRow::default() });
        data.salvage_exceptions = HashMap::from([(CRATE, 1)]);
        // Creature 1 is a banker, 2 a barber, 3 a guild banker.
        let service = |flags| CreatureActivation { flags, ..CreatureActivation::default() };
        let creatures = HashMap::from([(1, service(0x1)), (2, service(0x2000_0000)), (3, service(0x8000))]);
        let healing = SpellCast { cast_time_ms: 2000, cast_bar_type: 1, ..SpellCast::default() };
        // Not while riding (`Spell4Conditions` 3).
        let throw = SpellCast { target_type: 4, max_range: 20.0, caster_conditions_id: 3, ..SpellCast::default() };
        let mut spells = SpellCasts::from_spells([(HEALING, healing), (THROW, throw)]);
        spells.add_conditions(3, 0x20, 0);
        let mut vehicles = Vehicles::default();
        vehicles.add(411, UnitVehicle { kind: 4, ..Default::default() });
        let texts = [(4000, "You can't use that"), (4005, "Not there"), (128963, "Not in combat")];
        let texts = texts.into_iter().map(|(id, s)| (id, s.to_owned())).collect();
        let units = Rc::new(
            Units::new(Formulas::from_rows([]))
                .with_ui_texts(texts)
                .with_spells(spells)
                .with_vehicles(vehicles)
                .with_activation_tables(ActivationTables { creatures, ..Default::default() }),
        );
        units.insert(1, UnitState { kind: 20, level: 10, ..UnitState::default() });
        units.set_player(Some(1));
        let mut rt = LuaRuntime::new().unwrap();
        let tree = Rc::new(RefCell::new(WindowTree::new(&["Top", "DefaultStratum"])));
        let res = Rc::new(RefCell::new(UiResources::empty()));
        let files = Files(HashMap::from([("UI/Test/Test.xml".to_owned(), FORMS.to_owned())]));
        rt.attach_ui(Rc::clone(&tree), Rc::clone(&res), Rc::new(files));
        rt.attach_units(Rc::clone(&units));
        rt.attach_items(Rc::new(data));
        rt.register(GameLib::new(Rc::new(GameInfo::default()))).unwrap();
        tree.borrow_mut().set_screen_size(800.0, 600.0);
        rt.exec("Test", "t.lua", SCRIPT).unwrap();
        let root = tree.borrow().roots()[0];
        let bag = tree.borrow().find_child(root, "Bag").unwrap();
        let s = Setup { rt, units, tree, bag };
        s.frame();
        s
    }

    fn add(&self, guid: u64, item_id: u32, location: u16, slot: u32, stack_count: u32) {
        let location = ItemLocation { location, slot };
        let item = ItemRecord { item_guid: guid, item_id, location, stack_count, ..ItemRecord::default() };
        assert!(self.units.apply(&AnyMessage::ItemAdd(ItemAdd { item, reason: 49 })));
        self.frame();
    }

    fn frame(&self) {
        self.rt.fire_unit_events();
        self.rt.update(0.016);
        self.rt.dispatch_ui_events();
        self.rt.fire_unit_events();
    }

    fn eval(&self, src: &str) -> String {
        let v = self.rt.eval("t", src).unwrap();
        match v.front() {
            Some(mlua::Value::String(s)) => s.to_string_lossy(),
            Some(mlua::Value::Integer(n)) => n.to_string(),
            Some(mlua::Value::Boolean(b)) => b.to_string(),
            _ => "nil".into(),
        }
    }

    /// What the handlers logged, without the tooltips.
    fn log(&self) -> Vec<String> {
        let all = self.eval("local l = Log Log = {} return table.concat(l, '|')");
        all.split('|').filter(|s| !s.is_empty() && !s.starts_with("tip")).map(str::to_owned).collect()
    }

    /// The slots shown, in order.
    fn order(&self) -> Vec<u32> {
        self.tree.borrow().get(self.bag).unwrap().bag.as_ref().unwrap().cells.iter().map(|c| c.slot).collect()
    }

    fn mouse_to(&self, cell: usize) {
        self.tree.borrow_mut().mouse_move(10.0 + 21.0 * cell as f32, 10.0);
        self.frame();
    }

    fn click(&self, cell: usize, button: MouseButton, keys: u32) {
        self.mouse_to(cell);
        self.tree.borrow_mut().set_meta_keys(keys);
        self.tree.borrow_mut().mouse_button(button, true);
        self.tree.borrow_mut().mouse_button(button, false);
        self.frame();
        self.tree.borrow_mut().set_meta_keys(0);
    }

    fn sent(&self) -> Vec<ClientRequest> {
        self.units.drain_requests()
    }

    /// Opens the window of unit 9, of creature `creature_id`, 2 m away.
    fn visit(&self, creature_id: u32) {
        self.units.insert(9, UnitState { creature_id, ..UnitState::default() });
        self.units.set_player_position([0.0; 3]);
        self.units.set_unit_positions([(9, [0.0, 0.0, -2.0])].into_iter());
        assert!(self.units.act_on(9));
        self.frame();
        self.sent();
        self.log();
    }

    /// The server's answer to a move.
    fn answer(&self, error: u32) {
        self.units.apply(&AnyMessage::ItemOperationError(ItemOperationError { item_guid: 0, error }));
        self.frame();
    }

    /// Sets an integer reward property.
    fn property(&self, property_id: u8, value: u32) {
        let entry = RewardPropertyEntry { property_id, value_type: 1, value, ..RewardPropertyEntry::default() };
        assert!(self.units.apply(&AnyMessage::RewardProperties(RewardProperties { entries: vec![entry] })));
    }
}

fn at(location: u16, slot: u32) -> ItemLocation {
    ItemLocation { location, slot }
}

fn moved(from: ItemLocation, to: ItemLocation) -> ClientRequest {
    ClientRequest::ItemMove(ItemMoveRequest { source: from, destination: to })
}

#[test]
fn the_cells_follow_the_inventory() {
    let s = Setup::new();
    assert_eq!(s.order(), (0..16).collect::<Vec<_>>());
    s.add(7, POTION, 1, 2, 5);
    s.add(8, HELMET, 2, 3, 1);
    let tree = s.tree.borrow();
    let cells = &tree.get(s.bag).unwrap().bag.as_ref().unwrap().cells;
    let held: Vec<_> = cells.iter().filter_map(|c| Some((c.slot, c.item.as_ref()?.count))).collect();
    assert_eq!(held, [(2, 5)], "the bank's item is not the inventory's");
    assert!(cells[2].item.as_ref().unwrap().new);
}

#[test]
fn natives() {
    let s = Setup::new();
    s.add(7, POTION, 1, 2, 5);
    s.add(8, HELMET, 0, 18, 1);
    assert_eq!(s.eval("return B:GetItem(0x102):GetInventoryId()"), "258");
    assert_eq!(s.eval("return B:GetItem(0x103)"), "nil");
    assert_eq!(s.eval("return B:GetBagItem(2):GetInventoryId()"), "18");
    assert_eq!(s.eval("return B:GetBagItem(1)"), "nil");
    assert_eq!(s.eval("return B:GetBagId() .. ' ' .. B:GetTotalBagSlots() .. ' ' .. B:GetTotalEmptyBagSlots()"), "1 16 15");
    assert_eq!(s.eval("return GameLib.GetEmptyInventorySlots(B)"), "15");
    assert_eq!(s.eval("return GameLib.AreAnyItemsNew()"), "true");
    s.eval("B:MarkAllItemsAsSeen()");
    assert_eq!(s.eval("return GameLib.AreAnyItemsNew()"), "false");
    assert_eq!(s.eval("return tostring(pcall(B.SetItemSortComparer, B, 1))"), "false");
}

#[test]
fn sorting_by_the_comparer() {
    let s = Setup::new();
    s.add(7, POTION, 1, 1, 5);
    s.add(8, POTION, 1, 3, 2);
    s.add(9, POTION, 1, 6, 9);
    s.eval(
        "Calls = 0
         B:SetItemSortComparer(function(a, b)
             Calls = Calls + 1
             local x, y = a:GetStackCount(), b:GetStackCount()
             return x < y and -1 or x > y and 1 or 0
         end)
         B:SetSort(true)",
    );
    s.frame();
    assert_eq!(s.order()[..5], [3, 1, 6, 0, 2]);
    // Nothing changed: the comparer is not asked again.
    let calls = s.eval("return Calls");
    s.frame();
    assert_eq!(s.eval("return Calls"), calls);
    s.add(10, POTION, 1, 0, 1);
    assert_eq!(s.order()[..5], [0, 3, 1, 6, 2]);
    // Nil takes the comparer away, which leaves the slots' order with the empty ones last.
    s.eval("B:SetItemSortComparer(nil)");
    s.frame();
    assert_eq!(s.order()[..5], [0, 1, 3, 6, 2]);
    s.eval("B:SetSort(false)");
    s.frame();
    assert_eq!(s.order()[..4], [0, 1, 2, 3]);
}

#[test]
fn a_tooltip_for_each_item_entered() {
    let s = Setup::new();
    s.add(7, POTION, 1, 0, 5);
    s.add(8, POTION, 1, 1, 5);
    for cell in [0, 0, 1, 2, 1] {
        s.mouse_to(cell);
    }
    assert_eq!(s.eval("return table.concat(Log, '|')"), "tip 3 256|tip 3 257|tip 3 257");
}

#[test]
fn right_clicks() {
    let s = Setup::new();
    s.add(7, HELMET, 1, 0, 1);
    s.add(8, BINDING, 1, 1, 1);
    s.click(0, MouseButton::Right, 1);
    s.click(0, MouseButton::Right, 4);
    assert_eq!(s.log(), ["ItemLink 256", "ToggleItemContextMenu 256"]);
    // The window's handler takes the click.
    s.eval("Swallow = true");
    s.click(0, MouseButton::Right, 0);
    assert_eq!(s.log(), ["click 1 256"]);
    assert!(s.sent().is_empty());
    // Left to the bag, gear is equipped where it fits; what would bind asks first.
    s.eval("Swallow = false");
    s.click(0, MouseButton::Right, 0);
    assert_eq!(s.sent(), [moved(at(1, 0), at(0, 2))]);
    s.answer(0);
    s.click(1, MouseButton::Right, 0);
    assert!(s.sent().is_empty());
    assert_eq!(s.log(), ["click 1 256", "click 1 257", "confirm 2 257 2"]);
}

#[test]
fn a_right_click_sells_to_the_open_vendor() {
    let s = Setup::new();
    s.add(7, POTION, 1, 0, 5);
    s.units.insert(9, UnitState { creature_id: 1, vendor: Some(0), ..UnitState::default() });
    s.units.set_player_position([0.0; 3]);
    s.units.set_unit_positions([(9, [0.0, 0.0, -2.0])].into_iter());
    assert!(s.units.act_on(9));
    s.sent();
    s.click(0, MouseButton::Right, 0);
    assert_eq!(s.sent(), [ClientRequest::VendorSell(VendorSell { item_location: at(1, 0), count: 5 })]);
}

#[test]
fn using_a_crate_salvages_it() {
    let s = Setup::new();
    s.add(7, CRATE, 1, 0, 1);
    s.add(8, HELMET, 1, 1, 1);
    let can = "local a, b = B:GetItem(0x100), B:GetItem(0x101)
        return tostring(a:CanSalvage() and a:CanAutoSalvage()) .. tostring(b:CanSalvage() or b:CanAutoSalvage())";
    assert_eq!(s.eval(can), "truefalse");
    s.click(1, MouseButton::Right, 0);
    s.click(0, MouseButton::Right, 0);
    let salvage = ItemSalvageRequest { location: at(1, 0), item_guid: 7 };
    assert_eq!(s.sent(), [moved(at(1, 1), at(0, 2)), ClientRequest::ItemSalvage(salvage)]);
}

#[test]
fn dragging_to_another_slot() {
    let s = Setup::new();
    s.add(7, POTION, 1, 0, 5);
    s.mouse_to(0);
    s.tree.borrow_mut().mouse_button(MouseButton::Left, true);
    s.tree.borrow_mut().advance(0.2);
    s.mouse_to(3);
    let drag = s.tree.borrow().drag().map(|d| (d.kind.clone(), d.data, d.text.clone(), d.stuck));
    assert_eq!(drag, Some(("DDBagItem".into(), 0x100, "5".into(), false)));
    s.frame();
    s.tree.borrow_mut().mouse_button(MouseButton::Left, false);
    s.frame();
    assert_eq!(s.sent(), [moved(at(1, 0), at(1, 3))]);
    assert!(s.tree.borrow().drag().is_none());

    // A click picks the item up, a second one puts it down; on its own slot nothing is sent.
    s.click(0, MouseButton::Left, 0);
    assert!(s.tree.borrow().drag().is_some_and(|d| d.stuck));
    s.frame();
    s.click(0, MouseButton::Left, 0);
    assert!(s.tree.borrow().drag().is_none());
    assert!(s.sent().is_empty());
    // Dropped outside of every window's say, it asks what to do.
    s.click(0, MouseButton::Left, 0);
    s.tree.borrow_mut().mouse_button(MouseButton::Right, true);
    s.frame();
    assert_eq!(s.log(), ["cancel DDBagItem"]);
}

#[test]
fn splitting_a_stack() {
    let s = Setup::new();
    s.add(7, POTION, 1, 0, 5);
    s.add(8, HELMET, 1, 1, 1);
    s.click(0, MouseButton::Left, 1);
    assert_eq!(s.log(), ["SplitItemStack 256"]);
    s.eval("B:StartSplitStack(B:GetItem(0x100), 2)");
    assert_eq!(s.tree.borrow().drag().map(|d| (d.data, d.text.clone())), Some((0x2_0100, "2".into())));
    // Not onto another item.
    s.click(1, MouseButton::Left, 0);
    assert!(s.sent().is_empty());
    s.eval("B:StartSplitStack(B:GetItem(0x100), 2)");
    // Shift and the wheel over its own cell take one more.
    s.mouse_to(0);
    s.tree.borrow_mut().mouse_wheel(-1.0, 1);
    s.frame();
    s.click(4, MouseButton::Left, 0);
    let split = ItemSplitRequest { item_guid: 7, destination: at(1, 4), count: 3 };
    assert_eq!(s.sent(), [ClientRequest::ItemSplit(split)]);
}

#[test]
fn the_servers_moves_and_swaps() {
    let s = Setup::new();
    s.add(7, HELMET, 1, 0, 1);
    s.add(8, HELMET, 0, 2, 1);
    let place = |item_guid, inventory_id| ItemPlacement { item_guid, inventory_id };
    // Neither goes where the other is: ignored.
    s.units.apply(&AnyMessage::ItemSwap(ItemSwap { placements: [place(7, 0x105), place(8, 0x106)] }));
    assert_eq!(s.units.item(7).unwrap().slot, 0);
    s.units.apply(&AnyMessage::ItemSwap(ItemSwap { placements: [place(7, 2), place(8, 0x100)] }));
    s.frame();
    assert_eq!(s.log(), ["equipped 2 2 256"]);
    assert_eq!(s.units.item(8).map(|i| (i.location, i.slot)), Some((1, 0)));
    s.units.apply(&AnyMessage::ItemMove(ItemMove { item_guid: 7, inventory_id: 0x103 }));
    s.frame();
    assert_eq!(s.log(), ["equipped 2 nil 259"]);
}

#[test]
fn a_right_click_puts_into_the_open_bank() {
    let s = Setup::new();
    s.add(7, HELMET, 1, 0, 1);
    s.visit(1);
    s.click(0, MouseButton::Right, 0);
    assert_eq!(s.sent(), [ClientRequest::BankQuickMove(BankQuickMoveRequest { item_guid: 7, to_bank: true })]);
}

#[test]
fn a_right_click_puts_into_the_open_guild_bank_tab() {
    use openstar_lua::openstar_wire::{GuildBankTabSnapshot, GuildBankTransferItem, GuildIdentity, GuildInfo, GuildJoined};
    let s = Setup::new();
    s.add(7, HELMET, 1, 0, 1);
    s.visit(3);
    s.property(14, 1);
    let info = GuildInfo { guild_id: 5, guild_type: 1, bank_tab_count: 2, ..Default::default() };
    s.units.apply(&AnyMessage::GuildJoined(GuildJoined { info, ..Default::default() }));
    s.click(0, MouseButton::Right, 0);
    assert!(s.sent().is_empty(), "no tab is open");
    let guild = GuildIdentity { guild_id: 5, ..Default::default() };
    let tab = GuildBankTabSnapshot { guild: guild.clone(), tab_location: 101, items: Vec::new() };
    s.units.apply(&AnyMessage::GuildBankTabSnapshot(tab));
    s.click(0, MouseButton::Right, 0);
    assert_eq!(
        s.sent(),
        [ClientRequest::GuildBankTransferItem(GuildBankTransferItem {
            guild,
            bank_item_guid: 0,
            inventory_item_guid: 7,
            bank_item_id: 0,
            dest_location: at(101, 0),
            source_location: at(1, 0),
            auto_place: true,
            stack_count: 0,
        })]
    );
}

#[test]
fn a_right_click_offers_to_the_open_trade() {
    let s = Setup::new();
    s.property(14, 1);
    s.add(7, POTION, 1, 0, 5);
    s.add(8, HELMET, 1, 1, 1);
    s.units.apply(&AnyMessage::ItemFlags(ItemFlags { item_guid: 8, flags: 1 }));
    s.units.insert(5, UnitState { kind: 20, ..UnitState::default() });
    s.units.set_player_position([0.0; 3]);
    assert_eq!(s.units.initiate_trade(Some(5)), 0);
    s.sent();
    // Not accepted yet; the click is taken all the same.
    s.click(0, MouseButton::Right, 0);
    s.click(1, MouseButton::Right, 0);
    assert!(s.sent().is_empty());
    s.units.apply(&AnyMessage::P2PTradeResult(P2PTradeResult { result_code: 3, ..Default::default() }));
    // The helmet is soulbound.
    s.click(1, MouseButton::Right, 0);
    assert!(s.sent().is_empty());
    s.click(0, MouseButton::Right, 0);
    assert_eq!(s.sent(), [ClientRequest::AddTradeItem(P2PTradeAddItem { item_unique_id: 7 })]);
}

#[test]
fn refused_moves_say_why() {
    let s = Setup::new();
    s.add(7, HELMET, 1, 0, 1);
    s.add(8, POTION, 1, 1, 1);
    s.eval("B:AssignBag(0x100, 1)");
    s.frame();
    assert_eq!(s.log(), ["error 31 Not there"], "a helmet is no bag");
    s.units.update(1, |p| p.in_combat = true);
    s.click(0, MouseButton::Right, 0);
    assert_eq!(s.log(), ["click 1 256", "error 63 Not in combat"]);
    s.units.update(1, |p| p.in_combat = false);
    assert!(s.sent().is_empty());
    // One move at a time, until the server answers or for ten seconds.
    s.click(0, MouseButton::Right, 0);
    assert_eq!(s.sent().len(), 1);
    s.click(0, MouseButton::Right, 0);
    assert_eq!(s.log(), ["click 1 256", "click 1 256", "error 2 You can't use that"]);
    s.answer(31);
    assert_eq!(s.log(), ["error 31 Not there"]);
    s.click(0, MouseButton::Right, 0);
    assert_eq!(s.sent().len(), 1);
    s.units.set_clock(10_000);
    s.click(0, MouseButton::Right, 0);
    assert_eq!(s.sent().len(), 1);
}

#[test]
fn a_returnable_item_asks_before_it_is_worn() {
    let s = Setup::new();
    let item = ItemRecord {
        item_guid: 7,
        item_id: HELMET,
        location: at(1, 0),
        return_time_ms: 90_000,
        ..ItemRecord::default()
    };
    s.units.apply(&AnyMessage::ItemAdd(ItemAdd { item, reason: 49 }));
    s.frame();
    s.click(0, MouseButton::Right, 0);
    assert_eq!(s.log(), ["click 1 256", "restock 2 256 2"]);
    assert!(s.sent().is_empty());
    s.units.set_clock(90_000);
    s.click(0, MouseButton::Right, 0);
    assert_eq!(s.sent(), [moved(at(1, 0), at(0, 2))]);
}

#[test]
fn a_barber_asks_about_unlocking() {
    let s = Setup::new();
    s.add(7, HELMET, 1, 0, 1);
    s.visit(2);
    s.add(8, POTION, 1, 1, 1);
    s.click(0, MouseButton::Right, 0);
    s.click(1, MouseButton::Right, 0);
    assert_eq!(s.log(), ["click 1 256", "unlock 256", "click 1 257"]);
    assert!(s.sent().is_empty());
}

#[test]
fn a_right_click_attaches_to_an_open_mail() {
    let s = Setup::new();
    s.add(7, POTION, 1, 3, 5);
    s.units.insert(9, UnitState { kind: 12, ..UnitState::default() });
    s.units.set_interaction(9, 68);
    s.sent();
    // The account has no trading rights.
    s.click(3, MouseButton::Right, 0);
    assert_eq!(s.log(), ["click 1 259"]);
    s.property(14, 1);
    s.click(3, MouseButton::Right, 0);
    assert_eq!(s.log(), ["click 1 259", "mail 327939"]);
    assert!(s.sent().is_empty());
}

#[test]
fn an_item_shows_what_holds_its_spell_back() {
    let s = Setup::new();
    s.add(7, MEDISHOT, 1, 0, 1);
    let shown = || {
        s.frame();
        let tree = s.tree.borrow();
        let cells = &tree.get(s.bag).unwrap().bag.as_ref().unwrap().cells;
        let i = cells[0].item.clone().unwrap();
        (i.global_cooldown, i.cooldown, i.casting, i.cannot_use)
    };
    let cooldown = |r#type, cooldown_id, duration_ms| {
        s.units.apply(&AnyMessage::SpellCooldown(SpellCooldown { r#type, cooldown_id, duration_ms, ..Default::default() }));
    };
    assert_eq!(shown(), (0.0, String::new(), false, false));
    cooldown(0, 100, 4000);
    s.units.set_clock(1000);
    assert_eq!(shown(), (0.25, String::new(), false, true));
    cooldown(1, HEALING, 30_000);
    s.units.set_clock(2000);
    assert_eq!(shown(), (0.0, "29s".into(), false, true));
    // Being cast, it is dimmed and shows no cooldown.
    let start = SpellStart { casting_id: 9, spell4_id: HEALING, caster_unit_id: 1, ..Default::default() };
    s.units.apply(&AnyMessage::SpellStart(start));
    let (global, time, casting, _) = shown();
    assert_eq!((global, time, casting), (0.0, String::new(), true));
}

#[test]
fn a_bag_goes_on_an_open_slot() {
    let s = Setup::new();
    s.add(7, POUCH, 1, 0, 1);
    assert_eq!(s.eval("return B:GetItem(0x100):GetBagSlots() .. ' ' .. B:GetTotalBagSlots()"), "2 16");
    // Only the slots the account has are open.
    s.property(26, 1);
    s.eval("B:AssignBag(0x100, 2)");
    s.frame();
    assert_eq!(s.log(), ["error 31 Not there"]);
    s.eval("B:AssignBag(0x100, 1)");
    assert_eq!(s.sent(), [moved(at(1, 0), at(0, 17))]);
    s.units.apply(&AnyMessage::ItemMove(ItemMove { item_guid: 7, inventory_id: 17 }));
    assert_eq!(s.eval("return B:GetTotalBagSlots()"), "18");
}

#[test]
fn deleting_through_the_confirm_button() {
    let s = Setup::new();
    s.add(7, POTION, 1, 0, 5);
    s.add(8, KEEPSAKE, 1, 1, 1);
    s.add(9, POUCH, 0, 17, 1);
    let can = "local s = '' for _, id in ipairs({ 0x100, 0x101, 17 }) do s = s .. tostring(B:GetItem(id):CanDelete()) .. ' ' end return s";
    assert_eq!(s.eval(can), "true false false ");
    let confirm = |place: u32| {
        s.eval(&format!("W:FindChild('Delete'):SetActionData(3, {place})"));
        s.tree.borrow_mut().mouse_move(350.0, 20.0);
        s.tree.borrow_mut().mouse_button(MouseButton::Left, true);
        s.tree.borrow_mut().mouse_button(MouseButton::Left, false);
        s.frame();
        s.sent()
    };
    assert_eq!(confirm(0x100), [ClientRequest::ItemDelete(ItemDeleteRequest { location: 1, slot: 0 })]);
    assert_eq!(confirm(0x101), []);
    assert!(s.log().iter().any(|l| l.starts_with("error 156")));
    assert_eq!(confirm(17), []);
}

#[test]
fn a_thrown_item_waits_for_its_place() {
    use openstar_lua::ground_reticle::{Aimed, GroundPlace};
    let s = Setup::new();
    s.add(7, GRENADE, 1, 0, 1);
    let refused = || {
        let reason = |e| match e {
            openstar_lua::CombatEvent::CastRefused { reason, .. } => Some(reason),
            _ => None,
        };
        s.units.drain_events().into_iter().filter_map(reason).collect::<Vec<_>>()
    };
    let aim = |x| s.units.set_ground_place(Some(GroundPlace { at: [x, 0.0, 0.0], in_sight: true }));
    s.click(0, MouseButton::Right, 0);
    assert!(s.sent().is_empty());
    assert!(matches!(s.units.ground_reticle().map(|r| r.of), Some(Aimed::Item(i)) if (i.location, i.slot) == (1, 0)));
    aim(12.0);
    assert!(s.units.reticle_clicked());
    let sent = s.sent();
    let [ClientRequest::ItemUse(m)] = &sent[..] else { panic!("{sent:?}") };
    assert_eq!((m.item_location.clone(), m.target_unit_id, m.position.x), (at(1, 0), 0, 12.0));
    assert_eq!(s.units.ground_reticle(), None);
    // Too far off.
    s.click(0, MouseButton::Right, 0);
    aim(40.0);
    assert!(s.units.reticle_clicked());
    assert_eq!((s.sent(), refused()), (vec![], vec![105]));
    // For a higher level it is refused at the place.
    s.units.update(1, |u| u.level = 4);
    s.click(0, MouseButton::Right, 0);
    aim(12.0);
    assert!(s.units.reticle_clicked());
    assert_eq!((s.sent(), refused()), (vec![], vec![0x1a]));
}

/// On a mount the item is aimed and the player gets off at the click. Once they are down it is used again if it is still
/// the one there (`FUN_14039eaf0`), which aims it anew, and the next click throws it.
#[test]
fn an_item_thrown_from_a_mount_waits_for_the_player_to_get_off() {
    use openstar_lua::ground_reticle::GroundPlace;
    const MOUNT: u32 = 51;
    let thrown = |swapped: bool, cooldown_ms: u32| {
        let s = Setup::new();
        s.add(7, GRENADE, 1, 0, 1);
        s.units.insert(MOUNT, UnitState { kind: 7, unit_vehicle: 411, ..UnitState::default() });
        let passenger = VehiclePassenger { seat_type: 0, seat_index: 0, unit_id: 1 };
        s.units.apply(&AnyMessage::VehiclePassengerAdded(VehiclePassengerAdded { vehicle_unit_id: MOUNT, passenger }));
        s.sent();
        s.click(0, MouseButton::Right, 0);
        assert!(s.units.ground_reticle().is_some());
        s.units.set_ground_place(Some(GroundPlace { at: [12.0, 0.0, 0.0], in_sight: true }));
        // A global cooldown, as getting on leaves one: one short enough to queue behind does not keep the player on.
        let global = SpellCooldown { r#type: 0, cooldown_id: 100, duration_ms: cooldown_ms, ..Default::default() };
        s.units.apply(&AnyMessage::SpellCooldown(global));
        assert!(s.units.reticle_clicked());
        if !matches!(s.sent()[..], [ClientRequest::Disembark(_)]) {
            return false;
        }
        s.units.apply(&AnyMessage::SpellCooldown(SpellCooldown { r#type: 0, cooldown_id: 100, ..Default::default() }));
        if swapped {
            s.add(8, GRENADE, 1, 0, 1);
        }
        let off = VehiclePassengerRemoved { vehicle_unit_id: MOUNT, passenger_unit_id: 1 };
        s.units.apply(&AnyMessage::VehiclePassengerRemoved(off));
        assert!(!s.sent().iter().any(|r| matches!(r, ClientRequest::ItemUse(_))));
        s.units.set_ground_place(Some(GroundPlace { at: [12.0, 0.0, 0.0], in_sight: true }));
        s.units.reticle_clicked() && matches!(&s.sent()[..], [ClientRequest::ItemUse(m)] if m.position.x == 12.0)
    };
    assert!(thrown(false, 0));
    assert!(!thrown(true, 0));
    assert!(thrown(false, 100));
    assert!(!thrown(false, 5000));
}
