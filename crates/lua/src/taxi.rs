//! `GameLib.GetRapidTransportDestinationsForWorld`, `GetTaxisForWorld` and
//! `GetNearestRapidTransportNodeForWorldLocation`: the taxi nodes of a world, and the nodes the player has unlocked.
//!
//! **Nodes.** The taxi manager (`DAT_140c659d0`, vtable `0x140b687d0`, set up by `FUN_1404ae270` /
//! `FUN_1404ac000`) keeps the `TaxiNode.tbl` rows with a nonzero `ID` and a `WorldLocation2` row in two maps by
//! `ID`: the taxi map (`+0x10`) those whose `taxiNodeTypeEnum` is not 2 (the vtable `+0x18` check,
//! `0x1404adc40`, only asks that the world exists), the rapid transport map (`+0x30`) those whose type is not 1.
//! Each is grouped by the location's `worldId`, each world's list in `ID` order: `+0x130` (`FUN_1404acac0`) and
//! `+0x150` (`FUN_1404acb30`).
//!
//! **Unlocked nodes** (`+0x108`). 0x0188 TaxiNodeList (`FUN_1404accf0`) clears the set and adds each id that is in
//! the taxi map with the player's faction (below); 0x0186 TaxiNodeUnlocked (`FUN_1404aceb0`) adds one the same way;
//! 0x0187 TaxiNodesCleared clears it. Each fires `FlightPathUpdate`. A node counts as known (`FUN_1404ad9b0`) when it
//! is in the set, when its row has a type below 2 and `flags` bit 0, or (`FUN_1404af6b0` with type 1) when its
//! nonzero `autoUnlockLevel` is at most the player's level on a node of type 0 or 1.
//!
//! **`GetTaxisForWorld([idWorld])`** (`FUN_140706f90`): the world is the argument when there is one (a number,
//! `FUN_140056d60`), else the current world; nil when the taxi map has no list for it, else `FUN_140706ce0` over
//! that list with `param_3 = 1`: the entries below, with `bUnlocked` the known check above.
//!
//! **`GetNearestRapidTransportNodeForWorldLocation(idWorld, tPosition)`** (`FUN_140707020`): argument 2 must be a
//! table whose `x` and `z` are numbers (else the argument error "Invalid position table"). Over the world's rapid
//! transport list, the nodes `FUN_140706ce0` would list (below) whose location exists, the first with the
//! smallest `(x - x0)^2 + (z - z0)^2` to the location's `position0` / `position2`; its entry (`param_4 = 0`), or
//! nil.
//!
//! **`GetRapidTransportDestinationsForWorld([idWorld])`** (`FUN_140707640`): the optional argument is the world
//! id; nil when the world has no rapid transport list. Otherwise (`FUN_140706ce0`) a sequence of the nodes whose
//! `flags` has neither bit 1 nor bit 2 set, whose
//! `taxiNodeFactionEnum` is 0, or 1 for an Exile (167) or 2 for a Dominion (166) player, and whose location
//! exists. Each entry (`FUN_140706140` with `param_4 = 0`):
//! - `idNode`, `eType` (`flightPathTypeEnum`), `strName` (`localizedTextId`);
//! - `bUnlocked` (`FUN_1404ada70`): the faction check again, then true for a node of type 0 or 2 with `flags` bit 0,
//!   else (`FUN_1404af6b0` with type 2) a nonzero `autoUnlockLevel` at most the player's level (`unit + 0x38`) on a
//!   node of type 0 or 2;
//! - `nRecommendedMinLevel`, `nRecommendedMaxLevel`, and `nAutoUnlockLevel` when it is not 0;
//! - when `eType` is not 1: `bRapidTransportAllowed = true`, `monCostRapidTransport` and `monAltCostRapidTransport`
//!   (below), and `bTransportAllowed` (`FUN_1404adfe0`): false within `GameFormula` 1323 `datafloat0` of the node in
//!   the player's world, else `bUnlocked`; false without a player;
//! - when `eType` is not 2: `bTaxiAllowed = true`;
//! - `tLocation` `{x, y, z}` (the location's `position0..2`) and `idMapZone`, the map zone at that position in the
//!   location's world and `WorldZone` (`FUN_140448be0`, see `map_zone`), 0 for none.
//!
//! **Prices** (`FUN_1404adc50(node, out, selector)`, none without a player). `GameFormula` 1307 names two spells:
//! `dataint0` (the rapid transport cooldown) and `dataint01`. The account-currency price is used when the selector
//! is `dataint01`, or when it is 0 and the player has a cooldown on the `dataint0` spell; any other case is the
//! credits price.
//! - Credits (`FUN_1404af1e0`): `contentTier * GF1310.datafloat0 * GF952.datafloat0`, plus the distance from the
//!   player when the node is in the player's world, else plus `contentTier * GF1310.datafloat01`; truncated.
//! - Account currency 9 (`FUN_1404af440`): `GF1310.dataint0 + max(contentTier - 1, 0)`, at most
//!   `GF1310.dataint01`.
//!
//! `monCostRapidTransport` is the price for selector 0. `FUN_1404ade10` prices the node for the `dataint0` spell
//! (credits) and the `dataint01` spell (account currency); when both exist and the account price equals
//! `monCostRapidTransport`, the credits price is `monAltCostRapidTransport`. So on cooldown the node costs account
//! currency with credits as the alternative.
//!
//! **The kiosk's `Unit` methods** (`spec/protocol/_TAXI.md` §3): the unit's node is its creature's `taxiNodeId`.
//! `GetFlightPaths` (`FUN_14065d8f0`) lists the nodes of its world as `GetTaxisForWorld` does, with `bOrigin` on its
//! own; from a Settler node (`flags` bit 2) the Settler nodes, all unlocked. `GetFlightPathToPoint(idNode)` gives the
//! route's nodes (`tRoute`) and price (`tPriceInfo.monPrice1`), `PurchaseFlightPath(idNode)` (`FUN_14065e6c0`) sends
//! 0x00FF with its legs and `TakeShuttle()` (`FUN_14065e720`) the one leg out of a shuttle's node, whose
//! destination's name is `GetTransferDestination()` (`FUN_14065e760`). A route is the direct leg, else the cheapest
//! chain (`FUN_1404ad310`, `FUN_1404ad660`), a leg costing `contentTier^2 * GF952.datafloat0` of its destination.
//!
//! Not yet: the kiosk refresh the unlock messages ask for (`world + 0x6F98`).
//!
//! **PROVISIONAL**: the player's faction (`world + 0x1bf0`, vtable `+0x18`) is taken to be the player's initial
//! faction, as `quest_log` does.

use mlua::{Lua, MultiValue, Table, Value};
use openstar_wire::AnyMessage;

use crate::money::Money;
use crate::path_episode::WorldLocation;
use crate::unit::{units, ClientRequest, LuaUnit, Units};

/// `GameFormula` rows the prices and distance check read.
const COST_SPELLS: u32 = 1307;
const COST_TERMS: u32 = 1310;
const COST_SCALE: u32 = 952;
const NEAR_DISTANCE: u32 = 1323;

/// The account currency of the cooldown price.
const COST_CURRENCY: i32 = 9;

/// The factions `taxiNodeFactionEnum` 1 and 2 require.
const EXILE: u32 = 167;
const DOMINION: u32 = 166;

/// `flightPathTypeEnum` of a shuttle.
const SHUTTLE: u32 = 1;
/// `flags` bit 2: a node of the Settlers' network.
const SETTLER_NODE: u32 = 0x4;

/// A `TaxiNode.tbl` row (`FUN_1402413c0`).
#[derive(Debug, Clone, Default, PartialEq)]
pub struct TaxiNodeRow {
    pub id: u32,
    /// `localizedTextId` (`+0x04`), as text.
    pub name: String,
    /// `taxiNodeTypeEnum` (`+0x08`).
    pub node_type: u32,
    /// `flags` (`+0x0c`).
    pub flags: u32,
    /// `flightPathTypeEnum` (`+0x10`).
    pub flight_path_type: u32,
    /// `taxiNodeFactionEnum` (`+0x14`).
    pub faction: u32,
    /// `worldLocation2Id` (`+0x18`).
    pub world_location: u32,
    /// `contentTier` (`+0x1c`).
    pub content_tier: u32,
    /// `autoUnlockLevel` (`+0x20`).
    pub auto_unlock_level: u32,
    /// `recommendedMinLevel` (`+0x24`).
    pub min_level: u32,
    /// `recommendedMaxLevel` (`+0x28`).
    pub max_level: u32,
}

impl Units {
    /// `TaxiRoute.tbl`: each leg's `ID`, `taxiNodeIdSource` and `taxiNodeIdDestination`.
    pub fn with_taxi_routes(mut self, legs: impl IntoIterator<Item = (u32, u32, u32)>) -> Units {
        self.taxi_routes = legs.into_iter().collect();
        self
    }

    /// `unit`'s taxi node, if its creature has one.
    fn taxi_of(&self, unit: u32) -> Option<&TaxiNodeRow> {
        self.in_taxi_map(self.creature_activation(unit).taxi_node)
    }

    /// The activation row a creature with taxi node `id` has on (`spec/protocol/_TAXI.md` §3.1).
    pub(crate) fn taxi_row(&self, id: u32) -> Option<u32> {
        use crate::activation::rows;
        let node = self.in_taxi_map(id)?;
        if node.flight_path_type == SHUTTLE {
            return Some(rows::SHUTTLE);
        }
        if node.flags & SETTLER_NODE != 0 {
            return Some(rows::FLIGHT_PATH_SETTLER);
        }
        let row = if self.taxi_known(node) { rows::FLIGHT_PATH } else { rows::FLIGHT_PATH_NEW };
        self.taxi_faction_ok(node).then_some(row)
    }

    /// The legs from node `from` to `to` and their price in copper (`FUN_1404ad310`), `None` without a way there.
    fn taxi_route(&self, from: u32, to: u32) -> Option<(Vec<(u32, u32)>, i64)> {
        let world = self.taxi_location(self.in_taxi_map(from)?)?.world;
        let node = |id: u32| {
            self.in_taxi_map(id).filter(|n| self.taxi_location(n).is_some_and(|l| l.world == world))
        };
        let scale = self.formulas().float(COST_SCALE, 0, 0.0);
        let price = |n: &TaxiNodeRow| ((n.content_tier * n.content_tier) as f32 * scale) as i64;
        let target = node(to).filter(|_| from != to)?;
        if let Some(&(id, ..)) = self.taxi_routes.iter().find(|r| (r.1, r.2) == (from, to)) {
            return Some((vec![(id, to)], price(target)));
        }
        // The cheapest chain, by the node reached, over nodes the player may pass through.
        let mut open = std::collections::BTreeSet::from([(0i64, from)]);
        let mut reached = std::collections::HashMap::from([(from, (0i64, 0u32, 0u32))]);
        while let Some((cost, at)) = open.pop_first() {
            if at == to {
                break;
            }
            if at != from && !node(at).is_some_and(|n| self.taxi_known(n) && self.taxi_faction_ok(n)) {
                continue;
            }
            for &(id, _, next) in self.taxi_routes.iter().filter(|r| r.1 == at) {
                let Some(n) = node(next) else { continue };
                let total = cost + price(n);
                if reached.get(&next).is_none_or(|r| total < r.0) {
                    if let Some(old) = reached.insert(next, (total, id, at)) {
                        open.remove(&(old.0, next));
                    }
                    open.insert((total, next));
                }
            }
        }
        let total = reached.get(&to)?.0;
        let mut legs = Vec::new();
        let mut at = to;
        while at != from {
            let (_, id, before) = reached[&at];
            legs.push((id, at));
            at = before;
        }
        legs.reverse();
        Some((legs, total))
    }

    /// `TaxiNode.tbl`; only the rows the manager keeps (module docs) are listed.
    pub fn with_taxi_nodes(mut self, rows: impl IntoIterator<Item = TaxiNodeRow>) -> Units {
        self.taxi_nodes = rows.into_iter().filter(|r| r.id != 0).map(|r| (r.id, r)).collect();
        self
    }

    fn taxi_location(&self, node: &TaxiNodeRow) -> Option<&WorldLocation> {
        self.path_data().world_locations.get(&node.world_location)
    }

    /// The manager's rapid transport list for `world` (`FUN_1404acb30`), in `ID` order; empty when it has none.
    fn taxi_nodes_in(&self, world: u32) -> Vec<&TaxiNodeRow> {
        self.taxi_nodes
            .values()
            .filter(|n| n.node_type != 1)
            .filter(|n| self.taxi_location(n).is_some_and(|l| l.world == world))
            .collect()
    }

    /// Whether `id` is in the taxi map (`+0x10`): a row whose type is not 2, with a location.
    fn in_taxi_map(&self, id: u32) -> Option<&TaxiNodeRow> {
        self.taxi_nodes.get(&id).filter(|n| n.node_type != 2 && self.taxi_location(n).is_some())
    }

    /// The manager's taxi list for `world` (`FUN_1404acac0`), in `ID` order; empty when it has none.
    fn taxi_route_nodes_in(&self, world: u32) -> Vec<&TaxiNodeRow> {
        if world == 0 {
            return Vec::new();
        }
        self.taxi_nodes
            .values()
            .filter(|n| n.node_type != 2)
            .filter(|n| self.taxi_location(n).is_some_and(|l| l.world == world))
            .collect()
    }

    /// The unlocked taxi node ids (`DAT_140c659d0 + 0x108`).
    pub fn unlocked_taxi_nodes(&self) -> Vec<u32> {
        self.taxi_unlocked.borrow().iter().copied().collect()
    }

    /// 0x0188 / 0x0186 / 0x0187 (module docs). Returns whether the message was one of them.
    pub(crate) fn apply_taxi_unlocks(&self, msg: &AnyMessage) -> bool {
        let add = |id: u32| {
            if self.in_taxi_map(id).is_some_and(|n| self.taxi_faction_ok(n)) {
                self.taxi_unlocked.borrow_mut().insert(id);
            }
        };
        match msg {
            AnyMessage::TaxiNodeList(m) => {
                self.taxi_unlocked.borrow_mut().clear();
                m.taxi_node_ids.iter().for_each(|&id| add(id));
            }
            AnyMessage::TaxiNodeUnlocked(m) => add(u32::from(m.taxi_node_id)),
            AnyMessage::TaxiNodesCleared(_) => self.taxi_unlocked.borrow_mut().clear(),
            _ => return false,
        }
        self.fire("FlightPathUpdate", Vec::new());
        true
    }

    /// `FUN_1404ad9b0`: whether the player knows the taxi node (module docs).
    pub(crate) fn taxi_known(&self, node: &TaxiNodeRow) -> bool {
        if node.id == 0 {
            return false;
        }
        if self.taxi_unlocked.borrow().contains(&node.id) || (node.node_type < 2 && node.flags & 1 != 0) {
            return true;
        }
        let level = self.player().and_then(|id| self.get(id)).map_or(0, |p| p.level);
        node.node_type < 2 && node.auto_unlock_level != 0 && node.auto_unlock_level <= level
    }

    /// `FUN_140706ce0`'s filter: `flags` bits 1 and 2 clear, the player's faction, and a location.
    fn taxi_listed(&self, node: &TaxiNodeRow) -> Option<&WorldLocation> {
        if node.flags & 0x6 != 0 || !self.taxi_faction_ok(node) {
            return None;
        }
        self.taxi_location(node)
    }

    fn player_faction(&self) -> u32 {
        self.player().and_then(|id| self.get(id)).map_or(0, |p| p.initial_faction)
    }

    pub(crate) fn taxi_faction_ok(&self, node: &TaxiNodeRow) -> bool {
        let faction = self.player_faction();
        node.faction == 0 || (node.faction == 1 && faction == EXILE) || (node.faction == 2 && faction == DOMINION)
    }

    /// `FUN_1404ada70`.
    fn taxi_unlocked(&self, node: &TaxiNodeRow) -> bool {
        if !self.taxi_faction_ok(node) {
            return false;
        }
        let rapid = node.node_type & !2 == 0;
        if rapid && node.flags & 1 != 0 {
            return true;
        }
        let level = self.player().and_then(|id| self.get(id)).map_or(0, |p| p.level);
        rapid && node.auto_unlock_level != 0 && node.auto_unlock_level <= level
    }

    /// `FUN_1404adfe0`.
    fn taxi_transport_allowed(&self, node: &TaxiNodeRow, world: u32) -> bool {
        let Some(loc) = self.taxi_location(node) else { return false };
        if self.player().is_none() {
            return false;
        }
        if world == loc.world {
            let near = self.formulas().float(NEAR_DISTANCE, 0, 0.0);
            if distance(self.player_position.get(), loc.position) < near {
                return false;
            }
        }
        self.taxi_unlocked(node)
    }

    /// `FUN_1404adc50`: the price for `selector`, `None` without a player.
    fn taxi_price(&self, node: &TaxiNodeRow, world: u32, selector: u32) -> Option<Money> {
        self.player()?;
        let f = self.formulas();
        let account = selector == f.int(COST_SPELLS, 1, 0)
            || (selector == 0 && {
                let spell = f.int(COST_SPELLS, 0, 0);
                self.cooldowns.borrow().iter().any(|c| c.spell4_id == spell)
            });
        let tier = node.content_tier;
        if account {
            // FUN_1404af440: 0 when the node has no location.
            let amount = match self.taxi_location(node) {
                Some(_) => {
                    let steps = f.int(COST_TERMS, 0, 0) + tier.saturating_sub(1);
                    let v = steps as f32 + f.float(COST_TERMS, 2, 0.0) * 0.0;
                    (v as u64).min(u64::from(f.int(COST_TERMS, 1, 0)))
                }
                None => 0,
            };
            return Some(Money::account(COST_CURRENCY, amount as i64));
        }
        // FUN_1404af1e0.
        let amount = match self.taxi_location(node) {
            Some(loc) => {
                let base = tier as f32 * f.float(COST_TERMS, 0, 0.0) * f.float(COST_SCALE, 0, 0.0);
                let v = if world == loc.world {
                    distance(self.player_position.get(), loc.position) + base
                } else {
                    tier as f32 * f.float(COST_TERMS, 1, 0.0) + base
                };
                v as i64
            }
            None => 0,
        };
        Some(Money::credits(amount))
    }
}

fn distance(a: [f32; 3], b: [f32; 3]) -> f32 {
    let d = [a[0] - b[0], a[1] - b[1], a[2] - b[2]];
    (d[0] * d[0] + d[1] * d[1] + d[2] * d[2]).sqrt()
}

/// `FUN_140706140`; `taxi` is `param_4`, which picks `bUnlocked`: the taxi check (`FUN_1404ad9b0`) or the rapid
/// transport one (`FUN_1404ada70`).
fn node_table(
    lua: &Lua,
    u: &Units,
    node: &TaxiNodeRow,
    loc: &WorldLocation,
    world: u32,
    taxi: bool,
) -> mlua::Result<Table> {
    let t = lua.create_table()?;
    t.set("idNode", node.id)?;
    t.set("eType", node.flight_path_type)?;
    t.set("strName", node.name.as_str())?;
    t.set("bUnlocked", if taxi { u.taxi_known(node) } else { u.taxi_unlocked(node) })?;
    t.set("nRecommendedMinLevel", node.min_level)?;
    t.set("nRecommendedMaxLevel", node.max_level)?;
    if node.auto_unlock_level != 0 {
        t.set("nAutoUnlockLevel", node.auto_unlock_level)?;
    }
    if node.flight_path_type != 1 {
        t.set("bRapidTransportAllowed", true)?;
        let cost = u.taxi_price(node, world, 0);
        if let Some(m) = cost {
            t.set("monCostRapidTransport", m)?;
        }
        let f = u.formulas();
        let credits = u.taxi_price(node, world, f.int(COST_SPELLS, 0, 0));
        let account = u.taxi_price(node, world, f.int(COST_SPELLS, 1, 0));
        if let (Some(c), Some(a)) = (credits, account) {
            if cost == Some(a) {
                t.set("monAltCostRapidTransport", c)?;
            }
        }
        t.set("bTransportAllowed", u.taxi_transport_allowed(node, world))?;
    }
    if node.flight_path_type != 2 {
        t.set("bTaxiAllowed", true)?;
    }
    let location = lua.create_table()?;
    location.set("x", f64::from(loc.position[0]))?;
    location.set("y", f64::from(loc.position[1]))?;
    location.set("z", f64::from(loc.position[2]))?;
    t.set("tLocation", location)?;
    let hex = crate::map_zone::hex_at(loc.position[0], loc.position[2]);
    let zone = u.map_zones().find(loc.world, loc.zone, hex, None, |a, b| u.zone_within(a, b)).map_or(0, |z| z.id);
    t.set("idMapZone", zone)?;
    Ok(t)
}

/// The taxi kiosks' `Unit` methods (module docs).
pub(crate) fn add_taxi_methods<M: mlua::UserDataMethods<LuaUnit>>(m: &mut M) {
    m.add_method("GetFlightPaths", |lua, this, ()| {
        let Some(u) = units(lua) else { return Ok(None) };
        let Some(origin) = u.taxi_of(this.0) else { return Ok(None) };
        let Some(world) = u.taxi_location(origin).map(|l| l.world) else { return Ok(None) };
        let settler = origin.flags & SETTLER_NODE != 0;
        let out = lua.create_table()?;
        for node in u.taxi_route_nodes_in(world) {
            let listed = if settler {
                let near = node.flags & SETTLER_NODE != 0 && u.taxi_faction_ok(node);
                near && (node.id == origin.id || u.taxi_route(origin.id, node.id).is_some())
            } else {
                u.taxi_listed(node).is_some() || node.id == origin.id
            };
            let Some(loc) = u.taxi_location(node).filter(|_| listed) else { continue };
            let t = node_table(lua, &u, node, loc, world, true)?;
            if settler {
                t.set("bUnlocked", true)?;
            }
            if node.id == origin.id {
                t.set("bOrigin", true)?;
            }
            out.raw_push(t)?;
        }
        Ok(Some(out))
    });
    m.add_method("GetFlightPathToPoint", |lua, this, id: Option<f64>| {
        let Some(u) = units(lua) else { return Ok(None) };
        let Some(origin) = u.taxi_of(this.0) else { return Ok(None) };
        let Some((legs, price)) = u.taxi_route(origin.id, id.unwrap_or(0.0) as i64 as u32) else { return Ok(None) };
        let route = lua.create_table()?;
        route.raw_push(origin.id)?;
        for (_, node) in legs {
            route.raw_push(node)?;
        }
        let prices = lua.create_table()?;
        prices.set("monPrice1", Money::credits(price))?;
        let t = lua.create_table()?;
        t.set("tRoute", route)?;
        t.set("tPriceInfo", prices)?;
        Ok(Some(t))
    });
    // FUN_1404acfa0. PROVISIONAL: whether the player can pay is left to the server.
    m.add_method("PurchaseFlightPath", |lua, this, id: Option<f64>| {
        let Some(u) = units(lua) else { return Ok(()) };
        let Some(origin) = u.taxi_of(this.0) else { return Ok(()) };
        let to = id.unwrap_or(0.0) as i64 as u32;
        let settler = |n: &TaxiNodeRow| n.flags & SETTLER_NODE != 0;
        let usable = |n: &TaxiNodeRow| u.taxi_known(n) && u.taxi_faction_ok(n);
        let allowed = u.in_taxi_map(to).is_some_and(|d| settler(origin) && settler(d) || usable(origin) && usable(d));
        if let Some((legs, _)) = u.taxi_route(origin.id, to).filter(|_| allowed) {
            let taxi_route_ids = legs.into_iter().map(|(id, _)| id).collect();
            u.push_request(ClientRequest::TaxiTravel(openstar_wire::TaxiTravel { taxi_route_ids }));
        }
        Ok(())
    });
    // FUN_1404ad250: the leg out of the shuttle's node, in its world or another.
    m.add_method("TakeShuttle", |lua, this, ()| {
        let Some(u) = units(lua) else { return Ok(()) };
        let Some(origin) = u.taxi_of(this.0) else { return Ok(()) };
        if let Some(&(id, ..)) = u.taxi_routes.iter().find(|r| r.1 == origin.id) {
            u.push_request(ClientRequest::TaxiTravel(openstar_wire::TaxiTravel { taxi_route_ids: vec![id] }));
        }
        Ok(())
    });
    m.add_method("GetTransferDestination", |lua, this, ()| {
        let Some(u) = units(lua) else { return Ok(None) };
        let Some(origin) = u.taxi_of(this.0) else { return Ok(None) };
        let leg = u.taxi_routes.iter().find(|r| r.1 == origin.id);
        Ok(leg.and_then(|r| u.in_taxi_map(r.2)).map(|n| n.name.clone()))
    });
}

/// Adds `GetRapidTransportDestinationsForWorld`, `GetRapidTransportCooldown`, `GetTaxisForWorld` and
/// `GetNearestRapidTransportNodeForWorldLocation` to `GameLib`.
pub(crate) fn add_taxi_natives(lua: &Lua, t: &Table) -> mlua::Result<()> {
    // FUN_140706f90.
    t.set(
        "GetTaxisForWorld",
        lua.create_function(|lua, args: MultiValue| {
            let current = crate::gamelib::game_info(lua).map_or(0, |i| i.world_id.get());
            let world = match args.front() {
                None | Some(Value::Nil) => current,
                Some(v) => match lua.coerce_number(v.clone())? {
                    Some(n) => n as i64 as u32,
                    None => {
                        let got = v.type_name();
                        let msg = format!("bad argument #1 to 'GetTaxisForWorld' (number expected, got {got})");
                        return Err(mlua::Error::runtime(msg));
                    }
                },
            };
            let Some(u) = units(lua) else { return Ok(Value::Nil) };
            let nodes = u.taxi_route_nodes_in(world);
            if nodes.is_empty() {
                return Ok(Value::Nil);
            }
            let out = lua.create_table()?;
            for node in nodes {
                let Some(loc) = u.taxi_listed(node) else { continue };
                out.raw_push(node_table(lua, &u, node, loc, current, true)?)?;
            }
            Ok(Value::Table(out))
        })?,
    )?;
    // FUN_140707020.
    t.set(
        "GetNearestRapidTransportNodeForWorldLocation",
        lua.create_function(|lua, (world, pos): (f64, Value)| {
            let bad = || mlua::Error::runtime("bad argument #2 (Invalid position table)");
            let Value::Table(pos) = pos else { return Err(bad()) };
            let coord = |key: &str| -> mlua::Result<f32> {
                match pos.get::<Value>(key)? {
                    Value::Integer(i) => Ok(i as f32),
                    Value::Number(n) => Ok(n as f32),
                    _ => Err(bad()),
                }
            };
            let (x, z) = (coord("x")?, coord("z")?);
            let Some(u) = units(lua) else { return Ok(Value::Nil) };
            let mut best: Option<(&TaxiNodeRow, &WorldLocation, f32)> = None;
            for node in u.taxi_nodes_in(world as i64 as u32) {
                let Some(loc) = u.taxi_listed(node) else { continue };
                let (dx, dz) = (x - loc.position[0], z - loc.position[2]);
                let d = dz * dz + dx * dx;
                if best.is_none_or(|(_, _, b)| d < b) {
                    best = Some((node, loc, d));
                }
            }
            let Some((node, loc, _)) = best else { return Ok(Value::Nil) };
            let current = crate::gamelib::game_info(lua).map_or(0, |i| i.world_id.get());
            Ok(Value::Table(node_table(lua, &u, node, loc, current, false)?))
        })?,
    )?;
    // FUN_1407076d0: the seconds left on the player's kind-1 cooldown whose id is `GameFormula` 1307 (0x51b)
    // `dataint0`, the rapid transport spell (0 without the row), 0 without one or a player.
    t.set(
        "GetRapidTransportCooldown",
        lua.create_function(|lua, ()| {
            let Some(u) = units(lua) else { return Ok(0.0) };
            if u.player().is_none() {
                return Ok(0.0);
            }
            let id = u.formulas().int(COST_SPELLS, 0, 0);
            Ok(f64::from(u.cooldown_by_id_ms(id) as f32 * 0.001))
        })?,
    )?;
    t.set(
        "GetRapidTransportDestinationsForWorld",
        lua.create_function(|lua, world: Option<f64>| {
            let Some(u) = units(lua) else { return Ok(Value::Nil) };
            let world = world.map_or(0, |w| w as i64 as u32);
            let nodes = u.taxi_nodes_in(world);
            if nodes.is_empty() {
                return Ok(Value::Nil);
            }
            let current = crate::gamelib::game_info(lua).map_or(0, |i| i.world_id.get());
            let out = lua.create_table()?;
            for node in nodes {
                let Some(loc) = u.taxi_listed(node) else { continue };
                out.raw_push(node_table(lua, &u, node, loc, current, false)?)?;
            }
            Ok(Value::Table(out))
        })?,
    )?;
    Ok(())
}
