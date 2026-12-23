//! `Apollo.BagWindow` over the player's items (`spec/rules/bag-window.md`): its cells, sorting, tooltips, clicks,
//! drags and drops, and the messages they send.

use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;

use openstar_lua::openstar_rules::Formulas;
use openstar_lua::openstar_ui::{MouseButton, UiFiles, UiResources, WindowId, WindowTree};
use openstar_lua::openstar_wire::{
    AnyMessage, ItemAdd, ItemLocation, ItemMove, ItemMoveRequest, ItemPlacement, ItemRecord, ItemSalvageRequest,
    ItemSplitRequest, ItemSwap, VendorSell,
};
use openstar_lua::unit::{ClientRequest, UnitState};
use openstar_lua::{GameInfo, GameLib, Item2Row, ItemData, ItemKindRow, LuaRuntime, Units};

/// A supply crate: used, it is salvaged.
const CRATE: u32 = 4;
/// A stackable potion, gear for equipped slot 2, and gear for it that binds when equipped.
const POTION: u32 = 1;
const HELMET: u32 = 2;
const BINDING: u32 = 3;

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
        ];
        let types = HashMap::from([
            (10, ItemKindRow { flags: 4, ..Default::default() }),
            (11, ItemKindRow { flags: 0x400, ..Default::default() }),
        ]);
        // The item slot row that lets gear keep its slots.
        let mut data = ItemData::from_rows(&rows, types, HashMap::new(), HashMap::new(), HashMap::from([(0, 0)]));
        data.salvage_exceptions = HashMap::from([(CRATE, 1)]);
        let units = Rc::new(Units::new(Formulas::from_rows([])));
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
