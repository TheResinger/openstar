//! `LiveEventsLib.GetBonusLiveEventList` (`FUN_1406f37f0`) and the `Game.LiveEvent` object, over the public events
//! 0x0700 lists.

use std::collections::BTreeMap;
use std::rc::Rc;

use openstar_lua::live_event::{LiveEventRow, LiveEventTables};
use openstar_lua::openstar_rules::Formulas;
use openstar_lua::openstar_wire::{ActivePublicEventState, AnyMessage};
use openstar_lua::path_episode::{PathData, WorldLocation};
use openstar_lua::public_event::PublicEventTables;
use openstar_lua::{LiveEventsLib, LuaRuntime, UnitState, Units};

const PLAYER: u32 = 1;

/// Live event 14 is a bonus event of public events 671 (its progress) and 672; 15 is not one, of public event 673.
fn runtime() -> (LuaRuntime, Rc<Units>) {
    let bonus = LiveEventRow {
        flags: 0x24,
        max_value: 100,
        parent: 15,
        name: "Winterfest".into(),
        summary: "Buy things".into(),
        title_sprite: "Title".into(),
        currency: 9,
        currency_tooltip: "Tooltip_Key".into(),
        locations: [60, 61],
        items: vec![85120, 84815],
        ..Default::default()
    };
    let rows = BTreeMap::from([(14, bonus), (15, LiveEventRow { flags: 0x8, ..Default::default() })]);
    let events = PublicEventTables {
        events: [(671, false), (672, false), (673, true)].into(),
        types: [(671, 16), (672, 2), (673, 16)].into(),
        live_events: [(671, 14), (672, 14), (673, 15)].into(),
        ..Default::default()
    };
    let mut path = PathData::default();
    path.world_locations.insert(60, WorldLocation { position: [1.0, 2.0, 3.0], ..Default::default() });
    let units = Rc::new(
        Units::new(Formulas::from_rows([]))
            .with_public_event_tables(events)
            .with_live_event_tables(LiveEventTables { rows })
            .with_path_data(path),
    );
    units.insert(PLAYER, UnitState { kind: 20, initial_faction: 167, ..Default::default() });
    units.set_player(Some(PLAYER));
    let mut rt = LuaRuntime::new().unwrap();
    rt.attach_units(Rc::clone(&units));
    rt.register(LiveEventsLib).unwrap();
    rt.register_catalog().unwrap();
    (rt, units)
}

fn eval(rt: &LuaRuntime, code: &str) -> Vec<String> {
    rt.eval("t", code).unwrap().iter().map(|v| format!("{v:?}")).collect()
}

const LIST: &str = "local t = {} for i, e in ipairs(require('LiveEventsLib').GetBonusLiveEventList()) do \
                    t[i] = e:GetId() end return table.concat(t, ' ')";

/// 0x0700 for `id`, and the names of the events it fires.
fn set(units: &Units, id: u32, active: bool) -> Vec<String> {
    units.apply(&AnyMessage::ActivePublicEventState(ActivePublicEventState { public_event_id: id, active }));
    units.drain_ui_events().into_iter().map(|e| e.name.to_string()).collect()
}

#[test]
fn a_bonus_event_runs_while_one_of_its_public_events_is_active() {
    let (rt, units) = runtime();
    assert_eq!(eval(&rt, LIST), [r#"String("")"#]);
    assert_eq!(set(&units, 671, true), ["PublicEventStart", "BonusEventsChanged"]);
    assert_eq!(eval(&rt, LIST), [r#"String("14")"#]);
    // A second public event of it changes nothing, and an event without the flag is not listed.
    assert_eq!(set(&units, 672, true), ["PublicEventStart"]);
    assert_eq!(set(&units, 673, true), ["PublicEventStart"]);
    assert_eq!(eval(&rt, LIST), [r#"String("14")"#]);
    assert_eq!(set(&units, 671, false), ["PublicEventCleared"]);
    assert_eq!(set(&units, 672, false), ["PublicEventCleared", "BonusEventsChanged"]);
    assert_eq!(eval(&rt, LIST), [r#"String("")"#]);
}

#[test]
fn the_object_answers_its_row() {
    let (rt, units) = runtime();
    set(&units, 671, true);
    rt.eval("t", "E = require('LiveEventsLib').GetBonusLiveEventList()[1]").unwrap();
    assert_eq!(
        eval(&rt, "return E:GetName(), E:GetSummary(), E:GetTitleSprite(), E:GetMaxValue(), E:ShouldSucceedOnExpire()"),
        [r#"String("Winterfest")"#, r#"String("Buy things")"#, r#"String("Title")"#, "Integer(100)", "Boolean(true)"]
    );
    assert_eq!(
        eval(&rt, "return E:GetEarnedCurrencyType(), E:GetEarnedCurrencyTooltip(), E:GetParent():GetId(), E:GetParent():GetParent()"),
        ["Integer(9)", r#"String("Tooltip_Key")"#, "Integer(15)", "Nil"]
    );
    assert_eq!(
        eval(&rt, "local t = E:GetDisplayItems() return #t.tItems, #t.tStoreLinks, E:GetActivePublicEvent() ~= nil"),
        ["Integer(2)", "Integer(0)", "Boolean(true)"]
    );
    assert_eq!(
        eval(&rt, "local l = require 'LiveEvent' return l.is(E), l.is({}), E == E, E == E:GetParent()"),
        ["Boolean(true)", "Boolean(false)", "Boolean(true)", "Boolean(false)"]
    );
    // The start location is the player's faction's; the Dominion's has no row here.
    let at = "local t = E:GetStartLocation() return t and t.tPosition.z, t and t.nMapZoneId";
    assert_eq!(eval(&rt, at), ["Integer(3)", "Integer(0)"]);
    units.update(PLAYER, |u| u.initial_faction = 166);
    assert_eq!(eval(&rt, at), ["Nil", "Nil"]);
}
