//! `GameLib.GetRapidTransportDestinationsForWorld`: the taxi nodes of a world that rapid transport can list.
//!
//! **Nodes.** The taxi manager (`DAT_140c659d0`, set up by `FUN_1404ae270` / `FUN_1404ac000`) keeps every
//! `TaxiNode.tbl` row with a nonzero `ID`, a `WorldLocation2` row and a `taxiNodeTypeEnum` other than 1 in a map by
//! `ID` (`+0x30`), and groups those by the location's `worldId` (`+0x150`), each world's list in `ID` order
//! (`FUN_1404acb30` looks one up).
//!
//! **Native** (`FUN_140707640`): the optional argument is the world id; nil when the world has no list. Otherwise
//! (`FUN_140706ce0`) a sequence of the nodes whose `flags` has neither bit 1 nor bit 2 set, whose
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
//! **PROVISIONAL**: the player's faction (`world + 0x1bf0`, vtable `+0x18`) is taken to be the player's initial
//! faction, as `quest_log` does.

use mlua::{Lua, Table, Value};

use crate::money::Money;
use crate::path_episode::WorldLocation;
use crate::unit::{units, Units};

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
    /// `TaxiNode.tbl`; only the rows the manager keeps (module docs) are listed.
    pub fn with_taxi_nodes(mut self, rows: impl IntoIterator<Item = TaxiNodeRow>) -> Units {
        self.taxi_nodes = rows.into_iter().filter(|r| r.id != 0).map(|r| (r.id, r)).collect();
        self
    }

    fn taxi_location(&self, node: &TaxiNodeRow) -> Option<&WorldLocation> {
        self.path_data().world_locations.get(&node.world_location)
    }

    /// The manager's list for `world` (`FUN_1404acb30`), in `ID` order; empty when it has none.
    fn taxi_nodes_in(&self, world: u32) -> Vec<&TaxiNodeRow> {
        self.taxi_nodes
            .values()
            .filter(|n| n.node_type != 1)
            .filter(|n| self.taxi_location(n).is_some_and(|l| l.world == world))
            .collect()
    }

    fn player_faction(&self) -> u32 {
        self.player().and_then(|id| self.get(id)).map_or(0, |p| p.initial_faction)
    }

    fn taxi_faction_ok(&self, node: &TaxiNodeRow) -> bool {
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

/// `FUN_140706140` with `param_4 = 0`.
fn node_table(lua: &Lua, u: &Units, node: &TaxiNodeRow, loc: &WorldLocation, world: u32) -> mlua::Result<Table> {
    let t = lua.create_table()?;
    t.set("idNode", node.id)?;
    t.set("eType", node.flight_path_type)?;
    t.set("strName", node.name.as_str())?;
    t.set("bUnlocked", u.taxi_unlocked(node))?;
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

/// Adds `GetRapidTransportDestinationsForWorld` and `GetRapidTransportCooldown` to `GameLib`.
pub(crate) fn add_taxi_natives(lua: &Lua, t: &Table) -> mlua::Result<()> {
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
                let Some(loc) = u.taxi_location(node) else { continue };
                if node.flags & 0x6 != 0 || !u.taxi_faction_ok(node) {
                    continue;
                }
                out.raw_push(node_table(lua, &u, node, loc, current)?)?;
            }
            Ok(Value::Table(out))
        })?,
    )?;
    Ok(())
}
