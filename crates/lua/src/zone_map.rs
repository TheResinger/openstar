//! What a `ZoneMapWindow` shows (`spec/rules/zone-map-window.md`): each frame the zone's picture, its points of
//! interest and the player go into the window's [`ZoneMapData`], which `openstar_ui::zone_map` draws; and the natives
//! that ask about the map's zones or set how it looks. The projection and the display modes are in
//! [`crate::window`].

use std::sync::Arc;

use mlua::{Lua, MultiValue, UserDataMethods, Value, Variadic};
use openstar_ui::geom::Rect;
use openstar_ui::zone_map::{HexState, MapPicture, MapPoint, MAP_SIZE};
use openstar_ui::WindowId;

use crate::map_zone::{hex_at, hex_corner, MapZoneRow};
use crate::unit::{units, Units};
use crate::window::{self, ui, Wnd};

/// What a zone map keeps besides its window's properties.
#[derive(Default)]
pub(crate) struct MapState {
    picture: Option<Picture>,
    /// Whether the player does not show (`+0x534` is 0; the constructor sets 1).
    player_off: bool,
    /// The player's position the map last followed (`+0x550`).
    followed: Option<(f32, f32)>,
}

/// The picture of a zone and what it was made from.
struct Picture {
    zone: u32,
    /// The exploration's version ([`crate::map_zone::ZoneExploration`]).
    explored: u32,
    picture: Arc<MapPicture>,
}

/// Each frame: what every zone map on the screen shows follows its zone, the exploration and the player.
pub(crate) fn update(lua: &Lua) {
    let Ok(host) = ui(lua) else { return };
    let maps: Vec<WindowId> = host.tree.borrow().shown_zone_maps();
    let Some(u) = units(lua).filter(|_| !maps.is_empty()) else { return };
    for id in maps {
        if let Err(e) = update_map(lua, &u, id) {
            log::warn!(target: "lua", "zone map: {e}");
        }
    }
}

/// Changes what map `id` keeps.
fn with_state<R>(lua: &Lua, id: WindowId, f: impl FnOnce(&mut MapState) -> R) -> mlua::Result<R> {
    Ok(f(ui(lua)?.zone_maps.borrow_mut().entry(id).or_default()))
}

/// The map's frame update (`FUN_14052a8c0`): it follows the player when they moved. **PROVISIONAL**: how far they must
/// have (`DAT_140c46288`) is not read; any move counts.
fn follow_player(lua: &Lua, u: &Units, id: WindowId) -> mlua::Result<()> {
    let [x, _, z] = u.player_position.get();
    if u.player().is_none() || with_state(lua, id, |s| s.followed.replace((x, z)) == Some((x, z)))? {
        return Ok(());
    }
    player_indicator(lua, id)
}

fn update_map(lua: &Lua, u: &Units, id: WindowId) -> mlua::Result<()> {
    follow_player(lua, u, id)?;
    let mode = window::zone_map_int(lua, id, "zone_map_mode", 3)?;
    let view = window::zone_map_view(lua, id)?;
    let (mut picture, mut continent, mut points, mut arrow) = (None, None, Vec::new(), None);
    if let Some((row, client)) = &view {
        let rect = |[l, t, r, b]: [i32; 4]| Rect::new(l as f32, t as f32, r as f32, b as f32);
        if mode == 4 {
            // FUN_1405286f0: the continent's art over the drawn rect.
            if let Some(c) = u.map_zones().continent(row.continent).filter(|c| c.art().is_some()) {
                let (w, h) = c.image_size;
                let dst = window::fit_map(*client, (w, h), false);
                let art = c.art().unwrap_or_default();
                continent = Some((Arc::from(art), rect(dst), Rect::new(0.0, 0.0, w as f32, h as f32)));
            }
        } else if mode < 4 {
            let pan = window::zone_map_pan(lua, id)?;
            let dst = window::zone_map_drawn_rect(row, *client, mode);
            let hexes = zone_picture(lua, u, id, row)?;
            picture = Some((hexes, rect(dst), source_rect(row, dst, mode, pan)));
            let to_window = |x: f32, z: f32| {
                let (px, py) = window::zone_map_pixel(row, *client, mode, x, z);
                if mode < 3 { (px - pan.0 as i32, py - pan.1 as i32) } else { (px, py) }
            };
            points = shown_points(u, row, *client, to_window);
            // FUN_14052bd40: with `+0x534` set, a player and a continent that holds the world.
            let shown = u.player().is_some() && u.map_zones().continent_holds(row.continent, world(lua));
            if shown && with_state(lua, id, |s| !s.player_off)? {
                let [x, _, z] = u.player_position.get();
                // The arrow turns by `2 pi` less the unit's facing (`+0x12c0`), which grows to the west from north.
                arrow = Some((to_window(x, z), -u.player_yaw.get()));
            }
        }
    }
    let host = ui(lua)?;
    if let Some(m) = host.tree.borrow_mut().get_mut(id).and_then(|w| w.zone_map.as_mut()) {
        (m.picture, m.continent, m.points, m.arrow) = (picture, continent, points, arrow);
    }
    Ok(())
}

/// The part of the zone's art the drawn rect `dst` shows, in map pixels (`FUN_14052bd40`): all of the zone (without
/// the margins of `FUN_14052b810`) in the Scaled mode; in the panning modes as much as fits from the pan on, half as
/// much each way in SuperPanning.
fn source_rect(row: &MapZoneRow, dst: [i32; 4], mode: i64, pan: (f32, f32)) -> Rect {
    let (w, h) = window::zone_map_size(row);
    let (mx, my) = ((MAP_SIZE - w as f32) * 0.5, (MAP_SIZE - h as f32) * 0.5);
    if mode >= 3 {
        return Rect::new(mx, my, mx + w as f32, my + h as f32);
    }
    let zoom = if mode == 1 { 0.5 } else { 1.0 };
    let (l, t) = (mx + pan.0 * zoom, my + pan.1 * zoom);
    Rect::new(l, t, l + (dst[2] - dst[0]) as f32 * zoom, t + (dst[3] - dst[1]) as f32 * zoom)
}

/// The picture of `row` for map `id`, made again when the zone or its exploration changed.
fn zone_picture(lua: &Lua, u: &Units, id: WindowId, row: &MapZoneRow) -> mlua::Result<Arc<MapPicture>> {
    let explored = u.zone_exploration_version(row.id);
    with_state(lua, id, |s| {
        if let Some(p) = s.picture.as_ref().filter(|p| p.zone == row.id && p.explored == explored) {
            return p.picture.clone();
        }
        let picture = Arc::new(make_picture(u, row));
        s.picture = Some(Picture { zone: row.id, explored, picture: picture.clone() });
        picture
    })
}

/// The art and the hexes of `row`: `FUN_14052d5c0` for the cells, the constants of `FUN_14052db00` for where the
/// art lies in the world.
fn make_picture(u: &Units, row: &MapZoneRow) -> MapPicture {
    let bounds @ [x0, y0, x1, y1] = row.bounds();
    let mut cells = Vec::with_capacity(((x1 - x0).max(0) * (y1 - y0).max(0)) as usize);
    for y in y0..y1 {
        for x in x0..x1 {
            let state = match row.hex_flags((x, y)) {
                f if f & 1 != 0 => HexState::Outside,
                _ if u.hex_explored(row, (x, y)) => HexState::Explored,
                _ => HexState::Unexplored,
            };
            cells.push([state as u8, MapPicture::NO_OVERLAY]);
        }
    }
    let scale = window::zone_map_base_scale(row);
    let (w, h) = window::zone_map_size(row);
    let (west, north) = hex_corner(x0, y0);
    let margin = |size: i32| (2048 - size) as f32 * 0.5 * scale;
    MapPicture {
        art: format!("UI/Maps/{}/UI_CRB_Revealed.tex", row.folder).into(),
        bounds,
        scale,
        origin: [west - margin(w), north - margin(h)],
        cells,
        overlay: Vec::new(),
    }
}

/// The zone's points of interest inside `client` whose hexes are explored. **PROVISIONAL**: the client also wants the
/// hex's byte in the array `+0x548` set; what fills it is not read.
fn shown_points(
    u: &Units,
    row: &MapZoneRow,
    [l, t, r, b]: [i32; 4],
    to_window: impl Fn(f32, f32) -> (i32, i32),
) -> Vec<MapPoint> {
    row.points
        .iter()
        .map(|p| (p, to_window(p.position.0, p.position.1)))
        .filter(|(p, (x, y))| {
            let hex = hex_at(p.position.0, p.position.1);
            l <= *x && *x < r && t <= *y && *y < b && row.holds(hex) && u.hex_explored(row, hex)
        })
        .map(|(p, at)| MapPoint { at, sprite: p.sprite.clone(), label: p.name.clone() })
        .collect()
}

/// The world the player is in.
fn world(lua: &Lua) -> u32 {
    crate::gamelib::game_info(lua).map_or(0, |i| i.world_id.get())
}

/// `FUN_140529ff0`: whether the player shows (`+0x534`): on a map without a zone, else with a player, and over a
/// zone with a parent only while they are in that very zone. **PROVISIONAL**: `FUN_14052b8d0`, which finds the zone
/// they are in, is not read; taken as `GetCurrentZoneMap`'s search. The other rules for a player inside a building
/// are not modelled, as whether one is inside is not known.
fn player_shown(lua: &Lua, u: &Units, id: WindowId) -> mlua::Result<bool> {
    let Some(row) = window::zone_map_row(lua, id)? else { return Ok(true) };
    if u.player().is_none() {
        return Ok(false);
    }
    Ok(row.parent == 0 || u.current_map_zone(world(lua), None).is_some_and(|z| z.id == row.id))
}

/// Sets `+0x534` again, as `SetZone`, `SetDisplayMode` and the frame update do; a change fires
/// `ZoneMapPlayerIndicatorUpdated` with the new value.
pub(crate) fn player_indicator(lua: &Lua, id: WindowId) -> mlua::Result<()> {
    let Some(u) = units(lua) else { return Ok(()) };
    let on = player_shown(lua, &u, id)?;
    if with_state(lua, id, |s| std::mem::replace(&mut s.player_off, !on) == on)? {
        let args = MultiValue::from_vec(vec![Value::Boolean(on)]);
        crate::host::host(lua).fire(lua, "ZoneMapPlayerIndicatorUpdated", &args);
    }
    Ok(())
}

/// Adds the natives of this module to the `ZoneMapWindow` class.
pub(crate) fn add_methods<M: UserDataMethods<Wnd>>(m: &mut M) {
    // The setters of what the paint reads: `+0x530`, `+0x470` and `+0x408`.
    m.add_method("ShowLabels", |lua, this, args: Variadic<Value>| {
        let on = args.first().is_some_and(|v| !matches!(v, Value::Nil | Value::Boolean(false)));
        set(lua, this.0, |m| m.show_labels = on)
    });
    m.add_method("SetLabelTextColor", |lua, this, color: Value| {
        match window::color_arg(lua, &color) {
            Some(c) => set(lua, this.0, |m| m.label_color = c),
            None => Ok(()),
        }
    });
    m.add_method("SetPlayerArrowSprite", |lua, this, sprite: Option<String>| {
        set(lua, this.0, |m| m.arrow_sprite = sprite.unwrap_or_default())
    });
    // FUN_14052f370: the zone's table, as `GetContinentZoneInfo` lists it; the loaded zone's without an id or with a
    // negative one.
    m.add_method("GetZoneInfo", |lua, this, args: Variadic<Value>| {
        let id = match args.first() {
            None | Some(Value::Nil) => -1,
            v => window::int_arg(v).into(),
        };
        let id = if id < 0 { window::zone_map_int(lua, this.0, "zone_map_zone", 0)? } else { id };
        Ok(maybe(crate::map_zone::zone_info(lua, id as u32)?))
    });
    // FUN_14052f4e0: the zones whose parent the given one is.
    m.add_method("GetAllSubZoneInfo", |lua, _this, args: Variadic<Value>| {
        Ok(maybe(crate::map_zone::sub_zone_tables(lua, window::int_arg(args.first()) as u32)?))
    });
    // FUN_14052fc40.
    m.add_method("GetContinentInfo", |lua, _this, args: Variadic<Value>| {
        crate::map_zone::continent_info(lua, window::int_arg(args.first()) as u32)
    });
    // FUN_140530160: with a zone loaded, whether its art, 2048 pixels square or twice that in the SuperPanning mode, is
    // wider or higher than the client rect.
    m.add_method("CanZoomZone", |lua, this, _args: Variadic<Value>| {
        let size = if window::zone_map_int(lua, this.0, "zone_map_mode", 3)? == 1 { 4096 } else { 2048 };
        Ok(window::zone_map_view(lua, this.0)?.is_some_and(|(_, [l, t, r, b])| size > r - l || size > b - t))
    });
    // FUN_14052ec80: `+0x534`.
    m.add_method("IsShowPlayerOn", |lua, this, _args: Variadic<Value>| with_state(lua, this.0, |s| !s.player_off));
}

/// A native's result: the table, or nothing at all.
fn maybe(t: Option<mlua::Table>) -> MultiValue {
    t.map(Value::Table).into_iter().collect()
}

/// Changes a zone map's data; nothing for another window.
fn set(lua: &Lua, id: WindowId, f: impl FnOnce(&mut openstar_ui::zone_map::ZoneMapData)) -> mlua::Result<()> {
    if let Some(m) = ui(lua)?.tree.borrow_mut().get_mut(id).and_then(|w| w.zone_map.as_mut()) {
        f(m);
    }
    Ok(())
}
