---
title: The Minimap Window (what it draws and from what)
status: partial
date: 2026-12-22
client_functions:
  - FUN_1406bd600
  - FUN_1406bfdb0
  - FUN_1406bd700
  - FUN_1406be680
  - FUN_1406bfd00
  - FUN_1406bfc00
  - FUN_1406bd0d0
  - FUN_1406bc4a0
  - FUN_1406bc0b0
  - FUN_1406c2020
  - FUN_140773320
  - FUN_140773a90
  - FUN_140773e50
  - FUN_1407711c0
  - FUN_140771080
  - FUN_140770e90
  - FUN_140770fc0
  - FUN_140770b60
  - FUN_1403e70d0
  - FUN_14043edc0
  - FUN_1406c0540
  - FUN_1406c02d0
  - FUN_1406c0270
  - FUN_1406c1640
  - FUN_1406c1040
  - FUN_1406c2140
  - FUN_1406c2200
  - FUN_1406c24e0
  - FUN_1406c2550
  - FUN_1406bfa00
  - FUN_1406bfb80
files:
  - UI/MiniMap/MiniMap.xml
  - Map/<asset>/<name>.<zz><xx>.tex
  - Shaders/UIOverlayMaskPS
  - Shaders/SimpleCbPS
  - DB/GameFormula.tbl
---

# The Minimap Window (`WildStar64.exe` Build 16042)

The `MiniMapWindow` control of the MiniMap addon: vtable `0x140b70300`, Lua class `Apollo.MiniMapWindow` (pushed by
`FUN_1406bc0b0`, 25 natives in the table at `0x140c5e2a0`, `docs/lua_api_catalogue.md`). It is not the
`ZoneMapWindow` of [zone-map-window.md](zone-map-window.md): it draws the terrain's own map tiles, not the zone's
art and hexes. `[code]` unless marked.

Openstar: `openstar_ui::mini_map` (the layout and the drawing), `openstar_lua::mini_map` and `zone_map_marks` (the
natives and what the map shows each frame), `ui_render.rs` (the tiles' textures and the mask). §9 lists what differs.

## 1. The form

`MiniMap.xml`'s control `MapContent` `[data]`: `Mask="ui\textures\UI_CRB_HUD_MiniMap_Mask.tex"`,
`CircularItems="1"`, `ItemRadius="0.700000"`, `MapOrientation="0"`, `MaintainAspectRatio="1"`.

`FUN_1406bc4a0` reads `CircularItems` (an integer, set when not 0), `ItemRadius` (1.0 without it), `MapOrientation` and
`Mask` (a texture; a one-pixel one when it does not load), and loads four sprites by name: `sprMM_PlayerMarker`,
`MiniMapCameraCone`, `MiniMapCompass` and `MiniMapCompassOverlay`. The scale starts at 1.

`[data]` The mask is 204 x 204: alpha 255 in the middle, 0 in the corners, about 25 pixels of falloff between.
`sprMM_PlayerMarker` is 60 x 59 with its hotspot at (30, 30), `MiniMapCameraCone` 128 x 128 with it at (64, 64),
`MiniMapCompassOverlay` 204 x 204. No sprite sheet found has a `MiniMapCompass`.

## 2. The window's fields

| Offset | Field |
|-------:|-------|
| `+0x400` | the objects' state, given to `FUN_140773e50`, `FUN_140773320` and `FUN_140773a90` |
| `+0x750` | scale, `f32` |
| `+0x754` | zoom level, `f32` in -1..1 |
| `+0x760` | the player's position last seen |
| `+0x770`, `+0x774` | the area tile the textures were last loaded for |
| `+0x780` | nine 0x20-byte tile records: a tile's smallest and largest corner in the world, 0x10 bytes each |
| `+0x8a0` | nine tile textures, three rows of three |
| `+0x8e8` | what an object's placement is given (§6): the round flag (`CircularItems`), left, top, right and bottom at `+0x8ec..+0x8f8`, the orientation at `+0x8fc` and `ItemRadius` at `+0x900` |
| `+0x8fc` | orientation mode (§4) |
| `+0x908` | the mask texture |
| `+0x910` | the final render target, the window's size |
| `+0x918` | the map pass's render target |
| `+0x920` | a one-pixel colour texture, filled with (0, 0, 0, 0) (`FUN_1406bfc00`) |
| `+0x928`, `+0x930` | the interior pass's colour and depth targets |
| `+0x970` | the interior object last drawn |
| `+0x978`, `+0x980` | the tiles' shader (`Shaders/SimpleCbPS`) and the composite's (`Shaders/UIOverlayMaskPS`) |
| `+0x990`, `+0x9c0`, `+0x9f0`, `+0xa20` | the player marker, camera cone, compass and compass overlay sprites |
| `+0xa50` | the last overlay type given out; 5 at first |

`FUN_1406bd0d0` (vtable `+0x180`) makes the targets again when the window's size changes; each side is clamped to
1..4095.

## 3. The paint (vtable `+0xe8`, `FUN_1406bd600`)

With a controlled unit (`world + 0x6490`) it draws the texture at `+0x910` over its own size in white. It draws
nothing else and nothing without one.

## 4. The update (vtable `+0xe0`, `FUN_1406bfdb0`)

Each frame with a controlled unit, when the renderer is ready (`DAT_140c65670` vtable `+0x258`):

1. **Position and rotation.** The position is `unit + 0x11e0`. When it or the scale changed, `FUN_1406bfd00` hands
   the rotation to the objects' layout (`FUN_140773e50(window + 0x400, changed, rotation, window + 0x8e8)`). The
   rotation by the mode at `+0x8fc`: 0 none (north up), 1 the unit's facing (`unit + 0x12c0`), 2 the camera's yaw
   (`world + 0x71a8`, else `+0x71a0`, vtable `+8`). `SetMapOrientation` sets the mode.
2. **The tiles.** The tile is `((x / 65536 + 0.5) * 128, (z / 65536 + 0.5) * 128)` truncated (`DAT_140c456d8` is
   1/65536): the indices of the `.area` file under the player. When it changes, the three by three tiles around it
   are asked of the map object (`world + 0x7240`, vtable `+0x78`; `FUN_1403e70d0` gets it from the map file's
   vtable `+0xc8`) and loaded as textures. The name is `%s\%s.%0.2x%0.2x.tex` (the string beside the `.area` one),
   z first as the area's: `Map\<asset>\<name>.<zz><xx>.tex`. `[data]` `Map/Eastern` holds 665 such textures, one for
   each of its 577 areas and 88 more, each 174,888 bytes; the player at (4110.71, -5145.48) is on `Eastern.3548.tex`,
   and there is no `Eastern.4835.tex`. A texture's u runs with x (east) and its v with z (south), unflipped: the seams
   of the nine tiles there only match that way round.
3. **Interiors** (`FUN_1406bd700`). When the player stands inside an interior object (`world + 0x7248` vtable
   `+0x1c8` at the position raised 0.1, unless its definition's flags have `0x800`), that object is drawn from above
   into `+0x928` with an orthographic projection (`2 / (width * scale)`, `2 / (height * scale)`, depth from the
   object's bounds). The picture is kept while the player stays within 24 % of the target's size of where it was
   drawn.
4. **The map pass** (`FUN_1406be680`), into `+0x918`, cleared to `DAT_140c777d0`:
   - With no interior object, the nine tiles as quads around the window's middle (its size halved as integers), turned
     about it by the rotation. A tile's side on screen is `floor((1 / scale) / (512 / DAT_140c4ad08) * 512 + 0.5)`
     pixels, so the scale is the world units a pixel spans (`DAT_140c4ad08` as 512). The first tile's corner is at
     `(tile corner - player) / scale + middle + 0.5` and the others follow side by side, rows of z outside, x inside.
     The shader is the texel times its constant `0x10`, the sky's light: the world's spherical harmonics (`world +
     0x7248` vtable `+0x28`) evaluated straight up (`DAT_140c77870`, (0, 1, 0)), plus the vector at `+0x90` of the same
     block, plus `DAT_140c777d0`; `(0.4, 0.4, 0.4)` when its squared length is at most 0.0289; then the square root of
     each channel.
   - With one, its picture from `+0x928`.
   - The objects that are not above the overlay (`FUN_140773320` with 0), then the lines (`FUN_140773a90`).
   - The player marker with its hotspot in the middle, turned clockwise by the rotation less the unit's facing, the
     camera cone the same with the camera's yaw, and `MiniMapCompass` stretched over the window and turned by the
     rotation.
5. **The composite**, into `+0x910`, cleared to 0, with the shader at `+0x980`: texture 0 is `+0x920`, 1 the map pass,
   2 the mask. `[data]` The colour is texture 0's over the map's by its alpha, which is 0, so the map's; the alpha is
   the mask's, times the map's own alpha when that is 1 and else 4 times the map's luminance, held to 0..1. Both are
   multiplied by the vertex colour, white with the window's opacity.
6. **Over it**, not cut out by the mask: `MiniMapCompassOverlay` stretched over the window and turned by the rotation,
   then the objects above the overlay (`FUN_140773320` with 1).

## 5. Zoom

`SetZoomLevel(v)` (`FUN_1406c2020`): `v` is clamped to -1..1 and kept at `+0x754`; the scale at `+0x750` becomes
`2 ^ v` (`FUN_1408fbfc0(2.0, v)`), and the objects are laid out again.

`ZoomIn` (`FUN_1406c2140`) takes 0.25 off the level, `GetZoomLevel` gives it. `ZoomOut` (`0x1406c21a0`) is not read.

## 6. The objects

The placement and the paint are the ones the zone map uses ([zone-map-window.md](zone-map-window.md) §6).

**Placement** (`FUN_1407711c0`). An object's offset from the player is turned by the rotation and divided by the scale:
with the rotation `r` (which grows to the west from north), `x' = dx cos r - dz sin r`, `y' = dx sin r + dz cos r`, so
that what lies the way of `r` is up.

- Round (`+0x8e8` set): the half axes of an ellipse are half the window's width and height times `ItemRadius`. An
  offset at least as long as the ellipse's radius in its direction (`a b / sqrt(a^2 t^2 + b^2)`, scaled by the
  direction, `t` its slope) is past the edge, and the object goes to that point of the ellipse.
- Else it is held 20 pixels inside the window's rect, as on the zone map.

One past the edge keeps the angle of its direction, clockwise from up. `FUN_140771080` is the same without the edge, for
the lines' ends.

**Each frame** (`FUN_140773e50`) every object's update (vtable `+0x20`) is given the player's position, the rotation, the
scale, whether they changed and the layout. An object whose update gives 0, as a lost unit's, is taken off.

**The sprite** (`FUN_140770e90`): the edge's (`+0x60`) for one past the edge. Else, for one with both a sprite for above
(`+0xb8`) and one for below (`+0xe8`), the first when it stands more than `d` higher than the player and the second when
more than `d` lower; else its own (`+0x30`). `d` is `GameFormula` 1134 `datafloat0`, 10 (also without the row).

**The paint** (`FUN_140773320`). Of each group, an object's or all of a unit's, the first one that is not hidden
(`+0x178`) and whose flag 0x20 (`bAboveOverlay`) is the pass's:

- past the edge, nothing with flag 0x2 (`bNeverShowOnEdge`); else the edge sprite at its own size, turned about its
  hotspot by the angle, in the edge's colour;
- on the map, nothing with flag 0x1 (`bOnlyShowOnEdge`); else the sprite in the object's colour, over a square with half
  the side `radius / scale` with flag 0x40, 16 with 0x10, 12 with 0x8, 8 with 0x4, else at its own size by its hotspot, or
  centred when that is (0, 0). Then the object's text (`+0x20`) in white, centred.

**The lines** (`FUN_140773a90`, `AddLine`): a rect as long as the line and as high as its width, in its colour with the
sprite `LineFill`, turned about the start's place; then, two depths higher, a sprite in white at each end. The
record has the start at `+0x10`, the end `+0x20`, the width `+0x30`, the colour `+0x40`, the sprites `+0x50`, `+0x80` and `+0xb0`, and the length
`+0xe0`.

## 7. The natives

| Native | What it does |
|--------|--------------|
| `CreateOverlayType()` (`FUN_1406c0270`) | counts `+0xa50` up and gives it: 6 first. 5 for another window |
| `AddObject(eType, tLoc, strName, tInfo, tOptions, bHidden, userData)` (`FUN_1406c0540`) | gives the object's id |
| `AddUnit(unit, eType, tInfo, tOptions, bHidden)` (`FUN_1406c02d0`) | gives the object's id; it has no user data |
| `AddQuestIndicator(quest, strText, tInfo, tOptions, bHidden)` (`FUN_1406c1640`) | objects of type 3 with the quest as user data, `strText` over them and the objective's text as name: at the four `worldLocationsIdIndicator` of each objective of an active quest that is open and not complete (`FUN_140553790`, `FUN_1405510d0`), and for an Achieved quest (state 2) at its receivers (`FUN_14054f5e0`). No result |
| `AddPathIndicator(mission, tInfo, tOptions, bHidden)` (`FUN_1406c1040`) | objects of type 2 with the mission as user data and its name: at the places of a mission that is not complete (`FUN_14056c320` with 0) whose `WorldLocation2.radius` is at most `GameFormula` 1039 `datafloat0`, 5 (also without the row). No result |
| `HideObjectsByType(eType)` | sets `+0x178` of all of the type |
| `ClientPointToWorldLoc(x, y)` (`FUN_1406c2200`) | `{ x, y, z }`: `player + (point - size / 2) * scale` for x and z, whatever the rotation, and the player's height |
| `SetMapOrientation(n)` (`FUN_1406c24e0`) | `+0x8fc`, only when it has an argument |
| `AddLine(tStart, tEnd, fWidth, crColor, strStartSprite, strEndSprite)` (`FUN_1406c2550`) | adds a line (§6) |

Both indicators leave out a place whose zone does not pass `FUN_14043edc0(world, zone, place's worldZoneId)` with the
player's zone `world + 0x7150`, the test `Unit:IsVisibleOnCurrentZoneMinimap` (`FUN_140661590`) makes of a unit's zone.
Each new object is laid out at once (`FUN_140770fc0`).

**The zone test** (`FUN_14043edc0(world, zone, other)`) `[code]`. The same zone passes; an `other` without a node in the zone
tree does not. Else, with `k` the bit `WorldZone.flags & 8` of `other`, it goes up from `other` as long as the parent has the
same `k`, to a zone `top`. `zone` must be `top` or below it (`FUN_1403c9450`) and be reached from `top` down through zones that
all have the same `k` (a search in breadth). So a zone with flag 8 (620 of the 3,436 rows) and what lies under it are a map of
their own. A location without a zone (`worldZoneId` 0) shows nowhere.

**What marks a quest's targets.** The window draws no indicator of its own: its update calls none of the quest functions.
The places come from `AddQuestIndicator`, whose `strIconEdge` is the arrow at the edge, and the units from their
activation rows 95 to 98, which `Unit:GetMiniMapMarkers` names ([minimap-markers.md](minimap-markers.md) §1) and the
addon shows on the map only (`bNeverShowOnEdge`) `[lua]`. A public event's places come from `AddObject` with
`PublicEvent:GetLocations()` and `PublicEventObjective:GetMapRegions()`.

`tInfo` `[data]` (the stock MiniMap addon): `strIcon`, `crObject`, `strIconEdge`, `crEdge`, and for quests
`strIconAbove` and `strIconBelow`.

## 8. The mouse

Vtable `+0x140` (`FUN_1406bfa00`): button 1 in the window sends client message 0x459 with the world place under it and
fires `ZoneMapPing`.

Vtable `+0x150` (`FUN_1406bfb80`), the wheel: with the mouse outside the client rect (`FUN_140001d30`) it is the plain
window's (`FUN_1400d2660`). Inside, a turn up (above 0) takes 0.25 off the zoom level `+0x754`, at least -1
(`FUN_1406c0120`), and any other adds 0.25, at most 1 (`FUN_1406c0170`); both set the scale `+0x750` to 2 to the power
of the level and lay the objects out again (`FUN_1406bfd00`). Then `FUN_1406bcfb0` holds the scale: when the larger of
`+0x988` and `+0x98c` times the scale is more than twice `DAT_140c4ad08`, the scale becomes that limit over the size
and the level the step of 0.25 in -1..1 whose scale is nearest. It returns 0, so the window's `MouseWheel` does not fire.

## 9. Openstar

Built: the tiles, the mask, the opacity, the zoom, the three orientations, the sky's tint, the marker, the cone, the
compass sprites, and the objects with every native of the class but the four for lines.

It differs in how it draws: there is no target for the map pass. Each thing is multiplied by the mask as it is drawn on
the screen, which only shows where things overlap on the mask's falloff or in a window that is see-through. The
composite's luminance rule is left out, as everything it draws is opaque (it matters to an interior's picture). A tile
that is still loading, or that the map does not have, is black.

Not built:

- interiors (step 3 of §4): the terrain's tiles show there too;
- the lines (`AddLine`, `RemoveLine`, `GetLineInfo`, `RemoveAllLines`); no stock addon calls them;
- the ping (§8), and `FUN_1406bcfb0`'s hold on the scale after the wheel.

The wheel is built. **PROVISIONAL**: how it reaches the window is not traced. The stock form gives the map
`IgnoreMouse` and lays a plain window over it, so it is given to every shown minimap under the mouse in the form the
mouse is over.

Which units the stock addon puts on it, and with which icon, is in [minimap-markers.md](minimap-markers.md).

**PROVISIONAL**:

- `DAT_140c777d0` is black with alpha 1, so that past the tiles the map is black; its value is not read. The texture
  coordinates `DAT_140c4ae28` and `+ DAT_140c4adc8` are 0 and 1.
- The vector at `+0x90` of the light block is the directional light's colour. The block holds the harmonics before it
  and the sun's own colour at `+0xa0`, as the frame's lighting does (`FUN_1407c4fc0`).
- `strIconAbove` and `strIconBelow` are the sprites at `+0xb8` and `+0xe8`, by their names; the other `tInfo` keys as on the
  zone map (`FUN_140770630` is not read). No option is known to set flag 0x40, so an object's radius does not show.
- The angle of a direction is taken clockwise from up; its arguments are lost in the pseudocode.
- `ZoomOut` adds 0.25.
- The name of a quest indicator is the objective's text as `Quest:GetVisibleObjectiveData` gives it.
- `RemoveObject`, `RemoveUnit`, `RemoveAllObjects`, the `Remove`, `Show` and `Hide` natives by type and user data and
  `GetObjectsAtPoint` do as the zone map's of the same names. The tooltip of the window gets
  `GenerateTooltip(TooltipGenerateType_Map, x, y)`, as the stock addon wants it.
- A `Mask` that does not load hides the map; without the attribute it is square.

## Not read

`FUN_140775350` (`GetObjectsAtPoint`), `FUN_140770630` (`tInfo`), `FUN_140774a40` (a new line's result),
the natives at `0x1406c0b80` to `0x1406c0d30`, `0x1406c21a0`,
`0x1406c2880` to `0x1406c29c0` and `0x1406c2ac0` to `0x1406c2cd0`; what vtable `+0x138` (`FUN_1406bf980`) tells the
script; `DAT_140c4ad08`, `DAT_140c777d0`, `DAT_140c4ae28` and `DAT_140c4adc8`.
