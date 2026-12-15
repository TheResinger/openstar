//! The map zone the player is in and `GameLib.GetCurrentZoneMap` (`0x1406fb130`), which the zone map, minimap,
//! quest tracker, taxi map and welcome window ask for. The full write-up is `spec/rules/map-zones.md`.
//!
//! **Data.** The client's map-zone manager (`DAT_140c658f8`, built by `FUN_140445ee0`) keeps one record per
//! `MapZone.tbl` row in `ID` order, with the row, its `MapContinent.tbl` row and its hex bounds
//! `[hexMinX, hexLimX + 1) x [hexMinY, hexLimY + 1)`. A shared index (`ZoneMapClient_16042.ZoneToIndices`,
//! `FUN_140446360`) gives each zone its `MapZoneHex.tbl` rows (sorted by `pos1`, then `pos0`) and its
//! `MapZoneWorldJoin.tbl` rows, and each world the zones joined to it. Children are the zones whose
//! `mapZoneIdParent` names the zone, in record order (the manager's map at `+0x18`).
//!
//! **Hex of a position** (`FUN_140448be0`). With `C = 32768` (`DAT_140c3b738`), `W = 32` (`DAT_140c66f1c`, from
//! `DAT_140c3bdcc`) and `H = W * 0.8660254` (`DAT_140c66f48`):
//! `rz = (C + z) / H + 1`, `rx = (C + x) / W + 0.5`, `row = floor(rz)`, `a = floor(rx + rz / 2) - 2 row`,
//! `b = floor(a / 3 + 1e-5)`, `c = floor(rx - rz / 2)`,
//! `d = floor(((c - row) - 3b + 1 + (a - 3b)) / 3 + 1e-5)`; the hex is `(2b + row + d, floor((row - d) / 2))`.
//!
//! **Search** (`FUN_140448be0` with `param_6 = 1`), for the world, the player's `WorldZone` (`unit + 0x17e8`)
//! and the hex. "`a` within `b`" is `FUN_1403c9450`: `a == b`, or `b` is on `a`'s `parentZoneId` chain.
//! 1. A hint zone (the native's optional argument, found by id) is kept when it is joined to the world, the hex
//!    is in its bounds and, if the player has a zone, the player's zone is within the hint's. A hint without a
//!    parent gives way to its first child the hex is in (see 2). A hint that fails falls back to the search.
//! 2. For each zone joined to the world, in order: when the hex is in its bounds, a zone without a parent is
//!    replaced by its first child whose `WorldZone` contains the player's (the player's within the child's),
//!    whose bounds hold the hex and whose `MapZoneHex` row at the hex (if any) has bit 0 of `flags` clear. The
//!    first such zone becomes the best (distance 0) and joins the candidates. Then any zone with a parent whose
//!    `WorldZone` contains the player's becomes the best; otherwise, while the best is not at distance 0, the
//!    nearest by the smallest squared hex distance to a corner of its bounds does.
//! 3. The first candidate whose `WorldZone` contains the player's, or is within it, wins; else the best.
//!
//! **Result** (`FUN_14052ed60`): nothing unless the zone's continent exists and its `flags` bit 0 is clear.
//! `strFolder`, `strName`, `id`, `nWorldId` (the first joined world whose `World.tbl` `type` is 0, else 0,
//! `FUN_140448850`), the bounds in world units (`FUN_14044a3b0`: `fWest`/`fNorth` at the minimum hex's corner,
//! `fEast`/`fSouth` past the limit hex's), `continentId` and `parentZoneId`.
//!
//! **`IsTutorialZone(idZone)`** (`FUN_140703ce0`): the argument must be a number (`FUN_140056d60`); bit 2 of the
//! map zone's `flags` (slot `0x40`, row `+0x34`), false for an unknown id. The zones with it are the Arkship and
//! new-player tutorial zones (`ExileArkShipTutorial`, `NPEUMain`, ...).
//!
//! **PROVISIONAL / not modelled:** `rtZoneRewardTrack` (the zone's `rewardTrackId`, else its parents',
//! `FUN_140449570`, as a `RewardTrack` object, `FUN_1406b9790`), since `RewardTrackLib` is not built; the order
//! of a world's zones in the shared index (taken as `ID` order).

use std::collections::HashMap;

use mlua::{Lua, MultiValue, Table, Value};

use crate::unit::{units, Units};

/// `DAT_140c3b738`: the half extent of the world.
const ORIGIN: f32 = 32768.0;
/// `DAT_140c66f1c`: the hex grid's column unit.
const HEX_W: f32 = 32.0;
/// `DAT_140b79ea8`: `sqrt(3) / 2`, giving the row unit `DAT_140c66f48`.
const SQRT3_2: f32 = 0.866_025_4;
/// `DAT_140c7ce00` / `DAT_140c7ce04`: a hex's full width and height in world units (`FUN_14044a2d0`).
const CELL_W: f32 = 64.0;
const CELL_H: f32 = 55.425_625;
/// `DAT_140c7ce20` / `DAT_140c7ce28`: the world's minimum x and z (`-DAT_140c45098`).
const WORLD_MIN: f32 = -32768.0;
/// `MapZone.tbl` `flags` bit 2: a tutorial zone (`FUN_140703ce0`).
pub const FLAG_TUTORIAL: u32 = 0x4;
/// A bound on the `WorldZone` parent walk; the client's has none.
const MAX_ZONE_DEPTH: usize = 64;

/// One `MapZone.tbl` row with what the manager joins to it.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct MapZoneRow {
    /// `ID`.
    pub id: u32,
    /// `localizedTextIdName` as text.
    pub name: String,
    /// `mapContinentId`.
    pub continent: u32,
    /// `folder`.
    pub folder: String,
    /// `hexMinX`, `hexMinY`.
    pub hex_min: (i32, i32),
    /// `hexLimX`, `hexLimY` (inclusive; the manager stores them + 1).
    pub hex_lim: (i32, i32),
    /// `mapZoneIdParent`.
    pub parent: u32,
    /// `worldZoneId`.
    pub world_zone: u32,
    /// `flags` (row `+0x34`, slot `0x40`): bit 2 marks a tutorial zone (`IsTutorialZone`).
    pub flags: u32,
    /// `rewardTrackId`.
    pub reward_track: u32,
    /// The `MapZoneWorldJoin.tbl` worlds, in the join table's order.
    pub worlds: Vec<u32>,
    /// `MapZoneHex.tbl` `flags` by (`pos0`, `pos1`).
    pub hexes: HashMap<(i32, i32), u32>,
}

impl MapZoneRow {
    /// The manager's bounds (`slot + 0x58`): `[min, lim + 1)`.
    fn bounds(&self) -> [i32; 4] {
        [self.hex_min.0, self.hex_min.1, self.hex_lim.0 + 1, self.hex_lim.1 + 1]
    }

    fn holds(&self, (x, y): (i32, i32)) -> bool {
        let [x0, y0, x1, y1] = self.bounds();
        x0 <= x && x < x1 && y0 <= y && y < y1
    }

    /// `slot + 0x68` (`FUN_140712f50`): the zone's `MapZoneHex` `flags` at the hex, 0 for none.
    fn hex_flags(&self, hex: (i32, i32)) -> u32 {
        self.hexes.get(&hex).copied().unwrap_or(0)
    }

    /// The smallest squared hex distance from `hex` to a corner of the bounds (`FUN_140448be0`).
    fn corner_distance(&self, (x, y): (i32, i32)) -> u32 {
        let [x0, y0, x1, y1] = self.bounds();
        let sq = |dx: i32, dy: i32| (dx.wrapping_mul(dx) as u32).wrapping_add(dy.wrapping_mul(dy) as u32);
        [sq(x0 - x, y0 - y), sq(x1 - x, y0 - y), sq(x0 - x, y1 - y), sq(x1 - x, y1 - y)].into_iter().min().unwrap()
    }
}

/// The map tables.
#[derive(Debug, Clone, Default)]
pub struct MapZones {
    /// The zones in `ID` order.
    zones: Vec<MapZoneRow>,
    /// `MapContinent.tbl` `flags` by `ID`.
    continents: HashMap<u32, u32>,
    /// `World.tbl` `type` by `ID`.
    world_types: HashMap<u32, u32>,
    /// The zone completion manager's entries (`DAT_140c65a20`, `FUN_1404ce7d0`): `ZoneCompletion.tbl` in table
    /// order.
    pub completion: Vec<ZoneCompletionRow>,
}

/// A `ZoneCompletion.tbl` row as `FUN_1404ce7d0` copies it (a 0x2c-byte entry).
#[derive(Debug, Clone, Default, PartialEq)]
pub struct ZoneCompletionRow {
    /// `mapZoneId` (`+0x00`).
    pub map_zone: u32,
    /// `zoneCompletionFactionEnum` (`+0x08`): 0 both factions, 1 Exile, 2 Dominion.
    pub faction: u32,
    /// The goal per category (`+0x0c + category * 4`): `episodeQuestCount`, `taskQuestCount`, `challengeCount`,
    /// 0 for the taxi nodes (the table has no column for them), `datacubeCount`, `taleCount`, `journalCount`.
    pub goals: [u32; 7],
}

impl MapZones {
    /// The tables: zones (any order), continents' `flags` and worlds' `type`.
    pub fn new(mut zones: Vec<MapZoneRow>, continents: HashMap<u32, u32>, world_types: HashMap<u32, u32>) -> MapZones {
        zones.sort_by_key(|z| z.id);
        MapZones { zones, continents, world_types, completion: Vec::new() }
    }

    pub fn is_empty(&self) -> bool {
        self.zones.is_empty()
    }

    pub fn len(&self) -> usize {
        self.zones.len()
    }

    /// `FUN_140448420`: the zone with `id`.
    pub fn get(&self, id: u32) -> Option<&MapZoneRow> {
        self.zones.binary_search_by_key(&id, |z| z.id).ok().map(|i| &self.zones[i])
    }

    fn children(&self, parent: u32) -> impl Iterator<Item = &MapZoneRow> {
        self.zones.iter().filter(move |z| z.parent == parent)
    }

    /// The first child of `zone` that takes the hex (module docs, step 2).
    fn child_at(&self, zone: &MapZoneRow, hex: (i32, i32), within: &impl Fn(u32, u32) -> bool, player_zone: u32) -> Option<&MapZoneRow> {
        self.children(zone.id)
            .find(|c| within(player_zone, c.world_zone) && c.holds(hex) && c.hex_flags(hex) & 1 == 0)
    }

    /// `FUN_140448be0` (module docs). `within(a, b)` is `FUN_1403c9450`.
    pub fn find(
        &self,
        world: u32,
        player_zone: u32,
        hex: (i32, i32),
        hint: Option<u32>,
        within: impl Fn(u32, u32) -> bool,
    ) -> Option<&MapZoneRow> {
        if let Some(h) = hint.and_then(|id| self.get(id)) {
            // `slot + 0x70` (`FUN_140712f80`): joined to the world and the hex in bounds.
            if h.worlds.contains(&world) && h.holds(hex) && (player_zone == 0 || within(player_zone, h.world_zone)) {
                if h.parent == 0 {
                    return Some(self.child_at(h, hex, &within, player_zone).unwrap_or(h));
                }
                return Some(h);
            }
        }
        let mut best: Option<&MapZoneRow> = None;
        let mut best_distance = u32::MAX;
        let mut candidates: Vec<&MapZoneRow> = Vec::new();
        for zone in self.zones.iter().filter(|z| z.worlds.contains(&world)) {
            let mut z = zone;
            if z.holds(hex) {
                if z.parent == 0 {
                    if let Some(c) = self.child_at(z, hex, &within, player_zone) {
                        z = c;
                    }
                }
                if best_distance != 0 {
                    best_distance = 0;
                    best = Some(z);
                }
                if !candidates.iter().any(|c| c.id == z.id) {
                    candidates.push(z);
                }
            }
            if z.parent != 0 {
                if within(player_zone, z.world_zone) {
                    best_distance = 0;
                    best = Some(z);
                } else if best_distance != 0 {
                    let d = z.corner_distance(hex);
                    if d < best_distance {
                        best_distance = d;
                        best = Some(z);
                    }
                }
            }
        }
        candidates
            .into_iter()
            .find(|c| within(player_zone, c.world_zone) || within(c.world_zone, player_zone))
            .or(best)
    }

    /// `nWorldId` (`FUN_140448850`): the first joined world whose `World.tbl` `type` is 0, else 0.
    pub fn display_world(&self, zone: &MapZoneRow) -> u32 {
        zone.worlds.iter().copied().find(|w| self.world_types.get(w) == Some(&0)).unwrap_or(0)
    }

    /// `World.tbl` `type` of world `id`, when the row is known.
    pub fn world_type(&self, id: u32) -> Option<u32> {
        self.world_types.get(&id).copied()
    }

    /// `IsTutorialZone` (`FUN_140703ce0`): bit 2 of the zone's `flags`, false for an unknown id.
    pub fn is_tutorial(&self, id: u32) -> bool {
        self.get(id).is_some_and(|z| z.flags & FLAG_TUTORIAL != 0)
    }

    /// The zones `ZoneMapWindow:GetContinentZoneInfo` (`FUN_14052feb0`) lists for a continent: every zone of it
    /// (the zone map's `+0x490` map, filled by its constructor `FUN_140528bd0` through `FUN_140527f50` with the
    /// manager's zones whose continent is that continent, in the manager's order) when the continent is known
    /// with `flags` bit 2 set. A continent with `flags` bit 0 set lists none: `FUN_14052feb0` then asks the
    /// continent whether it holds the current world (slot `0x40`), but `FUN_14052ed60` refuses each of its zones.
    pub fn continent_zones(&self, continent: u32) -> impl Iterator<Item = &MapZoneRow> {
        let listed = self.continents.get(&continent).is_some_and(|f| f & 1 == 0 && f & 4 != 0);
        self.zones.iter().filter(move |z| listed && z.continent == continent)
    }

    /// Whether `FUN_14052ed60` builds a table for the zone: its continent exists with `flags` bit 0 clear.
    pub fn shown(&self, zone: &MapZoneRow) -> bool {
        self.continents.get(&zone.continent).is_some_and(|f| f & 1 == 0)
    }
}

/// The hex under world position (`x`, `z`) (`FUN_140448be0`, module docs).
pub fn hex_at(x: f32, z: f32) -> (i32, i32) {
    let h = HEX_W * SQRT3_2;
    let rz = (ORIGIN + z) / h + 1.0;
    let rx = (ORIGIN + x) / HEX_W + 0.5;
    let row = rz.floor();
    let a = (rx + rz * 0.5).floor() - row * 2.0;
    let b = (a * 0.333_333_34 + 1e-5).floor();
    let c = (rx - rz * 0.5).floor();
    let d = ((((c - row) - b * 3.0) + 1.0 + (a - b * 3.0)) * 0.333_333_34 + 1e-5).floor();
    ((b * 2.0 + row + d) as i32, ((row - d) * 0.5).floor() as i32)
}

/// The hexes within `radius` of `pos` (`FUN_140449b10`), ordered by row then column as the client's set is
/// (`FUN_14044a5f0`). The scan covers `hex_at(x - r, z - r) - (1, 1)` to `hex_at(x + r, z + r) + (2, 2)`
/// (exclusive), clamped to the world's hexes (`DAT_140c7ce10..1c`, which `FUN_140940c00` sets the same way from
/// the world's corners `DAT_140c7ce20..38`; PROVISIONAL: the corners taken as `-C` and `+C`), and keeps a hex
/// whose centre `(1.5 * 32 * col - C, 32 * 0.8660254 * (col % 2 + 2 * row) - C)` (`DAT_140c7ac4c`,
/// `DAT_140c7cdf8 = DAT_140c7ac4c * 0.8660254`, `DAT_140c45098`) is strictly within `radius`. The hex under
/// `pos` is always added when the scan is not empty.
pub fn hexes_within(pos: [f32; 3], radius: f32) -> Vec<(i32, i32)> {
    let (lo_x, lo_y) = hex_at(pos[0] - radius, pos[2] - radius);
    let (hi_x, hi_y) = hex_at(pos[0] + radius, pos[2] + radius);
    let (world_lo, world_hi) = (hex_at(-ORIGIN, -ORIGIN), hex_at(ORIGIN, ORIGIN));
    let (x0, y0) = ((lo_x - 1).max(world_lo.0 - 1), (lo_y - 1).max(world_lo.1 - 1));
    let (x1, y1) = ((hi_x + 2).min(world_hi.0 + 2), (hi_y + 2).min(world_hi.1 + 2));
    if x0 >= x1 || y0 >= y1 {
        return Vec::new();
    }
    let row_step = HEX_W * SQRT3_2;
    let mut set = std::collections::BTreeSet::new();
    for y in y0..y1 {
        for x in x0..x1 {
            let dx = (x as f32 * 1.5 * HEX_W - ORIGIN) - pos[0];
            let dz = (((x & 1) + y * 2) as f32 * row_step - ORIGIN) - pos[2];
            if dx * dx + dz * dz < radius * radius {
                set.insert((y, x));
            }
        }
    }
    let (cx, cy) = hex_at(pos[0], pos[2]);
    set.insert((cy, cx));
    set.into_iter().map(|(y, x)| (x, y)).collect()
}

/// The north-west corner of hex (`x`, `y`) in world units (`FUN_14044a2d0`): odd columns sit half a hex south.
pub fn hex_corner(x: i32, y: i32) -> (f32, f32) {
    let wx = (WORLD_MIN - CELL_W * 0.5) + CELL_W * 3.0 * 0.25 * x as f32;
    let mut wz = (WORLD_MIN - CELL_H * 0.5) + y as f32 * CELL_H;
    if x.rem_euclid(2) == 1 {
        wz += CELL_H * 0.5;
    }
    (wx, wz)
}

/// `fWest`, `fNorth`, `fEast`, `fSouth` of a zone's bounds (`FUN_14044a3b0`).
pub fn zone_edges(zone: &MapZoneRow) -> [f32; 4] {
    let [x0, y0, x1, y1] = zone.bounds();
    let (west, north) = hex_corner(x0, y0);
    let (ex, sz) = hex_corner(x1, y1);
    [west, north, ex + CELL_W, sz + CELL_H]
}

impl Units {
    /// Adds the map tables.
    pub fn with_map_zones(mut self, zones: MapZones) -> Units {
        self.map_zones = zones;
        self
    }

    /// The map tables.
    pub fn map_zones(&self) -> &MapZones {
        &self.map_zones
    }

    /// Sets the player's position (`unit + 0x11e0`), which the map-zone search reads.
    pub fn set_player_position(&self, pos: [f32; 3]) {
        self.player_position.set(pos);
    }

    /// `FUN_1403c9450`: `a == b`, or `b` is on `a`'s `WorldZone.tbl` parent chain.
    pub fn zone_within(&self, a: u32, b: u32) -> bool {
        if a == b {
            return true;
        }
        let mut row = self.world_zones.get(&a);
        for _ in 0..MAX_ZONE_DEPTH {
            let Some(r) = row else { return false };
            if r.parent == b && self.world_zones.contains_key(&b) {
                return true;
            }
            row = self.world_zones.get(&r.parent);
        }
        false
    }

    /// The map zone the player is in (`GetCurrentZoneMap`'s search) in `world`, with an optional hint.
    pub fn current_map_zone(&self, world: u32, hint: Option<u32>) -> Option<&MapZoneRow> {
        let [x, _, z] = self.player_position.get();
        let player_zone = self.zone_state().current;
        self.map_zones.find(world, player_zone, hex_at(x, z), hint, |a, b| self.zone_within(a, b))
    }
}

/// The table `FUN_14052ed60` builds for a zone.
fn zone_table(lua: &Lua, zones: &MapZones, z: &MapZoneRow) -> mlua::Result<Table> {
    let t = lua.create_table()?;
    t.set("strFolder", z.folder.as_str())?;
    t.set("strName", z.name.as_str())?;
    t.set("id", z.id)?;
    t.set("nWorldId", zones.display_world(z))?;
    let [west, north, east, south] = zone_edges(z);
    t.set("fNorth", f64::from(north))?;
    t.set("fSouth", f64::from(south))?;
    t.set("fEast", f64::from(east))?;
    t.set("fWest", f64::from(west))?;
    t.set("continentId", z.continent)?;
    t.set("parentZoneId", z.parent)?;
    Ok(t)
}

/// `ZoneMapWindow:GetContinentZoneInfo` (`FUN_14052feb0`): a sequence of the continent's zone tables, empty for
/// an unknown or unlisted continent.
pub(crate) fn continent_zone_tables(lua: &Lua, continent: u32) -> mlua::Result<Table> {
    let out = lua.create_table()?;
    if let Some(u) = units(lua) {
        let zones = u.map_zones();
        for (i, z) in zones.continent_zones(continent).enumerate() {
            out.raw_set(i + 1, zone_table(lua, zones, z)?)?;
        }
    }
    Ok(out)
}

/// Adds `GetCurrentZoneMap` to `GameLib`; `world` gives the current world id.
pub(crate) fn add_map_zone_natives(lua: &Lua, t: &Table, world: impl Fn() -> u32 + 'static) -> mlua::Result<()> {
    // 0x1406fb130: the zone table, or nothing without a player, a zone or a shown continent.
    t.set(
        "GetCurrentZoneMap",
        lua.create_function(move |lua, hint: Option<f64>| {
            let Some(u) = units(lua) else { return Ok(MultiValue::new()) };
            if u.player().is_none() {
                return Ok(MultiValue::new());
            }
            let hint = hint.map(|h| h as i64 as u32);
            match u.current_map_zone(world(), hint) {
                Some(z) if u.map_zones().shown(z) => Ok(MultiValue::from_vec(vec![Value::Table(zone_table(lua, u.map_zones(), z)?)])),
                _ => Ok(MultiValue::new()),
            }
        })?,
    )?;
    // FUN_140703d60: the seven categories and the manager's texts for them.
    t.set(
        "GetZoneCompletionTypes",
        lua.create_function(|lua, _: MultiValue| {
            let out = lua.create_table()?;
            for (i, id) in ZONE_COMPLETION_TYPE_TEXTS.into_iter().enumerate() {
                let name = units(lua).and_then(|u| u.ui_texts.get(&id).cloned()).unwrap_or_default();
                let t = lua.create_table()?;
                t.set("nTypeEnum", i)?;
                t.set("strTypeName", name)?;
                out.raw_push(t)?;
            }
            Ok(out)
        })?,
    )?;
    // FUN_1406fb750: the zone completion list of the player's faction, nothing without one.
    t.set("GetAllZoneCompletionMapZones", lua.create_function(all_zone_completion_map_zones)?)?;
    // 0x140703ce0: a number argument (`FUN_140056d60` raises an error for anything else).
    t.set(
        "IsTutorialZone",
        lua.create_function(|lua, id: f64| Ok(units(lua).is_some_and(|u| u.map_zones().is_tutorial(id as i64 as u32))))?,
    )?;
    Ok(())
}

/// `GameLib.GetAllZoneCompletionMapZones` (`FUN_1406fb750`). The manager (`FUN_1404ce7d0`) keeps each
/// `ZoneCompletion.tbl` row, in table order, on the Exile list (`+0x10`) when its `zoneCompletionFactionEnum` is 0
/// or 1 and on the Dominion list (`+0x18`) when it is 0 or 2, with the `MapZone` row's `worldZoneId`. The faction
/// (`world + 0x1bf0`, vtable `+0x18`) picks the list: 166 Dominion, 167 Exile, any other returns nothing. Each entry
/// whose `MapZone` row exists gives `{nMapZoneId, strName, nWorldZoneId}`. **PROVISIONAL**: the faction is taken to
/// be the player's initial faction, as `quest_log` does.
fn all_zone_completion_map_zones(lua: &Lua, _: MultiValue) -> mlua::Result<MultiValue> {
    let Some(u) = units(lua) else { return Ok(MultiValue::new()) };
    let faction = u.player().and_then(|id| u.get(id)).map_or(0, |p| p.initial_faction);
    let keep = match faction {
        166 => |f: u32| f & !2 == 0,
        167 => |f: u32| f < 2,
        _ => return Ok(MultiValue::new()),
    };
    let zones = u.map_zones();
    let out = lua.create_table()?;
    for zone in zones.completion.iter().filter(|r| keep(r.faction)).map(|r| r.map_zone) {
        let Some(z) = zones.get(zone) else { continue };
        let t = lua.create_table()?;
        t.set("nMapZoneId", zone)?;
        t.set("strName", z.name.as_str())?;
        t.set("nWorldZoneId", z.world_zone)?;
        out.raw_push(t)?;
    }
    Ok(MultiValue::from_vec(vec![Value::Table(out)]))
}

/// The zone completion categories' names, which the manager's constructor (`FUN_1404cebc0`, `+0x50..+0x80`) looks up
/// for `GameLib.GetZoneCompletionTypes`: episode quests, tasks, challenges, taxi nodes ("Unknown"), datacubes, tales,
/// journals.
pub const ZONE_COMPLETION_TYPE_TEXTS: [u32; 7] = [0x6f3ca, 0x6f3cb, 0x6f3cc, 0x9e3b4, 0x6f3ce, 0x6f3d4, 0x6f3d5];
