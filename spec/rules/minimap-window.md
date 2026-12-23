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
  - FUN_1403e70d0
files:
  - UI/MiniMap/MiniMap.xml
  - Map/<asset>/<name>.<xx><yy>.tex
---

# The Minimap Window (`WildStar64.exe` Build 16042)

The `MiniMapWindow` control of the MiniMap addon: vtable `0x140b70300`, Lua class `Apollo.MiniMapWindow` (pushed by
`FUN_1406bc0b0`, 25 natives in the table at `0x140c5e2a0`, `docs/lua_api_catalogue.md`). It is not the
`ZoneMapWindow` of [zone-map-window.md](zone-map-window.md): it draws the terrain's own map tiles, not the zone's
art and hexes. `[code]` unless marked.

Openstar: not built. The window shows its ring and buttons and the world shows through (#314).

## 1. The form

`MiniMap.xml`'s control `MapContent` `[data]`: `Mask="ui\textures\UI_CRB_HUD_MiniMap_Mask.tex"`,
`CircularItems="1"`, `ItemRadius="0.700000"`, `MapOrientation="0"`, `MaintainAspectRatio="1"`.

`FUN_1406bc4a0` reads `CircularItems`, `ItemRadius`, `MapOrientation` and `Mask`, and loads four sprites by name:
`sprMM_PlayerMarker`, `MiniMapCameraCone`, `MiniMapCompass` and `MiniMapCompassOverlay`.

## 2. The window's fields

| Offset | Field |
|-------:|-------|
| `+0x400` | the objects' state, given to `FUN_140773e50`, `FUN_140773320` and `FUN_140773a90` |
| `+0x750` | scale, `f32` |
| `+0x754` | zoom level, `f32` in -1..1 |
| `+0x760` | the player's position last seen |
| `+0x770`, `+0x774` | the area tile the textures were last loaded for |
| `+0x780` | nine 0x20-byte tile records |
| `+0x8a0` | nine tile textures, three rows of three |
| `+0x8fc` | orientation mode (§4) |
| `+0x908` | the mask texture |
| `+0x910` | the final render target, the window's size |
| `+0x918` | the map pass's render target |
| `+0x920` | a one-pixel colour texture (`FUN_1406bfc00`) |
| `+0x928`, `+0x930` | the interior pass's colour and depth targets |
| `+0x970` | the interior object last drawn |
| `+0x980` | the composite shader |
| `+0x990`, `+0x9c0`, `+0x9f0` | the player marker, camera cone and compass sprites |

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
   so `Map\<asset>\<name>.<xx><yy>.tex`. `[data]` `Map/Eastern` holds 665 such textures for its 665 areas, each
   174,888 bytes.
3. **Interiors** (`FUN_1406bd700`). When the player stands inside an interior object (`world + 0x7248` vtable
   `+0x1c8` at the position raised 0.1, unless its definition's flags have `0x800`), that object is drawn from above
   into `+0x928` with an orthographic projection (`2 / (width * scale)`, `2 / (height * scale)`, depth from the
   object's bounds). The picture is kept while the player stays within 24 % of the target's size of where it was
   drawn.
4. **The map pass** (`FUN_1406be680`), into `+0x918`:
   - With no interior object, the nine tiles as quads around the window's centre, turned by the rotation. A tile's
     side on screen is `floor((1 / scale) / (512 / DAT_140c4ad08) * 512 + 0.5)` pixels. They are lit by the sky: the
     world's spherical harmonics (`world + 0x7248` vtable `+0x28`) evaluated along `DAT_140c77870`, plus
     `DAT_140c777d0`, with the square root of each channel, and `(0.4, 0.4, 0.4)` when its squared length is at most
     0.0289. That colour is the pass's shader constant `0x10`.
   - With one, its picture from `+0x928`.
   - The objects (`FUN_140773320`, then `FUN_140773a90`).
   - The player marker turned by the rotation less the unit's facing, the camera cone turned by the camera's yaw,
     and the compass.
5. **The composite**, into `+0x910` with the shader at `+0x980`: texture 0 is `+0x920`, 1 the map pass, 2 the mask.
   The window's opacity is the colour's alpha.

## 5. Zoom

`SetZoomLevel(v)` (`FUN_1406c2020`): `v` is clamped to -1..1 and kept at `+0x754`; the scale at `+0x750` becomes
`2 ^ v` (`FUN_1408fbfc0(2.0, v)`), and the objects are laid out again.

## Not read

The composite shader's body and what the colour texture at `+0x920` holds; `DAT_140c4ad08`; the objects
(`FUN_140773320`, `FUN_140773a90`, `FUN_140773e50`: where an object is put, `CircularItems` and `ItemRadius`, the
overlay types); the natives; the mouse (vtable `+0x138` `FUN_1406bf980`, `+0x140` `FUN_1406bfa00`, `+0x150`
`FUN_1406bfb80`); and the tile records at `+0x780`.
