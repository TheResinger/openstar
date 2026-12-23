//! `Unit:GetMiniMapMarkers` (`FUN_1406586f0`): the names the MiniMap and ZoneMap addons look a unit's icons up by,
//! and the messages that change them. The write-up is `spec/rules/minimap-markers.md`.
//!
//! A marker of the unit's own (0x0262, 0x088A) or of the harvest node it is stands alone. Any other unit lists the
//! names of its activation rows ([`crate::activation`]), then what it is to the player, then its affiliation's
//! marker.
//!
//! `UnitMiniMapMarkerChanged(unit)` goes out for 0x088A, and for 0x08AC when the unit's creature is a harvest node.
//!
//! **PROVISIONAL:** a missing `InstancePortal.tbl` row, which the client reads without a check, gives no
//! `InstancePortal`. The names follow the rows [`crate::activation`] decides, so what it does not model is missing
//! here too: the Soldier's targets (row 94), and the rows whose path flag is set on the unit's copy only, but for the
//! Scientist's datacubes. The quests' and public events' targets (95..98) come from [`crate::quest_target`].

use mlua::{UserDataMethods, Value};
use openstar_rules::faction::{HOSTILE, NEUTRAL};
use openstar_wire::{UnitMiniMapMarkerChanged, UnitVisibility};

use crate::activation::{rows, ActivationRow, CreatureActivation};
use crate::friendship::{TYPE_FRIEND, TYPE_FRIEND_RIVAL, TYPE_RIVAL};
use crate::ui_event::EventArg;
use crate::unit::{units, LuaUnit, Units};

/// Unit kinds (`unit + 0x80`).
const KIND_NON_PLAYER: u32 = 0;
const KIND_TURRET: u32 = 13;
const KIND_INSTANCE_PORTAL: u32 = 14;

/// `Creature2.uiFlags` 0x20 (`unit + 0x28`), the flag that also hides the nameplate.
const UI_FLAG_HIDE_NAMEPLATE: u32 = 0x20;
/// An activation row's flag at `+0x0c`: the row belongs to a path.
const ROW_PATH: u32 = 0x0c;
/// A group member's flag 0x8 (`bDisconnected`).
const MEMBER_DISCONNECTED: u32 = 0x8;
/// The Scientist's path (`DAT_140c65970 + 8`).
const PATH_SCIENTIST: u32 = 2;

impl Units {
    /// `FUN_14047a890`: the `MiniMapMarker.tbl` row that alone stands for `unit`: the one the server gave it, else for a
    /// harvest node that is not forced invisible its `TradeskillHarvestingInfo.miniMapMarkerId`, when the player's
    /// profession of its tier's tradeskill is active. 0 for none.
    fn own_marker(&self, unit: u32, c: &CreatureActivation) -> u32 {
        let (own, hidden) = self.get(unit).map_or((0, false), |u| (u.minimap_marker, u.forced_hidden));
        if own != 0 {
            return own;
        }
        let Some(node) = c.harvest.filter(|h| !hidden && h.marker != 0) else { return 0 };
        if self.profession(node.tradeskill).is_some_and(|p| p.active) { node.marker } else { 0 }
    }

    /// `MiniMapMarker.luaName` of row `id` (`FUN_140217440`).
    fn marker_name(&self, id: u32) -> Option<String> {
        self.activation_tables.minimap_markers.get(&id).cloned()
    }

    /// The name of an activation row that is on: `BindPointCurrent` for the player's bind point (`FUN_14045b800`),
    /// nothing for a portal, and a path's row with the player's path after it.
    fn row_marker(&self, row: &ActivationRow, c: &CreatureActivation) -> String {
        let mut name = row.name.to_string();
        if row.id == rows::BIND_POINT && c.bind_point != 0 && c.bind_point == self.bind_point() {
            name.push_str("Current");
        } else if row.id == rows::INSTANCE_PORTAL {
            name.clear();
        }
        let path = self.paths().map(|p| p.active);
        // FUN_140479560 sets the flag for a Scientist's datacube of `datacubeTypeEnum` 0.
        let datacube = || {
            row.id == rows::DATACUBE
                && path == Some(PATH_SCIENTIST)
                && self.datacube_tables.datacubes.get(&c.datacube).is_some_and(|d| d.kind == 0)
        };
        if (row.flag(ROW_PATH) || datacube()) && row.id != rows::COLLECT {
            name.push_str(match path {
                Some(0) => "Soldier",
                Some(1) => "Settler",
                Some(PATH_SCIENTIST) => "Scientist",
                Some(3) => "Explorer",
                _ => "",
            });
        }
        name
    }

    /// `FUN_1406586f0`: the names of `unit`'s markers, in the client's order; `None` for a unit that is not known.
    pub fn minimap_markers(&self, unit: u32) -> Option<Vec<String>> {
        let (kind, ui_flags, group, character, creature) = {
            let u = self.get(unit)?;
            (u.kind, u.ui_flags, u.group_id, u.character, u.creature_id)
        };
        let c = self.creature_activation(unit);
        if let Some(name) = self.marker_name(self.own_marker(unit, &c)) {
            return Some(vec![name]);
        }
        let on = self.activation_rows(unit);
        let mut out: Vec<String> = on.iter().map(|r| self.row_marker(r, &c)).filter(|n| !n.is_empty()).collect();
        let mut add = |name: &str| out.push(name.to_string());

        let portal = on.iter().any(|r| r.id == rows::INSTANCE_PORTAL) || matches!(c.instance_portal_type, Some(0 | 2));
        if kind == KIND_INSTANCE_PORTAL && portal {
            add("InstancePortal");
        }
        if let Some(who) = character {
            let grouped = self.groups().primary.as_ref().is_some_and(|g| {
                g.id == group
                    && g.members.iter().any(|m| m.identity == who && m.flags & MEMBER_DISCONNECTED == 0)
            });
            if grouped {
                add("GroupMember");
            }
            let relation = self.friendship_kind(who);
            if matches!(relation, Some(TYPE_FRIEND | TYPE_FRIEND_RIVAL)) {
                add("Friend");
            }
            if matches!(relation, Some(TYPE_RIVAL | TYPE_FRIEND_RIVAL)) {
                add("Rival");
            }
        }
        // The client leaves a mount with a driver out here (kind 7), which the kinds below do anyway.
        let plain = creature == 0 || ui_flags & UI_FLAG_HIDE_NAMEPLATE == 0;
        if let Some(player) = self.player().filter(|_| plain && matches!(kind, KIND_NON_PLAYER | KIND_TURRET)) {
            match self.disposition(player, unit) {
                HOSTILE => add("Hostile"),
                NEUTRAL => add("Neutral"),
                _ => {}
            }
        }
        out.extend(self.marker_name(c.affiliation_marker));
        Some(out)
    }

    /// 0x088A (`0x1403ede16`): the unit's own marker, then `UnitMiniMapMarkerChanged(unit)`.
    pub(crate) fn minimap_marker_changed(&self, m: &UnitMiniMapMarkerChanged) {
        if self.update(m.unit_id, |u| u.minimap_marker = m.minimap_marker_id.into()) {
            self.fire("UnitMiniMapMarkerChanged", vec![EventArg::Unit(m.unit_id)]);
        }
    }

    /// 0x08AC (`0x1403edece`): the forced invisibility, then `UnitMiniMapMarkerChanged(unit)` for a harvest node.
    pub(crate) fn unit_visibility(&self, m: &UnitVisibility) {
        let known = self.update(m.unit_id, |u| u.forced_hidden = m.hidden);
        if known && self.creature_activation(m.unit_id).harvest.is_some() {
            self.fire("UnitMiniMapMarkerChanged", vec![EventArg::Unit(m.unit_id)]);
        }
    }
}

/// Adds `GetMiniMapMarkers` and `IsVisibleOnCurrentZoneMinimap`, which MiniMap and ZoneMap ask of every unit
/// `UnitCreated` names.
pub(crate) fn add_marker_methods<M: UserDataMethods<LuaUnit>>(m: &mut M) {
    // FUN_140661590: whether the unit's zone (`unit + 0x17e8`) passes `FUN_14043edc0` with the player's (`world +
    // 0x7150`); false for a missing unit. PROVISIONAL: the units' zones are not kept, so every known unit passes.
    m.add_method("IsVisibleOnCurrentZoneMinimap", |lua, this, ()| {
        Ok(units(lua).is_some_and(|u| u.get(this.0).is_some()))
    });
    // FUN_1406586f0: a missing unit raises "invalid unit".
    m.add_method("GetMiniMapMarkers", |lua, this, ()| {
        let markers = units(lua).and_then(|u| u.minimap_markers(this.0));
        let Some(markers) = markers else { return Err(mlua::Error::runtime("invalid unit")) };
        lua.create_sequence_from(markers).map(Value::Table)
    });
}
