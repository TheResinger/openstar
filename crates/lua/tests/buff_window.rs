//! `Apollo.BuffContainerWindow` over a unit's buffs (`spec/rules/buff-windows.md`): the icons it has, their tooltips and
//! the right click that asks for one to end; and `Apollo.ProgressBar`'s natives (`spec/rules/progress-bar.md`).

use std::cell::RefCell;
use std::rc::Rc;

use openstar_lua::openstar_rules::{EffectTiming, EffectTimings, Formulas, SpellCast, SpellCasts};
use openstar_lua::openstar_ui::{MouseButton, UiFiles, UiResources, WindowId, WindowTree};
use openstar_lua::openstar_wire::{
    AnyMessage, CancelBuff, SpellEffectInfo, SpellGo, SpellStart, SpellTargetInfo, SpellTargetsRemoved,
};
use openstar_lua::unit::{ClientRequest, UnitState};
use openstar_lua::{GameInfo, GameLib, LuaRuntime, Units};

const PLAYER: u32 = 1;
/// A dispellable buff, one that cannot be dispelled, a debuff, and a buff of no dispel class.
const SHIELD: u32 = 100;
const BLESSING: u32 = 101;
const POISON: u32 = 200;
const PLAIN: u32 = 300;
const EFFECT: u32 = 1000;

struct Files;

impl UiFiles for Files {
    fn read(&self, path: &str) -> Option<Vec<u8>> {
        path.eq_ignore_ascii_case("UI/Test/Test.xml").then(|| FORMS.as_bytes().to_vec())
    }
    fn list(&self, _dir: &str) -> Vec<String> {
        Vec::new()
    }
}

/// The target frame's bar of good effects: it names no side, only dispel classes.
const FORMS: &str = r#"<Forms>
  <Form Class="Window" Name="Main" LAnchorPoint="0" TAnchorPoint="0" RAnchorPoint="1" BAnchorPoint="1">
    <Control Class="BuffContainerWindow" Name="Buffs" RAnchorOffset="200" BAnchorOffset="30" IgnoreMouse="1"
        BeneficialBuffs="0" HarmfulBuffs="0" BuffDispellable="1" BuffNonDispellable="1" ShowBuffTypeBorder="1"
        BuffOverlaySprite="Good">
      <Event Name="GenerateTooltip" Function="OnTooltip"/>
      <Event Name="BuffRemoved" Function="OnRemoved"/>
    </Control>
    <Control Class="ProgressBar" Name="Bar" TAnchorOffset="100" RAnchorOffset="100" BAnchorOffset="120"
        SetTextToProgress="1" UseValues="1"/>
  </Form>
</Forms>"#;

const SCRIPT: &[u8] = br#"
    GameLib = require "GameLib"
    Log = {}
    H = {}
    function H:OnTooltip(wndHandler, wndControl, eType, spl) Log[#Log + 1] = "tip " .. eType .. " " .. spl:GetId() end
    function H:OnRemoved() Log[#Log + 1] = "removed" end
    W = Apollo.LoadForm(XmlDoc.CreateFromFile("UI/Test/Test.xml"), "Main", nil, H)
    Bar = W:FindChild("Bar")
    W:FindChild("Buffs"):SetUnit(GameLib.GetPlayerUnit())
"#;

struct Setup {
    rt: LuaRuntime,
    units: Rc<Units>,
    tree: Rc<RefCell<WindowTree>>,
    buffs: WindowId,
}

impl Setup {
    fn new() -> Setup {
        let spell = |beneficial, spell_class| SpellCast { beneficial, spell_class, ..Default::default() };
        let spells = [(SHIELD, spell(true, 36)), (BLESSING, spell(true, 37)), (POISON, spell(false, 38)), (PLAIN, spell(true, 0))];
        let timing = EffectTiming { duration_ms: 90_000, ..Default::default() };
        let units = Rc::new(
            Units::new(Formulas::from_rows([]))
                .with_spells(SpellCasts::from_spells(spells))
                .with_effect_timings(EffectTimings::from_effects([(EFFECT, timing)])),
        );
        units.insert(PLAYER, UnitState { kind: 20, level: 10, ..UnitState::default() });
        units.set_player(Some(PLAYER));
        let mut rt = LuaRuntime::new().unwrap();
        let tree = Rc::new(RefCell::new(WindowTree::new(&["Top", "DefaultStratum"])));
        let res = Rc::new(RefCell::new(UiResources::empty()));
        rt.attach_ui(Rc::clone(&tree), Rc::clone(&res), Rc::new(Files));
        rt.attach_units(Rc::clone(&units));
        rt.register(GameLib::new(Rc::new(GameInfo::default()))).unwrap();
        tree.borrow_mut().set_screen_size(800.0, 600.0);
        cast(&units, 5, BLESSING);
        rt.exec("Test", "t.lua", SCRIPT).unwrap();
        let root = tree.borrow().roots()[0];
        let buffs = tree.borrow().find_child(root, "Buffs").unwrap();
        let s = Setup { rt, units, tree, buffs };
        s.frame();
        s
    }

    fn frame(&self) {
        self.rt.fire_unit_events();
        self.rt.update(0.016);
        self.rt.dispatch_ui_events();
        self.tree.borrow_mut().layout(&UiResources::empty());
    }

    fn eval(&self, src: &str) -> String {
        match self.rt.eval("t", src).unwrap().front() {
            Some(mlua::Value::String(s)) => s.to_string_lossy(),
            other => format!("{other:?}"),
        }
    }

    /// The icons' borders, times and counts.
    fn icons(&self) -> Vec<(String, String, bool)> {
        let tree = self.tree.borrow();
        tree.buff_icons(self.buffs).iter().map(|(_, b)| (b.buff_border.clone(), b.time.clone(), b.gone)).collect()
    }
}

fn cast(units: &Units, casting_id: u32, spell4_id: u32) {
    units.apply(&AnyMessage::SpellStart(SpellStart {
        casting_id,
        spell4_id,
        caster_unit_id: PLAYER,
        target_unit_id: PLAYER,
        ..Default::default()
    }));
    let effects = vec![SpellEffectInfo { spell4_effect_id: EFFECT, effect_instance_id: casting_id, ..Default::default() }];
    let target = SpellTargetInfo { unit_id: PLAYER, stack_count: 1, effects, ..Default::default() };
    units.apply(&AnyMessage::SpellGo(SpellGo { casting_id, targets: vec![target], ..Default::default() }));
}

#[test]
fn a_container_shows_the_buffs_it_asks_for() {
    let s = Setup::new();
    let one = ("Good".to_owned(), "1m".to_owned(), false);
    assert_eq!(s.icons(), [one.clone()], "the one there was at SetUnit");
    for (id, spell) in [(6, SHIELD), (7, POISON), (8, PLAIN)] {
        cast(&s.units, id, spell);
    }
    s.frame();
    assert_eq!(s.icons(), [one.clone(), one.clone()], "not the debuff, nor the one of no class");
    s.units.set_clock(60_000);
    s.frame();
    assert_eq!(s.icons()[0].1, "30s");
    // The mouse over the second, and a right click on it.
    s.tree.borrow_mut().mouse_move(45.0, 15.0);
    s.frame();
    assert_eq!(s.eval("return Log[#Log]"), "tip 4 100");
    for down in [true, false] {
        s.tree.borrow_mut().mouse_button(MouseButton::Right, down);
    }
    s.frame();
    assert_eq!(s.units.drain_requests(), [ClientRequest::CancelBuff(CancelBuff { casting_id: 6 })]);
    // The first is of a class that the player cannot end.
    s.tree.borrow_mut().mouse_move(15.0, 15.0);
    for down in [true, false] {
        s.tree.borrow_mut().mouse_button(MouseButton::Right, down);
    }
    s.frame();
    assert!(s.units.drain_requests().is_empty());
    // The server ends it: its icon says so, closes up and goes.
    s.units.apply(&AnyMessage::SpellTargetsRemoved(SpellTargetsRemoved { casting_id: 6, unit_ids: vec![PLAYER] }));
    s.frame();
    assert_eq!(s.eval("return Log[#Log]"), "removed");
    assert!(s.icons()[1].2);
    s.tree.borrow_mut().advance(0.3);
    s.frame();
    assert_eq!(s.icons().len(), 1);
    s.eval("W:FindChild('Buffs'):SetUnit(nil)");
    assert!(s.icons().is_empty());
}

#[test]
fn a_progress_bar_goes_where_it_is_told_at_its_rate() {
    let s = Setup::new();
    let progress = || s.eval("return tostring(Bar:GetProgress())");
    s.eval("Bar:SetMax(2000) Bar:SetProgress(500) Bar:SetProgress(2000, 1000)");
    assert_eq!(progress(), "500", "GetProgress is what shows");
    s.tree.borrow_mut().advance(0.5);
    assert_eq!(progress(), "1000");
    assert_eq!(s.eval("return Bar:GetText()"), "2000 / 2000");
    assert_eq!(s.eval("Bar:SetStyleEx('EdgeGlow', true) return tostring(Bar:IsStyleExOn('EdgeGlow'))"), "true");
    s.eval("Bar:SetClipPoints({nX = 1, nY = 2}, {nX = 3, nY = 4}, {nX = 5, nY = 6}, {nX = 7, nY = 8})");
    assert_eq!(s.eval("local t = Bar:GetClipPoints() return t[1].nX .. ' ' .. t[4].nY"), "1 8");
    assert_eq!(s.eval("Bar:EnableGlow(false) return tostring(Bar:IsStyleExOn('EdgeGlow'))"), "false");
}
