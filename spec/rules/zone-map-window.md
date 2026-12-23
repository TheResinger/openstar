---
title: The Zone Map Window (what it draws, in which order and from what)
status: partial
date: 2026-12-22
client_functions:
  - FUN_140528300
  - FUN_14052a8c0
  - FUN_14052bd40
  - FUN_14052e160
  - FUN_140536ec0
  - FUN_14052b440
  - FUN_14052b810
  - FUN_14052b130
  - FUN_14052b1a0
  - FUN_14052ab00
  - FUN_14052d5c0
  - FUN_14052d8a0
  - FUN_14052db00
  - FUN_14052de20
  - FUN_1405286f0
  - FUN_140528bd0
  - FUN_140529ff0
  - FUN_14052f370
  - FUN_14052f4e0
  - FUN_14052fc40
  - FUN_140530160
  - FUN_140531cb0
  - FUN_140531fb0
  - FUN_140532e50
  - FUN_140533770
  - FUN_140535130
  - FUN_140535a60
  - FUN_140770e90
  - FUN_140770fc0
  - FUN_1407711c0
  - FUN_140772c80
  - FUN_140773080
  - FUN_140773320
  - FUN_140773a90
tables:
  - MapZone.tbl
  - MapContinent.tbl
  - MapZoneHex.tbl
  - MapZonePOI.tbl
  - MapZoneSprite.tbl
---

# The Zone Map Window (`WildStar64.exe` Build 16042)

The `ZoneMapWindow` control of the ZoneMap and TaxiMap addons. `FUN_14052bd40` is its paint. Which zone it shows is in
[map-zones.md](map-zones.md). Openstar: `openstar-ui`'s `zone_map` (what is drawn), `openstar-lua`'s `zone_map` and
`window` (from what), and `ui_zone_map.rs` / `ui_zone_map.wgsl` in the client (the hexes).

`[capture]` below is one screenshot of the unmodified client: Northern Wilds (zone 1) in the Scaled mode, in a window
of 1758 x 971 pixels.

## 1. The window's fields `[code]`

| Offset | Field |
|-------:|-------|
| `+0x2cc`..`+0x2d8` | the client rect |
| `+0x408` | the player arrow's sprite (`SetPlayerArrowSprite`), first `sprMap_PlayerArrow` |
| `+0x438` | the sprite behind a label, `sprMap_LabelBacker` |
| `+0x470` | the labels' colour (`SetLabelTextColor`), first the one at `DAT_140b7b6f0` (not read) |
| `+0x480` / `+0x4a8` | the loaded map zone / its continent |
| `+0x4b0` | the sprites of the points of interest |
| `+0x4c0` | ghost mode (`SetGhostWindow`) |
| `+0x4e0` / `+0x4e4` | the pan, in map pixels |
| `+0x4f0` | the display mode: SuperPanning 1, Panning 2, Scaled 3 (the first), Continent 4, World 5 |
| `+0x500`..`+0x514` | the bounds of the world shown |
| `+0x520` | the player's position |
| `+0x530` / `+0x534` / `+0x538` / `+0x53c` | show the labels (`ShowLabels`) / the player / the level bands' labels (`ShowLevelBandLabels`) / the points of interest (`TogglePOIs`). At first the player and the points show, the labels do not |
| `+0x548` | a byte per hex; a point of interest needs its hex's to be set |
| `+0x560` | the objects and regions of each zone, by zone id |
| `+0x580` | the number of overlay types, 5 before `CreateOverlayType` adds any |
| `+0x588` / `+0x590` / `+0x598` / `+0x5a8` | the textures: the zone's art, the zone's hexes, the palette, the overlay's hexes |
| `+0x5c0` / `+0x5f0` | the sprites left and right of a continent, `sprMap_SuperMapEdgeLeft` and `sprMap_SuperMapEdgeRight` |
| `+0x620` | the overlay's hexes are to be written again |

The first values are the constructor's (`FUN_140528bd0`). Setter names are matched by their use in the stock addon
where the setter itself was not read.

### 1.1 Asking about zones `[code]`

- `GetZoneInfo([id])` (`FUN_14052f370`): the table of [map-zones.md](map-zones.md) §4, of the loaded zone without an id
  or with a negative one. Nothing for a zone that has no table.
- `GetAllSubZoneInfo(id)` (`FUN_14052f4e0`): nothing when the zone is unknown or has a parent itself. Otherwise a list of
  the tables of its child zones whose `flags` have bit 1 clear and whose `prerequisiteIdVisibility` is 0 or met. In the
  data that is few: all but six of the 384 zones with a parent have the bit `[data]`.
- `GetContinentInfo(id)` (`FUN_14052fc40`): `id`, `strName` and `bCanDisplay` (bit 2 of `MapContinent.flags`); an empty
  table for an unknown continent.
- `CanZoomZone()` (`FUN_140530160`): with a zone loaded, whether 2048, or 4096 in the SuperPanning mode, is more than the
  client rect's width or height.
- `IsShowPlayerOn()` (`FUN_14052ec80`): `+0x534`.

### 1.2 Whether the player shows `[code]`

`FUN_140529ff0` gives `+0x534`: 1 without a loaded zone; 0 without a player; and then

- outside a building (what the scene's slot `0x1c8` finds at the player, `0.1` up): 1 over a zone without a parent, and
  over one with a parent only when the player's zone (`FUN_14052b8d0`) is that very zone;
- inside: 0 in the Continent mode; 1 when the building has no row (`FUN_14024db80`) or the row's `+0x1c` has bit 1; else
  only over a zone with a parent.

`SetZone`, `SetDisplayMode` and the frame update (`FUN_140529e90`) work it out again, and fire
`ZoneMapPlayerIndicatorUpdated` with it when it changed.

## 2. The projection `[code]`

- The zone's edges are those of `FUN_14044a3b0` ([map-zones.md](map-zones.md) §4), `W` by `D` world units.
- `FUN_14052b130`: a map pixel is `max(W, D) / 2048` world units.
- `FUN_14052b810`: the zone covers `[mx, my, 2048 - mx, 2048 - my)` of its art, `mx = (int)((2048 - W / scale) / 2)` and
  `my` likewise.
- `FUN_14052b440`, the drawn rect. In the panning modes, or when the map's size fits the client rect both ways: centred
  on each axis it fits, the client's edges on the other. Otherwise the client rect letterboxed to the map's aspect. In
  the Continent mode the map's size is the continent's image (`+0x40`, `+0x44`: `imageWidth`, `imageHeight`).
- `FUN_14052ab00`, a world position's pixel: `(int)((x - west) / s + 0.5) + left`, the same for z. `s` is `scale`,
  halved in SuperPanning; in the Scaled mode it is multiplied by 2048 over the drawn rect's longer side. The callers take
  the pan off in the panning modes, truncated.

- `FUN_140528300`, a continent: its art fills the drawn rect, and its hexes (`MapContinent.tbl` `hexMinX`.., the edges as
  for a zone) the part of it from `imageOffsetX`, `imageOffsetY` on, scaled with the art. `s` is that part's world width
  over its pixel width, for both axes. **PROVISIONAL**: the part's size (`FUN_140528400`) is not read. The width is
  taken as the image's less the offset on both sides, the height from it by the hexes' aspect. On four of the five
  continents with a map that also leaves `imageOffsetY` free below, to a percent; Arcterra (92) has an offset of its own
  kind, -60 by 160 `[data]`.

`[capture]` The hexes of `MapZoneHex.tbl` projected this way fall on the shot's hexes to the pixel.

### 2.1 Following the player `[code]`

The frame update (`FUN_14052a8c0`) compares the player's x and z with those it last saw (`+0x550`, first the origin). When
they moved by more than a threshold (`DAT_140c46288`, not read) it takes the new position into `+0x520`, works out §1.2
again, and in the panning modes `FUN_14052e160` centres the map on them, as `CenterOnPlayer` does, unless `+0x4c8` is
set. A player who stands still leaves the pan alone.

## 3. The hexes

Two passes over the drawn rect, the second one depth higher: `FUN_14052db00` for the zone's hexes and `FUN_14052de20` for
the overlay's `[code]`. The source rect is that of `FUN_14052b810`; in the panning modes it starts at its corner plus the
pan and is as large as the drawn rect, both halved in SuperPanning.

### 3.1 The hex textures `[code]`

- `FUN_14052d5c0` writes one texel per hex of the zone's bounds, as a number of palette row: with `n` overlay types
  (`+0x580`), `n` for a hex whose `MapZoneHex` `flags` have bit 0, else `n + 1` for one with neither bit 1 nor
  explored (slot `0x88`), else `n + 2`.
- `FUN_14052d8a0` does the same for the overlay when it is dirty: every hex is cleared to `n + 2`, then `FUN_140772c80`
  writes the hexes of the regions that are both visible (`+0xd8`) and highlighted (`+0xdc`): a hex gets the lowest of
  their types, whose row has the type's interior colour as the fill and its border colour as the edge.
- The palette (`+0x598`) has `n + 3` rows. A quarter in from the left is a row's fill, three quarters in its edge
  colour.

### 3.2 The shader `[data]`

`Shaders/ZoneMapPS` in the game's archives. Variants 0 and 2 draw the first and the second pass, 1 and 3 the same with
ghost mode's alpha (`DAT_140c4a0b0`, by a setting). Per pixel, with the world position `p` from the art's coordinate
`uv`:

1. The hex under `p`, by the formula of [map-zones.md](map-zones.md) §2, gives the row.
2. The rows of the eight points one screen pixel around `p`. Each that differs adds to the edge weight, 1 for a side
   neighbour and 0.5 for a corner one, up to 1. The edge has the colour of the lowest of the nine rows.
3. First pass only: the fill is lit. Each hex is a flat-topped bump lit from the north west: with `d` from the hex's
   centre, the slope is that of `(d / 32, 6)` normalised in the middle and goes to `(0, 0.75)` over the outer sixth, and
   the light is `0.707107 * (slope.y - slope.x)`. The whole falls off as `0.125 / |(0.5 - u, 0.25, 0.5 - v)|²`.
4. The colour is the fill mixed with the edge by the weight, then laid over the art by its alpha.

A texel past the texture reads 0, so outside the zone's bounds the second pass takes row 0.

### 3.3 The colours

**PROVISIONAL**: the function that fills the palette, `FUN_14052a510` by its place in the constructor, is not read. The
values are measured in the `[capture]`: divided by
the shader's light and falloff, each fill is the same everywhere to within a grey level.

| Row | Fill | Edge |
|-----|------|------|
| `n`, not in the zone | 38, 38, 38 | 89, 255, 255 |
| `n + 1`, unexplored | 26, 64, 64 | 0, 0, 0 |
| `n + 2`, explored | clear | not visible, nothing is higher |
| 0, outside the bounds (second pass) | 0, 0, 0 | clear |

So the bright line is the border of the zone, and the black one that between explored and unexplored hexes.

## 4. The art `[data]`

- A zone: `UI/Maps/<MapZone.folder>/UI_CRB_Revealed.tex`, 2048 x 2048.
- A continent: `UI/Maps/<MapContinent.imagePath>/UI_CRB_Revealed_0.tex`. Continents without an `imagePath` have none.

## 5. The order `[code]`

`FUN_14052bd40` draws, raising the depth by 1 before each step:

1. An empty drawn rect or bounds: the renderer's default sprite, and nothing else.
2. In the Continent mode with a texture: the side sprites `+0x5c0` and `+0x5f0`, then the continent's art stretched to the
   drawn rect (`FUN_1405286f0`). Otherwise the hexes and art of §3.
   A side sprite is as high as the drawn rect, as wide as its own aspect makes it, and stands against the rect's side.
3. The regions' markers (`FUN_140773080`): for each visible region (`+0xd8`) the object at `+0x60`, or `+0x68` while it is
   highlighted (`+0xdc`).
4. The objects (`FUN_140773320`, §6), then the lines (`FUN_140773a90`). In the Continent mode those of all the
   continent's zones.
5. The points of interest (§7), not in the Continent mode, and only with `+0x53c` set (`TogglePOIs(bShow)`,
   `FUN_140536ec0`).
6. The level bands' labels, "%u - %u". `MapZoneLevelBand.tbl` is empty in build 16042 `[data]`.
7. The player: with `+0x534` set and a continent that holds the current world (slot `0x40`), the sprite `+0x408` by its
   hotspot at the pixel of `+0x520`, turned by `2 * pi - facing` (`DAT_140c46348`, unit `+0x12c0`), in white. `[capture]` It is the stock addon's
   `sprMap_PlayerArrow`: a small green arrow, a ring that pulses, and a white arrow that flashes over it.

The control draws no text of its own: the form's `TextId="OK"` never shows.

## 6. Objects and regions `[code]`

The natives, with the names the stock addons give the arguments `[addons]`:

| Native | Arguments |
|--------|-----------|
| `CreateOverlayType` (`FUN_140531cb0`) | `crBorder, crInterior, strSprite, strSpriteLit`; gives the new type's number, 6 for the first |
| `SetOverlayTypeInfo` (`FUN_140531fb0`) | `eType` and the same four |
| `AddObject` (`FUN_140532e50`) | `eType, tLoc, strName, tInfo, tOptions, bHidden, userData`; gives an id |
| `AddUnit` (`FUN_140535130`) | `unit, eType, tInfo, tOptions, bHidden, userData`; gives an id |
| `AddRegion` (`FUN_140533770`) | `eType, nWorldZoneId, tHexes, userData, tIndicator, strText`; gives an id, or nothing for a negative type or no hexes. Hexes outside the zone (`MapZoneHex.flags` bit 0) are dropped |
| `SetObjectsVisibility` (`FUN_140535a60`) | `tTypes, tShowUserData, tHideUserData`: with the first list only the objects and regions of its types show, then those with the user data of the second list show and those with the third's hide |

An object or region belongs to one map zone, the loaded one unless its user data, the unit or `nWorldZoneId` names
another, and shows only while that zone, or its continent in the Continent mode, is on the map.

`tInfo` has `strIcon`, `crObject`, and for the map's edge `strIconEdge` and `crEdge`. A region's marker is its type's
sprite, at `tIndicator`; the lit one while the region is highlighted.

Objects are kept in groups, all of a unit's in one; of each group only the first one not hidden (`+0x178`) is drawn, objects "above the overlay"
(flag `0x20`) in a pass of their own. The flags at `+0x158`:

| Bit | Meaning |
|----:|---------|
| `0x1` | `bOnlyShowOnEdge`: not drawn while it is on the map |
| `0x2` | `bNeverShowOnEdge`: not drawn while it is off the map |
| `0x4` / `0x8` / `0x10` | `bFixedSizeSmall` / `Medium` / `Large`: a square of half the side 8 / 12 / 16 (`DAT_140b4f258`) |
| `0x20` | `bAboveOverlay`: in the pass above the overlay |
| `0x40` | a radius: a square of half the side `+0xb0` over the scale |

Without a size bit the sprite is drawn at its hotspot, or centred when that is (0, 0). A region's marker needs one of the
fixed sizes. The tint is `+0x90`, or `+0xa0` when `+0x150` is set. The text `+0x20` is centred in white.

`FUN_1407711c0` puts an object on the map. With `(x, z)` its place from the middle of the drawn rect in pixels, and `w`
and `h` half the rect's sides less 20: past `h` it is moved along its line from the middle to `|z| = h` when `|x|` is then
within `w`, else past `w` to `|x| = w` when `|z|` is then within `h`. A moved object is off the map: it gets the edge
sprite and colour (`FUN_140770e90`), in its own size over its hotspot and turned to point away from the middle.

**PROVISIONAL**

- The pseudocode of `FUN_1407711c0` uses `h` where `w` is meant in the second case, as if x were held to the height. Both
  are followed as written; in a map wider than high such an object stops short of the side.
- The two arguments of its angle are lost. The edge sprites point up from their hotspot, so they are turned from north
  to the object.
- `tInfo` and `tOptions` are read by functions not seen (`FUN_140770630`, `FUN_140770490`). A missing colour is taken as
  white; no option is known for bit `0x40`.
- A region's marker is 32 pixels square, starts visible and is not highlighted. `[capture]` The three Scientist missions'
  icons are 32 pixels square at the missions' indicators, and their hexes are not lit.

Not read, and built from their names and the stock addons' calls: `RemoveObject`, `RemoveUnit`, `RemoveAllObjects`,
`RemoveAllRegions`, the `Remove`, `Show`, `Hide`, `Highlight` and `Unhighlight` natives `...ByType` and `...ByUserData`,
`Get` / `SetObjectRadius`, `AddObjectByWorldLocId`, `GetObjectsAt` and `GetRegionsAt`.

## 7. Points of interest `[code]`

The zone's rows of `MapZonePOI.tbl` (slots `0x78`, `0x80`): `pos0` and `pos2` are the world x and z as signed integers,
`localizedTextId` the label, and `mapZoneSpriteId` the row of `MapZoneSprite.tbl` whose `spriteName` is the sprite.

- One is drawn when its pixel is in the client rect, its hex is explored and inside the bounds, and the hex's byte at
  `+0x548` is set. Loading a zone clears those bytes; what sets them is `FUN_14052a120`, which is not read. The frame
  update calls it once the art is loaded and whenever the zone's exploration changed.
- The sprite is drawn in white by its hotspot.
- The label shows with `+0x530`, or while the mouse is on the sprite: a box of the text's width + 40 by the font's line
  height + 15, its top at the point and centred on it, kept inside the client rect. The sprite `+0x438` is stretched over
  the box and the text centred in it in the colour `+0x470`, in the window's font.

`[capture]` "Crash Site" and "Landing Site" match in place, box and sprite.

## 7a. The wheel (vtable `+0x150`, `FUN_14052e4a0`) `[code]`

A window that is not enabled (`+0x1c` bit 7) leaves it to the plain window (`FUN_1400d2660`), and class flag bit 0
(`+0x298`) turns it off. A turn down (below 0) takes the display mode `+0x4f0` one up, at most to the maximum `+0x4f8`;
any other takes it one down, at least to the minimum `+0x4f4`. When that changes the mode:

1. the world place under the mouse is taken first (`FUN_14052af60` of the point less the client's corner);
2. into a panning mode (below 3) the pan becomes that place's map pixel (`FUN_14052ab00`) less half the drawn rect
   (`FUN_14052b440`), the drift `+0x4e8` is zeroed and `FUN_14052e280` holds the pan;
3. into the Scaled mode (3) the pan and the drift are zeroed; on a turn up with a continent (`+0x4a8`) the zone
   under the mouse (`FUN_140449420`) is loaded (`FUN_140529b60`). `ZoneMapWindowChange` does not fire: the client
   compares the zone with the loaded one (`+0x480`) after loading it, when they are the same;
4. `FUN_140529f90`, then `ZoneMapWindowModeChange` fires with the mode and `+0x400` is set to 1.

It returns 0, so the window's `MouseWheel` does not fire. The stock addon's handler of `ZoneMapWindowModeChange`
(`OnMouseScroll`) sets its buttons to the mode.

The left button down (`FUN_14052e790`) in the Continent mode (4) with a minimum under 4 loads the zone under the mouse and
sets the mode to 3. For another zone than the loaded one it fires `ZoneMapWindowChange` (`Si`) with the continent's name and
the new zone's id, then `ZoneMapWindowModeChange`; for the loaded one it zeroes the pan and fires the second alone. Without a
zone there nothing happens. Then the plain window gets the button. No stock addon listens to `ZoneMapWindowChange` `[lua]`.

**The zone under the mouse** (`FUN_140449420(manager, continent, hex)`) `[code]`: of the continent's zones in the manager's
order, those without a parent whose bounds hold the hex; the first whose `MapZoneHex` row there does not have flag 0x1
([map-zones.md](map-zones.md) §1), else the last of them.

**PROVISIONAL**: no attribute is known for class flag bit 0. `FUN_140529f90` is not read.

## 8. Openstar

The wheel and the click of the Continent mode are built; the player indicator is worked out again in place of
`FUN_140529f90`.

Built: the art and the hexes in the modes 1 to 3, following the player, the continent's art with its sides, the objects, units and regions of §6, the points of
interest and their labels, and the player.

**PROVISIONAL**

- The player's zone of §1.2 is taken as `GetCurrentZoneMap`'s search, and a continent holds a world when one of its zones
  is joined to it. Whether the player is inside a building is not known, so those rules are not applied.
- Which zone an object belongs to when its user data is a quest, a mission or an event (`FUN_14052b980`,
  `FUN_14052bab0`) is taken as the loaded zone when it holds the place, else the zone found there.
- The byte at `+0x548` is taken as set.
- Ghost mode is only remembered (`SetGhostWindow`, `IsShowingGhostWindow`): its alpha table `DAT_140c4a0b0` is all zero in
  the file, and what writes it is not read.
- Any move of the player centres the map (§2.1).

Not built: the lines, and dragging the map with the mouse.
