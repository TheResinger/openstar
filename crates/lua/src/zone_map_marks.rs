//! What scripts put on a `ZoneMapWindow` (`spec/rules/zone-map-window.md` §6): the overlay types, the objects
//! (`AddObject`, `AddUnit`), the regions of hexes (`AddRegion`), and the natives that remove, show, hide, highlight and
//! find them. Each frame [`Marks::drawn`] gives what `openstar_ui::zone_map` draws of them.
//!
//! The client keeps one store per map zone in the window (`+0x560`); here each object and region names its zone.
//!
//! A `MiniMapWindow` has the same objects in one store of its own (`+0x400`), with natives of the same names
//! ([`crate::mini_map`]).

use mlua::{Lua, Table, UserDataMethods, Value, Variadic};
use openstar_ui::mini_map::{held_in_rect, EDGE_MARGIN};
use openstar_ui::zone_map::{HexColors, MapMark, OVERLAY_DEFAULT};
use openstar_ui::{Color, WindowId};

use crate::map_zone::{hex_at, MapZoneRow};
use crate::stored::Stored;
use crate::unit::{units, Units};
use crate::window::{self, color_arg, int_arg, ui, Wnd};
use crate::zone_map::{with_state, world, Area};

/// The overlay types a map starts with (`+0x580`).
const FIRST_TYPES: usize = 5;
/// The options' flags (`+0x158`, the names at `PTR_u_bOnlyShowOnEdge_140b13f68`).
const FLAGS: [(&str, u32); 6] = [
    ("bOnlyShowOnEdge", ONLY_ON_EDGE),
    ("bNeverShowOnEdge", NEVER_ON_EDGE),
    ("bFixedSizeSmall", 0x4),
    ("bFixedSizeMedium", 0x8),
    ("bFixedSizeLarge", LARGE),
    ("bAboveOverlay", ABOVE_OVERLAY),
];
const ONLY_ON_EDGE: u32 = 0x1;
const NEVER_ON_EDGE: u32 = 0x2;
const LARGE: u32 = 0x10;
const ABOVE_OVERLAY: u32 = 0x20;
/// Half the sides of the fixed sizes, the largest first (`DAT_140b4f258`).
const HALF_SIDES: [(u32, f32); 3] = [(LARGE, 16.0), (0x8, 12.0), (0x4, 8.0)];

/// An overlay type (`+0x628`, 0x60 bytes): the colours of its regions' hexes and the sprites of their markers, plain
/// and highlighted.
#[derive(Clone, Default)]
struct OverlayType {
    border: Option<Color>,
    interior: Option<Color>,
    sprite: String,
    lit: String,
}

/// Where an object is: at a place, or with a unit.
#[derive(Clone, Copy, PartialEq)]
enum Place {
    At([f32; 3]),
    Unit(u32),
}

struct MapObject {
    id: i32,
    kind: i32,
    zone: u32,
    place: Place,
    name: String,
    /// What is written over it (`+0x20`), which only the minimap's quest indicators have.
    text: String,
    /// `strIconAbove` and `strIconBelow` (`+0xb8`, `+0xe8`).
    levels: Option<[String; 2]>,
    /// `strIcon` / `strIconEdge` and `crObject` / `crEdge`.
    sprite: String,
    edge_sprite: String,
    color: Color,
    edge_color: Color,
    radius: f32,
    flags: u32,
    hidden: bool,
    data: Stored,
}

/// How a map puts its objects on itself.
pub(crate) struct MapPlan<'a> {
    /// Where a world x and z goes, and the way to it when it is past the map's edge.
    pub(crate) place: &'a dyn Fn(f32, f32) -> ((f32, f32), Option<f32>),
    /// The player's height, and how far above or below it an object shows as such.
    pub(crate) level: Option<(f32, f32)>,
}

struct Region {
    id: i32,
    kind: i32,
    zone: u32,
    hexes: Vec<(i32, i32)>,
    indicator: [f32; 3],
    text: String,
    data: Stored,
    visible: bool,
    lit: bool,
}

/// What a map holds.
pub(crate) struct Marks {
    types: Vec<OverlayType>,
    objects: Vec<MapObject>,
    regions: Vec<Region>,
    last_id: i32,
    /// Counts the changes to the overlay's hexes and colours (`+0x620`).
    pub(crate) version: u32,
}

impl Default for Marks {
    fn default() -> Self {
        Marks {
            types: vec![OverlayType::default(); FIRST_TYPES + 1],
            objects: Vec::new(),
            regions: Vec::new(),
            last_id: 0,
            version: 0,
        }
    }
}

impl Marks {
    fn next_id(&mut self) -> i32 {
        self.last_id += 1;
        self.last_id
    }

    /// The palette rows of the overlay types. Row 0 is also what lies past the zone's bounds.
    pub(crate) fn colors(&self) -> Vec<HexColors> {
        const CLEAR: Color = Color { r: 0.0, g: 0.0, b: 0.0, a: 0.0 };
        let row = |t: &OverlayType| HexColors { fill: t.interior.unwrap_or(CLEAR), edge: t.border.unwrap_or(CLEAR) };
        let mut rows: Vec<HexColors> = self.types.iter().map(row).collect();
        rows[0] = OVERLAY_DEFAULT;
        rows
    }

    /// The overlay type over `hex` of `zone` (`FUN_140772c80`): the lowest one of the regions there that are both
    /// visible and highlighted.
    pub(crate) fn overlay_cells(&self, zone: u32) -> std::collections::HashMap<(i32, i32), u8> {
        let mut out = std::collections::HashMap::new();
        for r in self.regions.iter().filter(|r| r.zone == zone && r.visible && r.lit) {
            let kind = r.kind.clamp(0, self.types.len() as i32 - 1) as u8;
            for hex in &r.hexes {
                out.entry(*hex).and_modify(|k: &mut u8| *k = kind.min(*k)).or_insert(kind);
            }
        }
        out
    }

    /// What the zones that `shows` accepts draw over `area`, from the bottom up: the regions' markers
    /// (`FUN_140773080`), then the objects (`FUN_140773320`), of each unit the first one that is not hidden, those above
    /// the overlay last.
    pub(crate) fn drawn(&self, area: &Area, unit_at: impl Fn(u32) -> Option<[f32; 3]>, shows: impl Fn(u32) -> bool) -> Vec<MapMark> {
        let mut out = Vec::new();
        let place = |x: f32, z: f32| area.place(x, z);
        let plan = MapPlan { place: &place, level: None };
        for r in self.regions.iter().filter(|r| r.visible && shows(r.zone)) {
            let (at, _) = area.place(r.indicator[0], r.indicator[2]);
            let kind = &self.types[r.kind.clamp(0, self.types.len() as i32 - 1) as usize];
            let sprite = if r.lit { kind.lit.clone() } else { kind.sprite.clone() };
            out.push(MapMark { at, sprite, half: Some(HALF_SIDES[0].1), text: r.text.clone(), ..MapMark::default() });
        }
        for above in [false, true] {
            out.extend(self.objects_drawn(above, &plan, &unit_at, &shows));
        }
        out
    }

    /// The objects above the overlay or those under it (`FUN_140773320`), of each unit the first one that is not hidden.
    pub(crate) fn objects_drawn(
        &self,
        above: bool,
        plan: &MapPlan,
        unit_at: impl Fn(u32) -> Option<[f32; 3]>,
        shows: impl Fn(u32) -> bool,
    ) -> Vec<MapMark> {
        let mut out = Vec::new();
        let mut taken = Vec::new();
        for o in self.objects.iter().filter(|o| !o.hidden && (o.flags & ABOVE_OVERLAY != 0) == above && shows(o.zone)) {
            let at = match o.place {
                Place::At(p) => Some(p),
                Place::Unit(unit) if taken.contains(&(o.zone, unit)) => None,
                Place::Unit(unit) => {
                    taken.push((o.zone, unit));
                    unit_at(unit)
                }
            };
            out.extend(at.and_then(|at| object_mark(o, plan, at)));
        }
        out
    }

    /// Takes off the objects of units that are not there any more.
    pub(crate) fn drop_lost_units(&mut self, there: impl Fn(u32) -> bool) {
        self.objects.retain(|o| !matches!(o.place, Place::Unit(unit) if !there(unit)));
    }
}

/// How `o` shows at the world place `at`, if it does.
fn object_mark(o: &MapObject, plan: &MapPlan, [x, y, z]: [f32; 3]) -> Option<MapMark> {
    let (at, turn) = (plan.place)(x, z);
    if turn.is_some() {
        let mark = MapMark { at, sprite: o.edge_sprite.clone(), color: o.edge_color, turn, ..MapMark::default() };
        return (o.flags & NEVER_ON_EDGE == 0).then_some(mark);
    }
    let half = HALF_SIDES.iter().find(|(bit, _)| o.flags & bit != 0).map(|(_, half)| *half);
    // FUN_140770e90.
    let sprite = match (&o.levels, plan.level) {
        (Some([above, _]), Some((player, by))) if y > player + by => above,
        (Some([_, below]), Some((player, by))) if y < player - by => below,
        _ => &o.sprite,
    };
    let mark = MapMark { at, sprite: sprite.clone(), color: o.color, half, turn: None, text: o.text.clone() };
    (o.flags & ONLY_ON_EDGE == 0).then_some(mark)
}

impl Area {
    /// `FUN_1407711c0`: where a world place goes, and for one past the map's edge the way to it, clockwise from north.
    /// It is then held 20 pixels inside the edge, on the line from the middle ([`held_in_rect`]). **PROVISIONAL**: the
    /// angle's arguments are lost, so the way is taken from the sprite, an arrow that points up from its hotspot.
    fn place(&self, x: f32, z: f32) -> ((f32, f32), Option<f32>) {
        let [l, t, r, b] = self.rect;
        let middle = (((l + r) >> 1) as f32, ((t + b) >> 1) as f32);
        if r <= l || b <= t {
            return (middle, None);
        }
        let (x, z) = ((x - self.centre.0) / self.scale, (z - self.centre.1) / self.scale);
        let (w, h) = ((r - l) as f32 * 0.5 - EDGE_MARGIN, (b - t) as f32 * 0.5 - EDGE_MARGIN);
        match held_in_rect((x, z), (w, h)) {
            Some((hx, hz)) => ((middle.0 + hx, middle.1 + hz), Some(x.atan2(-z))),
            None => ((middle.0 + x, middle.1 + z), None),
        }
    }
}

/// The options' flags of a table argument (`FUN_140121ac0`).
fn flags_arg(v: Option<&Value>) -> mlua::Result<u32> {
    let Some(Value::Table(t)) = v else { return Ok(0) };
    let mut flags = 0;
    for (name, bit) in FLAGS {
        if truthy(&t.get::<Value>(name)?) {
            flags |= bit;
        }
    }
    Ok(flags)
}

fn truthy(v: &Value) -> bool {
    !matches!(v, Value::Nil | Value::Boolean(false))
}

fn string_arg(v: Option<&Value>) -> String {
    match v {
        Some(Value::String(s)) => s.to_string_lossy(),
        Some(Value::Integer(n)) => n.to_string(),
        Some(Value::Number(n)) => n.to_string(),
        _ => String::new(),
    }
}

/// A place's `x`, `y` and `z`, 0 where missing.
fn place_arg(v: Option<&Value>) -> mlua::Result<[f32; 3]> {
    let Some(Value::Table(t)) = v else { return Ok([0.0; 3]) };
    let mut out = [0.0; 3];
    for (o, key) in out.iter_mut().zip(["x", "y", "z"]) {
        *o = t.get::<Option<f32>>(key).ok().flatten().unwrap_or(0.0);
    }
    Ok(out)
}

/// The object a native's `tInfo` and `tOptions` describe. **PROVISIONAL**: the function that reads `tInfo`
/// (`FUN_140770630`) is not read; its keys are those the stock addons give, and a missing colour is white.
fn object(lua: &Lua, kind: i32, place: Place, name: String, args: [Option<&Value>; 4]) -> mlua::Result<MapObject> {
    let [info, options, hidden, data] = args;
    let get = |key: &str| match info {
        Some(Value::Table(t)) => t.get::<Value>(key),
        _ => Ok(Value::Nil),
    };
    let color = |key: &str| Ok::<_, mlua::Error>(color_arg(lua, &get(key)?).unwrap_or(Color::WHITE));
    let levels = [string_arg(Some(&get("strIconAbove")?)), string_arg(Some(&get("strIconBelow")?))];
    Ok(MapObject {
        text: String::new(),
        levels: levels.iter().all(|s| !s.is_empty()).then_some(levels),
        id: 0,
        kind,
        zone: 0,
        place,
        name,
        sprite: string_arg(Some(&get("strIcon")?)),
        edge_sprite: string_arg(Some(&get("strIconEdge")?)),
        color: color("crObject")?,
        edge_color: color("crEdge")?,
        radius: get("fRadius")?.as_f32().unwrap_or(0.0),
        flags: flags_arg(options)?,
        hidden: hidden.is_some_and(truthy),
        data: Stored::new(lua, data.cloned().unwrap_or(Value::Nil))?,
    })
}

/// The zone a thing at `hex` belongs to. **PROVISIONAL**: the client goes by what the user data is (a quest, a
/// mission or an event, `FUN_14052b980`, `FUN_14052bab0`), and else takes the loaded zone; those are not read. Here it is
/// the loaded zone, unless that does not hold the hex and the search finds another.
fn zone_of(lua: &Lua, u: &Units, loaded: Option<&MapZoneRow>, hex: (i32, i32)) -> u32 {
    let here = world(lua);
    if let Some(z) = loaded.filter(|z| !z.worlds.contains(&here) || (z.holds(hex) && z.hex_flags(hex) & 1 == 0)) {
        return z.id;
    }
    let found = u.map_zones().find(here, u.zone_state().current, hex, None, |a, b| u.zone_within(a, b));
    found.or(loaded).map_or(0, |z| z.id)
}

/// Whether `v` is one of the things whose zone the client asks them for.
fn has_own_zone(v: Option<&Value>) -> bool {
    let Some(Value::UserData(d)) = v else { return false };
    d.is::<crate::quest::LuaQuest>() || d.is::<crate::path_episode::LuaPathMission>() || d.is::<crate::public_event::LuaPublicEvent>()
}

fn add_object(lua: &Lua, id: WindowId, o: MapObject) -> mlua::Result<i32> {
    with_state(lua, id, |s| {
        let id = s.marks.next_id();
        s.marks.objects.push(MapObject { id, ..o });
        id
    })
}

/// Adds an object with a text over it at a place, for the minimap's indicators.
pub(crate) fn add_indicator(
    lua: &Lua,
    id: WindowId,
    kind: i32,
    at: [f32; 3],
    name: String,
    text: Option<&Value>,
    args: [Option<&Value>; 4],
) -> mlua::Result<i32> {
    let o = object(lua, kind, Place::At(at), name, args)?;
    add_object(lua, id, MapObject { text: string_arg(text), ..o })
}

/// `AddRegion(eType, nWorldZoneId, tHexes, userData, tIndicator, strText)` (`FUN_140533770`).
fn add_region(lua: &Lua, id: WindowId, args: &[Value]) -> mlua::Result<Option<i32>> {
    let kind = int_arg(args.first());
    let (Some(u), Some(Value::Table(list)), true) = (units(lua), args.get(2), kind >= 0) else { return Ok(None) };
    let mut hexes = Vec::new();
    for pair in list.pairs::<Value, Table>() {
        let (_, hex) = pair?;
        hexes.push((int_arg(Some(&hex.get("x")?)), int_arg(Some(&hex.get("y")?))));
    }
    let Some(&first) = hexes.first() else { return Ok(None) };
    let loaded = window::zone_map_row(lua, id)?;
    let world_zone = int_arg(args.get(1)) as u32;
    let zone = if has_own_zone(args.get(3)) {
        zone_of(lua, &u, loaded.as_deref(), first)
    } else if world_zone != 0 {
        let hint = loaded.as_ref().map(|z| z.id);
        let found = u.map_zones().find(world(lua), world_zone, first, hint, |a, b| u.zone_within(a, b)).map(|z| z.id);
        found.or(hint).unwrap_or(0)
    } else {
        loaded.as_ref().map_or(0, |z| z.id)
    };
    if let Some(row) = u.map_zones().get(zone) {
        hexes.retain(|&h| row.hex_flags(h) & 1 == 0);
    }
    // Without an indicator the client's is the origin.
    let region = Region {
        id: 0,
        kind,
        zone,
        hexes,
        indicator: place_arg(args.get(4))?,
        text: string_arg(args.get(5)),
        data: Stored::new(lua, args.get(3).cloned().unwrap_or(Value::Nil))?,
        visible: true,
        lit: false,
    };
    with_state(lua, id, |s| {
        let id = s.marks.next_id();
        s.marks.regions.push(Region { id, ..region });
        s.marks.version += 1;
        Some(id)
    })
}

/// What a native picks its objects or regions by.
enum Pick {
    All,
    Kinds(Vec<i32>),
    /// The user data, with `==` as the script has it, of the type if one is given.
    Data(Option<i32>, Vec<Value>),
}

impl Pick {
    /// `(type)`.
    fn kind(args: &[Value]) -> Pick {
        Pick::Kinds(vec![int_arg(args.first())])
    }

    /// `(type, userData)`, or only the user data.
    fn data(args: &[Value]) -> Pick {
        match args {
            [kind, data, ..] => Pick::Data(Some(int_arg(Some(kind))), vec![data.clone()]),
            [data] => Pick::Data(None, vec![data.clone()]),
            [] => Pick::Data(None, Vec::new()),
        }
    }

    /// The ids of those picked of `all`: their id, type and user data.
    fn of(&self, all: Vec<(i32, i32, Value)>) -> mlua::Result<Vec<i32>> {
        let mut out = Vec::new();
        for (id, kind, data) in all {
            let picked = match self {
                Pick::All => true,
                Pick::Kinds(kinds) => kinds.contains(&kind),
                Pick::Data(of, wanted) => {
                    let mut same = false;
                    for w in wanted.iter().filter(|_| of.is_none_or(|k| k == kind)) {
                        same |= w.equals(&data)?;
                    }
                    same
                }
            };
            if picked {
                out.push(id);
            }
        }
        Ok(out)
    }
}

/// Changes the objects `pick` picks; `f` says whether one stays.
fn objects(lua: &Lua, id: WindowId, pick: &Pick, f: impl Fn(&mut MapObject) -> bool) -> mlua::Result<()> {
    let all = with_state(lua, id, |s| {
        s.marks.objects.iter().map(|o| Ok((o.id, o.kind, o.data.get(lua)?))).collect::<mlua::Result<Vec<_>>>()
    })??;
    // Comparing user data can run a script, so the state is not held for it.
    let picked = pick.of(all)?;
    with_state(lua, id, |s| s.marks.objects.retain_mut(|o| !picked.contains(&o.id) || f(o)))
}

/// Changes the regions `pick` picks; `f` says whether one stays.
fn regions(lua: &Lua, id: WindowId, pick: &Pick, f: impl Fn(&mut Region) -> bool) -> mlua::Result<()> {
    let all = with_state(lua, id, |s| {
        s.marks.regions.iter().map(|r| Ok((r.id, r.kind, r.data.get(lua)?))).collect::<mlua::Result<Vec<_>>>()
    })??;
    let picked = pick.of(all)?;
    with_state(lua, id, |s| {
        s.marks.regions.retain_mut(|r| !picked.contains(&r.id) || f(r));
        s.marks.version += u32::from(!picked.is_empty());
    })
}

/// The values of a list argument.
fn list_arg(v: Option<&Value>) -> mlua::Result<Vec<Value>> {
    match v {
        Some(Value::Table(t)) => t.pairs::<Value, Value>().map(|p| p.map(|(_, v)| v)).collect(),
        _ => Ok(Vec::new()),
    }
}

/// `{ colours, sprites }` of `CreateOverlayType` and `SetOverlayTypeInfo`, from their first one on.
fn overlay_type(lua: &Lua, args: &[Value]) -> OverlayType {
    let color = |i: usize| args.get(i).and_then(|v| color_arg(lua, v));
    OverlayType { border: color(0), interior: color(1), sprite: string_arg(args.get(2)), lit: string_arg(args.get(3)) }
}

/// Whether the window is one of the two maps; the natives they share do nothing for another.
fn is_map(lua: &Lua, w: &Wnd) -> mlua::Result<bool> {
    Ok(window::is_zone_map(lua, w.0)? || crate::mini_map::is_mini_map(lua, w.0)?)
}

pub(crate) fn add_methods<M: UserDataMethods<Wnd>>(m: &mut M) {
    // The minimap's natives of the names below are 0x1406c0270 to 0x1406c0d30 and 0x1406c29f0 to 0x1406c2cd0. Its overlay
    // types are only numbers (FUN_1406c0270), its objects have no zone and its `AddUnit` (FUN_1406c02d0) no user data.
    //
    // FUN_140531cb0: `(crBorder, crInterior, strSprite, strSpriteLit)`: one more type (`+0x580`), whose number it gives;
    // 5 when the window is not a zone map.
    m.add_method("CreateOverlayType", |lua, this, args: Variadic<Value>| {
        if !is_map(lua, this)? {
            return Ok(FIRST_TYPES);
        }
        let new = overlay_type(lua, &args);
        with_state(lua, this.0, |s| {
            s.marks.types.push(new);
            s.marks.version += 1;
            s.marks.types.len() - 1
        })
    });
    // FUN_140531fb0: the same for a type there is.
    m.add_method("SetOverlayTypeInfo", |lua, this, args: Variadic<Value>| {
        let new = overlay_type(lua, args.get(1..).unwrap_or_default());
        with_state(lua, this.0, |s| {
            if let Some(t) = usize::try_from(int_arg(args.first())).ok().and_then(|i| s.marks.types.get_mut(i)) {
                *t = new;
                s.marks.version += 1;
            }
        })
    });
    // FUN_140532e50: `(eType, tLoc, strName, tInfo, tOptions, bHidden, userData)`; gives the object's id.
    m.add_method("AddObject", |lua, this, args: Variadic<Value>| {
        let Some(u) = units(lua).filter(|_| is_map(lua, this).unwrap_or(false)) else { return Ok(None) };
        let at = place_arg(args.get(1))?;
        let rest = [args.get(3), args.get(4), args.get(5), args.get(6)];
        let mut o = object(lua, int_arg(args.first()), Place::At(at), string_arg(args.get(2)), rest)?;
        let loaded = window::zone_map_row(lua, this.0)?;
        o.zone = if has_own_zone(args.get(6)) {
            zone_of(lua, &u, loaded.as_deref(), hex_at(at[0], at[2]))
        } else {
            loaded.map_or(0, |z| z.id)
        };
        add_object(lua, this.0, o).map(Some)
    });
    // 0x140532880: the same with a `WorldLocation2` id. **PROVISIONAL**: not read.
    m.add_method("AddObjectByWorldLocId", |lua, this, args: Variadic<Value>| {
        let Some(u) = units(lua).filter(|_| is_map(lua, this).unwrap_or(false)) else { return Ok(None) };
        let Some(l) = u.path_data.world_locations.get(&(int_arg(args.get(1)) as u32)) else { return Ok(None) };
        let rest = [args.get(3), args.get(4), args.get(5), args.get(6)];
        let mut o = object(lua, int_arg(args.first()), Place::At(l.position), string_arg(args.get(2)), rest)?;
        o.zone = window::zone_map_row(lua, this.0)?.map_or(0, |z| z.id);
        add_object(lua, this.0, o).map(Some)
    });
    // FUN_140535130: `(unit, eType, tInfo, tOptions, bHidden, userData)`: an object that goes with the unit, in the zone
    // the unit is in (`FUN_14052b8d0`).
    m.add_method("AddUnit", |lua, this, args: Variadic<Value>| {
        let Some(u) = units(lua).filter(|_| is_map(lua, this).unwrap_or(false)) else { return Ok(None) };
        let Some(unit) = unit_arg(&u, args.first()) else { return Ok(None) };
        let name = u.get(unit).map_or_else(String::new, |s| s.name.clone());
        let rest = [args.get(2), args.get(3), args.get(4), args.get(5)];
        let mut o = object(lua, int_arg(args.get(1)), Place::Unit(unit), name, rest)?;
        let loaded = window::zone_map_row(lua, this.0)?;
        o.zone = match u.unit_position(unit) {
            Some([x, _, z]) => zone_of(lua, &u, loaded.as_deref(), hex_at(x, z)),
            None => loaded.map_or(0, |z| z.id),
        };
        add_object(lua, this.0, o).map(Some)
    });
    m.add_method("AddRegion", |lua, this, args: Variadic<Value>| {
        if !window::is_zone_map(lua, this.0)? {
            return Ok(None);
        }
        add_region(lua, this.0, &args)
    });

    // **PROVISIONAL**: from here on the natives are not read, except `SetObjectsVisibility`. Each does what its name and
    // the stock addons' calls say.
    //
    // 0x1405327b0.
    m.add_method("RemoveUnit", |lua, this, args: Variadic<Value>| {
        let Some(unit) = units(lua).and_then(|u| unit_arg(&u, args.first())) else { return Ok(()) };
        objects(lua, this.0, &Pick::All, |o| o.place != Place::Unit(unit))
    });
    // 0x140532320.
    m.add_method("RemoveObject", |lua, this, args: Variadic<Value>| {
        let id = int_arg(args.first());
        objects(lua, this.0, &Pick::All, |o| o.id != id)
    });
    // 0x1405364a0 / 0x1405326b0 / 0x140534f20 and 0x140536540 / 0x1405341b0 / 0x1405342c0.
    m.add_method("RemoveAllObjects", |lua, this, _: Variadic<Value>| objects(lua, this.0, &Pick::All, |_| false));
    m.add_method("RemoveAllRegions", |lua, this, _: Variadic<Value>| regions(lua, this.0, &Pick::All, |_| false));
    m.add_method("RemoveObjectsByType", |lua, this, a: Variadic<Value>| objects(lua, this.0, &Pick::kind(&a), |_| false));
    m.add_method("RemoveObjectsByUserData", |lua, this, a: Variadic<Value>| {
        objects(lua, this.0, &Pick::data(&a), |_| false)
    });
    m.add_method("RemoveRegionByType", |lua, this, a: Variadic<Value>| regions(lua, this.0, &Pick::kind(&a), |_| false));
    m.add_method("RemoveRegionByUserData", |lua, this, a: Variadic<Value>| {
        regions(lua, this.0, &Pick::data(&a), |_| false)
    });
    // 0x140535770 / 0x140535480 / 0x1405358b0 / 0x1405355c0 and 0x140534780 / 0x1405348c0 / 0x1405344e0 / 0x140534630.
    for (name, by, on) in [
        ("ShowObjectsByType", Pick::kind as fn(&[Value]) -> Pick, true),
        ("HideObjectsByType", Pick::kind, false),
        ("ShowObjectsByUserData", Pick::data, true),
        ("HideObjectsByUserData", Pick::data, false),
    ] {
        m.add_method(name, move |lua, this, a: Variadic<Value>| {
            objects(lua, this.0, &by(&a), |o| {
                o.hidden = !on;
                true
            })
        });
    }
    for (name, by, on) in [
        ("ShowRegionsByType", Pick::kind as fn(&[Value]) -> Pick, true),
        ("HideRegionsByType", Pick::kind, false),
        ("ShowRegionsByUserData", Pick::data, true),
        ("HideRegionsByUserData", Pick::data, false),
    ] {
        m.add_method(name, move |lua, this, a: Variadic<Value>| {
            regions(lua, this.0, &by(&a), |r| {
                r.visible = on;
                true
            })
        });
    }
    // 0x140534a00 / 0x140534b40 / 0x140534c80 / 0x140534dd0.
    for (name, by, on) in [
        ("HighlightRegionsByType", Pick::kind as fn(&[Value]) -> Pick, true),
        ("UnhighlightRegionsByType", Pick::kind, false),
        ("HighlightRegionsByUserData", Pick::data, true),
        ("UnhighlightRegionsByUserData", Pick::data, false),
    ] {
        m.add_method(name, move |lua, this, a: Variadic<Value>| {
            regions(lua, this.0, &by(&a), |r| {
                r.lit = on;
                true
            })
        });
    }
    // FUN_140535a60: `(tTypes, tShowUserData, tHideUserData)`: with the first list, only the objects and regions of its
    // types show; the second shows and the third hides those with its user data.
    m.add_method("SetObjectsVisibility", |lua, this, args: Variadic<Value>| {
        let mut steps = Vec::new();
        if let Some(Value::Table(_)) = args.first() {
            let kinds = list_arg(args.first())?.iter().map(|v| int_arg(Some(v))).collect();
            steps.extend([(Pick::All, false), (Pick::Kinds(kinds), true)]);
        }
        steps.push((Pick::Data(None, list_arg(args.get(1))?), true));
        steps.push((Pick::Data(None, list_arg(args.get(2))?), false));
        for (pick, on) in steps {
            objects(lua, this.0, &pick, |o| {
                o.hidden = !on;
                true
            })?;
            regions(lua, this.0, &pick, |r| {
                r.visible = on;
                true
            })?;
        }
        Ok(())
    });
    // 0x140532420 / 0x140532570: `+0xb0`, which only an object with flag 0x40 is drawn by; no option sets that here.
    m.add_method("SetObjectRadius", |lua, this, args: Variadic<Value>| {
        let (id, radius) = (int_arg(args.first()), args.get(1).and_then(Value::as_f32).unwrap_or(0.0));
        objects(lua, this.0, &Pick::All, |o| {
            if o.id == id {
                o.radius = radius;
            }
            true
        })
    });
    m.add_method("GetObjectRadius", |lua, this, args: Variadic<Value>| {
        let id = int_arg(args.first());
        with_state(lua, this.0, |s| s.marks.objects.iter().find(|o| o.id == id).map_or(0.0, |o| o.radius))
    });
    // 0x1405315d0 / 0x140531780: lists of what shows under a point of the client rect.
    m.add_method("GetObjectsAt", |lua, this, args: Variadic<Value>| {
        objects_at(lua, this.0, int_arg(args.first()), int_arg(args.get(1)))
    });
    m.add_method("GetRegionsAt", |lua, this, args: Variadic<Value>| {
        regions_at(lua, this.0, int_arg(args.first()), int_arg(args.get(1)))
    });
}

/// The unit of a `Unit` argument, if the client knows it.
fn unit_arg(u: &Units, v: Option<&Value>) -> Option<u32> {
    let Some(Value::UserData(d)) = v else { return None };
    d.borrow::<crate::unit::LuaUnit>().ok().map(|x| x.0).filter(|&id| u.get(id).is_some())
}

/// The objects whose sprite is under the point, `{ eType, strName, id, userData, unit }` each.
fn objects_at(lua: &Lua, id: WindowId, x: i32, y: i32) -> mlua::Result<Option<Table>> {
    if !window::is_zone_map(lua, id)? {
        return Ok(None);
    }
    let Some((u, map)) = units(lua).zip(crate::zone_map::shown_area(lua, id)?) else { return lua.create_table().map(Some) };
    let place = |x: f32, z: f32| map.area.place(x, z);
    let plan = MapPlan { place: &place, level: None };
    objects_under(lua, id, &u, &plan, |zone| map.zones.contains(&zone), (x, y)).map(Some)
}

/// The same for any map, of its objects in the zones `shows` accepts.
pub(crate) fn objects_under(
    lua: &Lua,
    id: WindowId,
    u: &Units,
    plan: &MapPlan,
    shows: impl Fn(u32) -> bool,
    (x, y): (i32, i32),
) -> mlua::Result<Table> {
    let out = lua.create_table()?;
    let ui = ui(lua)?;
    let found = with_state(lua, id, |s| {
        let res = ui.res.borrow();
        let under = |o: &&MapObject| {
            let at = match o.place {
                Place::At(p) => Some(p),
                Place::Unit(unit) => u.unit_position(unit),
            };
            let mark = at.and_then(|at| object_mark(o, plan, at));
            mark.and_then(|m| m.rect(&res, 0.0)).is_some_and(|r| r.contains(x as f32, y as f32))
        };
        let shown = s.marks.objects.iter().filter(|o| !o.hidden && shows(o.zone));
        shown.filter(under).map(|o| Ok((o.id, o.kind, o.name.clone(), o.place, o.data.get(lua)?))).collect::<mlua::Result<Vec<_>>>()
    })??;
    for (id, kind, name, place, data) in found {
        let t = lua.create_table()?;
        t.set("id", id)?;
        t.set("eType", kind)?;
        t.set("strName", name)?;
        t.set("userData", data)?;
        if let Place::Unit(unit) = place {
            t.set("unit", crate::unit::LuaUnit(unit))?;
        }
        out.raw_push(t)?;
    }
    Ok(out)
}

/// The visible regions that hold the hex under the point, `{ eType, id, userData }` each.
fn regions_at(lua: &Lua, id: WindowId, x: i32, y: i32) -> mlua::Result<Option<Table>> {
    let Some((wx, wz)) = window::world_loc_at(lua, id, x, y)? else { return Ok(None) };
    let hex = hex_at(wx, wz);
    let out = lua.create_table()?;
    let Some(map) = crate::zone_map::shown_area(lua, id)? else { return Ok(Some(out)) };
    let found = with_state(lua, id, |s| {
        let here = s.marks.regions.iter().filter(|r| r.visible && map.zones.contains(&r.zone) && r.hexes.contains(&hex));
        here.map(|r| Ok((r.id, r.kind, r.data.get(lua)?))).collect::<mlua::Result<Vec<_>>>()
    })??;
    for (id, kind, data) in found {
        let t = lua.create_table()?;
        t.set("id", id)?;
        t.set("eType", kind)?;
        t.set("userData", data)?;
        out.raw_push(t)?;
    }
    Ok(Some(out))
}
