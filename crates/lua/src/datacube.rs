//! The datacube manager (`CDatacubeManager`, `DAT_140c659b0`) and `DatacubeLib`. The write-up is
//! `spec/rules/lore.md` §3.
//!
//! **Static data** (`FUN_1404a8d30`, `FUN_1404a7160`). The `Datacube.tbl` rows (type 0 datacube, 1 chronicle or
//! tale, 2 journal page) and the `DatacubeVolume.tbl` rows with their children (`datacubeId00..15`, those
//! `Datacube.tbl` has). Each faction sees the rows whose `datacubeFactionEnum` is 0 (both) or its own (1 Exile,
//! 2 Dominion); a volume takes its first child's faction and zone. The player's faction is its unit's initial
//! faction (`world + 0x1bf0`: 166 Dominion, 167 Exile); with neither, the faction views are empty.
//!
//! **Progress.**
//! - 0x00E0 ZoneCompletionSnapshot (`FUN_1404a75d0`) clears the completed set (`+0x3f0`), the partial chronicles
//!   (`+0x410`) and the volume masks (`+0x430`), then files each datacube entry the faction sees: a chronicle whose
//!   mask has fewer bits than its `unlockCount` is partial, anything else complete; volume entries go to the volume
//!   masks. Then `DatacubeUpdated()`.
//! - 0x00E1 ZoneCompletionUpdate (`FUN_1404a7b30`) files one datacube the same way, then `CombatLogDatacube({
//!   eDatacubeType, bHasPieces = false })` and `DatacubeUpdated(id, false)`.
//! - 0x00E2 ZoneCompletionJournalUpdate (`FUN_1404a7d40`) stores a volume's mask, then `CombatLogDatacube({
//!   eDatacubeType = 2, bHasPieces = the volume has more than one child })` and `DatacubeUpdated(id, true)`.
//!
//! Newly completed entries count towards the zone completion (`FUN_1404cf010`): category 5 for a chronicle, 4 for
//! any other datacube (journal pages sent in 0x00E1 included, as the client does) and 6 for a volume whose mask
//! covers its children, in the zone of the datacube (a volume's first child). 0x00E0 counts quietly, the updates
//! fire `ZoneCompletionUpdated`.
//!
//! A datacube is complete when it is in the completed set or is child `j` of a volume whose mask has more than `j`
//! bits (`FUN_1404a7f50`). A volume child is never in the completed set.
//!
//! **PROVISIONAL / not built:** the article text is the plain concatenation of the texts, without the markup
//! pass the client runs it through (`FUN_1404db7e0`); `CombatLogDatacube` goes out without the caster fields
//! and the log filter; the sounds are not played (`PlayDatacubeSound` / `StopDatacubeSound` do nothing and no
//! `DatacubePlaybackEnded` follows); `GetTotalCollectionSize` is not built.

use std::collections::{BTreeMap, BTreeSet};

use mlua::{Lua, MultiValue, Table, Value};
use openstar_wire::AnyMessage;

use crate::module::ApiModule;
use crate::ui_event::EventArg;
use crate::unit::{units, Units};

/// `datacubeTypeEnum` 1: a chronicle (tale), completed piece by piece.
pub const TYPE_CHRONICLE: u32 = 1;
/// `datacubeTypeEnum` 2: a journal page, part of a volume.
pub const TYPE_JOURNAL: u32 = 2;

/// The Dominion's faction id.
const FACTION_DOMINION: u32 = 166;
/// The Exile's faction id.
const FACTION_EXILE: u32 = 167;

/// A `Datacube.tbl` row.
#[derive(Debug, Clone, Default)]
pub struct DatacubeRow {
    /// `datacubeTypeEnum` (`+0x04`).
    pub kind: u32,
    /// `localizedTextIdTitle` (`+0x08`) as text.
    pub title: String,
    /// `localizedTextIdText00..05` (`+0x0c`) as texts, up to the first missing one.
    pub text: Vec<String>,
    /// `soundEventId` (`+0x24`).
    pub sound: u32,
    /// `worldZoneId` (`+0x28`).
    pub zone: u32,
    /// `unlockCount` (`+0x2c`).
    pub unlock_count: u32,
    /// `assetPathImage` (`+0x30`).
    pub image: String,
    /// `datacubeFactionEnum`: 0 both, 1 Exile, 2 Dominion.
    pub faction: u32,
    /// `worldLocation2Id` (`+0x3c`).
    pub world_location: u32,
    /// `questDirectionId` (`+0x40`).
    pub quest_direction: u32,
}

/// A `DatacubeVolume.tbl` row.
#[derive(Debug, Clone, Default)]
pub struct VolumeRow {
    /// `localizedTextIdName` as text.
    pub name: String,
    /// `assetPath`.
    pub image: String,
    /// `datacubeId00..15`, those `Datacube.tbl` has, in column order.
    pub children: Vec<u32>,
}

/// What the manager reads of `Datacube.tbl`, `DatacubeVolume.tbl` and `WorldZone.tbl`.
#[derive(Debug, Clone, Default)]
pub struct DatacubeTables {
    pub datacubes: BTreeMap<u32, DatacubeRow>,
    pub volumes: BTreeMap<u32, VolumeRow>,
    /// The `WorldZone.tbl` rows' names (`localizedTextIdName`), by id.
    pub zones: BTreeMap<u32, String>,
    /// Text 0x298af ([`LOCKED_TEXT`]), shown for what is not unlocked yet.
    pub locked_text: String,
}

/// The text an article shows in place of what is not unlocked yet (`FUN_140755660`).
pub const LOCKED_TEXT: u32 = 0x298af;

impl DatacubeTables {
    /// `+0x08`: the volume a datacube belongs to.
    pub fn parent_volume(&self, datacube: u32) -> Option<u32> {
        self.volumes.iter().find(|(_, v)| v.children.contains(&datacube)).map(|(&id, _)| id)
    }

    /// A volume's faction and zone: its first child's.
    fn volume_child(&self, volume: &VolumeRow) -> Option<&DatacubeRow> {
        volume.children.first().and_then(|c| self.datacubes.get(c))
    }
}

/// The player's progress (`+0x3f0`, `+0x410`, `+0x430`).
#[derive(Debug, Clone, Default)]
pub struct DatacubeProgress {
    pub complete: BTreeSet<u32>,
    /// Partial chronicles' masks.
    pub partial: BTreeMap<u32, u32>,
    pub volumes: BTreeMap<u32, u32>,
}

/// Whether a row of `datacubeFactionEnum` `enum_` is seen by faction `faction`.
fn faction_sees(faction: u32, enum_: u32) -> bool {
    match faction {
        FACTION_EXILE => enum_ == 0 || enum_ == 1,
        FACTION_DOMINION => enum_ == 0 || enum_ == 2,
        _ => false,
    }
}

impl Units {
    /// Sets the tables the datacube manager reads.
    pub fn with_datacube_tables(mut self, tables: DatacubeTables) -> Units {
        self.datacube_tables = tables;
        self
    }

    /// The player's datacube progress.
    pub fn datacube_progress(&self) -> DatacubeProgress {
        self.datacubes.borrow().clone()
    }

    /// `world + 0x1bf0`: the player's initial faction, 0 before 0x019B.
    fn lore_faction(&self) -> u32 {
        self.player().and_then(|p| self.get(p)).map_or(0, |u| u.initial_faction)
    }

    /// `FUN_1404a9b30`: the datacube row, when the player's faction sees it.
    fn faction_datacube(&self, id: u32) -> Option<&DatacubeRow> {
        let faction = self.lore_faction();
        self.datacube_tables.datacubes.get(&id).filter(|r| faction_sees(faction, r.faction))
    }

    /// `FUN_1404a9bb0`: the volume row, when the player's faction sees it.
    fn faction_volume(&self, id: u32) -> Option<&VolumeRow> {
        let faction = self.lore_faction();
        let t = &self.datacube_tables;
        t.volumes.get(&id).filter(|v| t.volume_child(v).is_some_and(|c| faction_sees(faction, c.faction)))
    }

    /// The faction's datacubes of `kind`, by id.
    fn faction_datacubes(&self, kind: u32) -> impl Iterator<Item = (u32, &DatacubeRow)> {
        let faction = self.lore_faction();
        self.datacube_tables
            .datacubes
            .iter()
            .filter(move |(_, r)| r.kind == kind && faction_sees(faction, r.faction))
            .map(|(&id, r)| (id, r))
    }

    /// `FUN_1404a85e0(zone)`: the faction's per-zone map (`+0xc8` Dominion, `+0xa8` Exile) of type 0 datacubes in
    /// `zone`, by id; empty with neither faction.
    pub fn zone_datacubes(&self, zone: u32) -> impl Iterator<Item = (u32, &DatacubeRow)> {
        self.faction_datacubes(0).filter(move |(_, r)| r.zone == zone)
    }

    /// The faction's volumes, by id.
    fn faction_volumes(&self) -> impl Iterator<Item = (u32, &VolumeRow)> {
        self.datacube_tables.volumes.keys().filter_map(|&id| self.faction_volume(id).map(|v| (id, v)))
    }

    /// `FUN_1404a7f50`: in the completed set, or within the first `popcount` children of its volume.
    pub fn is_datacube_complete(&self, id: u32) -> bool {
        let d = self.datacubes.borrow();
        if d.complete.contains(&id) {
            return true;
        }
        let Some(vol) = self.datacube_tables.parent_volume(id) else { return false };
        let done = d.volumes.get(&vol).map_or(0, |m| m.count_ones()) as usize;
        let children = &self.datacube_tables.volumes[&vol].children;
        children.iter().take(done).any(|&c| c == id)
    }

    /// `FUN_1404a8310(id, 0)`: the completed pieces of a chronicle (its `unlockCount` once complete).
    fn datacube_pieces(&self, id: u32) -> u32 {
        if self.is_datacube_complete(id) {
            return self.faction_datacube(id).map_or(0, |r| r.unlock_count);
        }
        self.datacubes.borrow().partial.get(&id).map_or(0, |m| m.count_ones())
    }

    /// `FUN_1404a8310(id, 1)`: the bits of a volume's mask.
    fn volume_pieces(&self, id: u32) -> u32 {
        self.datacubes.borrow().volumes.get(&id).map_or(0, |m| m.count_ones())
    }

    /// Files a datacube's mask (`FUN_1404a75d0`'s array 0, `FUN_1404a7b30`); its type, or None when the faction
    /// does not see it.
    fn file_datacube(&self, id: u32, mask: u32, fire: bool) -> Option<u32> {
        let row = self.faction_datacube(id)?;
        let (kind, zone, unlock) = (row.kind, row.zone, row.unlock_count);
        let newly = {
            let mut d = self.datacubes.borrow_mut();
            if kind == TYPE_CHRONICLE && mask.count_ones() < unlock {
                d.partial.insert(id, mask);
                false
            } else {
                d.partial.remove(&id);
                d.complete.insert(id)
            }
        };
        if newly {
            self.count_zone_completion(if kind == TYPE_CHRONICLE { 5 } else { 4 }, zone, fire);
        }
        Some(kind)
    }

    /// Files a volume's mask (`FUN_1404a75d0`'s array 1, `FUN_1404a7d40`); its child count, 0 when the faction does
    /// not see it.
    fn file_volume(&self, id: u32, mask: u32, fire: bool) -> usize {
        let old = self.datacubes.borrow_mut().volumes.insert(id, mask).unwrap_or(0);
        let Some(v) = self.faction_volume(id) else { return 0 };
        let n = v.children.len();
        let full = |m: u32| m.count_ones() as usize >= n;
        if full(mask) && !full(old) {
            if let Some(zone) = self.datacube_tables.volume_child(v).map(|c| c.zone) {
                self.count_zone_completion(6, zone, fire);
            }
        }
        n
    }

    /// 0x00E0, 0x00E1 and 0x00E2; the end of the message handlers.
    pub(crate) fn apply_datacube(&self, msg: &AnyMessage) -> bool {
        match msg {
            AnyMessage::ZoneCompletionSnapshot(m) => {
                *self.datacubes.borrow_mut() = DatacubeProgress::default();
                for e in &m.datacube_entries {
                    self.file_datacube(e.entry_id.into(), e.checklist_bitmask, false);
                }
                for e in &m.volume_entries {
                    self.file_volume(e.entry_id.into(), e.checklist_bitmask, false);
                }
                self.fire("DatacubeUpdated", vec![]);
                true
            }
            AnyMessage::ZoneCompletionUpdate(m) => {
                let id = u32::from(m.datacube_id);
                if let Some(kind) = self.file_datacube(id, m.progress_bitmask, true) {
                    self.fire_datacube_log(kind, false);
                    self.fire("DatacubeUpdated", vec![EventArg::Int(id.into()), EventArg::Bool(false)]);
                }
                true
            }
            AnyMessage::ZoneCompletionJournalUpdate(m) => {
                let id = u32::from(m.volume_id);
                let children = self.file_volume(id, m.progress_bitmask, true);
                self.fire_datacube_log(TYPE_JOURNAL, children > 1);
                self.fire("DatacubeUpdated", vec![EventArg::Int(id.into()), EventArg::Bool(true)]);
                true
            }
            _ => false,
        }
    }

    /// The client's own `CombatLogDatacube` record (type 33, `FUN_140610e70`).
    fn fire_datacube_log(&self, kind: u32, has_pieces: bool) {
        self.fire(
            "CombatLogDatacube",
            vec![EventArg::Table(vec![
                ("eDatacubeType", EventArg::Int(kind.into())),
                ("bHasPieces", EventArg::Bool(has_pieces)),
            ])],
        );
    }
}

/// `FUN_140755660`: the article table of a datacube, None when its zone is missing or nothing of it is done.
fn article(lua: &Lua, u: &Units, id: u32) -> mlua::Result<Option<Table>> {
    let Some(row) = u.faction_datacube(id).or_else(|| u.datacube_tables.datacubes.get(&id)) else { return Ok(None) };
    let Some(zone_name) = u.datacube_tables.zones.get(&row.zone) else { return Ok(None) };
    let complete = u.is_datacube_complete(id);
    let pieces = u.datacube_pieces(id);
    if !complete && pieces == 0 {
        return Ok(None);
    }
    let t = lua.create_table()?;
    t.set("nDatacubeId", id)?;
    t.set("eDatacubeType", row.kind)?;
    t.set("nWorldZoneId", row.zone)?;
    t.set("strZoneName", zone_name.as_str())?;
    t.set("nVolumeId", u.datacube_tables.parent_volume(id).unwrap_or(0))?;
    let locked = || u.datacube_tables.locked_text.clone();
    if complete {
        t.set("strText", row.text.concat())?;
        t.set("bIsComplete", true)?;
        t.set("bHasSound", row.sound != 0)?;
        t.set("strTitle", row.title.as_str())?;
    } else {
        t.set("strText", locked())?;
        t.set("bIsComplete", false)?;
        t.set("bHasSound", false)?;
        // A chronicle shows its title while incomplete.
        t.set("strTitle", if row.kind == TYPE_CHRONICLE { row.title.clone() } else { locked() })?;
    }
    if row.kind == TYPE_CHRONICLE {
        t.set("nNumCompleted", pieces)?;
        t.set("nNumTotal", row.unlock_count)?;
        t.set("strAsset", if complete { row.image.as_str() } else { "" })?;
    }
    Ok(Some(t))
}

/// `FUN_140755de0`: a volume's table, None while its mask is empty.
fn volume(lua: &Lua, u: &Units, id: u32) -> mlua::Result<Option<Table>> {
    let Some(v) = u.faction_volume(id) else { return Ok(None) };
    let done = u.volume_pieces(id);
    if done == 0 {
        return Ok(None);
    }
    let t = lua.create_table()?;
    t.set("nDatacubeId", id)?;
    t.set("strTitle", v.name.as_str())?;
    t.set("assetPathImage", v.image.as_str())?;
    t.set("bIsComplete", done as usize >= v.children.len())?;
    t.set("nNumCompleted", done)?;
    t.set("nNumTotal", v.children.len())?;
    Ok(Some(t))
}

/// A list of the tables `build` makes for `ids`, leaving out the ones it does not.
fn list_of(
    lua: &Lua,
    u: &Units,
    ids: impl IntoIterator<Item = u32>,
    build: fn(&Lua, &Units, u32) -> mlua::Result<Option<Table>>,
) -> mlua::Result<Table> {
    let list = lua.create_table()?;
    for id in ids {
        if let Some(t) = build(lua, u, id)? {
            list.raw_push(t)?;
        }
    }
    Ok(list)
}

/// `{ nZoneId, strName }` for each zone of `zones` `WorldZone.tbl` has, in id order.
fn zone_list(lua: &Lua, u: &Units, zones: BTreeSet<u32>) -> mlua::Result<Table> {
    let list = lua.create_table()?;
    for z in zones {
        let Some(name) = u.datacube_tables.zones.get(&z) else { continue };
        let e = lua.create_table()?;
        e.set("nZoneId", z)?;
        e.set("strName", name.as_str())?;
        list.raw_push(e)?;
    }
    Ok(list)
}

fn to_u32(v: &Value) -> u32 {
    match v {
        Value::Integer(i) => *i as u32,
        Value::Number(n) => *n as i64 as u32,
        _ => 0,
    }
}

/// `DatacubeLib`. Natives not built here raise the catalogue's errors.
#[derive(Default)]
pub struct DatacubeLib;

impl ApiModule for DatacubeLib {
    fn name(&self) -> &'static str {
        "DatacubeLib"
    }

    fn preload(&self) -> bool {
        true
    }

    fn build(&self, lua: &Lua) -> mlua::Result<Table> {
        let t = lua.create_table()?;
        crate::catalog::set_library_constants(lua, &t, "DatacubeLib")?;
        // FUN_140755f10.
        t.set(
            "IsDatacubeComplete",
            lua.create_function(|lua, id: Value| Ok(units(lua).is_some_and(|u| u.is_datacube_complete(to_u32(&id)))))?,
        )?;
        // FUN_140755f80: the faction's volumes with progress.
        t.set(
            "GetVolumes",
            lua.create_function(|lua, ()| {
                let Some(u) = units(lua) else { return Ok(None) };
                let ids: Vec<u32> = u.faction_volumes().map(|(id, _)| id).collect();
                list_of(lua, &u, ids, volume).map(Some)
            })?,
        )?;
        // FUN_140756110.
        t.set(
            "GetLastUpdatedDatacube",
            lua.create_function(|lua, (id, is_volume): (Value, Option<bool>)| {
                let Some(u) = units(lua) else { return Ok(None) };
                let id = to_u32(&id);
                if !is_volume.unwrap_or(false) {
                    if u.faction_datacube(id).is_none() {
                        return Ok(None);
                    }
                    return article(lua, &u, id);
                }
                let Some(v) = u.faction_volume(id) else { return Ok(None) };
                let i = (u.volume_pieces(id) as usize).saturating_sub(1);
                match v.children.get(i).copied() {
                    Some(child) => article(lua, &u, child),
                    None => Ok(None),
                }
            })?,
        )?;
        // FUN_140756220 / FUN_140756610: the zone's datacubes / chronicles that build an article.
        for (name, kind) in [("GetDatacubesForZone", 0), ("GetTalesForZone", TYPE_CHRONICLE)] {
            t.set(
                name,
                lua.create_function(move |lua, zone: Value| {
                    let Some(u) = units(lua) else { return Ok(None) };
                    let zone = to_u32(&zone);
                    let ids: Vec<u32> = u.faction_datacubes(kind).filter(|(_, r)| r.zone == zone).map(|(id, _)| id).collect();
                    list_of(lua, &u, ids, article).map(Some)
                })?,
            )?;
        }
        // FUN_1407563a0 / FUN_140756790: their totals.
        for (name, kind) in [("GetTotalDatacubesForZone", 0), ("GetTotalTalesForZone", TYPE_CHRONICLE)] {
            t.set(
                name,
                lua.create_function(move |lua, zone: Value| {
                    let zone = to_u32(&zone);
                    Ok(units(lua).map_or(0, |u| u.faction_datacubes(kind).filter(|(_, r)| r.zone == zone).count()))
                })?,
            )?;
        }
        // FUN_140756430: the zone's volumes with progress.
        t.set(
            "GetJournalsForZone",
            lua.create_function(|lua, zone: Value| {
                let Some(u) = units(lua) else { return Ok(None) };
                let zone = to_u32(&zone);
                let ids: Vec<u32> = u
                    .faction_volumes()
                    .filter(|(_, v)| u.datacube_tables.volume_child(v).is_some_and(|c| c.zone == zone))
                    .map(|(id, _)| id)
                    .collect();
                list_of(lua, &u, ids, volume).map(Some)
            })?,
        )?;
        // FUN_1407565b0.
        t.set(
            "GetTotalJournalsForZone",
            lua.create_function(|lua, zone: Value| {
                let zone = to_u32(&zone);
                Ok(units(lua).map_or(0, |u| {
                    u.faction_volumes()
                        .filter(|(_, v)| u.datacube_tables.volume_child(v).is_some_and(|c| c.zone == zone))
                        .count()
                }))
            })?,
        )?;
        // FUN_140756820: a volume's children that build an article.
        t.set(
            "GetDatacubesForVolume",
            lua.create_function(|lua, id: Value| {
                let Some(u) = units(lua) else { return Ok(None) };
                let Some(children) = u.faction_volume(to_u32(&id)).map(|v| v.children.clone()) else { return Ok(None) };
                list_of(lua, &u, children, article).map(Some)
            })?,
        )?;
        // FUN_140756950: every chronicle of the faction that builds an article.
        t.set(
            "GetTales",
            lua.create_function(|lua, ()| {
                let Some(u) = units(lua) else { return Ok(None) };
                let ids: Vec<u32> = u.faction_datacubes(TYPE_CHRONICLE).map(|(id, _)| id).collect();
                list_of(lua, &u, ids, article).map(Some)
            })?,
        )?;
        // FUN_140756ae0 / FUN_140757020 / FUN_140756d80: the zones with datacubes, chronicles or volumes; nil
        // without a player faction.
        for (name, kind) in [("GetZonesWithDatacubes", 0), ("GetZonesWithTales", TYPE_CHRONICLE), ("GetZonesWithJournals", TYPE_JOURNAL)] {
            t.set(
                name,
                lua.create_function(move |lua, ()| {
                    let Some(u) = units(lua) else { return Ok(None) };
                    if !matches!(u.lore_faction(), FACTION_DOMINION | FACTION_EXILE) {
                        return Ok(None);
                    }
                    let zones: BTreeSet<u32> = if kind == TYPE_JOURNAL {
                        u.faction_volumes().filter_map(|(_, v)| u.datacube_tables.volume_child(v).map(|c| c.zone)).collect()
                    } else {
                        u.faction_datacubes(kind).map(|(_, r)| r.zone).collect()
                    };
                    zone_list(lua, &u, zones).map(Some)
                })?,
            )?;
        }
        // FUN_140757330: the faction's volumes.
        t.set("GetTotalVolumeCount", lua.create_function(|lua, ()| Ok(units(lua).map_or(0, |u| u.faction_volumes().count())))?)?;
        // FUN_1407573d0 / FUN_140757420: local audio only, not played here.
        t.set("PlayDatacubeSound", lua.create_function(|_, _: MultiValue| Ok(()))?)?;
        t.set("StopDatacubeSound", lua.create_function(|_, _: MultiValue| Ok(()))?)?;
        Ok(t)
    }
}
