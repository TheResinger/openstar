//! What a `MiniMapWindow` shows (`spec/rules/minimap-window.md`): each frame the player, the way up and the objects go
//! into the window's `MiniMapData`, which `openstar_ui::mini_map` draws; and the natives of the class that the zone map
//! does not have. Those of the same names, which put objects on a map and take them off, are in
//! [`crate::zone_map_marks`].

use std::sync::Arc;

use mlua::{Lua, UserDataMethods, Value, Variadic};
use openstar_ui::mini_map::{zoom_scale, MapLayout, MiniMapData, MiniMapView, Orientation};
use openstar_ui::WindowId;

use crate::unit::{units, Units};
use crate::window::{self, int_arg, number_arg, ui, Wnd};
use crate::zone_map::{with_state, world};
use crate::zone_map_marks::{self, MapPlan};

/// How much `ZoomIn` and `ZoomOut` change the zoom level (`FUN_1406c2140`).
const ZOOM_STEP: f32 = 0.25;
/// `GameFormula` 1134 (`FUN_140770e90`): how far above or below the player an object shows as such. 10 without the row.
const LEVEL_FORMULA: u32 = 0x46e;
/// `GameFormula` 1039 (`FUN_1406c1040`): the largest radius of a mission's place that is marked. 5 without the row.
const PATH_RADIUS_FORMULA: u32 = 0x40f;
/// `WorldZone.flags` 0x8: the zone's places do not show on the minimap of the zones around it, nor theirs on its own.
const ZONE_FLAG_OWN_MAP: u32 = 0x8;
/// The overlay types of the indicators (`GameLib.CodeEnumMapOverlayType`).
const PATH_OBJECTIVE: i32 = 2;
const QUEST_OBJECTIVE: i32 = 3;

/// What the host knows of the world a minimap shows ([`Units::set_map_scene`]).
#[derive(Debug, Clone, PartialEq)]
pub struct MapScene {
    /// The world's map files without their tile and extension: `Map/Eastern/Eastern`.
    pub stem: Option<Arc<str>>,
    /// The way the camera looks, as [`Units::set_player_yaw`] has it.
    pub camera_yaw: f32,
    /// What the map's tiles are multiplied by.
    pub tint: [f32; 3],
}

impl Default for MapScene {
    fn default() -> Self {
        MapScene { stem: None, camera_yaw: 0.0, tint: [1.0; 3] }
    }
}

impl Units {
    /// Sets what the minimap needs of the world on the screen, each frame.
    pub fn set_map_scene(&self, scene: MapScene) {
        *self.map_scene.borrow_mut() = scene;
    }

    /// `FUN_14043edc0(world, zone, other)`: whether what lies in `zone` shows on the minimap of the zone the player is in
    /// (`world + 0x7150`): from `zone` up the parents, as far as they have `WorldZone.flags` 0x8 as it has, the player's
    /// zone must be the topmost of those or lie below it, with no zone of the other kind on the way. Nothing in a zone
    /// without a row shows, but in the player's own.
    fn zone_on_minimap(&self, zone: u32) -> bool {
        let current = self.zone_state().current;
        if zone == current {
            return true;
        }
        let Some(kind) = self.world_zones.get(&zone).map(|r| r.flags & ZONE_FLAG_OWN_MAP) else { return false };
        // The zones from `from` up that are of the same kind.
        let same_kind = |from: u32| {
            let row = |id: u32| self.world_zones.get(&id).filter(|r| r.flags & ZONE_FLAG_OWN_MAP == kind).map(|r| (id, r.parent));
            std::iter::successors(row(from), move |&(_, parent)| row(parent)).take(self.world_zones.len()).map(|(id, _)| id)
        };
        let top = same_kind(zone).last();
        same_kind(current).any(|z| Some(z) == top)
    }
}

/// Each frame: what every minimap on the screen shows.
pub(crate) fn update(lua: &Lua) {
    let Ok(host) = ui(lua) else { return };
    let maps: Vec<WindowId> = host.tree.borrow().shown_mini_maps();
    let Some(u) = units(lua).filter(|_| !maps.is_empty()) else { return };
    for id in maps {
        let view = view(lua, &u, id).unwrap_or_else(|e| {
            log::warn!(target: "lua", "minimap: {e}");
            None
        });
        if let Some(m) = host.tree.borrow_mut().get_mut(id).and_then(|w| w.mini_map.as_mut()) {
            m.view = view;
        }
    }
}

/// The part of the world minimap `id` shows; `None` without a player or for another window.
fn layout(lua: &Lua, u: &Units, id: WindowId) -> mlua::Result<Option<MapLayout>> {
    if u.player().is_none() {
        return Ok(None);
    }
    let [x, _, z] = u.player_position.get();
    let made = window::laid_out(lua, id, |_, w| {
        let m = w.mini_map.as_ref()?;
        let turn = match m.orientation {
            Orientation::North => 0.0,
            Orientation::Player => u.player_yaw.get(),
            Orientation::Camera => u.map_scene.borrow().camera_yaw,
        };
        let size = (w.rect.width(), w.rect.height());
        Some(MapLayout { size, player: (x, z), scale: zoom_scale(m.zoom), turn, circle: m.circle })
    })?;
    Ok(made.flatten())
}

/// How a minimap laid out as `l` places its objects.
fn with_plan<R>(u: &Units, l: &MapLayout, f: impl FnOnce(&MapPlan) -> R) -> R {
    let place = |x: f32, z: f32| l.place(x, z);
    let level = Some((u.player_position.get()[1], u.formulas().float(LEVEL_FORMULA, 0, 10.0)));
    f(&MapPlan { place: &place, level })
}

/// `FUN_1406bfdb0`, and `FUN_140773e50`: the objects of units that are gone go.
fn view(lua: &Lua, u: &Units, id: WindowId) -> mlua::Result<Option<MiniMapView>> {
    let Some(layout) = layout(lua, u, id)? else { return Ok(None) };
    let at = |unit| u.unit_position(unit);
    let (marks, marks_above) = with_state(lua, id, |s| {
        s.marks.drop_lost_units(|unit| u.get(unit).is_some());
        with_plan(u, &layout, |p| [false, true].map(|above| s.marks.objects_drawn(above, p, at, |_| true)))
    })?
    .into();
    let scene = u.map_scene.borrow();
    Ok(Some(MiniMapView {
        layout,
        facing: u.player_yaw.get(),
        camera: scene.camera_yaw,
        tint: scene.tint,
        stem: scene.stem.clone(),
        marks,
        marks_above,
    }))
}

/// Reads or changes minimap `id`; `None` for another window.
fn with_map<R>(lua: &Lua, id: WindowId, f: impl FnOnce(&mut MiniMapData) -> R) -> mlua::Result<Option<R>> {
    let ui = ui(lua)?;
    let mut tree = ui.tree.borrow_mut();
    Ok(tree.get_mut(id).and_then(|w| w.mini_map.as_mut()).map(|m| f(m)))
}

pub(crate) fn is_mini_map(lua: &Lua, id: WindowId) -> mlua::Result<bool> {
    Ok(ui(lua)?.tree.borrow().get(id).is_some_and(|w| w.mini_map.is_some()))
}

/// Adds the natives of this module to the `MiniMapWindow` class (table `0x140c5e2a0`). `AddLine`, `RemoveLine`,
/// `GetLineInfo` and `RemoveAllLines` are not built; no stock addon calls them.
pub(crate) fn add_methods<M: UserDataMethods<Wnd>>(m: &mut M) {
    // FUN_1406c2020: held to -1..1.
    m.add_method("SetZoomLevel", |lua, this, args: Variadic<Value>| {
        let level = args.first().and_then(number_arg).unwrap_or(0.0) as f32;
        with_map(lua, this.0, |m| m.zoom = level.clamp(-1.0, 1.0)).map(|_| ())
    });
    // 0x1406c20f0.
    m.add_method("GetZoomLevel", |lua, this, _args: Variadic<Value>| with_map(lua, this.0, |m| m.zoom));
    // FUN_1406c2140, and 0x1406c21a0, which is not read (**PROVISIONAL**: the same the other way).
    for (name, step) in [("ZoomIn", -ZOOM_STEP), ("ZoomOut", ZOOM_STEP)] {
        m.add_method(name, move |lua, this, _args: Variadic<Value>| {
            with_map(lua, this.0, |m| m.zoom = (m.zoom + step).clamp(-1.0, 1.0)).map(|_| ())
        });
    }
    // FUN_1406c24e0: only with an argument.
    m.add_method("SetMapOrientation", |lua, this, args: Variadic<Value>| {
        if args.is_empty() {
            return Ok(());
        }
        let way = Orientation::from_int(int_arg(args.first()));
        with_map(lua, this.0, |m| m.orientation = way).map(|_| ())
    });
    // FUN_1406c2200: `{ x, y, z }` at the player's height.
    m.add_method("ClientPointToWorldLoc", |lua, this, args: Variadic<Value>| {
        let Some(u) = units(lua) else { return Ok(None) };
        let Some(l) = layout(lua, &u, this.0)? else { return Ok(None) };
        let (x, z) = l.world_at(int_arg(args.first()) as f32, int_arg(args.get(1)) as f32);
        let t = lua.create_table()?;
        t.set("x", x)?;
        t.set("y", u.player_position.get()[1])?;
        t.set("z", z)?;
        Ok(Some(t))
    });
    // 0x1406c0ed0 -> FUN_140775350, which is not read. **PROVISIONAL**: as the zone map's `GetObjectsAt`.
    m.add_method("GetObjectsAtPoint", |lua, this, args: Variadic<Value>| {
        let Some(u) = units(lua) else { return Ok(None) };
        let Some(l) = layout(lua, &u, this.0)? else { return Ok(None) };
        let point = (int_arg(args.first()), int_arg(args.get(1)));
        with_plan(&u, &l, |p| zone_map_marks::objects_under(lua, this.0, &u, p, |_| true, point)).map(Some)
    });
    // FUN_1406c1640: `(quest, strText, tInfo, tOptions, bHidden)`: an object at each place the quest points at, with
    // the text over it and the objective's as its name.
    m.add_method("AddQuestIndicator", |lua, this, args: Variadic<Value>| {
        let Some(u) = units(lua).filter(|_| is_mini_map(lua, this.0).unwrap_or(false)) else { return Ok(()) };
        let Some(quest) = args.first().and_then(crate::quest::quest_of) else { return Ok(()) };
        let mut names: Option<(u32, String)> = None;
        for (objective, location) in u.quest_indicators(quest, world(lua)) {
            let Some(at) = u.path_data.world_locations.get(&location).filter(|l| u.zone_on_minimap(l.zone)) else { continue };
            if names.as_ref().is_none_or(|n| n.0 != objective) {
                names = Some((objective, crate::quest::objective_name(lua, &u, quest, objective)));
            }
            let name = names.as_ref().map_or_else(String::new, |n| n.1.clone());
            let rest = [args.get(2), args.get(3), args.get(4), args.first()];
            zone_map_marks::add_indicator(lua, this.0, QUEST_OBJECTIVE, at.position, name, args.get(1), rest)?;
        }
        Ok(())
    });
    // FUN_1406c1040: `(mission, tInfo, tOptions, bHidden)`: the same for a path mission that is not complete, at its
    // places that are not too wide.
    m.add_method("AddPathIndicator", |lua, this, args: Variadic<Value>| {
        let Some(u) = units(lua).filter(|_| is_mini_map(lua, this.0).unwrap_or(false)) else { return Ok(()) };
        let Some(id) = args.first().and_then(crate::path_episode::mission_of) else { return Ok(()) };
        let Some(mission) = u.path_data.mission(id) else { return Ok(()) };
        if u.mission_record(id).is_some_and(|r| r.complete) {
            return Ok(());
        }
        let widest = u.formulas().float(PATH_RADIUS_FORMULA, 0, 5.0);
        // A mission whose places are not built (`mission_locations`) has no marks rather than stopping the script.
        let places = u.mission_locations(id, world(lua), false).unwrap_or_else(|e| {
            log::debug!(target: "lua", "minimap: {e}");
            Vec::new()
        });
        for l in places.iter().filter_map(|l| u.path_data.world_locations.get(l)) {
            if l.radius <= widest && u.zone_on_minimap(l.zone) {
                let rest = [args.get(1), args.get(2), args.get(3), args.first()];
                zone_map_marks::add_indicator(lua, this.0, PATH_OBJECTIVE, l.position, mission.name.clone(), None, rest)?;
            }
        }
        Ok(())
    });
}
