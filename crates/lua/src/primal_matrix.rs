//! The Primal Matrix: the node store (`DAT_140c65a50`) built from `PrimalMatrixNode.tbl` by `FUN_1404d64d0`, the
//! player's saved ranks from 0x06DF PrimalMatrixStateUpdate (`FUN_1404d6af0`,
//! `spec/protocol/0x06DF-PrimalMatrixStateUpdate.md`), and the `MatrixWindow` node records and reward tables its
//! methods return.
//!
//! The store keeps every row whose `primalMatrixNodeTypeEnum` is not 1 (those are the sectors), in row order, keyed
//! by id and by its hex position (`positionX`, `positionY`); a second row at a position fails the whole store. Each
//! node's six neighbours are the nodes at the offsets `DAT_140c49e40` lists.
//!
//! The window constructor (`FUN_1406dfad0`) makes one record per node (`FUN_1406df690`): its rank starts at the
//! saved one, its visual type comes from which essence costs it has, and its state is Started (2) or Completed (3)
//! once ranked, else Unlocked (1) for the starter node (`flags` bit 0, also the window's `+0x940`) and Locked (0)
//! for the rest; then a Locked node next to a Started or Completed one becomes Unlocked (`FUN_1406e4720`).
//!
//! **PROVISIONAL:** the window builds its records once, when it is made, and later only its own input changes
//! them; here they are rebuilt from the store on each call, which is the same while nothing is allocated in the
//! window (nothing here allocates). The AMP power bonus 0x06DF carries (`world + 0x6e68`) is not kept, and
//! AbilityUnlock (4) rewards are left out of a node's reward lists (`FUN_1406e8a60` checks them against the
//! Ability Book, `FUN_1403acd90`).

use std::collections::{BTreeMap, HashMap};

use mlua::{Lua, Table, Value};
use openstar_wire::AnyMessage;

use crate::buff::LuaSpell;
use crate::money::Money;
use crate::unit::{units, Units};

/// A `PrimalMatrixNode.tbl` row.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct MatrixNodeRow {
    /// `ID`.
    pub id: u32,
    /// `positionX` / `positionY`: the hex column and row.
    pub position: (i32, i32),
    /// `primalMatrixNodeTypeEnum`: 1 for a sector.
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
}

/// `DAT_140c49e40`: the six neighbouring hexes' offsets.
const NEIGHBOURS: [(i32, i32); 6] = [(0, -1), (1, -1), (1, 0), (0, 1), (-1, 1), (-1, 0)];

impl PrimalMatrixTables {
    /// `FUN_1404d64d0`: the store from the node rows in table order, and the reward rows by `ID`. Empty when two
    /// nodes share a position (the store then fails to build, `FUN_1404d6c40`).
    pub fn new(rows: Vec<MatrixNodeRow>, rewards: HashMap<u32, [MatrixRewardSlot; 4]>) -> PrimalMatrixTables {
        let mut out = PrimalMatrixTables {
            rewards,
            ..Default::default()
        };
        for row in rows.into_iter().filter(|r| r.kind != 1) {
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

    fn neighbours(&self, i: usize) -> impl Iterator<Item = usize> + '_ {
        let (x, y) = self.nodes[i].position;
        NEIGHBOURS
            .iter()
            .filter_map(move |&(dx, dy)| self.by_position.get(&(x + dx, y + dy)).copied())
    }
}

/// A window's record of one node (`FUN_1406df690`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct WindowNode {
    /// The node's index in the store.
    pub index: usize,
    /// `+0x1e8`: `CodeEnumPrimalMatrixNodeVisualType`.
    pub visual: u32,
    /// `+0x40`: `CodeEnumPrimalMatrixNodeState`.
    pub state: u32,
    /// `+0x44`: the rank, saved plus pending.
    pub allocations: u32,
    /// The store record's saved rank (`+0x40`).
    pub saved: u32,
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

    /// The window's node records (`FUN_1406dfad0`'s node loops).
    pub fn matrix_window_nodes(&self) -> Vec<WindowNode> {
        let t = &self.primal_matrix;
        let mut nodes: Vec<WindowNode> = t
            .nodes
            .iter()
            .enumerate()
            .map(|(index, row)| {
                let saved = self.primal_matrix_rank(row.id);
                let state = if saved == 0 {
                    row.flags & 1
                } else if saved < row.max_allocations {
                    2
                } else {
                    3
                };
                WindowNode {
                    index,
                    visual: visual_type(row.costs),
                    state,
                    allocations: saved,
                    saved,
                }
            })
            .collect();
        for i in 0..nodes.len() {
            if nodes[i].state == 0 && t.neighbours(i).any(|n| matches!(nodes[n].state, 2 | 3)) {
                nodes[i].state = 1;
            }
        }
        nodes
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

/// `FUN_1406e9330`: a node's table.
pub(crate) fn node_table(lua: &Lua, u: &Units, node: &WindowNode) -> mlua::Result<Table> {
    let row = &u.primal_matrix.nodes[node.index];
    let t = lua.create_table()?;
    t.set("id", row.id)?;
    t.set("eVisualType", node.visual)?;
    t.set("eState", node.state)?;
    t.set("nAllocations", node.allocations)?;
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
        if node.allocations != 0 {
            t.set("arCurrentRewards", rewards_at(lua, u, &slots, node.allocations)?)?;
        }
        if node.allocations < row.max_allocations {
            t.set("arNextRewards", rewards_at(lua, u, &slots, node.allocations + 1)?)?;
        }
    }
    Ok(t)
}

/// `MatrixWindow:GetStarterNode` (`FUN_1406e9b70`): the last node with `flags` bit 0, nil when there is none.
pub(crate) fn starter_node(lua: &Lua) -> mlua::Result<Value> {
    let Some(u) = units(lua) else { return Ok(Value::Nil) };
    let nodes = u.matrix_window_nodes();
    match nodes
        .iter()
        .rev()
        .find(|n| u.primal_matrix.nodes[n.index].flags & 1 != 0)
    {
        Some(n) => Ok(Value::Table(node_table(lua, &u, n)?)),
        None => Ok(Value::Nil),
    }
}

/// `GetAllocationCount` / `GetPendingAllocationCount` / `GetTotalAllocationCount` (`FUN_1406eb160` /
/// `FUN_1406eb230` / `FUN_1406eb2c0`): the saved ranks, the ranks above them, and the maximum ranks, summed.
pub(crate) fn allocation_counts(lua: &Lua) -> [u32; 3] {
    let Some(u) = units(lua) else { return [0; 3] };
    u.matrix_window_nodes().iter().fold([0; 3], |[a, p, t], n| {
        let max = u.primal_matrix.nodes[n.index].max_allocations;
        [a + n.saved, p + n.allocations.saturating_sub(n.saved), t + max]
    })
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
    for n in u.matrix_window_nodes() {
        let row = &u.primal_matrix.nodes[n.index];
        let Some(slots) = u.matrix_reward(row) else { continue };
        let (saved, max) = (n.saved, row.max_allocations);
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
