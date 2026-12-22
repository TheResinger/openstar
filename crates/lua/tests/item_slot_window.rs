//! `Apollo.ItemSlotWindow` over the player's equipped items (`spec/rules/item-slot-window.md`): its item, natives,
//! tooltip, clicks, drags and drops.

use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;

use openstar_lua::openstar_rules::Formulas;
use openstar_lua::openstar_ui::{MouseButton, UiFiles, UiResources, WindowId, WindowTree};
use openstar_lua::openstar_wire::{AnyMessage, ItemAdd, ItemLocation, ItemMove, ItemMoveRequest, ItemRecord};
use openstar_lua::unit::{ClientRequest, UnitState};
use openstar_lua::{GameInfo, GameLib, Item2Row, ItemData, ItemKindRow, LuaRuntime, Units};

/// Gear for equipped slot 2.
const HELMET: u32 = 2;

struct Files;

impl UiFiles for Files {
    fn read(&self, path: &str) -> Option<Vec<u8>> {
        path.eq_ignore_ascii_case("UI/Test/Test.xml").then(|| FORMS.as_bytes().to_vec())
    }
    fn list(&self, _dir: &str) -> Vec<String> {
        Vec::new()
    }
}

/// The head slot at x 0 to 48, the chest's at 50 to 98.
const FORMS: &str = r#"<Forms>
  <Form Class="Window" Name="Main" LAnchorPoint="0" TAnchorPoint="0" RAnchorPoint="1" BAnchorPoint="1">
    <Control Class="ItemSlotWindow" Name="Head" RAnchorOffset="48" BAnchorOffset="48" EquipmentSlot="2" WhenEmpty="Hat">
      <Event Name="GenerateTooltip" Function="OnTooltip"/>
    </Control>
    <Control Class="ItemSlotWindow" Name="Chest" LAnchorOffset="50" RAnchorOffset="98" BAnchorOffset="48"/>
    <Control Class="BagWindow" Name="Bag" TAnchorOffset="100" RAnchorOffset="200" BAnchorOffset="200" SquareSize="20"/>
  </Form>
</Forms>"#;

const SCRIPT: &[u8] = br#"
    Log = {}
    local function log(s) Log[#Log + 1] = s end
    local function id(item) return item and item:GetInventoryId() or "nil" end
    H = {}
    function H:OnTooltip(wndHandler, wndControl, eType, item)
        log("tip " .. eType .. (eType == 3 and " " .. id(item) or ""))
    end
    for _, name in ipairs({"ItemLink", "ShowItemInDressingRoom", "ToggleItemContextMenu", "CraftingModItem"}) do
        H[name] = function(self, item) log(name .. " " .. id(item)) end
        Apollo.RegisterEventHandler(name, name, H)
    end
    W = Apollo.LoadForm(XmlDoc.CreateFromFile("UI/Test/Test.xml"), "Main", nil, H)
    Head, Chest = W:FindChild("Head"), W:FindChild("Chest")
"#;

struct Setup {
    rt: LuaRuntime,
    units: Rc<Units>,
    tree: Rc<RefCell<WindowTree>>,
    head: WindowId,
}

impl Setup {
    fn new() -> Setup {
        let row = Item2Row { id: HELMET, item_type: 11, equipped_slot_flags: 4, ..Item2Row::default() };
        let types = HashMap::from([(11, ItemKindRow { flags: 0x400, ..Default::default() })]);
        let data = ItemData::from_rows(&[row], types, HashMap::new(), HashMap::new(), HashMap::from([(0, 0)]));
        let units = Rc::new(Units::new(Formulas::from_rows([])));
        units.insert(1, UnitState { kind: 20, level: 10, ..UnitState::default() });
        units.set_player(Some(1));
        let mut rt = LuaRuntime::new().unwrap();
        let tree = Rc::new(RefCell::new(WindowTree::new(&["Top", "DefaultStratum"])));
        rt.attach_ui(Rc::clone(&tree), Rc::new(RefCell::new(UiResources::empty())), Rc::new(Files));
        rt.attach_units(Rc::clone(&units));
        rt.attach_items(Rc::new(data));
        rt.register(GameLib::new(Rc::new(GameInfo::default()))).unwrap();
        tree.borrow_mut().set_screen_size(800.0, 600.0);
        rt.exec("Test", "t.lua", SCRIPT).unwrap();
        // As drawing does.
        tree.borrow_mut().layout(&UiResources::empty());
        let head = {
            let t = tree.borrow();
            t.find_child(t.roots()[0], "Head").unwrap()
        };
        let s = Setup { rt, units, tree, head };
        s.frame();
        s
    }

    fn add(&self, guid: u64, location: u16, slot: u32) {
        let location = ItemLocation { location, slot };
        let item = ItemRecord { item_guid: guid, item_id: HELMET, location, stack_count: 1, ..ItemRecord::default() };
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
        match self.rt.eval("t", src).unwrap().front() {
            Some(mlua::Value::String(s)) => s.to_string_lossy(),
            Some(mlua::Value::Integer(n)) => n.to_string(),
            _ => "nil".into(),
        }
    }

    fn log(&self) -> String {
        self.eval("local l = Log Log = {} return table.concat(l, '|')")
    }

    /// The item the head slot shows.
    fn shown(&self) -> Option<u64> {
        let tree = self.tree.borrow();
        tree.get(self.head).unwrap().item_slot.as_ref().unwrap().cell.item.as_ref().map(|i| i.guid)
    }

    fn mouse_to(&self, x: f32, y: f32) {
        self.tree.borrow_mut().mouse_move(x, y);
        self.frame();
    }

    fn button(&self, button: MouseButton, down: bool, keys: u32) {
        self.tree.borrow_mut().set_meta_keys(keys);
        self.tree.borrow_mut().mouse_button(button, down);
        self.frame();
    }

    fn click(&self, button: MouseButton, keys: u32) {
        self.button(button, true, keys);
        self.button(button, false, keys);
    }
}

fn moved(from: (u16, u32), to: (u16, u32)) -> ClientRequest {
    let at = |(location, slot)| ItemLocation { location, slot };
    ClientRequest::ItemMove(ItemMoveRequest { source: at(from), destination: at(to) })
}

#[test]
fn it_follows_the_equipped_item() {
    let s = Setup::new();
    assert_eq!((s.shown(), s.eval("return Head:GetItem()")), (None, "nil".into()));
    s.add(7, 0, 2);
    assert_eq!(s.shown(), Some(7));
    assert_eq!(s.eval("return Head:GetItem():GetInventoryId()"), "2");
    assert_eq!(s.eval("return Chest:GetItem()"), "nil");
    s.units.apply(&AnyMessage::ItemMove(ItemMove { item_guid: 7, inventory_id: 0x103 }));
    s.frame();
    assert_eq!(s.shown(), None);
}

#[test]
fn natives() {
    let s = Setup::new();
    assert_eq!(s.eval("Head:SetContentId(5) return Head:GetSprWhenEmpty()"), "Hat");
    assert_eq!(s.eval("return Chest:GetSprWhenEmpty()"), "nil");
}

#[test]
fn every_move_makes_the_tooltip() {
    let s = Setup::new();
    s.mouse_to(10.0, 10.0);
    // With no tooltip set, the event any window gets follows.
    assert_eq!(s.log(), "tip 3 nil|tip 0");
    s.add(7, 0, 2);
    s.eval("Head:SetTooltip('hat')");
    s.mouse_to(11.0, 10.0);
    s.mouse_to(12.0, 10.0);
    assert_eq!(s.log(), "tip 3 2|tip 3 2");
}

#[test]
fn clicks() {
    let s = Setup::new();
    s.add(7, 0, 2);
    s.add(8, 1, 0);
    s.mouse_to(10.0, 10.0);
    s.log();
    for keys in [1, 2, 4] {
        s.click(MouseButton::Right, keys);
    }
    assert_eq!(s.log(), "ItemLink 2|ShowItemInDressingRoom 2|ToggleItemContextMenu 2");
    // It cannot be crafted with, having no budget; Alt does not pick it up either.
    s.click(MouseButton::Left, 4);
    assert!(s.log().is_empty() && s.tree.borrow().drag().is_none());
    assert!(s.units.drain_requests().is_empty());
    s.click(MouseButton::Right, 0);
    assert_eq!(s.units.drain_requests(), [moved((0, 2), (1, 1))]);
}

#[test]
fn drags_out_and_in() {
    let s = Setup::new();
    s.add(7, 0, 2);
    s.mouse_to(10.0, 10.0);
    s.click(MouseButton::Left, 0);
    let drag = s.tree.borrow().drag().map(|d| (d.kind.clone(), d.data, d.source));
    assert_eq!(drag, Some(("DDBagItem".into(), 2, s.head)));
    // Not onto a slot it does not fit; the bag's second cell takes it.
    s.mouse_to(60.0, 10.0);
    s.button(MouseButton::Left, true, 0);
    s.button(MouseButton::Left, false, 0);
    assert!(s.units.drain_requests().is_empty());
    s.mouse_to(10.0, 10.0);
    s.click(MouseButton::Left, 0);
    let cell = {
        let t = s.tree.borrow();
        let bag = t.shown_bags()[0].0;
        let w = t.get(bag).unwrap();
        w.bag.as_ref().unwrap().cell_rect(1, w.client, (0.0, 0.0))
    };
    s.mouse_to(cell.left + 5.0, cell.top + 5.0);
    s.click(MouseButton::Left, 0);
    assert_eq!(s.units.drain_requests(), [moved((0, 2), (1, 1))]);

    // And from the bag onto the slot.
    s.units.apply(&AnyMessage::ItemMove(ItemMove { item_guid: 7, inventory_id: 0x101 }));
    s.frame();
    s.click(MouseButton::Left, 0);
    s.mouse_to(10.0, 10.0);
    s.click(MouseButton::Left, 0);
    assert_eq!(s.units.drain_requests(), [moved((1, 1), (0, 2))]);
}
