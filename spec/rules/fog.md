---
title: The world's fog, and the land past the view distance
status: derived
date: 2026-12-23
client_functions:
  - FUN_140262750
  - FUN_140262160
  - FUN_1402622d0
  - FUN_140261650
  - FUN_14025ed60
  - FUN_140367b30
  - FUN_14035ff70
  - FUN_140362750
  - FUN_1407c4fc0
  - FUN_1407cbac0
  - FUN_1407cb160
  - FUN_1407cb5a0
  - FUN_1407cbe00
  - FUN_1407d3560
  - FUN_1407d8b00
  - FUN_14043ddb0
---

# The world's fog, and the land past the view distance

Two fogs are added together: one by the distance from the eye, whose range comes from the sky, and one that hides
where the drawn world ends, from three quarters of `lod.viewDistance` to all of it. Both have one colour, which
depends only on the direction looked in: it is read from a small picture of the fog, the **fog map**, drawn each frame
with the scene's own camera. Past the view distance only the shape of the land is drawn, in that colour, out to
`lod.farFogDistance`.

## 1. In the sky file

All are tracks of the `.sky` header (the descriptor is a count, then the offsets of the keys and of the values, as for
the light's). They are sampled linearly and hold their first and last values outside their keys, with no wrap across
midnight (`FUN_1407d8b00`, the distance's) `[code]`. The names are the debug names together at `0x140b54388` on; they
are matched to the tracks by their order and by what the values do `[inferred]`.

| Header | Name | Record | Without the track (`FUN_1407d3560`) |
|---|---|---|---|
| `+0x2D0` | `FogDistance` | 6 × `f32`: `FogStart`, `FogEnd`, `SkyStart`, `SkyEnd`, `CloudFog`, `SkyFog` | 50, 700, –, –, 0.5, 0 (values at `0x140c55f80`, `0x140c55fe0`, `0x140c56040`, `0x140c560a0`) |
| `+0x3C8` | `HorizonFogMod` | RGBA | 0.5 for all four (`DAT_140c777f0`) |
| `+0x158` | `FogSH` | the third lighting block: its lights, added up as SH as the others are | 0 |
| `+0x1D8` | its gradient (the block's `+0x80`) | 272 bytes: pitch and yaw in degrees, 8 unused, 16 × RGBA | 0 |

`SkyStart` and `SkyEnd` are sampled and never handed on `[code]`. `[data]` Of the 1289 skies of build 16042, 128 have
the distance track, 203 the horizon's and 1211 the gradient. The two `Sky` distances are 0 in those looked at. No
gradient is turned (pitch and yaw 0 in all), and 48 skies have an alpha other than 1 somewhere in one.

The skies in effect are blended by weight with everything else of theirs (`weather.md` §4); a sky without a track leaves it to
the others, and only what no sky sets takes the default values. The result goes into the frame lighting (sky manager `+0xBC0`, copied to
scene `+0xAA0` and, in view space, `+0xDB0`):

| Frame lighting | What |
|---|---|
| `+0xC0` | the fog SH's mean colour (its first coefficients × 0.282095) |
| `+0xD0` | the point the camera looks at (scene `+0x360`) |
| `+0x260` | `HorizonFogMod` |
| `+0x2B8`, `+0x2BC` | `FogStart`, `FogEnd` |
| `+0x2C0..+0x2CC` | the water's range (§6) |
| `+0x2E0`, `+0x2E4` | `CloudFog`, `SkyFog` |
| `+0x2EC`, `+0x2F0` | 0.75 × `lod.viewDistance`, `lod.viewDistance` (`FUN_140367b30`, scene `+0x88`) |
| `+0x2F4` | how deep the eye is under water, 0 above it |
| `+0x300` | the fog map |

With bit `0x10000` of the scene's settings clear the range is zeroed, which is no distance fog; the world's settings
(`FUN_14043ddb0`, `0xB79FFFD` or `0xB7BFFFD`) have it set `[code]`.

## 2. The fog map (`FUN_1407cbac0`)

A square target of `lod.fogMapSize` (32 to 128, 64 by default; made by `FUN_1407c4c00`) texels a side, 8 bits a channel (sky manager `+0x19B0`). At the
start of each frame's drawing (`FUN_14035ff70`) the sky's dome mesh is drawn into it with the scene's camera
(`FUN_1407cb160`), with `SkyVS` and `SkyPS` variants 1:

    rgb   = min(2 × SH(d) × band.rgb, 1.5)      (then 1, by the target)
    alpha = band.a

`d` is the direction of the vertex, `SH` the fog's with the irradiance weights of `FUN_140262d50`, and `band` the
gradient's colour for the ring the vertex is in. (The sky's own dome, variants 0, *adds* its band and does not double.)
So rgb is the fog's colour toward `d` and alpha its density.

**The dome mesh** (`FUN_1407cb5a0`): 16 bands, 32 sides. Band 0 is the pole at height 10, bands 1 to 14 are rings of
radius 1 at the heights 7.5958, 3.7321, 2.4142, 1.7321, 1.3032, 1, 0.7673, 0.5774, 0.4142, 0.2679, 0.1317, 0, −0.5774
and −1.7321, and band 15 is the pole at −5. The rings are thus every 7.5° from 82.5° down to the horizon, then −30° and
−60°. The heights are the first of the 16 values behind `0x140c3acf0`, less the others in turn. The gradient's pitch and
yaw turn the mesh.

## 3. On what is solid (`FogPS`, `FUN_14025ed60`)

The renderer's pass table has a state for the fog of each of its buffers: 9 `Opaque_FogScene`, 13
`Transparent_FogScene`, 18 `Water_FogSurface`. After the light passes `FUN_14035ff70` enters 9 and then, once the
translucent G-buffer is lit, 13, and in each draws a quad (`FUN_1402622d0`) over the lit colour with the factors
`ONE`, `SRC_ALPHA`:

    out.rgb = f × map.rgb,   out.a = 1 − f       so   colour = lerp(colour, map.rgb, f)

State 9 goes over the opaque scene (`+0x670`), 13 over the lit translucents (`+0x678`), whose opacity it leaves. The
states' stencil bits (1 opaque, 2 translucent, 4 water) keep each to its own pixels: **the sky is not fogged here**
`[code]`, the bits' meaning `[inferred]`.

With `p` the pixel in view space from the linear depth, `d = |p|` and `map` read at the pixel's place on the screen:

    f1 = saturate((2^(map.a × (d² + d) × X) − 1) × Y)
    f2 = saturate(r × S + B)                     r = the distance of p from the vertical axis through the point looked at
    f  = f1 + f2 × (1 − f1)

`FUN_140262750` makes the constants (`cb1[1..3]`; the same three vec4s go to every shader that fogs):

- `X = −1 / m²`, `m = (FogStart + FogEnd) / 2`; `Y = 1 / (2^(FogEnd² × X) − 1)`. Zeros when the end is not past the
  start. So the fog is about half at `m` and whole at `FogEnd`.
- `S = 1 / (vd − 0.75 vd)`, `B = −0.75 vd × S`, with `vd` = `lod.viewDistance`.
- `cb1[2].xyz` the point looked at, `cb1[3].xyz` the world's up, both in view space.

With the default sky range and view distance the fog is 0.05 at 100 m, 0.20 at 200, 0.55 at 375 and whole at 640.

## 4. On what is drawn after, and on the sky

- **Forward materials** (`ModelPS`, `cb0[7..9]`): the same `f`, but with `|p|²` alone in the exponent, neither the odd
  `d` nor the map's density. The colour goes toward the blend's neutral colour `cb2[0].xyz` by `f × cb2[2].x`, and for
  the blends below 3 the alpha is multiplied by `1 − f × cb2[2].x`. `cb2[2].x` is 0 with material flag `0x8000`, else 1.
  None of the 16,958 variants reads the fog map.
- **Particles and ribbons**: that same `f`; `particles.md` §9.3's table is what it does for each blend. Only the alpha
  blend takes the map's colour (t5).
- **The sky** (`FUN_140262160`, `fogSkyPS`): the sky's pass (`FUN_1407cbe00`) ends with a quad of the fog map,
  blended by its alpha (`SRC_ALPHA`, `INV_SRC_ALPHA`):

      rgb = map.rgb × 2 × HorizonFogMod.rgb,   alpha = map.a × SkyFog × 2 × HorizonFogMod.a

  A sky without the distance track has `SkyFog` 0 and is left clear.
- **Clouds**: they take `CloudFog` of the same `f`, toward the map's colour, by their distance in the sky's space and
  without the fade at the view distance (`M3CloudVS` cb0[7].x, `clouds.md` §3).

## 5. The land past the view distance (`FUN_140362750`, `lod.farFogDistance`)

`lod.farFogDistance` (1024 to 2048, 1536 by default) changes no fog: it is how far the map's `_Low` tiles are loaded
(`FUN_140355150`) and drawn (settings `+0x0C`, scene `+0x8C`). They have heights alone: cells of 256 m with 33 × 33
vertices. They are drawn in state 4, after the sky and before the opaque scene, with depth, by `LandLowPS`:

    r = the level distance from the point looked at;  dropped where r < vd or r > lod.farFogDistance
    rgb = lerp(map.rgb, map.rgb × 2 × HorizonFogMod.rgb, saturate((r − (vd + 362.04)) / (2048 − (vd + 362.04))))

362.04 is a cell's diagonal (256 × √2). With the detailed land wholly in the fog at `vd`, the ground runs on as a
silhouette in the fog's colour that turns to the colour of the fogged horizon.

**The mesh** (`FUN_14034ea90`, `[code]`): 35 × 35 vertices a cell, the outer ring standing where the edge's do, two triangles a
square. There are four index buffers, one for each quadrant the cell can lie in from the eye's (cell X below the eye's: 1, Z
below: 2), so that a cell is drawn from the near side. Quadrants 0 and 3 cut a square along (x+1, z)–(x, z+1), 1 and 2 along
(x, z)–(x+1, z+1). First come the 128 squares of the skirt, from the edge to the outer ring, then the land's 32 × 32. How far down
the ring hangs is not read `[unproven]`.

## 6. Under and behind water

Not built in Openstar, which draws no water. `FogPS` has variants (80 in all) that start or stop the air's fog at the
water's surface and give the way through the water a fog of its own (`FUN_140261650`): its colour and its range from
two small tables (t4, t5), twelve kinds of water across and two rows down: the first row's adds colour, the second's
only dims. That range is `exp2(distance × x)`, linear in the distance where the air's is squared.
`WorldWaterFog.tbl`'s row of the water the eye is in fills `+0x2C0` / `+0x2C4` (seen from above) and `+0x2C8` /
`+0x2CC` (from under water) for the shaders of §4, which `FUN_140262750` turns into `−2 / (start + end)` and its scale.
How the tables t4 and t5 are filled is not read `[unproven]`.

## 7. In Openstar

`vfs::sky::fog` reads the tracks, `scene/fog.rs` makes the constants and `fog.wgsl` has the shader's part. Built: §1, §3, §4
and §5. What differs:

- There is no fog map. Each pixel works out the map's value for its own direction, and `lod.fogMapSize` has nothing to
  change. The two cannot be told apart by eye: the map holds a function that is straight between the dome's rings, so reading
  it back with linear filtering is off only where two bands meet. `[measured]` Computed for the 1211 skies with a gradient at
  four times of day, level and looking up a little, 16:9, the largest difference anywhere in a picture (of 255):

  | Vertical field of view | Map | Median sky | 90 % | 99 % | Worst |
  |---:|---:|---:|---:|---:|---:|
  | 50 (default) | 32 | 1.6 | 3.7 | 6.4 | 13 |
  | 50 | 64 (default) | 0.8 | 1.7 | 2.7 | 6 |
  | 50 | 128 | 0.5 | 0.8 | 1.1 | 2 |
  | 120 | 32 | 3.3 | 8.9 | 20 | 30 |
  | 120 | 64 | 1.5 | 3.9 | 8.7 | 14 |

  Only the smallest map at the widest view comes near showing, as a softer line at the horizon.
- There are no passes: each solid pixel is fogged as it is shaded. Translucent meshes that the client lights in its
  G-buffer take the solid formula, the forward ones §4's.
- The sky's own dome has its gradient too (header `+0x140`, added to its light: `SkyVS` variant 0, `FUN_1407cad20`), without
  which the fog and the far land would stand against a black sky.
- Opaque forward materials take the solid formula. In the client they are blended like the rest (`FUN_1403283c0`: blends 0
  to 2 are `SRC_ALPHA`, `INV_SRC_ALPHA` in the forward pass, without depth writes), so that in the fog they give way to what is
  behind them, which is as deep in it or deeper.
- The environment cube's sky has the fog over it by direction, where the client lays the main view's map over each face.
- The `_Low` squares are all cut along (x+1, z)–(x, z+1), and the cells have no skirt.
- The client's far plane is not read `[unproven]`; ours is past the far land.
- The terrain's blend and colour maps are read at their one level. Smaller levels, which we made of a tile's 256 maps side by
  side, ran the cells together and showed as bright dashes along the cells' edges far off.
- Compared with a screenshot of the client by night in world 1346, at `-3629.148 -910.995 -6216.758`: the hills at the
  end of the view distance stand in the same colour within about 10 % (client (15, 76, 93) low on a hill, ours (14, 71, 86)), as does
  the sky over the horizon ((49, 120, 97) and (49, 118, 95)). The hour of the screenshot is not known, and the plain
  before them, which has the client's grass on it, is darker in ours.
- The PreGame scenes have no fog. The client's was neutral there (Frida, ARCHITECTURE.md).
