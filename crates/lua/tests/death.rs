//! The local player's death state (0x01B3, 0x01AB, 0x015B, 0x0555, 0x088C), the resurrect dialog's events and
//! button, and the 0x015A requests.

use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;

use openstar_lua::openstar_rules::formula::FormulaRow;
use openstar_lua::openstar_rules::Formulas;
use openstar_lua::openstar_ui::{MouseButton, UiFiles, UiResources, WindowTree};
use openstar_lua::openstar_wire::{
    AccountCurrencyUpdate, AnyMessage, CasterResurrectedPlayer, InstanceSetBusy, PlayerControlState, RegisterUnitCreature,
    RegisterUnitKindBody, RegisterWorldUnit, ResurrectOptions, ResurrectRequest, UnitDeathState,
};
use openstar_lua::openstar_wire::{RegisterUnitEntries88, RegisterUnitEntries88Body, RegisterUnitEntries88Tag0};
use openstar_lua::{rez_type, ClientRequest, CombatEvent, EventArg, GameInfo, GameLib, LuaRuntime, UiEvent, Units};

const PLAYER: u32 = 1;
const ALLY: u32 = 2;

/// A 0x0262 stat list of full health: a unit registered with none is dead.
fn alive() -> Vec<RegisterUnitEntries88> {
    vec![RegisterUnitEntries88 { stat: 0, body: RegisterUnitEntries88Body::Tag0(RegisterUnitEntries88Tag0 { value_0: 100 }) }]
}

fn store() -> Rc<Units> {
    let token_cost = FormulaRow { ints: [10, 0, 0, 0, 0], floats: [0.0; 5] };
    let units = Rc::new(Units::new(Formulas::from_rows([(1315, token_cost)])));
    for id in [PLAYER, ALLY] {
        units.apply(&AnyMessage::RegisterWorldUnit(RegisterWorldUnit {
            unit_id: id,
            kind_body_08: RegisterUnitKindBody::NonPlayer(RegisterUnitCreature::default()),
            entries_88: alive(),
            ..Default::default()
        }));
    }
    units.set_player(Some(PLAYER));
    units
}

fn control(dead: bool, options: u8, penalty: u32, wake_here: u32, force: u32) -> AnyMessage {
    AnyMessage::PlayerControlState(PlayerControlState {
        unit_id: PLAYER,
        unknown_4: 250,
        delay_8_ms: penalty,
        control_flag: dead as u8,
        unknown_10: options,
        unknown_14: 0,
        delay_18_ms: wake_here,
        delay_1c_ms: force,
    })
}

fn death(dead: bool, health: u32) -> AnyMessage {
    AnyMessage::UnitDeathState(UnitDeathState { unit_id: PLAYER, dead, unknown_8: 0, unknown_c: health })
}

#[test]
fn dying_and_coming_back() {
    let units = store();
    units.set_clock(1_000);
    assert!(units.apply(&death(true, 0)));
    assert!(units.apply(&control(true, 0x47, 3_000, 60_000, 360_000)));
    assert!(units.get(PLAYER).unwrap().dead);

    units.set_clock(2_000);
    let d = units.death_state();
    assert!(d.is_dead);
    assert_eq!((d.death_penalty_ms, d.wake_here_cooldown_ms, d.force_rez_ms), (2_000, 59_000, 359_000));
    assert!(d.offers(rez_type::WAKE_HERE) && d.offers(rez_type::HOLOCRYPT) && !d.offers(rez_type::EXIT_INSTANCE));
    assert_eq!((d.rez_cost, d.service_token_cost), (250, 10));
    assert_eq!(d.camera_unit, Some(PLAYER));

    // The timers run out without a message.
    units.set_clock(10_000);
    assert_eq!(units.death_state().death_penalty_ms, 0);

    assert_eq!(
        units.resurrect(rez_type::HOLOCRYPT, 0),
        Some(ResurrectRequest { unit_id: PLAYER, rez_type: rez_type::HOLOCRYPT, value: 0 })
    );
    // Only the confirm button sends the Service Token wake-up.
    assert_eq!(units.resurrect(rez_type::WAKE_HERE_SERVICE_TOKEN, 0), None);
    // ... and only when the account holds the price.
    assert_eq!(units.resurrect_with_service_tokens(), None);
    units.apply(&AnyMessage::AccountCurrencyUpdate(AccountCurrencyUpdate {
        currency_type: 9,
        total: 10,
        ..Default::default()
    }));
    assert_eq!(units.resurrect_with_service_tokens().unwrap().rez_type, rez_type::WAKE_HERE_SERVICE_TOKEN);

    units.apply(&death(false, 1_234));
    units.apply(&control(false, 0x04, 0, 0, 0));
    let u = units.get(PLAYER).unwrap();
    assert!(!u.dead);
    assert_eq!(u.health, 1_234);
    drop(u);
    let d = units.death_state();
    assert!(!d.is_dead);
    assert_eq!(d.options, 0x04);
    assert_eq!(d.camera_unit, None);
    assert_eq!(
        units.drain_events(),
        [CombatEvent::Died { unit: PLAYER }, CombatEvent::Resurrected { unit: PLAYER, health: Some(1_234) }]
    );

    // A repeated message logs nothing; another unit's revive health is not applied.
    units.apply(&death(false, 0));
    units.apply(&AnyMessage::UnitDeathState(UnitDeathState { unit_id: ALLY, dead: false, unknown_8: 0, unknown_c: 9 }));
    assert!(units.drain_events().is_empty());
    assert_eq!(units.get(ALLY).unwrap().health, 100);
}

#[test]
fn caster_offer_and_instance_lock() {
    let units = store();
    units.apply(&control(true, 0x22, 0, 0, 0));
    units.apply(&AnyMessage::InstanceSetBusy(InstanceSetBusy { is_busy: true }));
    let d = units.death_state();
    assert!(d.instance_busy && !d.has_caster_rez_request);

    units.apply(&AnyMessage::CasterResurrectedPlayer(CasterResurrectedPlayer {
        caster_unit_id: ALLY,
        ..Default::default()
    }));
    units.apply(&AnyMessage::ResurrectOptions(ResurrectOptions { option_flags: 0x26, unknown_4: true }));
    let d = units.death_state();
    assert!(d.has_caster_rez_request && d.offers(rez_type::SPELL_CASTER_LOCATION));
    assert_eq!(d.caster, Some(ALLY));
    assert_eq!(units.drain_events(), [CombatEvent::ResurrectOffered { caster: ALLY }]);
}

#[test]
fn player_control_state_without_a_player_keeps_no_timers() {
    let units = Rc::new(Units::new(Formulas::from_rows([])));
    units.apply(&control(true, 0x02, 5_000, 0, 0));
    let d = units.death_state();
    assert!(d.is_dead && d.offers(rez_type::HOLOCRYPT));
    assert_eq!(d.death_penalty_ms, 0);
    assert_eq!(units.resurrect(rez_type::HOLOCRYPT, 0), None);
}

#[test]
fn lua_resurrect() {
    let units = store();
    let mut rt = LuaRuntime::new().unwrap();
    rt.attach_units(units.clone());
    rt.lua().globals().set("me", rt.unit(PLAYER).unwrap()).unwrap();
    rt.lua().globals().set("gone", rt.unit(999).unwrap()).unwrap();
    rt.eval("t", "me:Resurrect(4, 0); me:Resurrect(64, 0); me:Resurrect(2, 5)").unwrap();
    assert_eq!(
        units.drain_requests(),
        [
            ClientRequest::Resurrect(ResurrectRequest { unit_id: PLAYER, rez_type: 4, value: 0 }),
            ClientRequest::Resurrect(ResurrectRequest { unit_id: PLAYER, rez_type: 2, value: 5 }),
        ]
    );
    assert!(rt.eval("t", "gone:Resurrect(2, 0)").is_err());
}

/// The resurrect dialog events queued since the last call.
fn dialog_events(units: &Units) -> Vec<UiEvent> {
    units.drain_ui_events().into_iter().filter(|e| e.name.ends_with("ResurrectDialog")).collect()
}

/// An event's name and its table's `bIsDead`, `bHolocrypt` and `bHasCasterRezRequest`.
fn summary(e: &UiEvent) -> (&'static str, [bool; 3]) {
    let [EventArg::DeathState(d)] = e.args.as_slice() else { panic!("{e:?}") };
    (e.name, [d.is_dead, d.offers(rez_type::HOLOCRYPT), d.has_caster_rez_request])
}

fn options(flags: u8, has_caster: bool) -> AnyMessage {
    AnyMessage::ResurrectOptions(ResurrectOptions { option_flags: flags, unknown_4: has_caster })
}

#[test]
fn the_dialog_events_follow_the_messages() {
    let units = store();
    units.apply(&death(true, 0));
    assert!(dialog_events(&units).is_empty());

    // Once per 0x01B3, with the state as that message left it.
    units.apply(&control(true, 0x02, 3_000, 0, 360_000));
    let ev = dialog_events(&units);
    assert_eq!(ev.iter().map(summary).collect::<Vec<_>>(), [("ShowResurrectDialog", [true, true, false])]);
    let [EventArg::DeathState(d)] = ev[0].args.as_slice() else { panic!() };
    assert_eq!(*d, units.death_state());
    assert_eq!((d.death_penalty_ms, d.force_rez_ms, d.rez_cost), (3_000, 360_000, 250));

    units.apply(&options(0x04, true));
    let ev = dialog_events(&units);
    assert_eq!(ev.iter().map(summary).collect::<Vec<_>>(), [("UpdateResurrectDialog", [true, false, true])]);

    // Coming back is reported by the same event, which is how the addon learns to close.
    units.apply(&death(false, 100));
    units.apply(&control(false, 0x04, 0, 0, 0));
    let ev = dialog_events(&units);
    assert_eq!(ev.iter().map(summary).collect::<Vec<_>>(), [("ShowResurrectDialog", [false, false, false])]);

    // 0x01AB to a living player (the offer mask sent on world entry) opens nothing.
    units.apply(&options(0x04, false));
    assert!(dialog_events(&units).is_empty());
}

#[test]
fn dying_without_a_player_unit_shows_no_dialog() {
    let units = Rc::new(Units::new(Formulas::from_rows([])));
    units.apply(&control(true, 0x02, 5_000, 0, 0));
    units.apply(&options(0x04, true));
    assert!(dialog_events(&units).is_empty());
    // 0x01AB is dropped whole without a player unit.
    let d = units.death_state();
    assert!(d.offers(rez_type::HOLOCRYPT) && !d.has_caster_rez_request);
}

#[test]
fn lua_gets_the_death_state_table() {
    let units = store();
    let mut rt = LuaRuntime::new().unwrap();
    rt.attach_units(units.clone());
    rt.register(GameLib::new(Rc::new(GameInfo::default()))).unwrap();
    let script = br#"
        require 'GameLib'
        Log = {}
        H = {}
        local function secs(f) return string.format('%.1f', f) end
        local function note(name, t)
            Log[#Log + 1] = table.concat({ name, tostring(t.bIsDead), tostring(t.bWakeHere), tostring(t.bHolocrypt),
                secs(t.fDeathPenalty), secs(t.fWakeHereCooldown), secs(t.fForceRezTimer), t.monRezCost:GetAmount(),
                t.monRezServiceTokenCost:GetAmount() }, ' ')
        end
        function H:OnShow(t) note('show', t) end
        function H:OnUpdate(t) note('update', t) end
        Apollo.RegisterEventHandler("ShowResurrectDialog", "OnShow", H)
        Apollo.RegisterEventHandler("UpdateResurrectDialog", "OnUpdate", H)
    "#;
    rt.exec("Test", "t.lua", script).unwrap();
    units.apply(&death(true, 0));
    units.apply(&control(true, 0x03, 2_000, 60_000, 360_000));
    units.apply(&options(0x02, false));
    rt.fire_unit_events();
    let log = rt.eval("t", "return table.concat(Log, '|')").unwrap();
    let Some(mlua::Value::String(log)) = log.front() else { panic!("{log:?}") };
    assert_eq!(log.to_string_lossy(), "show true true true 2.0 60.0 360.0 250 10|update true false true 2.0 60.0 360.0 250 10");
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
    <Control Class="ActionConfirmButton" Name="HereToken" ButtonType="PushButton" LAnchorOffset="10"
             TAnchorOffset="10" RAnchorOffset="50" BAnchorOffset="50">
      <Event Name="WakeHereServiceTokenCompleted" Function="OnHereTokenCompleted"/>
    </Control>
  </Form>
</Forms>"#;

#[test]
fn the_service_token_button_wakes_the_player() {
    let units = store();
    let mut rt = LuaRuntime::new().unwrap();
    rt.attach_units(units.clone());
    rt.register(GameLib::new(Rc::new(GameInfo::default()))).unwrap();
    let tree = Rc::new(RefCell::new(WindowTree::new(&["DefaultStratum"])));
    let res = Rc::new(RefCell::new(UiResources::empty()));
    let files = Files(HashMap::from([("UI/Test/Test.xml".to_owned(), FORMS.to_owned())]));
    rt.attach_ui(tree.clone(), res.clone(), Rc::new(files));
    let script = br#"
        require 'GameLib'
        Completed = 0
        H = {}
        function H:OnHereTokenCompleted() Completed = Completed + 1 end
        local xml = XmlDoc.CreateFromFile("UI/Test/Test.xml")
        W = Apollo.LoadForm(xml, "Main", nil, H)
        W:FindChild("HereToken"):SetActionData(GameLib.CodeEnumConfirmButtonType.WakeHereService)
    "#;
    rt.exec("Test", "t.lua", script).unwrap();
    tree.borrow_mut().set_screen_size(800.0, 600.0);
    tree.borrow_mut().layout(&res.borrow());
    let click = || {
        tree.borrow_mut().mouse_move(20.0, 20.0);
        tree.borrow_mut().mouse_button(MouseButton::Left, true);
        tree.borrow_mut().mouse_button(MouseButton::Left, false);
        rt.dispatch_ui_events();
        let completed = rt.eval("t", "return Completed").unwrap();
        completed.front().and_then(|v| v.as_i64().or(v.as_f64().map(|f| f as i64))).unwrap()
    };
    units.apply(&death(true, 0));
    units.apply(&control(true, 0x41, 0, 60_000, 0));

    // Short of the price the click does nothing.
    assert_eq!(click(), 0);
    assert!(units.drain_requests().is_empty());

    let wallet = AccountCurrencyUpdate { currency_type: 9, total: 10, ..Default::default() };
    units.apply(&AnyMessage::AccountCurrencyUpdate(wallet));
    assert_eq!(click(), 1);
    assert_eq!(
        units.drain_requests(),
        [ClientRequest::Resurrect(ResurrectRequest { unit_id: PLAYER, rez_type: 0x40, value: 0 })]
    );
}
