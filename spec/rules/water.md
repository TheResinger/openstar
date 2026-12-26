---
title: "Water: its sheets in the map, its layers, the passes that draw it, its shore, and the fog in it"
status: derived
date: 2026-12-23
client_functions:
  - FUN_1402e4ec0
  - FUN_1402e5720
  - FUN_1402de370
  - FUN_140387910
  - FUN_140392d60
  - FUN_140393020
  - FUN_140393160
  - FUN_140393280
  - FUN_140384d10
  - FUN_140384d90
  - FUN_140363090
  - FUN_1403638c0
  - FUN_140374f40
  - FUN_140375160
  - FUN_140375590
  - FUN_140254390
  - FUN_1402564a0
  - FUN_140261650
  - FUN_14025ed60
  - FUN_14025efb0
  - FUN_14025e420
  - FUN_1402dbc00
  - FUN_1407d13d0
  - FUN_1407c4fc0
---

# Water

A lake, a river or a fall is a set of triangle meshes in the map's cells, each made of up to four scrolling pairs of
textures. It is drawn after everything opaque, into the G-buffer: what lies behind goes in dimmed and fogged by its
depth, and the light passes add the sun, the sky and a mirror image of the screen. A fifth pair of textures makes the
waves along the shore. The sky colours the fog in it.

## 1. In the `.area` file

The chunk `WAtG` (`0x57417447`), among those after a cell's fields (`FUN_1402e4ec0`, `FUN_1402e5720`): `count u32`, then
for each mesh (`FUN_1402de370`) a header of 80 bytes, its indices (`u32`) and its vertices (72 bytes). `[code]`

| Header | Type | What |
|---|---|---|
| `+0x00` | u32 | `WorldWaterType` id |
| `+0x04` | u32 × 4 | `WorldWaterLayer` ids, 0 for none |
| `+0x14` | u32 | 1 in all looked at; maybe `WorldWaterEnvironment`, which has that one row. Its reader was not found `[unproven]` |
| `+0x18` | f32 | goes to the shader (`cb1[10]`), which does not read it |
| `+0x30` | f32 | the shore's scale (§5) |
| `+0x34` | f32 | how often the shore's waves go round (§5) |
| `+0x38` | u32 | the shore's `WorldWaterLayer` id |
| `+0x40`, `+0x44` | u32 | how many indices, how many vertices |
| `+0x48` | u32 | flags: `0x10` without the shore |

| Vertex | Type | What |
|---|---|---|
| `+0x00` | f32 × 3 | position in the world |
| `+0x0C`, `+0x18`, `+0x24` | f32 × 3 | normal, tangent, binormal |
| `+0x30` | f32 × 2 | texture coordinates: they lie along the flow |
| `+0x38` | u8 × 4 | colour, B G R A, not doubled |
| `+0x3C`, `+0x40` | f32 | two more coordinates; the pixel shader reads neither |
| `+0x44` | u8 × 4 | the weight of each layer, in order (the shader's `COLOR0` reads them z, y, x, w) |

The vertices go to the GPU as they are (`FUN_140393020`). `[data]` The 115 maps of build 16042 have about 100,000 meshes,
67,295 of them in `AdventureHycrest`; Eastern has 5356 and Western 6532. Those looked at name layer 110 or 111 for the
shore; 86 meshes of `NewCentral` have a 1.0 in its place, an id the table does not have.

**The sea.** A cell whose field 21 (a byte) has bit 0 set is covered by a sheet of ocean 32 × 32 at height −1000
(`FUN_14037cb70`, `FUN_140384d90`, `FUN_140387910`), with the four layers of field 22, their weights from the maps of
fields 19 and 20, and a colour from 31, drawn by `OceanVS` / `OceanPS`; the `.map` file's `OceanWaterTypeId` and
`OceanShoreWaveLayer` are for it. `[data]` No cell of any of the 115 maps has the bit set: it is never drawn.

## 2. The tables

- **`WorldWaterType`**: `worldWaterFogId` (which fog, §6; the client keeps the row's place in that table, not its id),
  `SurfaceType` (0 the sea, 1 everything else), `particleFile` (motes: a model of effects like a sky's weather, playing sequence 150, placed
  at the eye while that is under water, `0x14035fe90` to `0x14035ff4e`, scene `+0x12B0`; [weather.md](weather.md)), `soundDirectionalAmbienceId`. `FUN_140374f40`.
- **`WorldWaterLayer`**: §3.
- **`WorldWaterFog`**: §6.
- `WorldWaterWake` and `WaterSurfaceEffect` are the ripples units leave: when is in [swimming.md](swimming.md) §8, how they are drawn
  not read `[unproven]`.

## 3. A layer (`FUN_140375160`, `FUN_140375590`)

`RippleColorTex` and `RippleNormalTex` are read through a texture transform made each frame. With `t` the world's clock in
milliseconds, kept whole, `s` the `Scale` and `r` the `Rotation`:

    scroll = (t mod int(1000 / |Speed × s|)) × 0.001 × Speed × s                   0 without a speed
    θ      = ((t mod int(6283.185 / |OscFrequency|)) × 0.001 + OscLayerWeightPhase + OscPhase) × OscFrequency
    u' = s (cos r · u − sin r · v) − sin θ × OscMagnitude × sin OscRotation
    v' = s (sin r · u + cos r · v) − sin θ × OscMagnitude × cos OscRotation − scroll
    L  = OscMinLayerWeight + (OscMaxLayerWeight − OscMinLayerWeight) × (cos θ + 1) / 2

`L` is how much of the layer there is; without a frequency it is the largest. `materialBlend` is its share of the second
lighting material (§4).

## 4. The passes

`FUN_14035ff70` steps the deferred renderer through its states (`ARCHITECTURE.md`); the water's are:

| State | What |
|---|---|
| 2 (`FUN_140363090`) | after the opaque G-buffer, `LandWaterDepthPS`: per pixel, how deep the ground is and which way it faces (renderer `+0x6A0`, §5), and the surface's depth along the camera's axis with the place of its fog (`+0x6A8`, cleared to 65504) |
| 9 | the lit opaque scene is fogged, what is behind water by the water's fog (§6) |
| 14 | the translucents go over it; the copy at `+0x680` is where the water goes |
| 15 (`FUN_1403638c0`) | the surface, `LandWaterVS` / `LandWaterPS`, both sides, into the colour and the G-buffer, with depth written |
| 17 | the light passes over it (`LightSunSkyPS`, the variants with t8) |
| 18 `Water_FogSurface` | the air's fog over the surface |

What is not drawn: cells out of the view, and what the scene hides (a pixel more than 1 % behind it is dropped).

**`LandWaterPS`** (map of keys to its 8 variants: bit 0 the shore, bit 1 the eye under water, which changes nothing, bit
2 `SurfaceType` 1; `FUN_140393280`). For each layer `i` with vertex weight `w_i`, its colour `c_i` and normal map `n_i`
at the transformed coordinates, `row0` and `row1` the transform's rows:

    C      = Σ c_i × w_i × L_i                          rgb and alpha; alpha is how thick the water's own colour is
    b_i    = 2 × (n_i.a − 0.5, 0.5 − n_i.g) × w_i × L_i
    bend   = Σ b_i.x × row0.xy + b_i.y × row1.xy        (times a console variable, 1: 0x140c44240)
    shine  = Σ n_i.b × w_i
    N      = normalize(normal + bend.x × tangent + bend.y × binormal)
    f      = 0.125 + 0.5 × (1 − |N·V|)⁴

    o0.rgb = behind × (1 − f) × (1 − C.a)               the scene as state 9 left it (t10)
    o1.rgb = C.rgb × vertex colour × C.a
    o2     = the two lighting ids, Σ materialBlend_i × w_i, gloss = f × shine (× (1 − C.a) for the sea's type)
    o3     = N, octahedral; the baked shadow 1

There is no refraction: what is behind is read at the pixel itself. The lighting ids are the `.map` file's
`LandWaterPresetId`, which no shipped map sets, so its default 5 and 4 (`0x140af074c`, `FUN_1402dbc00`).

**The light** is the deferred sun and sky (`ARCHITECTURE.md`), with the sun's shadow map near the camera. For ids 4 and 5
the diffuse is half-Lambert cut at the terminator, the specular a sharp peak, no rim, and the environment is taken whole:
ramp 3 is 1, its mip 0. In state 17 that environment is the lit opaque scene on screen where the mirrored ray points away
from the camera (view-space `R.z < −0.001`), read where the ray's direction falls:

    uv  = (0.5 − 0.5 P00 × R.x / R.z,  0.5 + 0.5 P11 × R.y / R.z), clamped
    env = lerp(screen(uv), cube(R), |2 uv.y − 1|)

so that it gives way to the sky's cube toward the top and the bottom of the screen. The gloss multiplies it. `[code]`

## 5. The shore (`LandWaterDepthPS`, and `LandWaterPS` with bit 0)

State 2 leaves, from the depth of the ground behind and its normal `g` in the world:

    below  = max(ground's depth − surface's depth, 0) / (saturate(g.y) + 0.001)      both along the camera's axis
    facing = frac((atan2(−g.z, −g.x) + π) / 2π) × header +0x34

The shore's layer is read at `(facing, below)`, through its transform as any other's: its waves scroll in toward the
land. With `q = below × header(+0x30) × |normal·V|`:

    near = saturate(1 − q),   edge = saturate(1 − 16 q)
    (bend, shine) = normalize(lerp((bend, shine), (2 (n.a − 0.5), 2 (0.5 − n.g), n.b), near))
    C  = lerp(C, (c.rgb × c.a, c.a), near)
    o0 = lerp(o0, behind, edge),   o1 and the gloss × (1 − edge)

A mesh whose shore layer does not load has the picture of the ripples around the camera in its place
(`FUN_14035ef20`, scene `+0x15B0`). A console variable (`0x140c44360`, on) turns the shore off.

## 6. The fog in the water

`WorldWaterFog`: `fogStart`, `fogEnd` for an eye above the water and `fogStartUW`, `fogEndUW` for one under it; `modStart`
.. `modEndUW` likewise, over which what is seen dims; and `skyColorIndex`, one of the sky's eight liquids.

The sky's tracks `LiquidColor0..7` are at header `+0x3E0`, `0x18` apart (`FUN_1407d13d0`, sampled linearly and held at the
ends). A record is two RGBA: the fog's colour `A` and the dimming `M`. The skies in effect are added up by their weights
([weather.md](weather.md) §4), each of the eight liquids a property with shares of its own (`0x1407c7390`): only the skies
with its track count (`FUN_1407d5e70`), and where there is none both `A` and `M` are 0, for the sum starts there and unlike the
fog's distances has no default. `[data]` 798 of the 1289 skies colour no liquid at all. `FUN_1402564a0` puts the twelve rows'
colours into a small texture (t4):

    curve(start, end, d) = saturate((2^(d x) − 1) y),   x = −2 / (start + end),   y = 1 / (2^(end x) − 1)
    row 0 = saturate(A × (1 + (M − 1) × curve(modStart, modEnd, fogEnd)))     the UW columns with the eye under water
    row 1 = saturate(M)

`FUN_140254390` puts every row's `x` and `y` into another (t5). The exponent is linear in the distance, where the air's
is squared; an end not past the start is no fog. `FogPS` (`FUN_14025ed60`, `FUN_140261650`) then does, with `d` the way
through the water in metres:

    a = curve(fog, d),  b = curve(mod, d);   both joined by the fade at the end of the view distance (fog.md §3)
    out = row0 × a + scene × (1 − a) × (1 + b × (M.r − 1))

- **The eye above** (key 51): `d` runs from the surface to what is behind it. The air's fog, drawn next, takes no more of
  those pixels: `FogDepthPS` has zeroed their depth. The surface gets the air's in state 18, up to itself.
- **The eye under water** (key 54): `d` runs from the eye to what it sees or to the surface, whichever is nearer; past the
  surface the air's fog takes over (key 57). State 18 is left out.

The eye is under water when the highest sheet over it is higher (`FUN_14036e3a0`, §7): scene `+0x10F0`, its type's fog in
`+0x10F4`, how deep in frame lighting `+0x2F4`.

## 7. What the rest of the client asks of it (`FUN_140387910`)

The scene's point query (`vtbl+0x1B8`, `FUN_14036d040`) takes a mask and fills a record from the highest sheet over the
point, on the triangle it is over; none for a point below the cell's box. `[code]`

| Mask | Record | What |
|---|---|---|
| `0x40` | `+0x90` | the height of the surface, −FLT_MAX for none |
| `0x80` | `+0x40` | its normal |
| `0x100` | `+0x94` | `WorldWaterType` id |
| `0x200`, `0x400` | `+0x98`, `+0x50` | the four layers' ids, and their weights there |
| `0x800` | `+0x60`, `+0x70` | how the texture coordinates run over X and Z |
| `0x1000` | `+0x80` | the current in X and Z: Σ weight × the layer's own (`+0x60` of the layer: its scroll and swing, §3), taken through those |

**The current** (`0x140388344` to `0x140388476`). A layer's own (`+0x60`, `0x14037567d` to `0x1403756ce`) is how fast its picture goes
over the mesh's texture coordinates: what §3's scroll and swing add up to a second, with the scale and the turn taken off,

    a = cos θ × OscMagnitude × OscFrequency × sin OscRotation
    b = cos θ × OscMagnitude × OscFrequency × cos OscRotation + Speed × s
    (u, v) = (cos r × a + sin r × b,  cos r × b − sin r × a) / s

The layers' are added by their weights at the point, and the sum is turned into a velocity by how `u` and `v` run over X and Z on that
triangle, nothing where they do not span it (determinant under 1e-5). `[code]` So a river carries along its picture, and a lake
with a swinging layer sways. `[data]` On the sloping triangles of Eastern's sheets this runs downhill: a mean cosine of 0.57 with the
slope for type 3 (4943 triangles, 5.5 m/s), 0.45 for type 2 (1120, 8.8 m/s, falls among them) and 0.92 for type 5 (1486, 2 m/s).

The controller of the player (`FUN_1403a25c0`) asks with `0xA0041` (ground and surface height) to enter and leave the
water and with `0x10C1` (height, normal, current) for what it does there: [swimming.md](swimming.md).

## 8. In Openstar

`vfs::area::water` reads the chunk (`WaterMesh::point_at` for whoever needs the surface, through `client/src/water.rs`'s
`water_at` and its `WaterTables::current`),
`vfs::sky::fog` the liquids' colours, `client/src/water.rs` the tables, the layers' motion and the fog's curves, and
`scene/water_pass.rs` with `water.wgsl` draws. The order is the sky with its clouds, the opaque meshes, the clutter, the water,
the translucent meshes, the particles, and then the bloom and the grade. The scene's colour and depth are copied before the
water, then the sheets are drawn over it, one draw a material and tile, lit and fogged in one shader. The clutter is in that
copy, as in the client, which lays it over the scene in state 14: grass under the surface shows through it, and what
stands out of it hides it. The clouds shade the water as they do the ground ([clouds.md](clouds.md) §4). Built: §1 but for the
sea, §3 to §6. What differs:

- There is no G-buffer: the ground's normal at the shore comes from the depths around the pixel, without its normal map
  and in facets. **PROVISIONAL**
- The shore is found from a depth that has the clutter in it, where the client's state 2 comes before the clutter.
- The translucent meshes are drawn after the water, not before it: those under it show over its surface.
- The air's fog is already on the scene when the water is drawn: it is taken off by its own formula again.
- With the eye under water there is no air fog at all; the water's goes over the scene before the particles, whose own
  fog is off. The ripples around units ([swimming.md](swimming.md) §8) are not drawn. **PROVISIONAL**
- The sheets are drawn by tile, out to the far plane, and not cell by cell.
- An eye in a cave under a lake is taken to be out of the water when it is below its cell's lowest ground; the client
  tests the cell's box, whose making was not read. **PROVISIONAL**
- The motes are a flat grey square among others (`Art\Dev\BLANK_Grey.tex` in `Water_Lake.m3`): the client shows it too, as a
  screenshot of 2026-12-23 under Thermock Lake has it.
- The 8 bits of the client's targets are kept only as a cut at 1.
- Compared with the client at 18:00: in world 51 at `2400 -922.4 -2800.1` (`camera.fovY` 120 in both) the stream has the same
  green, mirror image and shore; under Thermock Lake at `4295.2 -968.4 -489` the water is the same blue, (30, 130, 180), though
  Openstar's picture there was at its default field of view, not at 120. The stream is somewhat brighter in ours; why was not
  found (the reflected cube is suspected). This was before the clouds shaded the water.
