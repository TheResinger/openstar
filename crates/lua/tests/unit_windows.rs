//! `UnitCreated` / `UnitDestroyed` ([`Units`]'s registrations, removals and stealth), and the `WorldFixedWindow`s that
//! follow the units on the screen.

use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;

use openstar_lua::openstar_rules::Formulas;
use openstar_lua::openstar_wire::{
    AnyMessage, DestroyEventInfo, RegisterWorldUnit, TargetUnitChanged, UnitDestroy, UnitDestroyedByEvent, UnitStealth,
};
use openstar_lua::{
    CVar, CcEntry, ClientRequest, GameInfo, GameLib, LuaRuntime, Placing, ScreenPoint, UnitState, Units, WorldView,
};
use openstar_ui::{Rect, UiFiles, UiResources, WindowTree};

const FORMS: &str = r#"<Forms>
  <Form Class="WorldFixedWindow" Name="Plate" LAnchorPoint="SELF" TAnchorPoint="SELF" RAnchorPoint="SELF" BAnchorPoint="SELF"
        LAnchorOffset="-150" TAnchorOffset="-93" RAnchorOffset="150" BAnchorOffset="37" RelativeToClient="1" UseMountUnit="1">
    <Event Name="WorldLocationOnScreen" Function="OnScreen"/>
  </Form>
  <Form Class="WorldFixedWindow" Name="Marker" AutoDestroyWithUnit="1"/>
  <Form Class="WorldFixedWindow" Name="Mixed" LAnchorPoint="SELF" TAnchorPoint="0" RAnchorPoint="1" BAnchorPoint="1"
        LAnchorOffset="-200" TAnchorOffset="-75" RAnchorOffset="200" BAnchorOffset="75" RelativeToClient="1">
    <Control Class="Window" Name="Name" LAnchorPoint="0" TAnchorPoint="0" RAnchorPoint="1" BAnchorPoint="0" BAnchorOffset="20"/>
  </Form>
  <Form Class="Window" Name="Plain"/>
</Forms>"#;

struct Files;

impl UiFiles for Files {
    fn read(&self, path: &str) -> Option<Vec<u8>> {
        path.eq_ignore_ascii_case("UI/Test/Test.xml").then(|| FORMS.as_bytes().to_vec())
    }
    fn list(&self, _dir: &str) -> Vec<String> {
        Vec::new()
    }
}

/// A camera that shows the world's x and y as pixels and its z as the depth, on a 1000 by 800 screen; `points` are
/// the attachment points of the drawn units.
#[derive(Default)]
struct View {
    points: HashMap<(u32, u32), [f32; 3]>,
}

impl WorldView for View {
    fn attachment(&self, unit: u32, id: u32) -> Option<[f32; 3]> {
        self.points.get(&(unit, id)).copied()
    }
    fn project(&self, [x, y, z]: [f32; 3]) -> ScreenPoint {
        let on_screen = z >= 0.0 && (0.0..=1000.0).contains(&x) && (0.0..=800.0).contains(&y);
        ScreenPoint { x, y, depth: z, on_screen }
    }
}

struct Game {
    rt: LuaRuntime,
    units: Rc<Units>,
    tree: Rc<RefCell<WindowTree>>,
}

/// The player is unit 1; `Log` gets a line per unit event.
fn game() -> Game {
    let units = Rc::new(Units::new(Formulas::from_rows([])));
    units.insert(1, UnitState { kind: 20, name: "Ana".into(), ..Default::default() });
    units.set_player(Some(1));
    let mut rt = LuaRuntime::new().unwrap();
    let tree = Rc::new(RefCell::new(WindowTree::new(&["DefaultStratum", "InWorldHudStratum"])));
    tree.borrow_mut().set_screen_size(1000.0, 800.0);
    rt.attach_ui(Rc::clone(&tree), Rc::new(RefCell::new(UiResources::empty())), Rc::new(Files));
    rt.attach_units(Rc::clone(&units));
    rt.register(GameLib::new(Rc::new(GameInfo::default()))).unwrap();
    rt.exec(
        "Test",
        "t.lua",
        br#"
        GameLib = require 'GameLib'
        Log = {}
        H = {}
        function H:OnCreated(u) Log[#Log + 1] = '+' .. tostring(u:GetId()) end
        function H:OnDestroyed(u) Log[#Log + 1] = '-' .. tostring(u:GetId()) .. ' ' .. tostring(u:GetName()) end
        function H:OnScreen(wndHandler, wndControl, bOnScreen)
            Log[#Log + 1] = wndHandler:GetName() .. (bOnScreen and ' on' or ' off')
        end
        Apollo.RegisterEventHandler('UnitCreated', 'OnCreated', H)
        Apollo.RegisterEventHandler('UnitDestroyed', 'OnDestroyed', H)
        function Plate(strForm) return Apollo.LoadForm('UI/Test/Test.xml', strForm, 'InWorldHudStratum', H) end
        "#,
    )
    .unwrap();
    Game { rt, units, tree }
}

impl Game {
    fn eval(&self, code: &str) -> String {
        self.rt.eval("t", code).unwrap().iter().map(|v| format!("{v:?}")).collect::<Vec<_>>().join(" ")
    }

    /// Fires what is queued and returns the lines it logged.
    fn log(&self) -> String {
        self.rt.fire_unit_events();
        self.rt.dispatch_ui_events();
        let out = self.rt.eval("t", "local s = table.concat(Log, ', ') Log = {} return s").unwrap();
        out[0].as_string().unwrap().to_string_lossy()
    }

    fn register(&self, unit_id: u32) {
        self.units.apply(&AnyMessage::RegisterWorldUnit(RegisterWorldUnit { unit_id, ..Default::default() }));
    }

    fn stealth(&self, unit_id: u32, stealthed: bool) {
        self.units.apply(&AnyMessage::UnitStealth(UnitStealth { unit_id, stealthed }));
    }

    /// A unit hostile to the player: it is fighting them.
    fn hostile(&self, id: u32, name: &str) {
        let aggro = [(1, 10)].into_iter().collect();
        self.units.insert(id, UnitState { kind: 10, name: name.into(), aggro, ..Default::default() });
    }

    fn rect(&self, form: &str) -> Rect {
        let mut tree = self.tree.borrow_mut();
        let id = tree.roots().into_iter().find(|r| tree.get(*r).unwrap().name == form).unwrap();
        tree.rect(id, &UiResources::empty())
    }
}

#[test]
fn units_come_and_go() {
    let g = game();
    g.register(5);
    assert_eq!(g.log(), "+5");
    // An id already in the world: the client drops the message, and so there is no event.
    g.register(5);
    assert_eq!(g.log(), "");
    // The handlers still read the unit that goes, and it is gone after them.
    g.units.update(5, |u| u.name = "Bob".into());
    g.units.apply(&AnyMessage::UnitDestroy(UnitDestroy { unit_id: 5, ..Default::default() }));
    assert!(g.units.get(5).is_none());
    assert_eq!(g.log(), "-5 Bob");
    assert!(g.units.get(5).is_none());
    // One the client does not know.
    g.units.apply(&AnyMessage::UnitDestroy(UnitDestroy { unit_id: 5, ..Default::default() }));
    assert_eq!(g.log(), "");
}

#[test]
fn an_id_used_again_before_the_events_fire_keeps_the_new_unit() {
    let g = game();
    g.register(5);
    g.units.update(5, |u| u.name = "Old".into());
    g.units.apply(&AnyMessage::UnitDestroy(UnitDestroy { unit_id: 5, ..Default::default() }));
    g.register(5);
    g.units.update(5, |u| u.name = "New".into());
    assert_eq!(g.log(), "+5, -5 Old, +5");
    assert_eq!(g.units.get(5).unwrap().name, "New");
}

#[test]
fn a_looted_unit_is_announced_twice() {
    let g = game();
    g.register(5);
    g.units.update(5, |u| u.name = "Coins".into());
    g.log();
    let info = DestroyEventInfo { removed_unit_id: 5, ..Default::default() };
    g.units.apply(&AnyMessage::UnitDestroyedByEvent(UnitDestroyedByEvent { info, ..Default::default() }));
    assert_eq!(g.log(), "-5 Coins, -5 Coins");
    assert!(g.units.get(5).is_none());
}

#[test]
fn a_world_change_destroys_every_unit_and_a_reload_announces_them() {
    let g = game();
    g.register(5);
    g.register(3);
    g.log();
    g.units.announce_units();
    assert_eq!(g.log(), "+1, +3, +5");
    g.units.update(3, |u| u.name = "C".into());
    g.units.update(5, |u| u.name = "E".into());
    g.units.clear();
    assert_eq!(g.log(), "-1 Ana, -3 C, -5 E");
    assert!(g.units.is_empty());
}

#[test]
fn stealth_hides_hostile_units() {
    let g = game();
    g.hostile(5, "Rat");
    g.units.insert(6, UnitState { kind: 10, name: "Pal".into(), ..Default::default() });
    g.stealth(5, true);
    g.stealth(5, true);
    assert_eq!(g.log(), "-5 Rat");
    // It is still in the world.
    assert!(g.units.get(5).unwrap().stealthed);
    g.stealth(5, false);
    assert_eq!(g.log(), "+5");
    // One that is not hostile stays, and is announced again when it comes out.
    g.stealth(6, true);
    assert_eq!(g.log(), "");
    g.stealth(6, false);
    assert_eq!(g.log(), "+6");
    // The player's own.
    g.stealth(1, true);
    g.stealth(1, false);
    assert_eq!(g.log(), "");
}

#[test]
fn a_hostile_target_going_into_stealth_is_let_go() {
    let g = game();
    g.hostile(5, "Rat");
    g.units.target_unit(5);
    g.units.drain_requests();
    g.log();
    g.stealth(5, true);
    assert_eq!(g.units.player_target(), 0);
    assert_eq!(g.units.drain_requests(), vec![ClientRequest::Target(TargetUnitChanged { target_unit_id: 0 })]);
    assert_eq!(g.log(), "-5 Rat");
    // A hostile one stays hidden when targeted; another in stealth is shown.
    g.units.target_unit(5);
    assert_eq!(g.log(), "");
    g.units.insert(6, UnitState { kind: 10, name: "Pal".into(), stealthed: true, ..Default::default() });
    g.units.target_unit(6);
    assert_eq!(g.log(), "-5 Rat, +6");
}

#[test]
fn a_window_follows_its_unit() {
    let g = game();
    g.units.insert(5, UnitState::default());
    g.units.set_unit_positions([(5, [500.0, 400.0, 0.5])].into_iter());
    g.rt.exec("Test", "w.lua", b"W = Plate('Plate') W:SetUnit(GameLib.GetUnitById(5), 1)").unwrap();
    assert_eq!(g.eval("return W:IsOnScreen(), W:IsOccluded(), W:GetUnit():GetId()"), "Boolean(false) Boolean(false) Integer(5)");
    // No model yet: at the unit's feet.
    let mut view = View::default();
    g.rt.place_world_windows(&view, Placing::New);
    assert_eq!(g.rect("Plate"), Rect::new(350.0, 307.0, 650.0, 437.0));
    assert_eq!(g.log(), "Plate on");
    assert_eq!(g.eval("return W:IsOnScreen()"), "Boolean(true)");
    // At its NAME point once it is drawn. A window placed already waits for the frame's placing.
    view.points.insert((5, 1), [500.0, 200.0, 0.5]);
    g.rt.place_world_windows(&view, Placing::New);
    assert_eq!(g.rect("Plate").top, 307.0);
    g.rt.place_world_windows(&view, Placing::All);
    assert_eq!(g.rect("Plate"), Rect::new(350.0, 107.0, 650.0, 237.0));
    assert_eq!(g.log(), "");
    // Off the side, and behind the camera.
    view.points.insert((5, 1), [-20.0, 200.0, 0.5]);
    g.rt.place_world_windows(&view, Placing::All);
    assert_eq!(g.log(), "Plate off");
    assert_eq!(g.eval("return W:IsOnScreen()"), "Boolean(false)");
    view.points.insert((5, 1), [500.0, 200.0, 0.5]);
    g.rt.place_world_windows(&view, Placing::All);
    view.points.insert((5, 1), [500.0, 200.0, -0.5]);
    g.rt.place_world_windows(&view, Placing::All);
    assert_eq!(g.log(), "Plate on, Plate off");
    // The unit goes: nowhere, and the window stays.
    g.units.remove(5);
    g.rt.place_world_windows(&view, Placing::All);
    assert_eq!(g.eval("return W:IsValid(), W:IsOnScreen(), W:GetUnit()"), "Boolean(true) Boolean(false) Nil");
}

#[test]
fn small_steps_wait_for_the_threshold() {
    let g = game();
    g.units.insert(5, UnitState::default());
    g.rt.exec("Test", "w.lua", b"W = Plate('Plate') W:SetUnit(GameLib.GetUnitById(5))").unwrap();
    let mut view = View::default();
    let mut at = |x: f32| {
        view.points.insert((5, 1), [x, 200.0, 0.5]);
        g.rt.place_world_windows(&view, Placing::All);
        g.rect("Plate").left + 150.0
    };
    // `ui.smoothNameplatePositions` on with `ui.smoothNameplateThresh` 1: less than a pixel does not move it.
    assert_eq!((at(500.0), at(500.5), at(501.0)), (500.0, 500.0, 501.0));
    g.rt.set_console_variable("ui.smoothNameplatePositions", CVar::Bool(false));
    assert_eq!(at(501.5), 501.5);
}

#[test]
fn a_rider_s_window_hangs_from_the_mount() {
    let g = game();
    g.units.insert(5, UnitState { riding: (7, 0, 0), ..Default::default() });
    g.units.insert(7, UnitState { kind: 7, ..Default::default() });
    g.rt.exec("Test", "w.lua", b"W = Plate('Plate') W:SetUnit(GameLib.GetUnitById(5))").unwrap();
    let mut view = View::default();
    view.points.insert((5, 1), [100.0, 100.0, 0.5]);
    view.points.insert((7, 1), [300.0, 100.0, 0.5]);
    g.rt.place_world_windows(&view, Placing::All);
    assert_eq!(g.rect("Plate").left, 150.0);
    g.units.update(7, |u| u.dead = true);
    g.rt.place_world_windows(&view, Placing::All);
    assert_eq!(g.rect("Plate").left, -50.0);
}

#[test]
fn a_blind_player_sees_where_the_unit_was() {
    let g = game();
    g.units.insert(5, UnitState::default());
    g.rt.exec("Test", "w.lua", b"W = Plate('Plate') W:SetUnit(GameLib.GetUnitById(5))").unwrap();
    let mut view = View::default();
    view.points.insert((5, 1), [500.0, 200.0, 0.5]);
    g.rt.place_world_windows(&view, Placing::All);
    g.units.update(1, |u| u.cc = vec![CcEntry { state: 15, instance_id: 1, casting_id: 1 }]);
    view.points.insert((5, 1), [700.0, 200.0, 0.5]);
    g.rt.place_world_windows(&view, Placing::All);
    assert_eq!(g.rect("Plate").left, 350.0);
    g.units.update(1, |u| u.cc.clear());
    g.rt.place_world_windows(&view, Placing::All);
    assert_eq!(g.rect("Plate").left, 550.0);
}

#[test]
fn nearer_windows_draw_over_farther_ones() {
    let g = game();
    for id in [5, 6, 7] {
        g.units.insert(id, UnitState::default());
    }
    g.rt.exec(
        "Test",
        "w.lua",
        b"W = {} for id = 5, 7 do W[id] = Plate('Plate') W[id]:SetName('P' .. id) W[id]:SetUnit(GameLib.GetUnitById(id)) end",
    )
    .unwrap();
    g.units.set_unit_positions([(5, [1.0, 1.0, 0.2]), (6, [1.0, 1.0, 0.9]), (7, [1.0, 1.0, 0.5])].into_iter());
    g.rt.place_world_windows(&View::default(), Placing::All);
    let tree = g.tree.borrow();
    let names: Vec<String> = tree.roots().iter().map(|r| tree.get(*r).unwrap().name.clone()).collect();
    assert_eq!(names, ["P6", "P7", "P5"]);
}

#[test]
fn a_window_goes_with_its_unit_when_the_form_says_so() {
    let g = game();
    g.units.insert(5, UnitState::default());
    g.rt.exec("Test", "w.lua", b"W = Plate('Marker') W:SetUnit(GameLib.GetUnitById(5), 8)").unwrap();
    g.rt.place_world_windows(&View::default(), Placing::All);
    assert_eq!(g.eval("return W:IsValid()"), "Boolean(true)");
    g.units.remove(5);
    g.rt.place_world_windows(&View::default(), Placing::All);
    assert_eq!(g.eval("return W:IsValid()"), "Boolean(false)");
}

/// As TwinkiePlates makes its nameplates: what is in one is arranged before it has a place, and only one edge says `SELF`.
#[test]
fn a_window_anchored_to_itself_has_its_size_before_it_is_placed() {
    let g = game();
    g.units.insert(5, UnitState::default());
    g.units.set_unit_positions([(5, [500.0, 400.0, 0.5])].into_iter());
    g.rt.exec("Test", "w.lua", b"W = Plate('Mixed') W:SetUnit(GameLib.GetUnitById(5), 1) N = W:FindChild('Name')").unwrap();
    assert_eq!(g.eval("return W:GetWidth(), W:GetHeight()"), "Integer(400) Integer(150)");
    g.eval("W:ArrangeChildrenVert(1)");
    assert_eq!(g.eval("return select(2, N:GetPos())"), "Integer(65)");
    g.rt.place_world_windows(&View::default(), Placing::All);
    assert_eq!(g.eval("return W:GetPos()"), "Integer(300) Integer(325)");
    assert_eq!(g.eval("return select(2, N:GetPos())"), "Integer(65)");
}

#[test]
fn set_nowhere_lets_the_unit_go() {
    let g = game();
    g.units.insert(5, UnitState::default());
    g.units.set_unit_positions([(5, [500.0, 400.0, 0.5])].into_iter());
    g.rt.exec("Test", "w.lua", b"W = Plate('Plate') W:SetUnit(GameLib.GetUnitById(5)) P = Plate('Plain')").unwrap();
    g.rt.place_world_windows(&View::default(), Placing::All);
    assert_eq!(g.eval("return W:IsOnScreen()"), "Boolean(true)");
    assert_eq!(g.eval("W:SetNowhere() return W:IsOnScreen(), W:GetUnit()"), "Boolean(false) Nil");
    // Another class has none of these.
    assert_eq!(g.eval("return P:IsOnScreen(), P:GetUnit()"), "Nil Nil");
}

#[test]
fn unit_getters_the_nameplates_read() {
    let g = game();
    g.units.insert(5, UnitState::default());
    g.units.set_unit_positions([(5, [1.5, -2.5, 3.5])].into_iter());
    let read = |code: &str| g.eval(&format!("local u = GameLib.GetUnitById(5) {code}"));
    assert_eq!(read("local p = u:GetPosition() return p.x, p.y, p.z"), "Number(1.5) Number(-2.5) Number(3.5)");
    assert_eq!(read("return next(u:GetActivationState()), u:ShouldShowNamePlate()"), "Nil Boolean(true)");
    assert_eq!(read("return u:IsVisibleOnCurrentZoneMinimap(), u:GetMiniMapMarkers()[1]"), "Boolean(true) String(\"Neutral\")");
    // A unit with no affiliation, whose width Nameplates asks for all the same.
    assert_eq!(read("return Apollo.GetTextWidth('Nameplates', u:GetAffiliationName()) == 0"), "Boolean(true)");
    // Creature2.uiFlags 0x20, HideNameplate, of a unit with a creature record.
    g.units.update(5, |u| u.ui_flags = 0x20);
    assert_eq!(read("return u:ShouldShowNamePlate()"), "Boolean(true)");
    g.units.update(5, |u| u.creature_id = 9);
    assert_eq!(read("return u:ShouldShowNamePlate()"), "Boolean(false)");
}

/// The host's pixels become the UI's units, by which the window is laid out.
#[test]
fn a_scaled_ui_has_its_windows_over_their_units() {
    let g = game();
    g.tree.borrow_mut().set_display(openstar_ui::DisplaySize::of((1000.0, 800.0), 1.0));
    g.units.insert(7, UnitState { name: "Bo".into(), ..Default::default() });
    g.rt.eval("t", "local w = Plate('Plate') w:SetUnit(GameLib.GetUnitById(7), 1)").unwrap();
    let view = View { points: HashMap::from([((7, 1), [500.0, 400.0, 0.5])]) };
    g.rt.place_world_windows(&view, Placing::All);
    let tree = g.tree.borrow();
    let scale = tree.display().scale;
    let [x, y, _] = tree.all_windows().into_iter().find_map(|id| tree.get(id)?.world_anchor).unwrap();
    assert!(scale < 0.75 && (x * scale - 500.0).abs() < 0.01 && (y * scale - 400.0).abs() < 0.01, "{x} {y} {scale}");
    assert!((x - tree.screen().width() / 2.0).abs() < 1.0 && (y - tree.screen().height() / 2.0).abs() < 1.0);
}

#[test]
fn places_of_the_world_are_found_on_the_screen() {
    let g = game();
    let point = "local p = GameLib.WorldLocToScreenPoint(Vector3.New(0.5, 0, 0.25)) return p.x, p.y, p.z";
    assert_eq!(g.eval("return select('#', GameLib.WorldLocToScreenPoint(Vector3.New(0, 0, 0)))"), "Integer(0)");
    // A camera at the origin that looks along z, everything as far as it is.
    struct Straight;
    impl WorldView for Straight {
        fn attachment(&self, _: u32, _: u32) -> Option<[f32; 3]> {
            None
        }
        fn project(&self, at: [f32; 3]) -> ScreenPoint {
            self.camera().unwrap().project(at)
        }
        fn camera(&self) -> Option<openstar_lua::ScreenCamera> {
            let row = |i: usize| std::array::from_fn(|j| f32::from(i == j));
            Some(openstar_lua::ScreenCamera { view_proj: std::array::from_fn(row), size: (1000.0, 800.0) })
        }
    }
    g.rt.place_world_windows(&Straight, Placing::All);
    assert_eq!(g.eval(point), "Integer(750) Integer(400) Number(0.25)");
    // The player's unit, where it stands; and out of sight behind the camera.
    let at = "local t = GameLib.GetUnitScreenPosition(GameLib.GetPlayerUnit()) return t.nX, t.nY, t.bOnScreen";
    g.units.set_player_position([-0.5, 0.5, 0.0]);
    assert_eq!(g.eval(at), "Integer(250) Integer(200) Boolean(true)");
    g.units.set_player_position([0.0, 0.0, -1.0]);
    assert_eq!(g.eval(at), "Integer(500) Integer(400) Boolean(false)");
}
