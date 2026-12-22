//! The Primal Matrix node store (`FUN_1404d64d0`), 0x06DF PrimalMatrixStateUpdate (`FUN_1404d6af0`) and the
//! `MatrixWindow` methods over them: `GetStarterNode` (`FUN_1406e9b70`), the allocation counts (`FUN_1406eb160`,
//! `FUN_1406eb230`, `FUN_1406eb2c0`) and `GetAllRewards` (`FUN_1406eb610`).

use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;

use openstar_lua::openstar_rules::Formulas;
use openstar_lua::openstar_ui::{MatrixData, MouseButton, UiFiles, UiResources, WindowTree};
use openstar_lua::openstar_wire::{
    AnyMessage, PlayerCounterUpdate, PrimalMatrixStateUpdate, RegisterUnitKind20, RegisterUnitKindBody, RegisterWorldUnit,
};
use openstar_lua::primal_matrix::{visual_type, MatrixNodeRow, MatrixRewardSlot, PrimalMatrixTables};
use openstar_lua::reward_property::StaticRewardTables;
use openstar_lua::unit_property::PropertyRow;
use openstar_lua::{LuaRuntime, Units};

struct Files(HashMap<String, String>);

impl UiFiles for Files {
    fn read(&self, path: &str) -> Option<Vec<u8>> {
        self.0
            .iter()
            .find(|(k, _)| k.eq_ignore_ascii_case(path))
            .map(|(_, v)| v.as_bytes().to_vec())
    }
    fn list(&self, _dir: &str) -> Vec<String> {
        Vec::new()
    }
}

const FORMS: &str = r#"<Forms>
  <Form Class="Window" Name="Main" RAnchorOffset="300" BAnchorOffset="300">
    <Control Class="MatrixWindow" Name="Matrix" RAnchorOffset="200" BAnchorOffset="200"/>
  </Form>
</Forms>"#;

fn node(id: u32, position: (i32, i32), flags: u32, max: u32, costs: [u32; 4], reward: u32) -> MatrixNodeRow {
    MatrixNodeRow {
        id,
        position,
        kind: 0,
        flags,
        max_allocations: max,
        costs,
        rewards: [reward; 6],
    }
}

fn slot(kind: u32, object: u32, value: f32) -> MatrixRewardSlot {
    MatrixRewardSlot {
        kind,
        object,
        sub_object: 0,
        value,
    }
}

/// The starter (1) at the origin, a neighbour (2), a far node (3) and a sector (9, dropped from the store).
fn tables() -> PrimalMatrixTables {
    let nodes = vec![
        node(1, (0, 0), 1, 1, [5000, 0, 0, 0], 10),
        node(2, (1, 0), 0, 3, [0, 0, 5000, 0], 11),
        MatrixNodeRow {
            id: 9,
            position: (0, 1),
            kind: 1,
            ..Default::default()
        },
        node(3, (5, 5), 0, 2, [0, 5000, 0, 0], 0),
    ];
    let rewards = HashMap::from([
        (
            10,
            [slot(2, 0, 2.0), slot(3, 0, 1.0), slot(5, 7, 1.5), slot(4, 88, 0.0)],
        ),
        (
            11,
            [slot(1, 33, 0.5), slot(5, 8, 1.0), slot(0, 0, 0.0), slot(0, 0, 0.0)],
        ),
    ]);
    PrimalMatrixTables::new(nodes, rewards)
}

fn runtime(units: &Rc<Units>) -> LuaRuntime {
    let mut rt = LuaRuntime::new().unwrap();
    rt.attach_units(Rc::clone(units));
    let tree = Rc::new(RefCell::new(WindowTree::new(&["Top", "DefaultStratum"])));
    let res = Rc::new(RefCell::new(UiResources::empty()));
    rt.attach_ui(
        tree,
        res,
        Rc::new(Files(HashMap::from([(
            "UI/Test/Test.xml".to_owned(),
            FORMS.to_owned(),
        )]))),
    );
    rt.exec(
        "Test",
        "t.lua",
        br#"W = Apollo.LoadForm(XmlDoc.CreateFromFile("UI/Test/Test.xml"), "Main", nil, {})"#,
    )
    .unwrap();
    rt
}

fn eval(rt: &LuaRuntime, code: &str) -> String {
    format!("{:?}", rt.eval("t", code).unwrap())
}

fn add_player(units: &Units, class: u32) {
    let m = RegisterWorldUnit {
        unit_id: 7,
        kind_body_08: RegisterUnitKindBody::PlayerCandidate(RegisterUnitKind20::default()),
        ..Default::default()
    };
    assert!(units.apply(&AnyMessage::RegisterWorldUnit(m)));
    units.update(7, |u| u.class_id = class);
    units.set_player(Some(7));
}

fn ranks(ids: &[u32], allocations: &[u8]) -> AnyMessage {
    AnyMessage::PrimalMatrixStateUpdate(PrimalMatrixStateUpdate {
        node_ids: ids.to_vec(),
        allocations: allocations.to_vec(),
        bonus_amp_power: 0,
    })
}

#[test]
fn a_node_s_colour_is_its_only_cost() {
    assert_eq!(visual_type([5000, 0, 0, 0]), 0);
    assert_eq!(visual_type([0, 0, 5000, 0]), 1);
    assert_eq!(visual_type([0, 5000, 0, 0]), 2);
    assert_eq!(visual_type([0, 0, 0, 5000]), 3);
    assert_eq!(visual_type([0, 0, 0, 0]), 4);
    assert_eq!(visual_type([10, 10, 0, 0]), 4);
}

#[test]
fn the_store_drops_sectors_and_fails_on_a_shared_position() {
    let ids: Vec<u32> = tables().nodes().iter().map(|n| n.id).collect();
    assert_eq!(ids, [1, 2, 3]);
    let clash = PrimalMatrixTables::new(
        vec![node(1, (0, 0), 1, 1, [0; 4], 0), node(2, (0, 0), 0, 1, [0; 4], 0)],
        HashMap::new(),
    );
    assert!(clash.nodes().is_empty());
}

#[test]
fn the_starter_node_is_unlocked_and_priced() {
    let units = Rc::new(Units::new(Formulas::from_rows([])).with_primal_matrix(tables()));
    let rt = runtime(&units);
    assert_eq!(
        eval(
            &rt,
            "local n = W:FindChild('Matrix'):GetStarterNode() \
             return n.id, n.eVisualType, n.eState, n.nAllocations, n.nMaxAllocations, n.nSavedAllocations, \
             n.tPrice.monRed:GetAmount(), n.tPrice.monRed:GetMoneyType(), n.tPrice.monBlue:GetMoneyType(), \
             n.tPrice.monGreen:GetAmount(), n.arCurrentRewards, n.arNextRewards"
        ),
        "MultiValue([Integer(1), Integer(0), Integer(1), Integer(0), Integer(1), Integer(0), Integer(5000), \
         Integer(11), Integer(12), Integer(0), Nil, Nil])"
    );
    // No starter row: nil.
    let empty = Rc::new(Units::new(Formulas::from_rows([])));
    assert_eq!(
        eval(&runtime(&empty), "return W:FindChild('Matrix'):GetStarterNode()"),
        "MultiValue([Nil])"
    );
}

#[test]
fn saved_ranks_complete_nodes_and_unlock_their_neighbours() {
    let units = Rc::new(Units::new(Formulas::from_rows([])).with_primal_matrix(tables()));
    let rt = runtime(&units);
    let counts = "local m = W:FindChild('Matrix') \
                  return m:GetAllocationCount(), m:GetPendingAllocationCount(), m:GetTotalAllocationCount()";
    assert_eq!(eval(&rt, counts), "MultiValue([Integer(0), Integer(0), Integer(6)])");
    units.apply(&ranks(&[1, 2], &[1, 2]));
    assert_eq!(units.primal_matrix_rank(2), 2);
    assert_eq!(eval(&rt, counts), "MultiValue([Integer(3), Integer(0), Integer(6)])");
    // The window's own ranks follow with `Revert`, which the stock addon calls on `PrimalMatrixUpdated`.
    assert_eq!(eval(&rt, "return W:FindChild('Matrix'):GetStarterNode().nAllocations"), "MultiValue([Integer(0)])");
    rt.exec("Test", "r.lua", b"W:FindChild('Matrix'):Revert()").unwrap();
    assert_eq!(
        eval(
            &rt,
            "local n = W:FindChild('Matrix'):GetStarterNode() return n.eState, n.nSavedAllocations"
        ),
        "MultiValue([Integer(3), Integer(1)])"
    );
    // An unknown id stops the update there.
    units.apply(&ranks(&[3, 99, 2], &[1, 1, 0]));
    assert_eq!((units.primal_matrix_rank(3), units.primal_matrix_rank(2)), (1, 2));
}

/// A sector at (0, 1) with its whole ring (ids 1 to 6 clockwise from the top) and a bridge (8) on its upper left node.
fn sector_tables() -> PrimalMatrixTables {
    let ring = [(0, 0), (1, 0), (1, 1), (0, 2), (-1, 2), (-1, 1)];
    let mut nodes: Vec<MatrixNodeRow> =
        ring.into_iter().zip(1..).map(|(at, id)| node(id, at, u32::from(id == 1), 1, [5000, 0, 0, 0], 10)).collect();
    nodes.push(MatrixNodeRow { id: 7, position: (0, 1), kind: 1, ..Default::default() });
    nodes.push(MatrixNodeRow { kind: 2, ..node(8, (-2, 1), 0, 1, [0, 0, 0, 5000], 11) });
    let none = slot(0, 0, 0.0);
    let rewards = HashMap::from([(10, [slot(5, 7, 1.5), none, none, none]), (11, [slot(3, 0, 1.0), none, none, none])]);
    PrimalMatrixTables::new(nodes, rewards)
}

/// Window `M`'s graph.
fn matrix(rt: &LuaRuntime) -> MatrixData {
    let ui = rt.ui().unwrap();
    let tree = ui.tree.borrow();
    let id = tree.shown_matrices()[0];
    tree.get(id).unwrap().matrix.as_deref().unwrap().clone()
}

#[test]
fn the_graph_joins_bridges_to_rings_and_rings_round_sectors() {
    let units = Rc::new(Units::new(Formulas::from_rows([])).with_primal_matrix(sector_tables()));
    add_player(&units, 1);
    let rt = runtime(&units);
    rt.update(0.0);
    let m = matrix(&rt);
    assert_eq!(m.nodes[6].hex, (-2, 1));
    assert_eq!(m.nodes[6].icon, "IconSprites:Icon_ItemMisc_PrimalMatrix_AMP");
    assert_eq!(m.nodes[0].icon, "", "a stat's node has only its button");
    // The bridge touches only the upper left node, and is further left.
    let own: Vec<_> = m.links.iter().filter(|l| l.path.is_none()).map(|l| (l.from, l.to, l.lit)).collect();
    assert_eq!(own, [(6, 5, false)]);
    assert_eq!((m.sectors.len(), m.sectors[0].hex, m.sectors[0].state), (1, (0, 1), 1), "the starter unlocks it");
    let mut ends: Vec<_> = m.links.iter().filter_map(|l| Some((l.path?.1, l.from, l.to))).collect();
    ends.sort();
    assert_eq!(ends, [(0, 0, 1), (1, 1, 2), (2, 3, 2), (3, 4, 3), (4, 5, 4), (5, 5, 0)]);
    // Paths and links light up between ranked nodes.
    units.apply(&ranks(&[1, 2, 6, 8], &[1, 1, 1, 1]));
    rt.exec("Test", "r.lua", b"W:FindChild('Matrix'):Revert()").unwrap();
    let m = matrix(&rt);
    let mut lit: Vec<_> = m.links.iter().filter(|l| l.lit).map(|l| l.path.map(|p| p.1)).collect();
    lit.sort();
    assert_eq!(lit, [None, Some(0), Some(5)]);
    units.apply(&ranks(&[3, 4, 5], &[1, 1, 1]));
    rt.exec("Test", "r.lua", b"W:FindChild('Matrix'):Revert()").unwrap();
    assert_eq!(matrix(&rt).sectors[0].state, 2);
}

/// The player holds 5000 red essence: enough for one rank on the ring.
#[test]
fn a_click_allocates_and_tells_the_addon() {
    let units = Rc::new(Units::new(Formulas::from_rows([])).with_primal_matrix(sector_tables()));
    add_player(&units, 1);
    units.apply(&AnyMessage::PlayerCounterUpdate(PlayerCounterUpdate {
        r#type: 10,
        value: 5000,
        ..Default::default()
    }));
    let rt = runtime(&units);
    rt.exec(
        "Test",
        "u.lua",
        br#"M, Log = W:FindChild('Matrix'), {}
            H = {}
            for _, name in ipairs({ "NodeAllocationChanged", "CantAffordNodeAllocation", "NodeDeallocationPrevented" }) do
                H[name] = function(_, _, _, ...) table.insert(Log, table.concat({ name, ... }, " ")) end
                M:AddEventHandler(name, name, H)
            end
            function State()
                local log = table.concat(Log, "; ") Log = {}
                local n = M:GetNodeAtHexCoord(0, 0)
                return log, M:HasPendingChanges(), M:GetTotalPendingCosts().nRed, M:GetPendingAllocationCount(), n.eState
            end"#,
    )
    .unwrap();
    rt.exec("Test", "z.lua", b"M:GetWidth()").unwrap();
    rt.update(0.0);
    let click = |button| {
        {
            let ui = rt.ui().unwrap();
            let mut tree = ui.tree.borrow_mut();
            tree.mouse_move(100.0, 100.0);
            tree.mouse_button(button, true);
            tree.mouse_button(button, false);
        }
        rt.dispatch_ui_events();
        eval(&rt, "return State()")
    };
    let state = |log: &str, pending: bool, red: u32, ranks: u32, state: u32| {
        format!("MultiValue([String({log:?}), Boolean({pending}), Integer({red}), Integer({ranks}), Integer({state})])")
    };
    assert_eq!(click(MouseButton::Left), state("NodeAllocationChanged 1 0 1", true, 5000, 1, 3));
    assert_eq!(click(MouseButton::Left), state("", true, 5000, 1, 3), "at its highest rank");
    // Its neighbour costs as much again.
    rt.exec("Test", "p.lua", b"M:SetPan(4, 45)").unwrap();
    assert_eq!(click(MouseButton::Left), state("CantAffordNodeAllocation 2", true, 5000, 1, 3));
    rt.exec("Test", "p.lua", b"M:SetPan(100, 100)").unwrap();
    assert_eq!(click(MouseButton::Right), state("NodeAllocationChanged 1 1 0", false, 0, 0, 1));
    click(MouseButton::Left);
    rt.exec("Test", "r.lua", b"M:Revert()").unwrap();
    assert_eq!(eval(&rt, "return State()"), state("", false, 0, 0, 1));
}

#[test]
fn the_view_is_the_scripts_to_set() {
    let units = Rc::new(Units::new(Formulas::from_rows([])).with_primal_matrix(sector_tables()));
    let rt = runtime(&units);
    let view = "M = W:FindChild('Matrix') local p = M:GetPan() return M:GetZoom(), p.nX, p.nY";
    assert_eq!(eval(&rt, view), "MultiValue([Integer(1), Integer(100), Integer(100)])");
    rt.exec("Test", "v.lua", b"M:SetZoom(0.75) M:SetPan(20, 30)").unwrap();
    assert_eq!(eval(&rt, view), "MultiValue([Number(0.75), Integer(20), Integer(30)])");
    rt.exec("Test", "v.lua", b"M:ResetZoom()").unwrap();
    assert_eq!(eval(&rt, view), "MultiValue([Integer(1), Integer(20), Integer(30)])");
    let bad = rt.eval("t", "return pcall(M.SetNodeButtonTemplate, M, 6, 0, 'x')").unwrap();
    assert!(format!("{bad:?}").contains("Invalid node type"), "{bad:?}");
}

#[test]
fn a_shown_window_gets_the_graph_and_finds_the_node_under_a_point() {
    let units = Rc::new(Units::new(Formulas::from_rows([])).with_primal_matrix(sector_tables()));
    add_player(&units, 1);
    let rt = runtime(&units);
    rt.exec(
        "Test",
        "u.lua",
        br#"M = W:FindChild('Matrix')
            M:SetNodeButtonTemplate(3, 1, "Node_Purple_Unlocked")
            M:HighlightRewardNodes(3, 0)
            function At(x, y)
                local h = M:GetMousePointToHexCoord(x, y)
                local n = M:GetNodeAtHexCoord(h.nX, h.nY)
                return h.nX, h.nY, n and n.id
            end"#,
    )
    .unwrap();
    // The window is 200 by 200, its middle hex (0, 0), the starter.
    assert_eq!(eval(&rt, "M:GetWidth() return At(100, 100)"), "MultiValue([Integer(0), Integer(0), Integer(1)])");
    assert_eq!(eval(&rt, "return At(196, 155)"), "MultiValue([Integer(1), Integer(0), Integer(2)])");
    assert_eq!(eval(&rt, "return At(100, 10)"), "MultiValue([Integer(0), Integer(-1), Nil])");
    rt.update(0.0);
    let m = matrix(&rt);
    assert_eq!((m.nodes.len(), m.links.len(), m.sectors.len()), (7, 7, 1));
    assert_eq!(m.buttons[3][1], "Node_Purple_Unlocked");
    assert_eq!(m.highlighted, [6]);
    rt.exec("Test", "v.lua", b"M:UnhighlightRewardNodes()").unwrap();
    assert!(matrix(&rt).highlighted.is_empty());
}

#[test]
fn a_node_s_rewards_follow_the_player_s_class() {
    let mut props = HashMap::new();
    props.insert(
        7,
        PropertyRow {
            flags: 0x24,
            ..Default::default()
        },
    );
    // Not a matrix stat (no 0x20 / 0x40).
    props.insert(
        8,
        PropertyRow {
            flags: 0x04,
            ..Default::default()
        },
    );
    let mut statics = StaticRewardTables::default();
    statics.value_types.insert(33, 1);
    let units = Rc::new(
        Units::new(Formulas::from_rows([]))
            .with_primal_matrix(tables())
            .with_property_rows(props)
            .with_static_reward_tables(statics),
    );
    let rt = runtime(&units);
    // No player: nil.
    assert_eq!(
        eval(&rt, "return W:FindChild('Matrix'):GetAllRewards()"),
        "MultiValue([Nil])"
    );
    add_player(&units, 1);
    units.apply(&ranks(&[1, 2], &[1, 1]));
    rt.exec("Test", "r.lua", b"W:FindChild('Matrix'):Revert()").unwrap();
    assert_eq!(
        eval(
            &rt,
            "local r = W:FindChild('Matrix'):GetAllRewards() \
             return r[2].nCurrent, r[2].nMax, r[3].nCurrent, r[3].nMax, r[5][7].fCurrent, r[5][7].fMax, r[5][8], \
             r[1][33].fCurrent, r[1][33].fMax, #r[4], r[4][1].nCurrent, r[4][1].nMax, type(r[4][1].spellAbility)"
        ),
        "MultiValue([Integer(2), Integer(2), Integer(1), Integer(1), Number(1.5), Number(1.5), Nil, Number(0.5), \
         Number(1.5), Integer(1), Integer(1), Integer(1), String(\"userdata\")])"
    );
    // The starter is at its maximum rank: its current rewards, no next ones. The ability unlock is left out.
    assert_eq!(
        eval(
            &rt,
            "local n = W:FindChild('Matrix'):GetStarterNode() local c = n.arCurrentRewards \
             return #c, c[1].eType, c[1].nAbilityPoints, c[2].nAMPPoints, c[3].tUnitProperty.idProperty, \
             c[3].tUnitProperty.fValue, n.arNextRewards"
        ),
        "MultiValue([Integer(3), Integer(2), Integer(2), Integer(1), Integer(7), Number(1.5), Nil])"
    );
}
