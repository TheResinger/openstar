//! The ActionBarButton's shortcut: `ContentType` / `ContentId` from the form and `SetContentId` (FUN_1406ca350),
//! the shortcut lookup (FUN_1406c5440) over the current action set, the icon its frame update loads
//! (FUN_1406c7e60), the key its paint writes under it and `GetContent` (FUN_1406ca170).

use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;

use openstar_lua::openstar_rules::{Formulas, SpellCast, SpellCasts};
use openstar_lua::openstar_ui::{MouseButton, UiFiles, UiResources, WindowTree};
use openstar_lua::action_bar::ActionBarSettings;
use openstar_lua::gc_bar::DEFAULT_ICON;
use openstar_lua::innate::ClassInnate;
use openstar_lua::keybinding::{InputAction, Key, KeyBindings, KeyTexts, SavedBinding, DEVICE_KEYBOARD, MOD_CTRL};
use openstar_lua::openstar_wire::{
    ActionSet, ActionSetEntry, AnyMessage, CharacterInitialize, CharacterInitializeItem, GuildInfo, GuildSnapshot, ItemAdd, ItemLocation,
    ItemRecord, RegisterWorldUnit, SpellCooldown, StanceChanged,
};
use openstar_lua::prerequisite::{PrerequisiteEntry, PrerequisiteRow};
use openstar_lua::{ClientRequest, GameInfo, GameLib, LuaRuntime, Units};

const PLAYER: u32 = 1;
const STRIKE_BASE: u32 = 500;
const STRIKE: u32 = 5001;
const SHIELD_BASE: u32 = 510;
const SHIELD: u32 = 5101;
const GADGET_BASE: u32 = 600;
const GADGET: u32 = 6001;
/// The test class's innate tiers: two actives (with their `Spell4Base` ids) and their passives.
const CLASS: u32 = 2;
const INNATE_BASE: [u32; 2] = [800, 810];
const INNATE: [u32; 2] = [8001, 8101];
const PASSIVE_BASE: [u32; 2] = [900, 910];
const PASSIVE: [u32; 2] = [9001, 9101];
/// `Prerequisite.tbl` 903: type 28, "You must be in combat".
const IN_COMBAT: u32 = 903;
/// In the action set but not in the ability list.
const UNKNOWN_BASE: u32 = 700;
const UNKNOWN: u32 = 7001;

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
    <Control Class="ActionBarButton" Name="Big" ContentType="LASBar" ContentId="0" RAnchorOffset="50" BAnchorOffset="50"/>
    <Control Class="ActionBarButton" Name="Wrapped" ContentType="LASBar" ContentId="13"/>
    <Control Class="ActionBarButton" Name="Gadget" ContentType="LASBar" ContentId="8"/>
    <Control Class="ActionBarButton" Name="Small" ContentType="ABar" ContentId="0"/>
    <Control Class="ActionBarButton" Name="Unknown" ContentType="LASBar" ContentId="2"/>
    <Control Class="ActionBarButton" Name="Empty" ContentType="LASBar" ContentId="3"/>
    <Control Class="ActionBarButton" Name="Innate" ContentType="GCBar" ContentId="2" LAnchorOffset="100" RAnchorOffset="150" BAnchorOffset="50">
      <Event Name="ButtonSignal" Function="OnSignal"/>
    </Control>
    <Control Class="Button" Name="Plain" ContentId="2"/>
  </Form>
</Forms>"#;

/// `UI/InputMap_Base.xml`'s bindings of the actions the test's buttons press; the gadget's is unbound here.
const INPUT_MAP: &str = r#"<InputMap>
  <Input Name="LimitedActionSet1"><Key Order="0" Device="Keyboard" Code="2" EventType="Raw" MetaKeys=""/>
    <Key Order="2" Device="Mouse" Code="0" EventType="Raw" MetaKeys="" AutomaticMouseMode="True"/></Input>
  <Input Name="LimitedActionSet2"><Key Order="0" Device="Keyboard" Code="3" EventType="Raw" MetaKeys=""/></Input>
  <Input Name="CastGadgetAbility"/>
  <Input Name="ActionBar1_Slot2"><Key Order="0" Device="Keyboard" Code="3" EventType="Raw" MetaKeys="CTRL"/></Input>
  <Input Name="CastInnateAbility"><Key Order="0" Device="Keyboard" Code="19" EventType="Raw" MetaKeys=""/></Input>
</InputMap>"#;

fn runtime() -> (LuaRuntime, Rc<RefCell<WindowTree>>, Rc<Units>) {
    let spell = |base_id, spell_type| SpellCast { base_id, tier: 1, spell_type, ..Default::default() };
    let mut spells = SpellCasts::from_spells([
        (STRIKE, spell(STRIKE_BASE, 5)),
        // Costs one of class resource 1 (`Vital.tbl` 6), as Mind Burst does.
        (SHIELD, SpellCast { innate_costs: [(6, 1), (0, 0)], ..spell(SHIELD_BASE, 5) }),
        // Not for a dead caster, as `Spell4Conditions` 3 has it.
        (GADGET, SpellCast { caster_conditions_id: 3, ..spell(GADGET_BASE, 6) }),
        (UNKNOWN, spell(UNKNOWN_BASE, 5)),
        // Asks for combat, as an Esper's Spectral Form does (`prerequisiteIdCasterCast` 903).
        (INNATE[0], SpellCast { caster_prerequisite: IN_COMBAT, ..spell(INNATE_BASE[0], 5) }),
        (INNATE[1], spell(INNATE_BASE[1], 5)),
        (PASSIVE[0], spell(PASSIVE_BASE[0], 5)),
        (PASSIVE[1], spell(PASSIVE_BASE[1], 5)),
    ]);
    for (base, id, icon) in [
        (STRIKE_BASE, STRIKE, "IconSprites:Icon_Strike"),
        (SHIELD_BASE, SHIELD, "IconSprites:Icon_Shield"),
        (GADGET_BASE, GADGET, "IconSprites:Icon_Gadget"),
        (UNKNOWN_BASE, UNKNOWN, "IconSprites:Icon_Unknown"),
        (INNATE_BASE[0], INNATE[0], "IconSprites:Icon_Stance1"),
        (INNATE_BASE[1], INNATE[1], "IconSprites:Icon_Stance2"),
        (PASSIVE_BASE[0], PASSIVE[0], "IconSprites:Icon_Passive1"),
        (PASSIVE_BASE[1], PASSIVE[1], "IconSprites:Icon_Passive2"),
    ] {
        spells.add_tier(base, 1, id);
        spells.set_icon(base, icon);
    }
    spells.add_conditions(3, 1, 0);
    let innate = ClassInnate::from_row([INNATE[0], INNATE[1], 0], [PASSIVE[0], PASSIVE[1], 0], [0; 3]);
    let mut bindings = KeyBindings::from_input_map(INPUT_MAP, KeyTexts::from_lookup(|id| format!("<{id}>"))).unwrap();
    bindings.list = [(49, "LimitedActionSet1"), (50, "LimitedActionSet2"), (57, "CastGadgetAbility"), (62, "ActionBar1_Slot2"),
        (123, "CastInnateAbility")]
    .map(|(id, name)| InputAction { id, name: name.into(), category: 4, ..Default::default() })
    .into();
    let mut in_combat = PrerequisiteRow::default();
    in_combat.entries[0] = PrerequisiteEntry { kind: 28, comparison: 1, ..Default::default() };
    let units = Rc::new(
        Units::new(Formulas::from_rows([]))
            .with_key_bindings(bindings)
            .with_spells(spells)
            .with_prerequisites(HashMap::from([(IN_COMBAT, in_combat)]))
            .with_class_innates(HashMap::from([(CLASS, innate)])),
    );
    units.apply(&AnyMessage::RegisterWorldUnit(RegisterWorldUnit { unit_id: PLAYER, ..Default::default() }));
    units.set_player(Some(PLAYER));
    // The ability list (inventory location 4).
    let record = |slot, item_id| CharacterInitializeItem {
        record: ItemRecord { item_id, location: ItemLocation { location: 4, slot }, ..Default::default() },
        reason: 0,
    };
    units.apply(&AnyMessage::CharacterInitialize(CharacterInitialize {
        items: vec![record(0, STRIKE_BASE), record(1, SHIELD_BASE)],
        ..Default::default()
    }));
    let entry = |shortcut_type, slot, object_id| ActionSetEntry {
        shortcut_type,
        location: ItemLocation { location: 0, slot },
        object_id,
    };
    units.apply(&AnyMessage::ActionSet(ActionSet {
        action_set_index: 0,
        set_flags: 1,
        result: 1,
        entries: vec![
            entry(4, 0, STRIKE_BASE),
            entry(4, 1, SHIELD_BASE),
            entry(4, 2, UNKNOWN_BASE),
            entry(6, 8, GADGET),
            entry(4, 13, SHIELD_BASE),
        ],
    }));

    let mut rt = LuaRuntime::new().unwrap();
    let tree = Rc::new(RefCell::new(WindowTree::new(&["Top", "DefaultStratum"])));
    let res = Rc::new(RefCell::new(UiResources::empty()));
    let files = Files(HashMap::from([("UI/Test/Test.xml".to_owned(), FORMS.to_owned())]));
    rt.attach_ui(Rc::clone(&tree), Rc::clone(&res), Rc::new(files));
    rt.attach_units(Rc::clone(&units));
    rt.register(GameLib::new(Rc::new(GameInfo::default()))).unwrap();
    rt.exec("Test", "t.lua", br#"W = Apollo.LoadForm(XmlDoc.CreateFromFile("UI/Test/Test.xml"), "Main", nil, {})"#)
        .unwrap();
    (rt, tree, units)
}

/// Each ActionBarButton's shortcut icon, by name.
fn icons(tree: &RefCell<WindowTree>) -> HashMap<String, String> {
    let mut out = HashMap::new();
    tree.borrow_mut().for_each_window_mut(|_, w| {
        if w.class == "ActionBarButton" {
            out.insert(w.name.clone(), w.shortcut_icon.clone());
        }
    });
    out
}

fn eval(rt: &LuaRuntime, code: &str) -> String {
    match rt.eval("t", code).unwrap().into_iter().next() {
        Some(mlua::Value::String(s)) => s.to_str().unwrap().to_string(),
        v => format!("{v:?}"),
    }
}

/// A button's `GetContent` as `type|icon|text|ready|spell id`.
fn content(rt: &LuaRuntime, name: &str) -> String {
    eval(
        rt,
        &format!(
            "local c = W:FindChild('{name}'):GetContent() \
             return table.concat({{tostring(c.strType), c.strIcon, c.strText, tostring(c.bReady), \
               c.spell and c.spell:GetId() or '-'}}, '|')"
        ),
    )
}

#[test]
fn the_form_gives_the_content_type_and_id() {
    let (rt, _, _) = runtime();
    let get = |name: &str| {
        eval(&rt, &format!("local b = W:FindChild('{name}') return tostring(b:GetContentType()) .. ' ' .. b:GetContentId()"))
    };
    assert_eq!(get("Big"), "LASBar 0");
    assert_eq!(get("Gadget"), "LASBar 8");
    assert_eq!(get("Innate"), "GCBar 2");
    assert_eq!(get("Plain"), "nil 2");
}

#[test]
fn an_abar_button_takes_no_id_below_12() {
    let (rt, _, _) = runtime();
    let set = |n: i32| eval(&rt, &format!("local b = W:FindChild('Small') b:SetContentId({n}) return tostring(b:GetContentId())"));
    assert_eq!(set(13), "13");
    assert_eq!(set(5), "0");
    assert_eq!(set(12), "12");
    // A plain button keeps any number.
    assert_eq!(eval(&rt, "local b = W:FindChild('Plain') b:SetContentId(5) return tostring(b:GetContentId())"), "5");
}

#[test]
fn the_frame_update_loads_each_buttons_icon() {
    let (rt, tree, units) = runtime();
    assert!(icons(&tree).values().all(String::is_empty), "nothing loads before the first frame");
    rt.exec("Test", "t.lua", b"W:FindChild('Small'):SetContentId(13)").unwrap();
    rt.update(0.0);
    let got = icons(&tree);
    assert_eq!(got["Big"], "IconSprites:Icon_Strike");
    // LASBar wraps at 12: id 13 shows slot 1.
    assert_eq!(got["Wrapped"], "IconSprites:Icon_Shield");
    // The gadget slot holds a spell shortcut (type 6) that is not a class ability.
    assert_eq!(got["Gadget"], "IconSprites:Icon_Gadget");
    // ABar shows the slot itself.
    assert_eq!(got["Small"], "IconSprites:Icon_Shield");
    // An ability missing from the ability list has no spell, so no icon; nor does an empty slot.
    assert_eq!(got["Unknown"], "");
    assert_eq!(got["Empty"], "");
    // The innate built-in has no spell bound (the player has no class innates) and keeps its default icon.
    assert_eq!(got["Innate"], DEFAULT_ICON);

    // Without a player the action set's shortcuts go, and their icons with them.
    units.set_player(None);
    rt.update(0.0);
    let got = icons(&tree);
    assert!(got.iter().filter(|(k, _)| *k != "Innate").all(|(_, v)| v.is_empty()));
}

/// `FUN_1406c7e60` gives the window its shortcut's text, which is empty: the text of the form stays only on a button
/// without a shortcut.
#[test]
fn a_shortcut_takes_the_place_of_the_buttons_text() {
    let (rt, tree, _units) = runtime();
    rt.exec("Test", "t.lua", b"W:FindChild('Big'):SetText('T') W:FindChild('Empty'):SetText('T')").unwrap();
    rt.update(0.0);
    let mut text = HashMap::new();
    tree.borrow_mut().for_each_window_mut(|_, w| drop(text.insert(w.name.clone(), w.text.clone())));
    assert_eq!((text["Big"].as_str(), text["Empty"].as_str()), ("", "T"));
}

/// Each ActionBarButton's key and whether it is red, by name.
fn hotkeys(tree: &RefCell<WindowTree>) -> HashMap<String, (String, bool)> {
    let mut out = HashMap::new();
    tree.borrow_mut().for_each_window_mut(|_, w| {
        if w.class == "ActionBarButton" {
            out.insert(w.name.clone(), (w.shortcut_hotkey.clone(), w.shortcut_state.refused));
        }
    });
    out
}

#[test]
fn a_buttons_key_follows_the_automatic_mouse_mode() {
    let (rt, tree, units) = runtime();
    let keys = |rt: &LuaRuntime| {
        rt.update(0.0);
        let mut out = HashMap::new();
        tree.borrow_mut().for_each_window_mut(|_, w| {
            out.insert(w.name.clone(), (w.shortcut_hotkey.clone(), w.shortcut_mouse_key.map(|s| s[0])));
        });
        ["Big", "Innate"].map(|name| out[name].clone())
    };
    let lock = |rt: &LuaRuntime| format!("{:?}", rt.eval("t", "require 'GameLib' return GameLib.IsMouseLockOn()").unwrap());
    let one = |text: &str| (text.to_string(), None);
    let out_of_it = [one("1"), one("R")];
    assert_eq!(keys(&rt), out_of_it);
    // On, the first is the left mouse button, a sprite; one with no key for the mode keeps its first.
    units.set_auto_look(true);
    let left = (String::new(), Some("BK3:UI_BK3_MouseKey_BottomBar_Izq"));
    assert_eq!(keys(&rt), [left, one("R")]);
    assert!(lock(&rt).contains("true"));
    // And off again, on the next frame.
    units.set_auto_look(false);
    assert_eq!(keys(&rt), out_of_it);
    assert!(lock(&rt).contains("false"));
}

#[test]
fn the_frame_update_gives_each_button_its_key() {
    let (rt, tree, units) = runtime();
    rt.exec("Test", "t.lua", b"W:FindChild('Small'):SetContentId(13)").unwrap();
    rt.update(0.0);
    let got = hotkeys(&tree);
    let key = |name: &str| got[name].0.as_str();
    assert_eq!(key("Big"), "1");
    assert_eq!(key("Wrapped"), "2");
    assert_eq!(key("Innate"), "R");
    // ABar 13 is ActionBar1_Slot2, Ctrl+2 (0xb3d95 is "C").
    assert_eq!(key("Small"), format!("<{}>-2", 0xb3d95));
    // An unbound action shows a bullet between apostrophes, and slots without a shortcut nothing.
    assert_eq!(key("Gadget"), "'\u{2022}'");
    assert_eq!(key("Empty"), "");
    assert_eq!(key("Unknown"), "");

    // A rebind shows on the next frame; the second binding goes before the first.
    let g = Key { device: DEVICE_KEYBOARD, code: 34, modifiers: MOD_CTRL };
    let two = Key { device: DEVICE_KEYBOARD, code: 3, modifiers: 0 };
    for (keys, want) in [
        ([g, Key::default(), Key::default()], format!("<{}>-G", 0xb3d95)),
        ([g, two, Key::default()], "2".to_owned()),
        ([Key::default(), two, Key::default()], "2".to_owned()),
        ([g, Key::default(), two], format!("<{}>-G", 0xb3d95)),
    ] {
        units.save_key_bindings(&[SavedBinding { action_id: 49, keys }]);
        rt.update(0.0);
        assert_eq!(hotkeys(&tree)["Big"].0, want);
    }

    // Without a player the action set's shortcuts go, and their keys with them.
    units.set_player(None);
    rt.update(0.0);
    assert_eq!(hotkeys(&tree)["Big"].0, "");
}

#[test]
fn a_button_whose_cost_the_player_lacks_is_unusable() {
    let (rt, tree, units) = runtime();
    rt.update(0.0);
    let got = hotkeys(&tree);
    assert!(got["Wrapped"].1, "costs a resource the player has none of");
    assert!(!got["Big"].1, "costs nothing");
    units.update(PLAYER, |u| u.resources[1] = 1.0);
    rt.update(0.0);
    assert!(!hotkeys(&tree)["Wrapped"].1);
}

#[test]
fn a_dead_player_cannot_use_a_button_whose_spell_is_for_the_living() {
    let (rt, tree, units) = runtime();
    let red = |dead| {
        units.update(PLAYER, |u| u.dead = dead);
        rt.update(0.0);
        let got = hotkeys(&tree);
        (got["Gadget"].1, got["Big"].1)
    };
    // A spell with no such condition stays as it was.
    assert_eq!(red(true), (true, false));
    assert_eq!(red(false), (false, false));
}

#[test]
fn a_button_on_cooldown_is_unusable_until_the_queue_covers_it() {
    let (rt, tree, units) = runtime();
    units.set_clock(0);
    units.apply(&AnyMessage::SpellCooldown(SpellCooldown {
        r#type: 1,
        spell4_id: STRIKE,
        cooldown_id: STRIKE,
        duration_ms: 1000,
    }));
    let red_at = |clock| {
        units.set_clock(clock);
        rt.update(0.0);
        hotkeys(&tree)["Big"].1
    };
    assert!(red_at(499));
    assert!(!red_at(500));
}

#[test]
fn an_innate_that_asks_for_combat_is_unusable_out_of_it() {
    let (rt, tree, units) = runtime();
    units.update(PLAYER, |u| u.class_id = CLASS);
    units.apply(&AnyMessage::StanceChanged(StanceChanged { stance_index: 0 }));
    let red = || {
        rt.update(0.0);
        hotkeys(&tree)["Innate"].1
    };
    assert!(red(), "out of combat");
    units.update(PLAYER, |u| u.in_combat = true);
    assert!(!red(), "in combat");
}

#[test]
fn get_content_answers_the_shortcut() {
    let (rt, _, _) = runtime();
    assert_eq!(content(&rt, "Big"), format!("LASBar|IconSprites:Icon_Strike||true|{STRIKE}"));
    assert_eq!(content(&rt, "Gadget"), format!("LASBar|IconSprites:Icon_Gadget||true|{GADGET}"));
    assert_eq!(content(&rt, "Empty"), "LASBar|||false|-");
    assert_eq!(content(&rt, "Unknown"), "LASBar|||false|-");
}

/// Adds `base` to the ability list (inventory location 4) at `slot`, as 0x0111 ItemAdd does.
fn add_ability(units: &Units, slot: u32, base: u32) {
    let record = ItemRecord { item_id: base, location: ItemLocation { location: 4, slot }, ..Default::default() };
    units.apply(&AnyMessage::ItemAdd(ItemAdd { item: record, reason: 49 }));
}

#[test]
fn the_innate_button_shows_the_stance_listed_as_an_ability() {
    let (rt, tree, units) = runtime();
    let innate = |rt: &LuaRuntime| {
        rt.update(0.0);
        icons(&tree)["Innate"].clone()
    };
    // A class without innates binds nothing: the built-in keeps its default icon.
    assert_eq!(innate(&rt), DEFAULT_ICON);
    assert_eq!(content(&rt, "Innate"), format!("GCBar|{DEFAULT_ICON}||false|-"));

    // Before any 0x019F the record's index (4) reads the second passive, which the refresh binds; it is not in
    // the ability list, so its icon is wiped.
    units.update(PLAYER, |u| u.class_id = CLASS);
    assert_eq!(innate(&rt), "");
    assert_eq!(content(&rt, "Innate"), format!("GCBar|||true|{}", PASSIVE[1]));

    // 0x019F binds tier 1's active: still no icon until the server lists it as an ability.
    units.apply(&AnyMessage::StanceChanged(StanceChanged { stance_index: 0 }));
    assert_eq!(innate(&rt), "");
    add_ability(&units, 2, INNATE_BASE[0]);
    assert_eq!(innate(&rt), "IconSprites:Icon_Stance1");
    assert_eq!(content(&rt, "Innate"), format!("GCBar|IconSprites:Icon_Stance1||true|{}", INNATE[0]));

    // Selecting tier 2 rebinds the button.
    add_ability(&units, 3, INNATE_BASE[1]);
    assert_eq!(eval(&rt, "require 'GameLib' return tostring(GameLib.SetCurrentClassInnateAbilityIndex(2))"), "2");
    assert_eq!(innate(&rt), "IconSprites:Icon_Stance2");

    // The shortcut is the world's: a new player record keeps the binding.
    units.set_player(Some(PLAYER));
    assert_eq!(innate(&rt), "IconSprites:Icon_Stance2");
}

/// The ability requests queued, as `(opcode, ability index, pressed)`.
fn sent(units: &Units) -> Vec<(&'static str, u16, bool)> {
    let requests = units.drain_requests().into_iter();
    requests
        .filter_map(|r| match r {
            ClientRequest::AbilityButton(m) => Some(("04DB", m.ability_index, m.pressed)),
            ClientRequest::CastAbilitySlot(m) => Some(("009A", m.slot, true)),
            ClientRequest::CastAbilitySlotAtPosition(m) => Some(("009B", m.slot, true)),
            _ => None,
        })
        .collect()
}

/// The left button goes down at `from` and up at `to`, the events dispatched after each as the client's frames do.
/// Returns what was sent for the press and for the release.
#[allow(clippy::type_complexity)]
fn click(
    rt: &LuaRuntime,
    tree: &RefCell<WindowTree>,
    units: &Units,
    from: (f32, f32),
    to: (f32, f32),
) -> (Vec<(&'static str, u16, bool)>, Vec<(&'static str, u16, bool)>) {
    tree.borrow_mut().mouse_move(from.0, from.1);
    tree.borrow_mut().mouse_button(MouseButton::Left, true);
    rt.dispatch_ui_events();
    let pressed = sent(units);
    tree.borrow_mut().mouse_move(to.0, to.1);
    tree.borrow_mut().mouse_button(MouseButton::Left, false);
    rt.dispatch_ui_events();
    (pressed, sent(units))
}

const BIG: (f32, f32) = (25.0, 25.0);
const INNATE_AT: (f32, f32) = (125.0, 25.0);
const NOWHERE: (f32, f32) = (400.0, 400.0);

fn laid_out() -> (LuaRuntime, Rc<RefCell<WindowTree>>, Rc<Units>) {
    let (rt, tree, units) = runtime();
    tree.borrow_mut().set_screen_size(800.0, 600.0);
    tree.borrow_mut().layout(&UiResources::empty());
    (rt, tree, units)
}

/// Moves the action bar's clock past the last click's debounce.
fn tick(units: &Units, now: u64) {
    units.action_bar_tick(ActionBarSettings::default(), now);
    sent(units);
}

/// The warplot boss tokens' built-in opens their window with the player's first War Party.
#[test]
fn the_boss_token_button_names_the_war_party() {
    let (rt, tree, units) = laid_out();
    let code = "O = {} function O:Open(g) Opened = g and g:GetName() or 'none' end \
        Apollo.RegisterEventHandler('WarPartyBattleOpen', 'Open', O) W:FindChild('Innate'):SetContentId(23)";
    rt.eval("t", code).unwrap();
    let opened = || {
        click(&rt, &tree, &units, INNATE_AT, INNATE_AT);
        rt.fire_unit_events();
        eval(&rt, "return Opened")
    };
    assert_eq!(opened(), "none");
    let guild = |guild_id, guild_type, name: &str| GuildInfo { guild_id, guild_type, name: name.into(), ..Default::default() };
    units.apply(&AnyMessage::GuildSnapshot(GuildSnapshot {
        guilds: vec![guild(5, 1, "Keepers"), guild(4, 3, "Raiders")],
        ..Default::default()
    }));
    assert_eq!(opened(), "Raiders");
}

#[test]
fn a_click_presses_and_releases_the_buttons_shortcut() {
    let (rt, tree, units) = laid_out();
    // Held: pressed on the way down, released on the way up inside the button.
    let (down, up) = click(&rt, &tree, &units, BIG, BIG);
    assert_eq!((down, up), (vec![("04DB", 0, true)], vec![("04DB", 0, false)]));
    // Let go outside the button, the ability is released too (FUN_1405c9900 with state 3).
    tick(&units, 1000);
    let (down, up) = click(&rt, &tree, &units, BIG, NOWHERE);
    assert_eq!((down, up), (vec![("04DB", 0, true)], vec![("04DB", 0, false)]));
    tick(&units, 2000);
    let (down, up) = click(&rt, &tree, &units, BIG, BIG);
    assert_eq!((down, up), (vec![("04DB", 0, true)], vec![("04DB", 0, false)]));
}

#[test]
fn without_hold_to_continue_a_click_casts_on_the_release() {
    let (rt, tree, units) = laid_out();
    rt.exec("Test", "c.lua", br#"Apollo.SetConsoleVariable("spell.holdToContinueCasting", false)"#).unwrap();
    let (down, up) = click(&rt, &tree, &units, BIG, BIG);
    assert_eq!((down, up), (vec![], vec![("009A", 0, true)]));
    let (down, up) = click(&rt, &tree, &units, BIG, NOWHERE);
    assert_eq!((down, up), (vec![], vec![]));
}

#[test]
fn a_click_on_the_innate_button_casts_the_innate() {
    let (rt, tree, units) = laid_out();
    // No shortcut yet (no class innate): nothing happens.
    let (down, up) = click(&rt, &tree, &units, INNATE_AT, INNATE_AT);
    assert_eq!((down, up), (vec![], vec![]));
    units.update(PLAYER, |u| u.class_id = CLASS);
    units.apply(&AnyMessage::StanceChanged(StanceChanged { stance_index: 0 }));
    add_ability(&units, 2, INNATE_BASE[0]);
    // It asks for combat: out of it the press stays here and only the release goes out (real-client capture of 2026-12-26).
    let (down, up) = click(&rt, &tree, &units, INNATE_AT, INNATE_AT);
    assert_eq!((down, up), (vec![], vec![("04DB", 2, false)]));
    tick(&units, 1000);
    units.update(PLAYER, |u| u.in_combat = true);
    let (down, up) = click(&rt, &tree, &units, INNATE_AT, INNATE_AT);
    assert_eq!((down, up), (vec![("04DB", 2, true)], vec![("04DB", 2, false)]));
}

#[test]
fn a_buttons_own_handler_runs_after_its_shortcut() {
    let (rt, tree, units) = laid_out();
    units.update(PLAYER, |u| u.class_id = CLASS);
    units.apply(&AnyMessage::StanceChanged(StanceChanged { stance_index: 0 }));
    add_ability(&units, 2, INNATE_BASE[0]);
    rt.exec("Test", "h.lua", br#"Signals = 0
        H = { OnSignal = function() Signals = Signals + 1 end }
        W = Apollo.LoadForm(XmlDoc.CreateFromFile("UI/Test/Test.xml"), "Main", nil, H)"#)
        .unwrap();
    tree.borrow_mut().layout(&UiResources::empty());
    click(&rt, &tree, &units, INNATE_AT, INNATE_AT);
    assert_eq!(eval(&rt, "return tostring(Signals)"), "1");
}

#[test]
fn a_button_writes_the_time_of_a_cooldown_but_not_of_the_global_one() {
    let (rt, tree, units) = runtime();
    units.set_clock(0);
    let start = |r#type, cooldown_id, duration_ms| {
        units.apply(&AnyMessage::SpellCooldown(SpellCooldown { r#type, spell4_id: STRIKE, cooldown_id, duration_ms }));
    };
    let shown = |clock| {
        units.set_clock(clock);
        rt.update(0.0);
        let mut cooldown = None;
        tree.borrow_mut().for_each_window_mut(|_, w| {
            if w.name == "Big" {
                cooldown = Some(w.shortcut_cooldown.clone());
            }
        });
        cooldown.expect("the button")
    };
    start(0, 100, 1000);
    let global = shown(250);
    assert_eq!((global.gone, global.global, global.text.as_str()), (0.25, true, ""));
    start(1, STRIKE, 4000);
    let own = shown(1250);
    assert_eq!((own.gone, own.global, own.text.as_str()), (0.25, false, "3s"));
    assert_eq!(shown(4250).gone, 0.0);
}

#[test]
fn the_shortcut_bars_buttons_show_and_cast_their_shortcuts() {
    let (rt, tree, units) = laid_out();
    units.apply(&AnyMessage::ActionBarShortcutDynamic(openstar_lua::openstar_wire::ActionBarShortcutDynamic {
        bar_index: 1,
        unit_id: PLAYER,
        object_ids: vec![STRIKE, 1],
        shortcut_types: vec![6, 11],
    }));
    let show = |id: i32| {
        rt.exec("Test", "t.lua", format!("local b = W:FindChild('Big') b:SetContentType('SBar') b:SetContentId({id})").as_bytes()).unwrap();
        rt.update(0.016);
        icons(&tree)["Big"].clone()
    };
    assert_eq!(show(13), "Icon_SkillMisc_UI_misc_dshbck");
    assert_eq!(content(&rt, "Big"), "SBar|Icon_SkillMisc_UI_misc_dshbck||false|-");
    assert_eq!(show(12), "IconSprites:Icon_Strike");
    assert_eq!(content(&rt, "Big"), format!("SBar|IconSprites:Icon_Strike||true|{STRIKE}"));
    tree.borrow_mut().mouse_move(BIG.0, BIG.1);
    tree.borrow_mut().mouse_button(MouseButton::Left, true);
    tree.borrow_mut().mouse_button(MouseButton::Left, false);
    rt.dispatch_ui_events();
    let casts = units.drain_requests().into_iter().filter(|r| matches!(r, ClientRequest::CastIndexedAction(m) if m.bar_group == 1 && m.slot_index == 0));
    assert_eq!(casts.count(), 1);
}

/// A challenge's button gets its type with the object, and casts what 0x0176
/// offers for it.
#[test]
fn an_objects_button_shows_and_casts_its_context_spell() {
    use openstar_lua::challenge::LuaChallenge;
    let (rt, tree, units) = laid_out();
    let challenge = rt.lua().create_userdata(LuaChallenge(9)).unwrap();
    rt.lua().globals().set("Challenge", challenge).unwrap();
    let set = |v: &str| eval(&rt, &format!("local b = W:FindChild('Big') b:SetContentId({v}) return b:GetContentType() .. b:GetContentId()"));
    assert_eq!(set("Challenge"), "TSCBar9");
    let offer = openstar_lua::openstar_wire::ContextSpellShortcut { spell4_id: STRIKE, owner_type: 4, owner_id: 9, add: true };
    units.apply(&AnyMessage::ContextSpellShortcut(offer));
    rt.update(0.016);
    assert_eq!(icons(&tree)["Big"], "IconSprites:Icon_Strike");
    units.drain_requests();
    tree.borrow_mut().mouse_move(BIG.0, BIG.1);
    for down in [true, false] {
        assert!(units.drain_requests().is_empty());
        tree.borrow_mut().mouse_button(MouseButton::Left, down);
        rt.dispatch_ui_events();
    }
    let sent = units.drain_requests();
    assert!(matches!(&sent[..], [ClientRequest::CastSpell(m)] if m.spell_id == STRIKE), "{sent:?}");
}
