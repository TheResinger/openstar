//! A client-side interaction from the cast that opens it to 0x0805, through `CSIsLib` and the events the addon hears.

use std::collections::HashMap;
use std::rc::Rc;
use std::sync::Arc;

use openstar_lua::csi::{CsiKind, CsiRow, CsiTables};
use openstar_lua::openstar_rules::{Formulas, SpellCast, SpellCasts};
use openstar_lua::openstar_wire::{AnyMessage, RegisterWorldUnit, SpellFinish, SpellStart};
use openstar_lua::{ClientRequest, CsisLib, LuaRuntime, Units};

const PLAYER: u32 = 1;
const TERMINAL: u32 = 2;
const CONFIRM: u32 = 100;
const TAPS: u32 = 101;

/// Logs the events the stock addon listens to, with what the library answers while they fire.
const LISTENER: &str = "
    require 'CSIsLib'
    log = {}
    local self = {}
    local function note(name)
        self[name] = function(_, a, b)
            local t = CSIsLib.GetActiveCSI()
            table.insert(log, table.concat({ name, tostring(a), tostring(b), t and t.eType or 'nil',
                tostring(CSIsLib.IsCSIRunning()) }, ' '))
        end
        Apollo.RegisterEventHandler(name, name, self)
    end
    for _, name in ipairs({ 'ProgressClickWindowDisplay', 'CSIKeyPressed' }) do note(name) end
";

fn runtime() -> (LuaRuntime, Rc<Units>) {
    let row = |id, kind, threshold| CsiRow {
        id,
        kind,
        threshold,
        duration_ms: 60_000,
        increment: 100,
        window: 0,
        decay: 0,
        flags: 0,
        tap_times: [0; 2],
        effects: [0; 4],
        target_effects: [0; 5],
        caster_effects: [0; 5],
        context: "Leave?".into(),
    };
    let tables = CsiTables {
        rows: [row(357, CsiKind::YesNo, 0), row(358, CsiKind::RapidTapping, 200)]
            .map(|r| (r.id, Arc::new(r)))
            .into(),
        by_base: HashMap::from([(20651, 357), (20652, 358)]),
    };
    let spell = |base_id| SpellCast { cast_method: 5, base_id, ..Default::default() };
    let spells = SpellCasts::from_spells([(CONFIRM, spell(20651)), (TAPS, spell(20652))]);
    let units = Rc::new(Units::new(Formulas::from_rows([])).with_spells(spells).with_csi_tables(tables));
    for id in [PLAYER, TERMINAL] {
        units.apply(&AnyMessage::RegisterWorldUnit(RegisterWorldUnit { unit_id: id, ..Default::default() }));
    }
    // Registered without health they count as dead.
    units.update(PLAYER, |u| u.dead = false);
    units.assign_player(PLAYER);
    units.set_clock(10_000);
    units.drain_ui_events();
    units.drain_requests();
    let mut rt = LuaRuntime::new().unwrap();
    rt.attach_units(Rc::clone(&units));
    rt.register(CsisLib).unwrap();
    rt.eval("t", LISTENER).unwrap();
    (rt, units)
}

fn cast(units: &Units, casting_id: u32, spell4_id: u32, caster_unit_id: u32) {
    units.apply(&AnyMessage::SpellStart(SpellStart {
        casting_id,
        spell4_id,
        caster_unit_id,
        target_unit_id: TERMINAL,
        ..Default::default()
    }));
}

/// The (cast, result, base id + 1) of each 0x0805 since the last call.
fn sent(units: &Units) -> Vec<(u32, u8, u32)> {
    let of = |r| match r {
        ClientRequest::SpellInteraction(m) => (m.casting_id, m.interaction_result, m.spell4_base_id_plus_one),
        other => panic!("{other:?}"),
    };
    units.drain_requests().into_iter().map(of).collect()
}

fn text(v: &mlua::Value) -> String {
    v.as_string().map(|s| s.to_string_lossy()).unwrap_or_default()
}

fn log(rt: &LuaRuntime) -> String {
    let v = rt.eval("t", "local s = table.concat(log, '; ') log = {} return s").unwrap();
    text(&v[0])
}

#[test]
fn a_confirmation_is_answered() {
    for (answer, result) in [("true", 1), ("false", 0)] {
        let (rt, units) = runtime();
        cast(&units, 9, CONFIRM, PLAYER);
        assert_eq!(sent(&units), [(9, 3, 20652)]);
        rt.fire_unit_events();
        // The window is built before it runs.
        assert_eq!(log(&rt), "ProgressClickWindowDisplay true nil 4 false");
        let v = rt.eval("t", "return CSIsLib.GetActiveCSI().strContext, CSIsLib.IsCSIRunning()").unwrap();
        assert_eq!(text(&v[0]), "Leave?");
        assert_eq!(v[1].as_boolean(), Some(true));
        // The interact key is not its: nothing hears it.
        units.interact(true);
        // The closing event has fired when the native returns, and could still ask what closes.
        rt.eval("t", &format!("CSIsLib.CSIProcessInteraction({answer})")).unwrap();
        assert_eq!(log(&rt), "ProgressClickWindowDisplay false nil 4 false");
        assert!(rt.eval("t", "return CSIsLib.GetActiveCSI()").unwrap()[0].is_nil());
        assert_eq!(sent(&units), [(9, result, 20652)]);
        // The server ends the cast: nothing more to say.
        units.apply(&AnyMessage::SpellFinish(SpellFinish { casting_id: 9 }));
        assert_eq!(sent(&units), []);
    }
}

#[test]
fn the_server_or_a_new_cast_ends_it() {
    let (_rt, units) = runtime();
    cast(&units, 9, CONFIRM, PLAYER);
    cast(&units, 10, TAPS, PLAYER);
    assert_eq!(sent(&units), [(9, 3, 20652), (9, 0, 20652)]);
    units.apply(&AnyMessage::SpellFinish(SpellFinish { casting_id: 10 }));
    assert_eq!(sent(&units), [(10, 2, 20653)]);
    // Too soon for another of the tapping kind.
    cast(&units, 11, TAPS, PLAYER);
    assert_eq!(sent(&units), [(11, 2, 20653)]);
    units.set_clock(12_000);
    cast(&units, 12, TAPS, PLAYER);
    assert_eq!(sent(&units), []);
    // Another's cast is not ours to answer.
    cast(&units, 13, CONFIRM, TERMINAL);
    assert_eq!(sent(&units), []);
}

#[test]
fn the_interact_key_taps() {
    let (rt, units) = runtime();
    cast(&units, 9, TAPS, PLAYER);
    rt.fire_unit_events();
    log(&rt);
    units.interact(true);
    units.interact(false);
    rt.fire_unit_events();
    assert_eq!(log(&rt), "CSIKeyPressed true nil 1 false; CSIKeyPressed false nil 1 false");
    for ms in [10_010, 10_020] {
        rt.eval("t", "CSIsLib.CSIProcessInteraction(true)").unwrap();
        units.set_clock(ms);
    }
    assert_eq!(sent(&units), [(9, 3, 20653), (9, 1, 20653)]);
}
