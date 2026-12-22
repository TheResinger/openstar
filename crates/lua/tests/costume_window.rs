//! `Apollo.CostumeWindow`'s natives: which model each selects and what it wears (`spec/rules/costume-window.md`).

use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;

use openstar_lua::costume::{CostumeTables, DyeRampRow};
use openstar_lua::openstar_rules::Formulas;
use openstar_lua::openstar_ui::{CostumeData, CostumeItem, CostumeSource, Spin, UiFiles, UiResources, WindowId, WindowTree};
use openstar_lua::unit::UnitState;
use openstar_lua::{GameInfo, GameLib, Item2Row, ItemData, ItemKindRow, ItemLib, LuaRuntime, Units};

const PLAYER: u32 = 0x10;
const HAT: u32 = 12;

struct Files(&'static str);

impl UiFiles for Files {
    fn read(&self, path: &str) -> Option<Vec<u8>> {
        path.eq_ignore_ascii_case("UI/Test/Test.xml").then(|| self.0.as_bytes().to_vec())
    }
    fn list(&self, _dir: &str) -> Vec<String> {
        Vec::new()
    }
}

const FORMS: &str = r#"<Forms>
  <Form Class="Window" Name="Main" RAnchorPoint="1" BAnchorPoint="1">
    <Control Class="CostumeWindow" Name="Costume" RAnchorOffset="200" BAnchorOffset="300" Camera="Target"
             FallbackCamera="Portrait" Animated="1" DisableZoom="1">
      <Event Name="ModelLoaded" Function="OnModelLoaded"/>
    </Control>
    <Control Class="CostumeWindow" Name="Other" RAnchorOffset="20" BAnchorOffset="30" Camera="Paperdoll"/>
  </Form>
</Forms>"#;

struct Setup {
    rt: LuaRuntime,
    tree: Rc<RefCell<WindowTree>>,
    costume: WindowId,
    other: WindowId,
}

impl Setup {
    fn new() -> Setup {
        let row = Item2Row { id: HAT, item_type: 3, item_display: 503, color_set: 7, max_stack: 1, ..Item2Row::default() };
        let types = HashMap::from([(3, ItemKindRow { flags: 0x400, item_slot: 3, ..Default::default() })]);
        let data = ItemData::from_rows(&[row], types, HashMap::new(), HashMap::new(), HashMap::from([(3, 4)]));
        let ramp = |ramp_index| DyeRampRow { ramp_index, component_map: 1, ..DyeRampRow::default() };
        let tables = CostumeTables::new(HashMap::from([(2, ramp(5)), (3, ramp(6))]), HashMap::new());
        let units = Rc::new(Units::new(Formulas::from_rows([])).with_costume_tables(tables));
        units.insert(PLAYER, UnitState { kind: 20, level: 10, ..UnitState::default() });
        units.set_player(Some(PLAYER));
        let mut rt = LuaRuntime::new().unwrap();
        let tree = Rc::new(RefCell::new(WindowTree::new(&["DefaultStratum"])));
        let res = Rc::new(RefCell::new(UiResources::empty()));
        rt.attach_ui(Rc::clone(&tree), res, Rc::new(Files(FORMS)));
        rt.attach_units(units);
        rt.attach_items(Rc::new(data));
        rt.register(GameLib::new(Rc::new(GameInfo::default()))).unwrap();
        rt.register(ItemLib).unwrap();
        let script = br#"
            GameLib = require "GameLib"
            Item = require "Item"
            H = { nLoaded = 0 }
            function H:OnModelLoaded() self.nLoaded = self.nLoaded + 1 end
            W = Apollo.LoadForm(XmlDoc.CreateFromFile("UI/Test/Test.xml"), "Main", nil, H)
            C, O = W:FindChild("Costume"), W:FindChild("Other")
            Hat = Item.GetDataFromId(12)
        "#;
        rt.exec("Test", "t.lua", script).unwrap();
        let root = tree.borrow().roots()[0];
        let find = |name| tree.borrow().find_child(root, name).unwrap();
        let (costume, other) = (find("Costume"), find("Other"));
        Setup { rt, tree, costume, other }
    }

    fn run(&self, src: &str) {
        self.rt.exec("Test", "t.lua", src.as_bytes()).unwrap();
    }

    fn data(&self, id: WindowId) -> CostumeData {
        self.tree.borrow().get(id).unwrap().costume.clone().unwrap()
    }
}

#[test]
fn the_form_names_the_cameras() {
    let s = Setup::new();
    let c = s.data(s.costume);
    assert_eq!((c.camera, c.fallback_camera), (2, Some(1)));
    assert!(c.animated && c.can_rotate && !c.can_zoom);
    assert!(!s.data(s.other).animated);
    s.run("C:SetCamera('Paperdoll') C:SetCamera('Nowhere') C:SetAnimated(false)");
    let c = s.data(s.costume);
    assert_eq!((c.camera, c.animated), (5, false), "an unknown camera changes nothing");
}

#[test]
fn each_native_selects_its_model() {
    let s = Setup::new();
    let source = |src: &str| {
        s.run(src);
        s.data(s.costume).look.source
    };
    assert_eq!(source(""), CostumeSource::None);
    assert_eq!(source("C:SetCostume(GameLib.GetPlayerUnit())"), CostumeSource::Unit(PLAYER));
    assert_eq!(source("C:SetCostumeToCreatureId(62426)"), CostumeSource::Creature(62426));
    assert_eq!(source("C:SetCostumeToRaceGender(1, 0)"), CostumeSource::Figure { race: 1, sex: 0 });
    assert_eq!(source("C:SetCostume(nil)"), CostumeSource::None);
}

#[test]
fn items_dyes_and_attachments_go_by_slot() {
    let s = Setup::new();
    s.run("C:SetCostume(GameLib.GetPlayerUnit(), true) C:SetItem(Hat) C:RemoveItem(1) C:SetAttachment(65, 6976)");
    let c = s.data(s.costume);
    assert!(c.sheathed);
    let item = |display, color_set, dye| Some(CostumeItem { display, color_set, dye });
    assert_eq!(c.look.items.into_iter().collect::<Vec<_>>(), [(1, None), (3, item(503, 7, 0)), (65, item(6976, 0, 0))]);
    // Ramp ids become the packed word of their ramp indices.
    s.run("C:SetItemDye(Hat, 2, 0, 3) C:SetAttachment(65, 0) C:SetAttachment(66) C:SetSheathed(false)");
    let c = s.data(s.costume);
    assert!(!c.sheathed);
    let dyed = [(1, None), (3, item(503, 7, 0x8000_0000 | 6 << 20 | 5))];
    assert_eq!(c.look.items.into_iter().collect::<Vec<_>>(), dyed);
    // So do a table's items.
    s.run("C:SetItem(Hat) C:SetItemDye({ Hat }, 2, -1, 3)");
    assert_eq!(s.data(s.costume).look.items.into_iter().collect::<Vec<_>>(), dyed);
    // Another window takes the whole look over.
    s.run("assert(O:SetCostumeFromCostumeWindow(C)) assert(not O:SetCostumeFromCostumeWindow(W))");
    assert_eq!(s.data(s.other).look, s.data(s.costume).look);
}

#[test]
fn the_zoom_is_the_scripts_to_set() {
    let s = Setup::new();
    s.run("C:SetZoom(0.5)");
    assert_eq!(s.data(s.costume).zoom, 0.5);
    s.run("C:ResetZoom()");
    assert_eq!(s.data(s.costume).zoom, 0.0);
}

#[test]
fn spin_and_sequence() {
    let s = Setup::new();
    s.run("C:SetModelSequence(150) C:SetSpin(30.9)");
    let c = s.data(s.costume);
    assert_eq!((c.sequence, c.turn, c.spin), (Some(150), 30f32.to_radians(), None));
    s.run("C:ResetSpin() C:ToggleLeftSpin(true)");
    let c = s.data(s.costume);
    assert_eq!((c.turn, c.spin), (0.0, Some((Spin::Left, 99.0))));
    s.run("C:ToggleLeftSpin(false)");
    assert_eq!(s.data(s.costume).spin, None);
    s.run("C:ToggleRightSpin(1)");
    assert_eq!(s.data(s.costume).spin, Some((Spin::Right, 0.3)));
    s.run("C:PlayTalkSequence()");
    assert_eq!(s.data(s.costume).sequence, Some(278));
    s.run("C:StopTalkSequence()");
    assert_eq!(s.data(s.costume).sequence, None);
}

#[test]
fn a_shown_model_raises_model_loaded() {
    let s = Setup::new();
    s.run("C:SetCostumeToCreatureId(7)");
    let generation = s.data(s.costume).generation;
    s.tree.borrow_mut().model_loaded(s.costume, generation);
    s.rt.dispatch_ui_events();
    s.run("assert(H.nLoaded == 1)");
}
