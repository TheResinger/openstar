//! `GameLib.GetRapidTransportDestinationsForWorld` (`FUN_140707640`), `GetTaxisForWorld` (`FUN_140706f90`),
//! `GetNearestRapidTransportNodeForWorldLocation` (`FUN_140707020`) and the unlocked taxi nodes.

use std::rc::Rc;

use openstar_lua::openstar_rules::{FormulaRow, Formulas};
use openstar_lua::openstar_wire::{AnyMessage, SpellCooldown, TaxiNodeList, TaxiNodeUnlocked, TaxiNodesCleared};
use openstar_lua::path_episode::{PathData, WorldLocation};
use openstar_lua::taxi::TaxiNodeRow;
use openstar_lua::{GameInfo, GameLib, LuaRuntime, UnitState, Units};

const COOLDOWN_SPELL: u32 = 82922;

fn formulas() -> Formulas {
    let row = |ints: [u32; 5], floats: [f32; 5]| FormulaRow { ints, floats };
    Formulas::from_rows([
        (1307, row([COOLDOWN_SPELL, 82956, 0, 0, 0], [0.0; 5])),
        (1310, row([2, 10, 0, 0, 0], [40.0, 2500.0, 2.0, 0.0, 0.0])),
        (952, row([0; 5], [133.0, 0.0, 0.0, 0.0, 0.0])),
        (1323, row([0; 5], [200.0, 0.0, 0.0, 0.0, 0.0])),
    ])
}

fn node(id: u32, location: u32) -> TaxiNodeRow {
    TaxiNodeRow {
        id,
        name: format!("Node {id}"),
        world_location: location,
        content_tier: 2,
        min_level: 3,
        max_level: 8,
        ..Default::default()
    }
}

fn runtime(player: bool) -> (LuaRuntime, Rc<Units>) {
    let loc = |x: f32, world| WorldLocation { position: [x, 5.0, 0.0], world, ..Default::default() };
    let mut data = PathData::default();
    data.world_locations = [(1, loc(100.0, 22)), (2, loc(1000.0, 22)), (3, loc(0.0, 51)), (4, loc(0.0, 22))].into();
    let nodes = vec![
        // Unlocked by flag; near the player, so transport is not allowed there.
        TaxiNodeRow { flags: 1, ..node(5, 1) },
        // Unlocked at level 3; a taxi-only flight path type.
        TaxiNodeRow { auto_unlock_level: 3, flight_path_type: 1, ..node(2, 2) },
        // Another world.
        node(3, 3),
        // Type 1 nodes are not kept; flag 0x2 and the Dominion faction are left out of the list.
        TaxiNodeRow { node_type: 1, ..node(4, 4) },
        TaxiNodeRow { flags: 2, ..node(6, 4) },
        TaxiNodeRow { faction: 2, ..node(7, 4) },
        // Exile, and too high a level.
        TaxiNodeRow { faction: 1, auto_unlock_level: 9, flight_path_type: 2, ..node(8, 4) },
    ];
    let units = Rc::new(Units::new(formulas()).with_path_data(data).with_taxi_nodes(nodes));
    if player {
        units.insert(1, UnitState { kind: 20, level: 5, initial_faction: 167, ..Default::default() });
        units.set_player(Some(1));
        units.set_player_position([0.0, 5.0, 0.0]);
    }
    let info = Rc::new(GameInfo::default());
    info.world_id.set(22);
    let mut rt = LuaRuntime::new().unwrap();
    rt.attach_units(Rc::clone(&units));
    rt.register(GameLib::new(info)).unwrap();
    (rt, units)
}

const DUMP: &str = "local l = require('GameLib').GetRapidTransportDestinationsForWorld(...) \
    if l == nil then return 'nil' end local out = {} \
    local function m(v) return v and (v:GetMoneyType() .. '/' .. v:GetAccountCurrencyType() .. '/' .. v:GetAmount()) \
      or '-' end \
    for i, e in ipairs(l) do out[#out + 1] = table.concat({i, e.idNode, e.eType, e.strName, tostring(e.bUnlocked), \
      e.nRecommendedMinLevel, e.nRecommendedMaxLevel, tostring(e.nAutoUnlockLevel), \
      tostring(e.bRapidTransportAllowed), \
      tostring(e.bTransportAllowed), tostring(e.bTaxiAllowed), m(e.monCostRapidTransport), \
      m(e.monAltCostRapidTransport), e.tLocation.x .. ',' .. e.tLocation.y .. ',' .. e.tLocation.z, \
      e.idMapZone}, ' ') end \
    return table.concat(out, ' | ')";

fn dump(rt: &LuaRuntime, world: Option<u32>) -> String {
    let f = rt.eval("t", &format!("return function(...) {DUMP} end")).unwrap();
    let f = match f.into_iter().next().unwrap() {
        mlua::Value::Function(f) => f,
        v => panic!("{v:?}"),
    };
    let v: String = f.call(world).unwrap();
    v
}

#[test]
fn destinations_without_a_player() {
    let (rt, _) = runtime(false);
    assert_eq!(dump(&rt, None), "nil");
    assert_eq!(dump(&rt, Some(99)), "nil");
    // Without a player: faction-0 nodes only, unlocked by flag alone, no prices, no transport.
    assert_eq!(
        dump(&rt, Some(22)),
        "1 2 1 Node 2 false 3 8 3 nil nil true - - 1000,5,0 0 | \
         2 5 0 Node 5 true 3 8 nil true false true - - 100,5,0 0"
    );
}

#[test]
fn destinations_with_prices() {
    let (rt, units) = runtime(true);
    // Credits: tier 2 * 40 * 133 = 10640, plus the distance in the player's world.
    assert_eq!(
        dump(&rt, Some(22)),
        "1 2 1 Node 2 true 3 8 3 nil nil true - - 1000,5,0 0 | \
         2 5 0 Node 5 true 3 8 nil true false true 1/0/10740 - 100,5,0 0 | \
         3 8 2 Node 8 false 3 8 9 true false nil 1/0/10640 - 0,5,0 0"
    );
    // Another world: plus tier * 2500.
    assert_eq!(dump(&rt, Some(51)), "1 3 0 Node 3 false 3 8 nil true false true 1/0/15640 - 0,5,0 0");
    // On the rapid transport cooldown: account currency 9 (2 + tier - 1), with credits as the alternative.
    units.apply(&AnyMessage::SpellCooldown(SpellCooldown {
        r#type: 1,
        spell4_id: COOLDOWN_SPELL,
        cooldown_id: COOLDOWN_SPELL,
        duration_ms: 60_000,
    }));
    assert_eq!(dump(&rt, Some(51)), "1 3 0 Node 3 false 3 8 nil true false true 15/9/3 1/0/15640 0,5,0 0");
}

#[test]
fn the_rapid_transport_cooldown_in_seconds() {
    let cooldown =
        |rt: &LuaRuntime| format!("{:?}", rt.eval("t", "return require('GameLib').GetRapidTransportCooldown()").unwrap());
    let (rt, _) = runtime(false);
    assert_eq!(cooldown(&rt), "MultiValue([Integer(0)])");
    let (rt, units) = runtime(true);
    assert_eq!(cooldown(&rt), "MultiValue([Integer(0)])");
    let cd = |r#type, cooldown_id| SpellCooldown { r#type, spell4_id: 1, cooldown_id, duration_ms: 90_000 };
    // A group cooldown with that id does not count; the spell cooldown does (seconds as the client's float).
    units.apply(&AnyMessage::SpellCooldown(cd(2, COOLDOWN_SPELL)));
    assert_eq!(cooldown(&rt), "MultiValue([Integer(0)])");
    units.apply(&AnyMessage::SpellCooldown(cd(1, COOLDOWN_SPELL)));
    assert_eq!(cooldown(&rt), "MultiValue([Number(90.00000762939453)])");
    units.set_clock(units.clock() + 30_000);
    assert_eq!(cooldown(&rt), "MultiValue([Number(60.000003814697266)])");
}

fn eval(rt: &LuaRuntime, code: &str) -> String {
    format!("{:?}", rt.eval("t", code).unwrap())
}

const TAXIS: &str = "local l = require('GameLib').GetTaxisForWorld(...) if l == nil then return 'nil' end \
    local out = {} for _, e in ipairs(l) do out[#out + 1] = e.idNode .. '=' .. tostring(e.bUnlocked) end \
    return table.concat(out, ' ')";

#[test]
fn taxis_and_their_unlocked_set() {
    let (rt, units) = runtime(true);
    let taxis = |world: &str| eval(&rt, &format!("return (function(...) {TAXIS} end)({world})"));
    // The taxi list keeps type 1 but not type 2; flag 0x2 and the Dominion node are left out. Node 2 by level, node 5
    // by flag.
    assert_eq!(taxis(""), r#"MultiValue([String("2=true 4=false 5=true 8=false")])"#);
    assert_eq!(taxis("22"), taxis(""));
    assert_eq!(taxis("51"), r#"MultiValue([String("3=false")])"#);
    assert_eq!(taxis("99"), r#"MultiValue([String("nil")])"#);
    // The list drops the other faction's node (7) and ids with no taxi entry (99); it replaces the set.
    units.apply(&AnyMessage::TaxiNodeUnlocked(TaxiNodeUnlocked { taxi_node_id: 8 }));
    units.apply(&AnyMessage::TaxiNodeList(TaxiNodeList { taxi_node_ids: vec![4, 7, 3, 99, 6] }));
    assert_eq!(units.unlocked_taxi_nodes(), [3, 4, 6]);
    assert_eq!(taxis(""), r#"MultiValue([String("2=true 4=true 5=true 8=false")])"#);
    units.apply(&AnyMessage::TaxiNodeUnlocked(TaxiNodeUnlocked { taxi_node_id: 8 }));
    assert_eq!(taxis(""), r#"MultiValue([String("2=true 4=true 5=true 8=true")])"#);
    units.apply(&AnyMessage::TaxiNodesCleared(TaxiNodesCleared {}));
    assert!(units.unlocked_taxi_nodes().is_empty());
}

#[test]
fn the_nearest_rapid_transport_node() {
    let (rt, _) = runtime(true);
    let nearest = |args: &str| {
        eval(
            &rt,
            &format!(
                "local e = require('GameLib').GetNearestRapidTransportNodeForWorldLocation({args}) \
                 return e and e.idNode or 'nil'"
            ),
        )
    };
    // Nodes 2 (x 1000), 5 (x 100) and 8 (x 0) are listed in world 22; only x and z count.
    assert_eq!(nearest("22, {x = 900, y = 1e9, z = 0}"), "MultiValue([Integer(2)])");
    assert_eq!(nearest("22, {x = 60, z = 0}"), "MultiValue([Integer(5)])");
    assert_eq!(nearest("22, {x = 10, z = 30}"), "MultiValue([Integer(8)])");
    assert_eq!(nearest("51, {x = 10, z = 30}"), "MultiValue([Integer(3)])");
    assert_eq!(nearest("99, {x = 10, z = 30}"), r#"MultiValue([String("nil")])"#);
    for bad in ["22, 5", "22, {x = '1', z = 0}", "22, {x = 1}"] {
        let code = format!("return require('GameLib').GetNearestRapidTransportNodeForWorldLocation({bad})");
        let err = rt.eval("t", &code);
        assert!(format!("{:?}", err.unwrap_err()).contains("Invalid position table"), "{bad}");
    }
}
