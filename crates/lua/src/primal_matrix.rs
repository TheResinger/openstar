//! The Primal Matrix: the node store (`DAT_140c65a50`) built from `PrimalMatrixNode.tbl` by `FUN_1404d64d0`, the
//! player's saved ranks from 0x06DF PrimalMatrixStateUpdate (`FUN_1404d6af0`,
//! `spec/protocol/0x06DF-PrimalMatrixStateUpdate.md`), and the `MatrixWindow` node records and reward tables its
//! methods return.
//!
//! The store keeps every row whose `primalMatrixNodeTypeEnum` is not 1 (those are the sectors), in row order, keyed
//! by id and by its hex position (`positionX`, `positionY`); a second row at a position fails the whole store. Each
//! node's six neighbours are the nodes at the offsets `DAT_140c49e40` lists.
//!
//! The window constructor (`FUN_1406dfad0`) makes one record per node (`FUN_1406df690`), which [`Units::matrix_nodes`]
//! gives: its visual type comes from which essence costs it has, and it starts at the saved rank. The records, their
//! ranks and states are the window's own after that (`openstar_ui::matrix`, `spec/rules/matrix-window.md`); [`graph`]
//! makes them when a window is first used and keeps what they read of the store and the player's essence up to date.
//!
//! **PROVISIONAL:** the AMP power bonus 0x06DF carries (`world + 0x6e68`) is not kept, and AbilityUnlock (4) rewards are
//! left out of a node's reward lists (`FUN_1406e8a60` checks them against the Ability Book, `FUN_1403acd90`). Saving
//! the ranks (the `SavePrimalMatrix` confirm button) is not built: its message is not known.

use std::collections::{BTreeMap, HashMap};

use mlua::{Lua, Table, UserDataMethods, Value, Variadic};
use openstar_ui::{MatrixData, MatrixNode, WindowId};
use openstar_wire::AnyMessage;

use crate::buff::LuaSpell;
use crate::money::Money;
use crate::unit::{units, Units};
use crate::window::{laid_out, number_arg, ui, wnd_arg, Wnd};

/// A `PrimalMatrixNode.tbl` row.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct MatrixNodeRow {
    /// `ID`.
    pub id: u32,
    /// `positionX` / `positionY`: the hex column and row.
    pub position: (i32, i32),
    /// `primalMatrixNodeTypeEnum`: 0 for a node of a sector's ring, 1 for a sector, 2 for a bridge between sectors.
    pub kind: u32,
    /// `flags`: bit 0 marks the starter node.
    pub flags: u32,
    /// `maxAllocations` (`+0x14`).
    pub max_allocations: u32,
    /// `costRedEssence`, `costBlueEssence`, `costGreenEssence`, `costPurpleEssence` (`+0x18..+0x24`).
    pub costs: [u32; 4],
    /// `primalMatrixRewardIdWarrior`, `Engineer`, `Esper`, `Medic`, `Stalker`, `Spellslinger` (`+0x28..+0x3c`).
    pub rewards: [u32; 6],
}

/// One of a `PrimalMatrixReward.tbl` row's four rewards.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct MatrixRewardSlot {
    /// `primalMatrixRewardTypeEnumN` (`CodeEnumPrimalMatrixRewardType`).
    pub kind: u32,
    /// `objectIdN`.
    pub object: u32,
    /// `subObjectIdN`.
    pub sub_object: u32,
    /// `valueN`: the amount per rank.
    pub value: f32,
}

/// The node store and the reward rows.
#[derive(Debug, Clone, Default)]
pub struct PrimalMatrixTables {
    nodes: Vec<MatrixNodeRow>,
    by_id: HashMap<u32, usize>,
    by_position: HashMap<(i32, i32), usize>,
    rewards: HashMap<u32, [MatrixRewardSlot; 4]>,
    /// The sectors' positions, which the store leaves out; the window draws them.
    sectors: Vec<(i32, i32)>,
}

impl PrimalMatrixTables {
    /// `FUN_1404d64d0`: the store from the node rows in table order, and the reward rows by `ID`. Empty when two
    /// nodes share a position (the store then fails to build, `FUN_1404d6c40`).
    pub fn new(rows: Vec<MatrixNodeRow>, rewards: HashMap<u32, [MatrixRewardSlot; 4]>) -> PrimalMatrixTables {
        let mut out = PrimalMatrixTables {
            rewards,
            ..Default::default()
        };
        for row in rows {
            if row.kind == 1 {
                out.sectors.push(row.position);
                continue;
            }
            let i = out.nodes.len();
            if out.by_position.insert(row.position, i).is_some() {
                return PrimalMatrixTables::default();
            }
            out.by_id.insert(row.id, i);
            out.nodes.push(row);
        }
        out
    }

    /// The nodes, in table order.
    pub fn nodes(&self) -> &[MatrixNodeRow] {
        &self.nodes
    }

}

/// `FUN_1406df690`: the visual type from the essence costs: the colour of the only cost, Mixed (4) for none or
/// several.
pub fn visual_type(costs: [u32; 4]) -> u32 {
    let [red, blue, green, purple] = costs;
    let sum = red.wrapping_add(blue).wrapping_add(green).wrapping_add(purple);
    if ![blue, green, purple, red].contains(&sum) {
        return 4;
    }
    if blue != 0 {
        2
    } else if green != 0 {
        1
    } else if purple != 0 {
        3
    } else if red != 0 {
        0
    } else {
        4
    }
}

/// `FUN_1406dfa40`: the reward column for a class (`Warrior` 1, `Engineer` 2, `Esper` 3, `Medic` 4, `Stalker` 5,
/// `Spellslinger` 7).
fn class_column(class: u32) -> Option<usize> {
    match class {
        1..=5 => Some(class as usize - 1),
        7 => Some(5),
        _ => None,
    }
}

impl Units {
    /// The same store with these Primal Matrix tables.
    pub fn with_primal_matrix(mut self, tables: PrimalMatrixTables) -> Units {
        self.primal_matrix = tables;
        self
    }

    /// The saved rank of a node (`FUN_1404d6a60`), 0 when none is known.
    pub fn primal_matrix_rank(&self, id: u32) -> u32 {
        self.primal_matrix_ranks.borrow().get(&id).copied().map_or(0, u32::from)
    }

    /// A window's node records at the saved ranks, in the store's order (`FUN_1406dfad0`'s node loop).
    pub fn matrix_nodes(&self) -> Vec<MatrixNode> {
        let node = |row: &MatrixNodeRow| MatrixNode {
            id: row.id,
            hex: row.position,
            visual: visual_type(row.costs),
            starter: row.flags & 1 != 0,
            max: row.max_allocations,
            costs: row.costs,
            icon: self.matrix_reward(row).map(|r| reward_icon(self, r)).unwrap_or_default(),
            saved: self.primal_matrix_rank(row.id),
            ..MatrixNode::default()
        };
        self.primal_matrix.nodes.iter().map(node).collect()
    }

    /// The red, blue, green and purple essence the player holds (`world + 0x1648..0x1660`).
    fn essences(&self) -> [u64; 4] {
        let wallet = self.wallet();
        [11, 12, 13, 14].map(|c| wallet.currency(c))
    }

    /// The player's `PrimalMatrixReward.tbl` row for a node (`FUN_1406dfa40`).
    fn matrix_reward(&self, row: &MatrixNodeRow) -> Option<&[MatrixRewardSlot; 4]> {
        let class = self.player().and_then(|p| self.get(p)).map(|u| u.class_id)?;
        self.primal_matrix.rewards.get(&row.rewards[class_column(class)?])
    }

    /// `FUN_1406eb610`'s test of a UnitProperty reward: a `UnitProperty2.tbl` row with `flags` 0x20 or 0x40, and
    /// 0x4 but not 0x8.
    fn matrix_unit_property(&self, id: u32) -> bool {
        self.property_rows
            .get(&id)
            .is_some_and(|r| r.flags & 0x60 != 0 && r.flags & 4 != 0 && r.flags & 8 == 0)
    }

    /// `FUN_14022f2c0`: whether `RewardProperty.tbl` has the row.
    fn matrix_reward_property(&self, id: u32) -> bool {
        self.static_reward_tables.value_types.contains_key(&id)
    }

    /// Applies 0x06DF; returns whether `msg` was it.
    pub(crate) fn apply_primal_matrix(&self, msg: &AnyMessage) -> bool {
        let AnyMessage::PrimalMatrixStateUpdate(m) = msg else {
            return self.apply_galactic_archive(msg);
        };
        let mut ranks = self.primal_matrix_ranks.borrow_mut();
        for (id, &rank) in m.node_ids.iter().zip(&m.allocations) {
            // `FUN_1404d6af0` stops at the first id the store lacks, without the event.
            if !self.primal_matrix.by_id.contains_key(id) {
                return true;
            }
            ranks.insert(*id, rank);
        }
        drop(ranks);
        self.fire("PrimalMatrixUpdated", vec![]);
        true
    }
}

/// The picture of a node's reward (`+0x1f0`): the ability it unlocks, the last one when there are several, else the
/// ability point's, else the AMP point's. The other rewards have none, their node's button shows them. **PROVISIONAL**:
/// the client shows an ability only if its Ability Book has it (`FUN_1403acd90`).
fn reward_icon(u: &Units, slots: &[MatrixRewardSlot; 4]) -> String {
    let has = |kind| slots.iter().rev().find(|s| s.kind == kind);
    let ability = has(4).map(|s| u.spells.icon(s.object)).filter(|i| !i.is_empty());
    match ability {
        Some(icon) => icon.to_owned(),
        None if has(2).is_some() => "IconSprites:Icon_ItemMisc_PrimalMatrix_AP".to_owned(),
        None if has(3).is_some() => "IconSprites:Icon_ItemMisc_PrimalMatrix_AMP".to_owned(),
        None => String::new(),
    }
}

/// Matrix window `id`'s graph, filled on its first use, with the saved ranks and the player's essence as they are now.
/// The window's own ranks stay until `Revert`.
pub(crate) fn graph<R>(lua: &Lua, id: WindowId, f: impl FnOnce(&mut MatrixData) -> R) -> mlua::Result<Option<R>> {
    let (Some(u), ui) = (units(lua), ui(lua)?) else { return Ok(None) };
    let mut tree = ui.tree.borrow_mut();
    let Some(m) = tree.matrix_mut(id) else { return Ok(None) };
    if m.nodes.is_empty() {
        m.set_nodes(u.matrix_nodes(), u.primal_matrix.sectors.clone());
    }
    for n in &mut m.nodes {
        n.saved = u.primal_matrix_rank(n.id);
    }
    m.held = u.essences();
    Ok(Some(f(m)))
}

/// Keeps the matrix windows on the screen up to date and the windows attached to their nodes at them.
pub(crate) fn update(lua: &Lua) {
    let Ok(ui) = ui(lua) else { return };
    let shown = ui.tree.borrow().shown_matrices();
    for id in shown {
        let completed = graph(lua, id, |m| std::mem::take(&mut m.sector_completed));
        ui.tree.borrow_mut().place_matrix_windows(id);
        // The window's `+0xac8`.
        if matches!(completed, Ok(Some(true))) {
            let play = "if Sound and Sound.PlayUIPrimalMatrixSFXVectorComplete then \
                        Sound.Play(Sound.PlayUIPrimalMatrixSFXVectorComplete) end";
            if let Err(e) = lua.load(play).exec() {
                log::warn!(target: "lua", "the Primal Matrix's sector sound: {e}");
            }
        }
    }
}

/// The class's `SetZoom` (`FUN_1406ea630`, 0 without a number), and its `ResetZoom` (`FUN_1406ea6f0`) without a zoom: the
/// one the window opens with. The pan stays.
pub(crate) fn set_zoom(lua: &Lua, id: WindowId, zoom: Option<&Variadic<Value>>) -> mlua::Result<()> {
    let zoom = zoom.map(|args| args.first().and_then(number_arg).unwrap_or_default() as f32);
    graph(lua, id, |m| match zoom {
        Some(z) => m.set_zoom(z),
        None => m.reset_zoom(),
    })
    .map(drop)
}

/// The `MatrixWindow` methods for its view, its nodes and their looks.
pub(crate) fn add_graph_methods<M: UserDataMethods<Wnd>>(m: &mut M) {
    fn number(args: &[Value], i: usize) -> f64 {
        args.get(i).and_then(number_arg).unwrap_or_default()
    }
    fn int(args: &[Value], i: usize) -> i64 {
        number(args, i) as i64
    }
    /// From the window's top left, as the mouse events count, to the client area's.
    fn client(lua: &Lua, id: WindowId) -> mlua::Result<(openstar_ui::Rect, (f32, f32))> {
        let at = laid_out(lua, id, |_, w| (w.client, (w.client.left - w.rect.left, w.client.top - w.rect.top)))?;
        Ok(at.unwrap_or_default())
    }
    fn pair(lua: &Lua, (x, y): (impl mlua::IntoLua, impl mlua::IntoLua), names: [&str; 2]) -> mlua::Result<Value> {
        let t = lua.create_table()?;
        t.set(names[0], x)?;
        t.set(names[1], y)?;
        Ok(Value::Table(t))
    }

    // FUN_1406ea5f0: the zoom as it is (`+0x470`), on its way or not.
    m.add_method("GetZoom", |lua, this, _args: Variadic<Value>| Ok(graph(lua, this.0, |m| m.zoom)?.unwrap_or(1.0)));
    // FUN_1406ea730: the graph's origin (`+0x450`).
    m.add_method("GetPan", |lua, this, _args: Variadic<Value>| {
        let (rect, inset) = client(lua, this.0)?;
        let (x, y) = graph(lua, this.0, |m| m.pan(rect))?.unwrap_or_default();
        pair(lua, (x + inset.0, y + inset.1), ["nX", "nY"])
    });
    // FUN_1406ea9b0: two numbers, 0 for one not given.
    m.add_method("SetPan", |lua, this, args: Variadic<Value>| {
        let (_, inset) = client(lua, this.0)?;
        let to = (number(&args, 0) as f32 - inset.0, number(&args, 1) as f32 - inset.1);
        graph(lua, this.0, |m| m.set_pan(to)).map(drop)
    });
    // FUN_1406eb140.
    m.add_method("Revert", |lua, this, _args: Variadic<Value>| graph(lua, this.0, |m| m.revert()).map(drop));
    // FUN_1406eaad0: (visual type, state, button sprite); a type or state left out is one past the last.
    m.add_method("SetNodeButtonTemplate", |lua, this, args: Variadic<Value>| {
        let arg = |i: usize, none: i64| args.get(i).and_then(number_arg).map_or(none, |n| n as i64);
        let (visual, state) = (arg(0, 6), arg(1, 4));
        let bad = |arg: u32, what: &str| {
            Err(mlua::Error::runtime(format!("bad argument #{arg} to 'SetNodeButtonTemplate' (Invalid node {what})")))
        };
        if visual > 5 {
            return bad(1, "type");
        }
        if state > 3 {
            return bad(2, "state");
        }
        let name = args.get(2).and_then(Value::as_string).map(|s| s.to_string_lossy()).unwrap_or_default();
        graph(lua, this.0, |m| {
            if let Some(b) = m.buttons.get_mut(visual as usize).and_then(|b| b.get_mut(state as usize)) {
                *b = name;
            }
        })
        .map(drop)
    });
    // FUN_1406ea2b0: the hex under a point of the window, `{ nX, nY }`.
    m.add_method("GetMousePointToHexCoord", |lua, this, args: Variadic<Value>| {
        let (rect, inset) = client(lua, this.0)?;
        let at = (number(&args, 0) as f32 - inset.0, number(&args, 1) as f32 - inset.1);
        pair(lua, graph(lua, this.0, |m| m.hex_at_point(rect, at))?.unwrap_or_default(), ["nX", "nY"])
    });
    // FUN_1406e99b0: the table of the node at a hex (FUN_1406e9330), nil without one.
    m.add_method("GetNodeAtHexCoord", |lua, this, args: Variadic<Value>| {
        let hex = (int(&args, 0) as i32, int(&args, 1) as i32);
        let node = graph(lua, this.0, |m| m.node_at(hex).map(|i| m.nodes[i].clone()))?.flatten();
        node_value(lua, node)
    });
    // FUN_1406ed970 (FUN_1406e6ed0): (reward type, object id): the nodes with that reward for the player's class. The
    // object does not matter for ability and AMP points; no other type has any.
    m.add_method("HighlightRewardNodes", |lua, this, args: Variadic<Value>| {
        let (kind, object) = (int(&args, 0) as u32, int(&args, 1) as u32);
        let Some(u) = units(lua) else { return Ok(()) };
        let has = |r: &MatrixNodeRow| {
            let any = matches!(kind, 2 | 3);
            let known = any || matches!(kind, 1 | 4 | 5);
            let is = |s: &MatrixRewardSlot| s.kind == kind && (any || s.object == object);
            known && u.matrix_reward(r).is_some_and(|s| s.iter().any(is))
        };
        let nodes = u.primal_matrix.nodes.iter().enumerate().filter(|(_, r)| has(r)).map(|(i, _)| i).collect();
        graph(lua, this.0, |m| m.highlighted = nodes).map(drop)
    });
    // FUN_1406eda20.
    m.add_method("UnhighlightRewardNodes", |lua, this, _args: Variadic<Value>| {
        graph(lua, this.0, |m| m.highlighted.clear()).map(drop)
    });
    // FUN_1406ed830 (FUN_1406e52a0) / FUN_1406ed8e0 (FUN_1406e5380): (node id, window) and (node id). A node has one
    // window, the last.
    m.add_method("AttachWindowToNode", |lua, this, args: Variadic<Value>| {
        let Some(wnd) = args.get(1).and_then(wnd_arg) else { return Ok(()) };
        graph(lua, this.0, |m| {
            let node = int(&args, 0) as u32;
            m.attached.retain(|a| a.0 != node);
            m.attached.push((node, wnd));
        })
        .map(drop)
    });
    m.add_method("DetachWindowFromNode", |lua, this, args: Variadic<Value>| {
        graph(lua, this.0, |m| m.attached.retain(|a| a.0 != int(&args, 0) as u32)).map(drop)
    });
    // FUN_1406eb390: `{ nRed, nGreen, nBlue, nPurple }`, what the ranks not saved cost (`+0xa90..+0xa9c`).
    m.add_method("GetTotalPendingCosts", |lua, this, _args: Variadic<Value>| {
        let [red, blue, green, purple] = graph(lua, this.0, |m| m.pending_costs)?.unwrap_or_default();
        let t = lua.create_table()?;
        for (key, cost) in [("nRed", red), ("nGreen", green), ("nBlue", blue), ("nPurple", purple)] {
            t.set(key, cost)?;
        }
        Ok(t)
    });
    // FUN_1406eb570: whether a pending cost is not 0 or a node's rank (`+0x44`) is above its saved one.
    m.add_method("HasPendingChanges", |lua, this, _args: Variadic<Value>| {
        Ok(graph(lua, this.0, |m| m.has_pending_changes())?.unwrap_or_default())
    });
    // FUN_1406eb160 / FUN_1406eb230 / FUN_1406eb2c0: the nodes' saved ranks, their ranks above those, and their highest
    // ranks, summed.
    type Count = fn(&MatrixNode) -> u32;
    let counts: [(&str, Count); 3] = [
        ("GetAllocationCount", |n| n.saved),
        ("GetPendingAllocationCount", |n| n.rank.saturating_sub(n.saved)),
        ("GetTotalAllocationCount", |n| n.max),
    ];
    for (name, count) in counts {
        m.add_method(name, move |lua, this, _args: Variadic<Value>| {
            Ok(graph(lua, this.0, |m| m.nodes.iter().map(count).sum::<u32>())?.unwrap_or_default())
        });
    }
    // FUN_1406e9b70: the starter node's table, the last node's with `flags` bit 0 (`+0x940`), nil without one.
    m.add_method("GetStarterNode", |lua, this, _args: Variadic<Value>| {
        let node = graph(lua, this.0, |m| m.nodes.iter().rfind(|n| n.starter).cloned())?.flatten();
        node_value(lua, node)
    });
}

/// A `Game.Money` of an essence currency.
fn essence(amount: u32, currency: i32) -> Money {
    Money {
        amount: amount.into(),
        ..Money::new(currency)
    }
}

/// `FUN_1406e8a60`: a node's rewards at `rank`, one entry per slot the client lists.
fn rewards_at(lua: &Lua, u: &Units, slots: &[MatrixRewardSlot; 4], rank: u32) -> mlua::Result<Table> {
    let list = lua.create_table()?;
    for s in slots {
        let value = f64::from(rank as f32 * s.value);
        let e = lua.create_table()?;
        match s.kind {
            1 if u.matrix_reward_property(s.object) => {
                let p = lua.create_table()?;
                p.set("idRewardProperty", s.object)?;
                // Named by `PrimalMatrix.lua` (`tRewardProperty.idSubRewardProperty`); the native's name is passed in
                // a register.
                p.set("idSubRewardProperty", s.sub_object)?;
                p.set("fValue", value)?;
                e.set("tRewardProperty", p)?;
            }
            2 => e.set("nAbilityPoints", value)?,
            3 => e.set("nAMPPoints", value)?,
            5 if u.matrix_unit_property(s.object) => {
                let p = lua.create_table()?;
                p.set("idProperty", s.object)?;
                p.set("fValue", value)?;
                e.set("tUnitProperty", p)?;
            }
            _ => continue,
        }
        e.set("eType", s.kind)?;
        list.raw_push(e)?;
    }
    Ok(list)
}

fn node_value(lua: &Lua, node: Option<MatrixNode>) -> mlua::Result<Value> {
    match (units(lua), node) {
        (Some(u), Some(n)) => Ok(Value::Table(node_table(lua, &u, &n)?)),
        _ => Ok(Value::Nil),
    }
}

/// `FUN_1406e9330`: a node's table.
fn node_table(lua: &Lua, u: &Units, node: &MatrixNode) -> mlua::Result<Table> {
    let row = &u.primal_matrix.nodes[u.primal_matrix.by_id[&node.id]];
    let t = lua.create_table()?;
    t.set("id", row.id)?;
    t.set("eVisualType", node.visual)?;
    t.set("eState", node.state)?;
    t.set("nAllocations", node.rank)?;
    t.set("nMaxAllocations", row.max_allocations)?;
    t.set("nSavedAllocations", node.saved)?;
    let price = lua.create_table()?;
    let [red, blue, green, purple] = row.costs;
    price.set("monRed", essence(red, 11))?;
    price.set("monGreen", essence(green, 13))?;
    price.set("monBlue", essence(blue, 12))?;
    price.set("monPurple", essence(purple, 14))?;
    t.set("tPrice", price)?;
    if u.player().is_some() {
        let slots = u.matrix_reward(row).copied().unwrap_or_default();
        if node.rank != 0 {
            t.set("arCurrentRewards", rewards_at(lua, u, &slots, node.rank)?)?;
        }
        if node.rank < row.max_allocations {
            t.set("arNextRewards", rewards_at(lua, u, &slots, node.rank + 1)?)?;
        }
    }
    Ok(t)
}

/// `MatrixWindow:GetAllRewards` (`FUN_1406eb610`): nil without a player; else each reward type's sums over the
/// nodes of the saved rank and of the maximum rank times the reward's value.
pub(crate) fn all_rewards(lua: &Lua) -> mlua::Result<Value> {
    let Some(u) = units(lua) else { return Ok(Value::Nil) };
    if u.player().is_none() {
        return Ok(Value::Nil);
    }
    let (mut points, mut amps) = ([0i64; 2], [0i64; 2]);
    let mut reward_props: BTreeMap<u32, [f32; 2]> = BTreeMap::new();
    let mut unit_props: BTreeMap<u32, [f32; 2]> = BTreeMap::new();
    let mut abilities: BTreeMap<u32, [u32; 2]> = BTreeMap::new();
    for row in &u.primal_matrix.nodes {
        let Some(slots) = u.matrix_reward(row) else { continue };
        let (saved, max) = (u.primal_matrix_rank(row.id), row.max_allocations);
        for s in slots {
            match s.kind {
                1 if u.matrix_reward_property(s.object) => {
                    let e = reward_props.entry(s.object).or_default();
                    e[0] += saved as f32 * s.value;
                    e[1] += max as f32 * s.value;
                }
                2 | 3 => {
                    let e = if s.kind == 2 { &mut points } else { &mut amps };
                    e[0] += i64::from(saved) * s.value as i64;
                    e[1] += i64::from(max) * s.value as i64;
                }
                4 => {
                    let e = abilities.entry(s.object).or_default();
                    e[0] += saved;
                    e[1] += max;
                }
                5 if u.matrix_unit_property(s.object) => {
                    let e = unit_props.entry(s.object).or_default();
                    e[0] += saved as f32 * s.value;
                    e[1] += max as f32 * s.value;
                }
                _ => {}
            }
        }
    }
    let t = lua.create_table()?;
    for (key, [current, max]) in [(2, points), (3, amps)] {
        let e = lua.create_table()?;
        e.set("nCurrent", current)?;
        e.set("nMax", max)?;
        t.set(key, e)?;
    }
    for (key, map) in [(5, &unit_props), (1, &reward_props)] {
        let by_id = lua.create_table()?;
        for (&id, &[current, max]) in map {
            let e = lua.create_table()?;
            e.set("fCurrent", f64::from(current))?;
            e.set("fMax", f64::from(max))?;
            by_id.set(id, e)?;
        }
        t.set(key, by_id)?;
    }
    // The ability entries' count names are passed in registers; `PrimalMatrix.lua` reads `nCurrent` / `nMax`.
    let list = lua.create_table()?;
    for (&id, &[current, max]) in &abilities {
        let e = lua.create_table()?;
        e.set("nCurrent", current)?;
        e.set("nMax", max)?;
        e.set("spellAbility", LuaSpell(id))?;
        list.raw_push(e)?;
    }
    t.set(4, list)?;
    Ok(Value::Table(t))
}
