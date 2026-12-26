---
title: Structures (.i3): the index and sector files of buildings, caves and dungeon halls, and how they are drawn
status: derived
date: 2026-12-24
client_functions:
  - FUN_140356560
  - FUN_140366730
  - FUN_140372af0
  - FUN_140391230
  - FUN_140391300
  - FUN_1403914b0
  - FUN_1403915c0
  - FUN_1403916d0
  - FUN_1402c9270
  - FUN_1402c9db0
  - FUN_1402c91b0
  - FUN_1402c8f30
  - FUN_1402ca530
  - FUN_1402ca5e0
  - FUN_1402ca6c0
  - FUN_1402cb440
  - FUN_1402cb820
  - FUN_1402cd410
  - FUN_1402cf690
  - FUN_1402cf8d0
  - FUN_1402cfa10
  - FUN_1402d07f0
  - FUN_1402d0e00
  - FUN_1402d1210
  - FUN_1402d1280
  - FUN_1402d2550
  - FUN_1402d28b0
  - FUN_1402d2e30
  - FUN_1402d3300
  - FUN_1402d35b0
  - FUN_1402d3720
  - FUN_1402d4020
  - FUN_1402d4800
  - FUN_1402d4f90
  - FUN_1402d51c0
  - FUN_1402d5f00
  - FUN_1402d6030
  - FUN_1402d8010
  - FUN_1402d9150
  - FUN_1402d9440
---

# Structures (`.i3`)

A structure is large fixed geometry: a building, a cave, a dungeon hall. It is one **index** file and, beside it, one
file for each of its **sectors**, its rooms and its outside. A map's `.area` places a structure by its index (record
type 1), or by a `.dgn` that names the index and dresses it (type 3; not described here).

The layouts come from the two fix-ups, `FUN_1402c9270` and `FUN_1402d2e30`, which give every array's element size and
nesting `[code]`; the meanings from the functions that use the loaded data `[code]`, and where it says so from the 1,704
files in the archives (413 indexes, 1,291 sectors) `[data]`. `openstar-vfs` reads both files (`i3.rs`).

## 1. Common to both files

- Little-endian. `u32` signature, `u32` version, then the header's fields.
- An **array** is 16 bytes: `u32` count (the four bytes after it are not read), `i64` offset. A header's offsets count from
  the header's end: `0x170` in an index, `0x1B0` in a sector. An array inside a record counts from the end of the table
  that holds the record, rounded up to 16.
- Text is UTF-16 with a closing NUL, which the count includes.
- Positions are in metres in the structure's own frame, y up. Triangles are counter-clockwise seen from the front
  `[data: 99.8 % of 14.8 million agree with their normals]`.
- A **placement** is 48 bytes: position (3 floats and a pad), scale (the same), rotation (quaternion x, y, z, w), as
  `FUN_1402cf690` composes it: scale, then rotation, then position.

A file that fails to load is replaced with an empty one (`FUN_1402c9db0`, `FUN_1402d3300`), so the structure or sector is
just not there.

## 2. The index (`FEDI`, `0x49444546`, version 41)

| Offset | Type | Meaning |
|---|---|---|
| `+0x0C` | u32 | `WorldSky.tbl` id for the sectors that name none (§4); 0 in every file |
| `+0x1C` | u32 | `WorldZone.tbl` id, the same; 0 in every file |
| `+0x20` | array, `0x40` | **sectors** (§2.1) |
| `+0x30` | array, `0x90` | **portals** (§2.3) |
| `+0x40` | array, `0x58` | **looks** (§2.2) |
| `+0x50` | array, `0x02` | unknown; empty in every file |
| `+0x60` | array, `0x40` | **props** (§2.4) |
| `+0x70` | array, `0x28` | **prop dressings** (§2.4) |
| `+0x80` | array, `0xB0` | **lights** (§2.5) |
| `+0x90` | array, `0x20` | the lights' textures, as a look's; empty in every file |
| `+0xA0` | array, `0x40` | **attachment points** (§2.6) |
| `+0xB0` | array, `u16` | attachment id to its record, `0xFFFF` for none |
| `+0xC0` | array, `0x38` | **hooks** (§2.6) |
| `+0xD0` | array, `0x08` | by hook type: first (`u32`) and count (`u32`) in `+0xE0` |
| `+0xE0` | array, `u16` | hook records, by type |
| `+0xF0` | array, `u16` | hook id to a record, `0xFFFF` for none |
| `+0x100` | array, `u32` | strings: names like sectors', 92 of the 391 of sectors that exist. Use unknown |
| `+0x110` | array, `u32` | unknown; empty in every file |
| `+0x120` | array, `u16` | all the strings, one after another |
| `+0x130` | array, `u32` | where each string starts in `+0x120`, in UTF-16 units. "String" below is an index into this |
| `+0x140`, `+0x150` | 3 floats each | bounds of the whole structure |

The other header words are 0 in every file.

### 2.1 Sectors

| Offset | Type | Meaning |
|---|---|---|
| `+0x00` | u32 | string: its name, e.g. `Sector_Exterior` |
| `+0x10`, `+0x20` | 3 floats each | its bounds, the same as in its file `[data: all]` |
| `+0x30` | u32 | bit 0: it is an outside, as in its file (§3) `[data: all]` |

The file is `<index's name>.<sector's name>.i3` in the index's folder (`FUN_1402c9db0`):
`STR_Housing_Extravaganza_000.i3` has `STR_Housing_Extravaganza_000.Sector_Exterior.i3`. All the sectors are asked for as
soon as the index is in; each is read when it arrives.

### 2.2 Looks (the "passes")

A look is a whole set of materials. The first is `Default_Pass`; the others go by a dressing's name (`Winterfest`,
`HousingExtravaganza`). All of a structure's looks have as many materials, in the same places `[data: all]`, and a sector says
which of its ranges each look draws (§3.3). So "pass" has nothing to do with the renderer's passes.

`FUN_1402cb820` picks the look whose name has the hash the structure was made with, else the first. The hash is
`h = h · 0xAA7F8EA9 + unit` over the name's UTF-16 units from 0, its low 32 bits. **PROVISIONAL**: who sets the wanted
hash is not traced.

| Offset | Type | Meaning |
|---|---|---|
| `+0x00`, `+0x04` | u32 | 0; 0 to 107 with no reader found |
| `+0x08` | array, `u16` | the name |
| `+0x18` | array, `0x28` | materials |
| `+0x28` | array, `u16` | unknown: 5 units in 115 of 754 looks, else empty |
| `+0x38` | array, `0x20` | textures |
| `+0x48` | array, `u16` | unknown; empty in every file |

A **texture** is an `.m3`'s: `+0x00` u16 slot (`0xFFFF`), `+0x02` u16 (0 colour, 1 normal), `+0x04` u32 address modes,
`+0x08` f32 texels to a unit, which the streaming goes by (`0x1402d7d40`), `+0x10` array of `u16` with the path.

A **material** is an `.m3`'s without its first eight bytes:

| Offset | Type | Meaning (`FUN_1402d8010`) |
|---|---|---|
| `+0x00` | u32 | 0 |
| `+0x04` | u32 | flags. `0x1`: the device's `+0x190` is given 7 in place of 3 (**PROVISIONAL**: the depth test). `0x2`: writes no depth and goes to the forward queue. `0x4`: drawn from both sides. `0x2000` and `0x4000` are set in 84 of 4,409; no reader found |
| `+0x08` | u32 | how the layers are combined, through `0x140b62cb8` to the pixel shader's family |
| `+0x0C` | u32 | blend, as an `.m3`'s: 0 opaque, 1 cut out, 2, 3, 4, 6 and 7 also used; §3.3 has their queues |
| `+0x10`, `+0x14` | u32 | the two lighting materials (constants `cb0[29].xy`) |
| `+0x18` | array, `0x128` | layers |

The families are 0, 4, 5, 6, 7, 8, 9, 9, 10, 10, 11, 11 for combine 0 to 11. Families 0 to 3 show layer 0, 1, 2 or 3 alone. For
combine 6 a range that shows one layer (§3.3) takes one of those in place of 9. That is most of them `[data]`.

A **layer** is an `.m3`'s 296 bytes (`FUN_1402c8f30` fixes up the same tracks): two `u16` textures, colour and normal; the
channels' sources, gates and tracks; the glow. Its `+0x124` is what it is made of, a `MaterialType.tbl`
id (`audio.md` §8.5). Its `+0x120` scales the texture coordinates by
`2^(mode − 3)` (the table at `0x140c58b38`: ⅛, ¼, ½, 1, 2, 4, 8, 16), so the usual 3 leaves them.
`InteriorPS` multiplies the coordinates by it and no more (`mul r0, v2, cb0[28].xxyy`), where an `.m3`'s are also shifted by
1 − the scale in v.

### 2.3 Portals

A flat polygon in an opening. Each opening has two records, one for each way through.

| Offset | Type | Meaning |
|---|---|---|
| `+0x00` | u32 | string: its name |
| `+0x04`, `+0x06` | u16 | the sector it is looked through from, and the one behind it |
| `+0x10` | placement | |
| `+0x40` | array, 16 bytes | the polygon's points (3 floats and a pad), in the placement's frame, z = 0 |
| `+0x50` | array, `u16` | triangles into them |
| `+0x60`, `+0x70` | 3 floats each | the points' bounds |
| `+0x80` | 4 floats | their plane: normal (0, 0, ±1) and distance |

`FUN_1402d5f00` makes an instance of each. The normal points away from the first sector
`[data: 1,732 of 1,845 inside sectors]`, and a portal takes no part unless the eye is on the first sector's side
(`FUN_1402d7360`, `n·eye + d ≤ 0`). It then clips the triangles by the view (`FUN_1402d6a30`) and gives the part of the
screen the opening leaves, cut down to the part the last one left; what is empty ends there. `FUN_1402d6c30` tests a ray against the
triangles and `FUN_1402d6f90` a box.

### 2.4 Props

The structure's own props (437 in 22 structures): `+0x00` string, the name; `+0x04` string, the `.m3` file; `+0x10`
placement.

A dressing is `+0x00` u32 (0), `+0x08` array of `u16`, its name, and `+0x18` array of `u16`, the props in it. Every index has
exactly one, `Default`, with all of them `[data]`. Which props stand in a sector is in the sector's file (§3.4). A `.dgn`'s props
come after these in the same numbering (`FUN_1402cd410`).

### 2.5 Lights

162 in 13 structures. `FUN_1402d2550` copies a record and `FUN_1402d28b0` makes the renderer's light of it (vtable `+0x10`), as
`FUN_1402fc240` does of a model's: the same descriptor, so the same light in all (`model-lights.md` §2 to §4) `[code]`.

| Offset | Type | Meaning |
|---|---|---|
| `+0x00` | u32 | string: its name |
| `+0x10` | placement | the scale (0.1 everywhere) is not used |
| `+0x40` | u32 | sector |
| `+0x44` | u32 | portal, `0xFFFFFFFF` for none (everywhere); kind 5 takes that portal's shape |
| `+0x48` | u16 | kind, 0 to 5: 0 (134 lights), 2 (22), 4 (5), 3 (1). The table at `0x140b62bc8` makes the renderer's type of it: 0 to 4 are a model's, 5 is a portal's shape |
| `+0x4A` | u16 | copied, no reader found |
| `+0x4C`, `+0x4E` | u16 | textures, into `+0x90`; `0xFFFF` everywhere |
| `+0x54`, `+0x58`, `+0x5C` | f32 | for kinds 1 and 2 the first, the cone's tip; for kinds 3 and 4 the others, the beam's slants; 0 everywhere |
| `+0x60` | 3 floats | the ambient colour, times the structure's; most are black |
| `+0x6C` | 3 floats | the light's colour, times the structure's |
| `+0x78` | f32 | intensity, times the structure's |
| `+0x7C` | 4 floats | the edge: all four for kinds 2, 4 and 5, the first two for 1 and 3, none for 0. In kind 2 they are angles in radians |
| `+0x8C` | 4 floats | near begin and near whole (0.0001; 0.01 to 4), far begin and far end (0.0001 to 25.6; 6.4 and up) |

### 2.6 Attachment points and hooks

**Attachment point**: `+0x00` u16 id (`ModelAttachment.tbl`), `+0x02` u16 sector, `+0x10` placement.

**Hook**, where a housing plug or decor goes (3,365 in 24 housing structures): `+0x00` string, its name (`HOOK_Landscape373`);
`+0x04` u16 id; `+0x08` u16 `HookType.tbl` id; `+0x0A` u16 sector; `+0x0C` and `+0x10` u32 (1); `+0x18` array of
placements (one); `+0x28` array of bytes (one, 1).

## 3. A sector (`FEDS`, `0x53444546`, version 30)

| Offset | Type | Meaning |
|---|---|---|
| `+0x08` | u32 | `WorldSky.tbl` id, 0 for none (§4) |
| `+0x18` | u32 | `WorldZone.tbl` id, 0 for none (§4) |
| `+0x20` | array, `u16` | its name |
| `+0x30` | u32 | bit 0: it is an outside |
| `+0x38` | array, 12 bytes | positions, 3 floats |
| `+0x48` | array, `0x14` | the vertices' other attributes, as many (§3.1) |
| `+0x58` | array, `u32` | indices, three to a triangle |
| `+0x68` | array, `u16` | one a triangle (§3.2) |
| `+0x78` | array, `0x1C` | ranges (§3.3) |
| `+0x88`, `+0x98`, `+0xA8` | arrays, 8, 8 and 4 bytes | the kd-tree over the triangles (§3.5) |
| `+0xB8`, `+0xC8` | arrays, `u32` | the portals out of it and into it `[data: all]` |
| `+0xD8` | array, `0x10` | for each prop dressing, an array of `u16`: the props that stand here (§3.4) |
| `+0xE8`, `+0xF8`, `+0x108` | arrays, `u32` | its attachment points, lights and hooks |
| `+0x120`, `+0x130` | 3 floats each | its bounds |
| `+0x140` | array, `0x18` | two textures everywhere, `BLANK_Grey` and `BLANK_Red` (u32 number, array of `u16` at `+0x08`). No reader found |
| `+0x150` | array, 16 bytes | in 24 sectors, all rocks, chasms and the like: positions with a fourth value from 0 to 1. Use unknown |
| `+0x160` | array, `u16` | triangles into those |
| `+0x170` | array, `u16` | unknown; empty in every file |
| `+0x180` | array, `0x20` | for each look (§2.2), the ranges it draws: `+0x08` array of `u16`, the look's name; `+0x18` u32 first and `+0x1C` u32 count in `+0x190` |
| `+0x190` | array, `u16` | ranges |

### 3.1 Vertices

`FUN_1402d35b0` puts the position and the 20 bytes side by side into a 32-byte vertex, as they are. It is vertex class 14 of
`PTR_DAT_140c38350`: `POSITION` float3, `COLOR0`, `COLOR1`, `TEXCOORD0` half2, `TEXCOORD1` half2, `COLOR2`, the colours
`B8G8R8A8`, so a shader's x, y, z, w are bytes 2, 1, 0, 3. What they hold is what `InteriorVS` and `InteriorPS` do with
them:

| Bytes | Shader | Meaning |
|---|---|---|
| 0–3 | `COLOR0` | xy the tangent, zw the bitangent, octahedral |
| 4–7 | `COLOR1` | xy the normal, octahedral; `z + 256·w` the weights of layers 0, 1 and 2, five bits each from bit 10 down |
| 8–11 | `TEXCOORD0` | first texture coordinates |
| 12–15 | `TEXCOORD1` | second |
| 16–19 | `COLOR2` | `x + 256·y` a 5-6-5 colour, red highest, **doubled** by the shader, so 16, 32, 16 is neutral; z the weight of layer 3; w alpha |

The normal map gives `A·tangent + G·bitangent + z·normal`, as a model's does.

### 3.2 Triangles

The high byte is a **material** of the look: `FUN_1402d4020` reports what its layers are made of and their weights at the point
for a hit. It is set for undrawn triangles too, and for drawn ones it is their range's `[data: all]`.

The low byte says what the triangle is for. A ray asks for some of the bits; its own flags 1, 2, 4, 8 stand for these 1, 4, 2, 8:

| Bit | Meaning |
|---|---|
| `0x01` | drawn in the colour pass, as its range is `[data: all]` |
| `0x02` | what moves collides with it. The mover's query (`0x4041`) has bit `0x40`, for which a placed prop gives its collision, 4 (`FUN_140379200`); a prop that is a structure passes that on (`FUN_140378ff0`, the structure's vtable `+0x1A8`) to each sector's box query (`FUN_1402d0b00`, `FUN_1402d4550`), which asks the tree for this bit |
| `0x04` | what the camera is kept out of: its query (`0x4011`, `spec/rules/camera.md` §7) has bit `0x10`, for which a placed prop gives 2, and a sector's box query turns that into this bit (`FUN_1402d4550`). Nearly always with `0x02` |
| `0x08` | the shell around an inside sector, which says what is in it (§4). 723 of the 900 have undrawn triangles with it that bound the sector to within 5 % `[data]` |
| `0x10` | drawn into the shadow map, as its range is `[data: all]` |

### 3.3 Ranges

| Offset | Type | Meaning |
|---|---|---|
| `+0x00` | u32 | `0x1` lies on another surface: drawn later, with depth bias −8. `0x2` drawn in the colour pass, `0x4` into the shadow map |
| `+0x04`, `+0x08` | u32 | first and **last** index |
| `+0x0C`, `+0x10` | u32 | lowest and **highest** vertex |
| `+0x14` | u8 | material, `0xFF` for none |
| `+0x15` | u8 | 1 to 4: all of it shows that layer alone; 0: mixed. Read only for combine 6 (§2.2) |
| `+0x16` | u16 | 0 |
| `+0x18` | 4 × u8 | for each layer, 1: it takes the second texture coordinates (one bit each of the vertex shader's key) |

The ranges follow one another and cover all the indices and vertices `[data: all]`. Indices count from the sector's first
vertex.

`FUN_1402d3720` queues the ranges of the look in use:

1. One without a material is not drawn: invisible walls and shells. They are the ones with flags 0 `[data: all]`.
2. With `0x2` or `0x4` set, it is drawn only in the passes it names: `0x2` in the colour pass, `0x4` when the renderer
   is filling the shadow map (`+0x4B8` bit 2; `spec/rules/sun-shadows.md` §3). **195 ranges have `0x4` alone**: simple
   stand-ins for a detailed surface, which must not be seen.
3. In the colour pass blend 0 and 1 go into the first queue (the second with flag `0x1`, or when the structure is not
   fully opaque), 2 and 7 into the second, the other blends and material flag `0x2` into the sixth, the forward one.

`FUN_1402d9150` joins a look's ranges that are alike and next to each other in its list, and `FUN_1402d9440` copies their indices together, as `u16`
when the sector has less than 65,536 vertices.

### 3.4 Props

One list of `u16` for each of the index's prop dressings: which of its props stand in this sector. `FUN_1402d07f0` counts them,
`FUN_1402d0860` gives them, with those a `.dgn` adds.

### 3.5 The tree

A **node** is a float, the split, and a `u32`: bit 31 set makes it a leaf. Bits 0 and 1 are the axis, bits 3 to 30 a byte
offset: into the leaves (`+0x98`) for a leaf, else to the first of two nodes, the one above the split; the one below follows it.
A **leaf** is first and count (`u32` each) in the list of triangles at `+0xA8`. `FUN_1402d4f90` walks it for a ray (over
`FUN_1402d3e70`, which filters by §3.2's bits and keeps the nearest hit), `FUN_1402d51c0` for a box. Triangles hit by a ray
from behind do not count (`0x1402d3a10`).

## 4. The sky and zone inside

A sector's instance has a sky (`FUN_1402d1280`): the sector's `+0x08`, else the index's `+0x0C`, else **35**
(`Sky\Interoir_Test01.sky`). A `.dgn` dressing can name another by the hash of the sector's name (`FUN_1402cb820`). Of the 60 ids in the
files 58 are `WorldSky.tbl` rows, and they fit: `Interior_AlgorocMine_002`, `Interior_YetiIceCave_002`.

**What it lights** `[code]`. A sector that is no outside (§2.1, bit 0) is a room with a light of its own:

- `FUN_140372af0` works out the sky's lighting block (at `+0x40` of the scene's object for that sky, `FUN_140391230`) and an environment
  cube of its own (`+0x350`), once a frame for each room in view. It also sets the block's `+0x2b4` to **1** (`0x140372ce0`): the
  light pass's cb1[8].w, which takes the whole shadow term to 1 (`sun-shadows.md` §4). So nothing shades a room's sun, neither
  the shadow map nor what is baked. A room whose sky is not loaded has the open air's block (the scene's `+0xdb0`).
- `FUN_140366730`, the light passes 8 and 0xC, goes from sector to sector, each being a part of the stencil. For each it draws the lights in
  it or let in by its portals (`FUN_140390390`, where flag `0x400` is on), then at each portal the two rooms' skies blended
  (`FUN_1403914b0`, renderer vtable `+0x88`), then the room's sun and sky (`+0x80`). The open air is lit the same way with
  its own list of lights (`+0x1528`) and block. Water (0x11) has the open air's sun and sky alone, and no lights.
- **The forward pass has the open air's light, in a room too**: what is blended or has material flag `0x2` (`FUN_1403283c0`, `0x14032905D`), and
  the particles (`0x140316552`, `0x140316F21`). `[measured]` In a real-client capture of 2026-12-26 inside Riverstone Caverns, all of their constants
  had the open air's SH while the deferred passes had one block for each room. A cave's cobwebs are grey-blue by it, not brown.
- The fog (passes 9 and 0xD): the room the camera is in fogs the whole picture with its sky's, what is seen through a portal has the
  fog of what lies there (`FUN_1403916d0`), and with the camera outside it is the open air's.

**What it does to the open air's** `[code]`. The scene keeps the room the camera is in at `+0x1538` (`0x140359c7f`). While there is one its sky
is the second group of the blend (`+0xA40`, `weather.md` §4), whose share `+0x3b4` goes up as an event's does and back
down once the camera is outside (`FUN_140356560`). So the dome, the clouds and the grade go over to the room's too. **The open air's light does
not**: `FUN_140356560` runs twice a frame, first with 0 in place of that share (its second argument 0, `0x14036DE98`), which gives the open air's block, and then
with it (`0x1403600D9`). What lies outside keeps its own light when seen from inside `[measured]`. An event's sky (the
third group) goes away meanwhile, but for one that is for interiors (`0x140356614`, `phasing.md` §6.2).

**Which room a point is in** `[code]` (`FUN_1402d0e00`, `FUN_1402d4800`). It is in one that is no outside, whose bounds hold it, and the first
triangle with bit `0x08` that a ray from it meets shows it its front. **PROVISIONAL**: the ray goes straight down (minus the vector at
`0x140c77870`, taken as the up vector).

Its zone (`FUN_1402d1210`) is the sector's `+0x18`, else the index's `+0x1C`; a hit on its triangles reports it. All 36 ids are
`WorldZone.tbl` rows.

## 5. Open

- The fields marked unknown above: the index's `+0x50`, `+0x100` and `+0x110`, a look's `+0x04` and `+0x28`, a sector's `+0x140`
  to `+0x170`.
- How the renderer goes from sector to sector (the caller of `FUN_1402d7360`), and which sectors it starts in.

## 6. In Openstar

`crates/client/src/structure.rs` reads a building's rooms, `rooms.rs` finds what is in which and which lights get in, and
`scene.wgsl` lights each thing by its room's sky. Departures, all **PROVISIONAL**: a room is told by the thing drawn, not by the
pixel, so a prop in two rooms is lit as in the first; a light goes through an opening without being cut to its shape; the skies are
not blended at the openings; a room reflects its sky's dome alone; the camera's room's fog is on everything; no more than 15 skies light rooms
and 31 rooms are told apart, the nearest.
