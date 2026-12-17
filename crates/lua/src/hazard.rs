//! The hazard manager (`DAT_140c659a8`) and `HazardsLib` (preloaded, `FUN_140754df0`): the environmental hazard
//! meters (breath, radiation, temperature, proximity, timer) the `Hazards` addon draws.
//!
//! The manager keeps:
//! - `+0x08`: a record per `Hazard.tbl` row, built at load (`FUN_1404a5620`): `+0x00` `ID`, `+0x0c` `flags`,
//!   `+0x10` `hazardTypeEnum`, `+0x1c..+0x24` `meterThreshold00-02` (and the change rate, max and spells, which
//!   nothing here reads);
//! - `+0x30`: the active hazards by id, each a copy of a 0x010A HazardStateUpdate `HazardStateEntry`, inserted or
//!   overwritten by id (`FUN_1404a63a0`); 0x0109 HazardNotify action 1 erases one and action 3 all
//!   (`FUN_1404a6560`, `FUN_1404a5f90`);
//! - `+0x88` / `+0x80`: a (scale, offset) pair per hazard id and per hazard type, overwritten from index 0 by
//!   0x010B's two lists (`FUN_1404a67a0`).
//!
//! `GetHazardActiveList` (`FUN_140754600`) lists, in id order, each active hazard that has a record and a
//! `Hazard.tbl` row, as `{ nId, eHazardType, fMeterValue, fMaxValue, strTooltip, tMeterThresholds }`:
//! `eHazardType` the record's type, `fMeterValue` the entry's meter, `fMaxValue` `FUN_1404a60e0` (see
//! [`HazardState::max_value`]), `strTooltip` the row's `localizedTextIdTooltip` text (empty for 0), and
//! `tMeterThresholds` the record's three thresholds, only when `flags & 0x80`. The key names were read from the
//! strings at `0x140b4bd38..0x140b4bdc0`.
//!
//! **PROVISIONAL:** the scale/offset arrays' contents before any 0x010B (the manager's constructor was not
//! read): taken as scale 1, offset 0, so that `fMaxValue` is the entry's max.
//!
//! Not yet: the `HazardEnabled`, `HazardRemoved` and minimap events of 0x0109, the countdown of `FUN_1404a6190`, and
//! `GetHazardDisplayString` (`FUN_140754ce0`). That native reads a map at `+0x68`, which the constructor
//! (`FUN_1404a5a30`) makes empty and `FUN_1404a6340` reads for `HazardEnabled`'s text. Its writer is not among the
//! manager's global references, so it is likely a virtual method.

use std::cell::RefCell;
use std::collections::BTreeMap;

use mlua::{Lua, Table, Value};
use openstar_wire::{AnyMessage, HazardStateEntry};

use crate::module::ApiModule;
use crate::unit::{units, Units};

/// A `Hazard.tbl` row, as the manager's record and the native read it.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct HazardRow {
    /// `ID`.
    pub id: u32,
    /// `localizedTextIdName`, as text (empty for 0).
    pub name: String,
    /// `localizedTextIdTooltip`, as text (empty for 0).
    pub tooltip: String,
    /// `flags`.
    pub flags: u32,
    /// `hazardTypeEnum`.
    pub hazard_type: u32,
    /// `meterThreshold00-02`.
    pub thresholds: [f32; 3],
}

/// The hazard manager's state.
#[derive(Debug, Clone, Default)]
pub struct HazardState {
    /// `+0x08`: the records, by id.
    pub rows: BTreeMap<u32, HazardRow>,
    /// `+0x30`: the active hazards, by id.
    pub active: BTreeMap<u32, HazardStateEntry>,
    /// `+0x88`: (scale, offset) by hazard id, as 0x010B last set them.
    pub by_id: Vec<(f32, f32)>,
    /// `+0x80`: (scale, offset) by hazard type.
    pub by_type: Vec<(f32, f32)>,
}

impl HazardState {
    /// `FUN_1404a60e0`: `id_scale * type_scale * max + id_offset + type_offset` for the active hazard `id`, with the
    /// type its entry's; -1 when `id` is not active.
    pub fn max_value(&self, id: u32) -> f32 {
        let Some(e) = self.active.get(&id) else { return -1.0 };
        let pair = |v: &[(f32, f32)], i: usize| v.get(i).copied().unwrap_or((1.0, 0.0));
        let (is, io) = pair(&self.by_id, id as usize);
        let (ts, to) = pair(&self.by_type, e.hazard_type as usize);
        is * ts * e.meter_max + io + to
    }
}

/// The hazard manager, kept in [`Units`].
pub type HazardCell = RefCell<HazardState>;

impl Units {
    /// The `Hazard.tbl` rows.
    pub fn with_hazards(self, rows: Vec<HazardRow>) -> Units {
        self.hazards.borrow_mut().rows = rows.into_iter().map(|r| (r.id, r)).collect();
        self
    }

    /// Applies `msg` if it is 0x0109, 0x010A or 0x010B; returns whether it was.
    pub(crate) fn apply_hazard(&self, msg: &AnyMessage) -> bool {
        let mut h = self.hazards.borrow_mut();
        match msg {
            AnyMessage::HazardStateUpdate(m) => {
                for e in &m.entries {
                    h.active.insert(u32::from(e.hazard_id), e.clone());
                }
            }
            AnyMessage::HazardNotify(m) => match m.action {
                1 => {
                    h.active.remove(&u32::from(m.hazard_id));
                }
                3 => h.active.clear(),
                _ => {}
            },
            AnyMessage::HazardRegionMarkersUpdate(m) => {
                fn overwrite(dst: &mut Vec<(f32, f32)>, src: &[openstar_wire::HazardMarkerPoint]) {
                    if dst.len() < src.len() {
                        dst.resize(src.len(), (1.0, 0.0));
                    }
                    for (d, s) in dst.iter_mut().zip(src) {
                        *d = (s.scale, s.offset);
                    }
                }
                overwrite(&mut h.by_id, &m.primary_points);
                overwrite(&mut h.by_type, &m.secondary_points);
            }
            other => return self.apply_storefront(other),
        }
        true
    }
}

fn active_list(lua: &Lua) -> mlua::Result<Table> {
    let out = lua.create_table()?;
    let Some(u) = units(lua) else { return Ok(out) };
    let h = u.hazards.borrow();
    for (&id, entry) in &h.active {
        let Some(row) = h.rows.get(&id) else { continue };
        let t = lua.create_table()?;
        t.set("nId", id)?;
        t.set("eHazardType", row.hazard_type)?;
        t.set("fMeterValue", entry.meter_value)?;
        t.set("fMaxValue", h.max_value(id))?;
        t.set("strTooltip", row.tooltip.as_str())?;
        if row.flags & 0x80 != 0 {
            t.set("tMeterThresholds", lua.create_sequence_from(row.thresholds)?)?;
        }
        out.push(t)?;
    }
    Ok(out)
}

/// `GetHazardDisplayString(nId)` (`FUN_140754ce0`): the hazard's name from the manager's `+0x60` map, which its
/// init (`FUN_1404a5bc0`) fills with the `localizedTextIdName` text of each `Hazard.tbl` row whose
/// `localizedTextIdName` is not 0; "" for any other id. The id is read as an integer (`FUN_1400f26a0`): 0 for a
/// non-number.
fn display_string(lua: &Lua, id: Value) -> String {
    let id = match id {
        Value::Integer(i) => i as u32,
        Value::Number(n) => n as i64 as u32,
        _ => 0,
    };
    let Some(u) = units(lua) else { return String::new() };
    let h = u.hazards.borrow();
    h.rows.get(&id).map(|r| r.name.clone()).unwrap_or_default()
}

/// `HazardsLib`. Natives not built here raise the catalogue's errors.
#[derive(Default)]
pub struct HazardsLib;

impl ApiModule for HazardsLib {
    fn name(&self) -> &'static str {
        "HazardsLib"
    }

    fn preload(&self) -> bool {
        true
    }

    fn build(&self, lua: &Lua) -> mlua::Result<Table> {
        let t = lua.create_table()?;
        crate::catalog::set_library_constants(lua, &t, "HazardsLib")?;
        t.set("GetHazardActiveList", lua.create_function(|lua, ()| active_list(lua))?)?;
        t.set("GetHazardDisplayString", lua.create_function(|lua, id: Value| Ok(display_string(lua, id)))?)?;
        Ok(t)
    }
}
