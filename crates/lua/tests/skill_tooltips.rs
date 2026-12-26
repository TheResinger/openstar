//! What a skill's tooltip needs: the formatter over a cost line's arguments and the spell texts' values
//! (`spec/rules/text-formatter.md`), and the ability builder's AbilityItemWindow.

use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;

use openstar_lua::openstar_rules::formula::FormulaRow;
use openstar_lua::openstar_rules::spell::EffectDef;
use openstar_lua::openstar_rules::tooltip_data::{AoeRow, EffectRow, SpellExtra, TooltipData};
use openstar_lua::openstar_rules::{Formulas, SpellCast, SpellCasts};
use openstar_lua::openstar_wire::{
    AbilityBook, AbilityBookEntry, AnyMessage, ItemAdd, ItemLocation, ItemRecord, RegisterUnitKind20, RegisterUnitKindBody, RegisterWorldUnit,
};
use openstar_lua::ingame::install_ingame_globals;
use openstar_lua::{GameInfo, GameLib, LuaRuntime, LuaSpell, Units};
use openstar_ui::{UiFiles, UiResources, WindowTree};

const IMPALE: u32 = 500;
const TEXT: u32 = 9001;

struct Files(HashMap<String, String>);

impl UiFiles for Files {
    fn read(&self, path: &str) -> Option<Vec<u8>> {
        self.0.get(path).map(|s| s.clone().into_bytes())
    }
    fn list(&self, _dir: &str) -> Vec<String> {
        Vec::new()
    }
}

const FORMS: &str = r#"<Forms>
  <Form Class="Window" Name="Main" RAnchorOffset="400" BAnchorOffset="400">
    <Control Class="AbilityItemWindow" Name="Icon" ListItem="1" RAnchorOffset="50" BAnchorOffset="50">
      <Control Class="Window" Name="Blocker" RAnchorPoint="1" BAnchorPoint="1"/>
      <Event Name="GenerateTooltip" Function="OnTooltip"/>
    </Control>
    <Control Class="AbilityItemWindow" Name="Numbered" LAnchorOffset="60" RAnchorOffset="110" BAnchorOffset="50"/>
  </Form>
</Forms>"#;

const SCRIPT: &[u8] = br#"
    Log = {}
    H = {}
    function H:OnTooltip(wndHandler, wndControl, eType, spl)
        Log[#Log + 1] = wndControl:GetName() .. " " .. eType .. " " .. spl:GetId()
    end
    W = Apollo.LoadForm(XmlDoc.CreateFromFile("UI/Test/Test.xml"), "Main", nil, H)
    I = W:FindChild("Icon")
"#;

fn spell(tier: u8) -> SpellCast {
    SpellCast {
        base_id: IMPALE,
        tier,
        description_text_id: TEXT,
        cooldown_ms: 1500,
        tags: [1, 0, 0, 0, 0],
        ..Default::default()
    }
}

fn units(text: &str) -> Rc<Units> {
    let mut spells = SpellCasts::from_spells([(5001, spell(1)), (5002, spell(2))]);
    spells.add_tier(IMPALE, 1, 5001);
    spells.add_tier(IMPALE, 2, 5002);
    spells.set_icon(IMPALE, "IconSprites:Impale");
    let effect = EffectRow {
        // 2.5 for each level, times the effect's own 2.
        def: EffectDef {
            id: 7,
            effect_type: 10,
            data_bits: [2f32.to_bits(), 0, 0, 0],
            parameter_types: [10, 0, 0, 0],
            parameter_values: [2.5, 0.0, 0.0, 0.0],
            ..Default::default()
        },
        data: [0.25f32.to_bits(), 1.3f32.to_bits(), (-3i32) as u32, 2500, 0, 0, 0, 0, 0, 0],
        tick_ms: 500,
        duration_ms: 10_000,
        ..Default::default()
    };
    let extra = SpellExtra {
        stack_cap: 4,
        aoe: AoeRow { min_range: 0.0, max_range: 8.0, target_count: 5 },
        phase_delays_ms: vec![100, 150],
    };
    let data = TooltipData {
        effects: HashMap::from([(7, effect)]),
        spells: HashMap::from([(5001, extra)]),
        las_data: HashMap::from([(IMPALE, [0.015, 1500.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0])]),
        ..Default::default()
    };
    let units = Units::new(Formulas::from_rows([(1, FormulaRow::default())]))
        .with_spells(spells)
        .with_spell_texts(HashMap::from([(TEXT, text.to_string())]))
        .with_tooltip_data(data);
    units.apply(&AnyMessage::RegisterWorldUnit(RegisterWorldUnit {
        unit_id: 1,
        kind_body_08: RegisterUnitKindBody::PlayerCandidate(RegisterUnitKind20::default()),
        ..Default::default()
    }));
    units.update(1, |u| u.level = 10);
    units.set_player(Some(1));
    units.apply(&AnyMessage::AbilityBook(AbilityBook {
        entries: vec![AbilityBookEntry { spell4_base_id: IMPALE, tier: 2, spec_index: 4 }],
    }));
    let location = ItemLocation { location: 4, slot: 0 };
    let item = ItemRecord { item_id: IMPALE, location, ..Default::default() };
    units.apply(&AnyMessage::ItemAdd(ItemAdd { item, reason: 0 }));
    Rc::new(units)
}

fn runtime(text: &str) -> (LuaRuntime, Rc<RefCell<WindowTree>>) {
    let mut rt = LuaRuntime::new().unwrap();
    let tree = Rc::new(RefCell::new(WindowTree::new(&["DefaultStratum"])));
    let res = Rc::new(RefCell::new(UiResources::empty()));
    let files = Files(HashMap::from([("UI/Test/Test.xml".to_owned(), FORMS.to_owned())]));
    rt.attach_units(units(text));
    rt.register(GameLib::new(Rc::new(GameInfo::default()))).unwrap();
    install_ingame_globals(rt.lua()).unwrap();
    rt.attach_ui(Rc::clone(&tree), Rc::clone(&res), Rc::new(files));
    rt.lua().globals().set("S", LuaSpell(5001)).unwrap();
    rt.exec("Test", "t.lua", SCRIPT).unwrap();
    tree.borrow_mut().set_screen_size(800.0, 600.0);
    tree.borrow_mut().layout(&res.borrow());
    (rt, tree)
}

fn ask(rt: &LuaRuntime, expr: &str) -> String {
    let v = rt.eval("t", &format!("return tostring({expr})")).unwrap();
    v.front().and_then(|v| v.as_string()).map(|s| s.to_string_lossy()).unwrap_or_default()
}

#[test]
fn cost_lines_take_tables() {
    let (rt, _tree) = runtime("");
    // `Tooltips_SpellCost` as `ToolTips.lua` fills it.
    assert_eq!(
        ask(&rt, r#"String_GetWeaselString("$1n$2+", "", { name = "Focus", count = 35 })"#),
        "35\u{a0}Focus"
    );
    assert_eq!(ask(&rt, r#"String_GetWeaselString("$1c/$2c", 2, 3)"#), "2/3");
    // The Welcome window's reward title: a count with no index takes the first argument.
    assert_eq!(ask(&rt, r#"String_GetWeaselString("FREE Daily Reward (Day $c)", 5)"#), "FREE Daily Reward (Day 5)");
    assert_eq!(ask(&rt, r#"String_GetWeaselString("$n(who), $(who.rank)", {key = "who", name = "Tess", rank = "Captain"})"#), "Tess, Captain");
}

#[test]
fn descriptions_show_their_values() {
    let cases = [
        // 10 levels x 2.5 x 2.
        ("Deals $(eff=7.input0pct) damage.\\n \\nOver $(eff=7.durationMS)s.", "Deals 50 damage.\n \nOver 10s."),
        ("$(eff=7.data00pct) $(eff=7.data01pctAdd) $(eff=7.data02rawIntabs) $(eff=7.data03ms)", "25% 30% 3 2.5"),
        ("$(spell=5001.aoeTc) in $(spell=5001.aoeMax)m, $(spell=5001.cd)s, x$(spell=5001.sc)", "5 in 8m, 1.5s, x4"),
        ("$(spell=5001.lasData00pct) $(spell=5001.lasData01msabs) $(spell=5001.mpms)", "1.5% 1.5 0.25"),
        ("none: $(eff=8.data00)$(spell=9.cd).", "none: ."),
    ];
    for (text, shown) in cases {
        let (rt, _tree) = runtime(text);
        assert_eq!(ask(&rt, "S:GetTooltips().strLASTooltip"), shown, "{text}");
    }
}

#[test]
fn ability_windows_show_their_ability() {
    let (rt, tree) = runtime("It hits.");
    assert_eq!(ask(&rt, "I:GetAbilityId() .. ' ' .. I:GetAbilityTierId() .. I:GetAbilityDescription()"), "0 0");
    rt.eval("t", "I:SetAbilityId(500) W:FindChild('Numbered'):SetAbilityId(500)").unwrap();
    // The active tier is 2; without `ListItem` it is the window's text.
    assert_eq!(ask(&rt, "I:GetAbilityId() .. ' ' .. I:GetAbilityTierId() .. ' ' .. I:GetAbilityDescription()"), "500 5002 It hits.");
    assert_eq!(ask(&rt, "I:GetText() .. '|' .. W:FindChild('Numbered'):GetText()"), "|2");
    let icon = |name: &str| {
        let mut out = String::new();
        tree.borrow_mut().for_each_window_mut(|_, w| {
            if w.name == name {
                out = w.shortcut_icon.clone();
            }
        });
        out
    };
    assert_eq!(icon("Icon"), "IconSprites:Impale");
    // Hovering it, through the window over it, sends the spell.
    tree.borrow_mut().mouse_move(20.0, 20.0);
    rt.dispatch_ui_events();
    assert_eq!(ask(&rt, "table.concat(Log, '|')"), "Icon 4 5002");
    rt.eval("t", "I:SetAbilityId(0) Log = {}").unwrap();
    assert_eq!((icon("Icon"), ask(&rt, "I:GetAbilityId()")), (String::new(), "0".to_string()));
    tree.borrow_mut().mouse_move(22.0, 22.0);
    rt.dispatch_ui_events();
    assert_eq!(ask(&rt, "table.concat(Log, '|')"), "");
}
