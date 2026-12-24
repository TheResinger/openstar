---
title: Ground clutter: which grass grows where, how it is drawn, and the wind that moves it
status: derived
date: 2026-12-23
client_functions:
  - FUN_140381970
  - FUN_140381180
  - FUN_140381300
  - FUN_140384690
  - FUN_1403621e0
  - FUN_140374420
  - FUN_140373470
  - FUN_140373540
  - FUN_1403748e0
  - FUN_140387000
  - FUN_1402da040
  - FUN_140372fe0
  - FUN_14035dbe0
  - FUN_14035e960
  - FUN_140391a50
  - FUN_140391c30
  - FUN_140391f40
  - FUN_140369260
  - FUN_1403693b0
  - FUN_1407d3e5d
  - FUN_1405b82a0
  - FUN_14043ddb0
---

# Ground clutter

The grass, small plants and stones near the camera are not in the map. The client strews them over each 32-unit
terrain cell from the cell's ground layers, with random numbers begun from the cell's place, so a cell always grows the
same. What is drawn fades over the last quarter of `lod.clutterDistance`.

## 1. Tables

`WorldLayer.tbl`, the ground's layers, names up to four clutters each, `worldClutterId00..03`. (523 of the 1117 rows
name one `[data]`.) `WorldClutter.tbl` (528 rows), read by `FUN_140374420`:

| Column | Row | Meaning |
|---|---|---|
| `density` | `+0x10` | how thick it grows (§3): 0 to 600, 200 in the middle |
| `clutterFlags` | `+0x14` | `0x2`: drawn from both sides (374 rows); without it back faces are culled |
| `assetPath0`, `01..05` | `+0x18` | the models |
| `assetWeight…` | `+0x48` | how often each is taken; a model with no path or a weight of 0 is left out |
| `flag…` | `+0x60` | `0x2`: stands square to the ground, else upright; `0x4`: takes the ground's colour (§4). `0x1` is set in some rows and no reader of it was found |
| `minScale…` | `+0x78` | the scale is between this and 1, whichever is the larger (1 to 8 is usual) |
| `rotationMin…`, `rotationMax…` | `+0x90`, `+0xA8` | the turn about its up axis, radians |
| `emissiveGlow00..05` | `+0xC0` | `0xAARRGGBB`: the colour that glows, and how much of the texture's mask does (0 in all but about 60 of 3168) |

## 2. The models (`CWorldClutterModel`, `FUN_140373470`, `FUN_140373540`)

Ordinary `.m3` files. The client keeps every vertex and index, whatever the submeshes say, with the bones at their
first keys: position, tangent, normal, bitangent, first texture coordinates, vertex colour, and vertex slot 10, a byte
that says how far the wind moves the vertex (0 for a model without it, half grey for a missing colour,
`FUN_140327110`). A model that is missing is skipped when it is picked; several rows name models that were never shipped.

All the clutter of one ground layer in one cell is drawn with **one pair of textures**, those of the layer's last clutter's
first model that has a material: its first material's first layer, colours and normals (`FUN_140381180`,
`FUN_1403748e0`). Their edges are held, not repeated (address flags 0).

## 3. Where it stands (`FUN_140381970`, a job per cell)

    seed  = (cell z << 11) + cell x           cells from the grid's corner: floor(coordinate / 32) + 1024
    next  = seed × 0x19660D + 0x3C6EF35F      (the client's common generator, vtable 0x140b5ef60)
    tries = min(⌊densest of the cell's 16 clutters⌋ × 16, 8000) >> (2, 1, 0 for lod.clutterDensity 0, 1, 2)

Every try takes seven numbers from 0 to 1, whatever comes of it, so a lower density setting grows the first half or
quarter of what a higher one does:

1. `v`, `u`: its place across the cell, z first (1 itself excluded).
2. *layer*, *thin*, *kind*, *scale*, *turn* (1 included), used below.

A try comes to nothing where the quad is a hole, or where bit `0x20` of the zone map's byte (`.area` cell field 16) is
set. Then (`FUN_1402da040`, flags `0x1411`):

- **The layers' cover** `w`: the blend map (field 17) between its texels, plus the second DXT1 map (field 18) ×
  (31/15, 63/31, 31/15) − 1, which gives back what the first one's compression lost; the fourth is 1 less the others,
  and all are held to 0..1. No cover where the blend map's alpha is under a half.
- Each is multiplied by its layer's height, `AverageColor.a × max(HeightScale, 0) + HeightOffset` (0.001 for an empty
  slot), and squared; then all are scaled so that their sum is what it was.
- *layer* takes the first layer at which the running sum reaches it; none past the sum. A layer that covers less than
  **0.25** there grows nothing.
- **Which of its four clutters**: two bits a layer, layer 0's the lowest, of field 27's byte (64 × 64, one every half
  unit).
- It stands only if *thin* × (the cell's densest) is no more than its own density.
- *kind* × (the weights' sum) picks the model, *scale* its scale `min + (1 − min) × scale`, *turn* its turn.
- The cell is full, and the job ends, at 0x4000 vertices or 0x10000 indices.

Its height and normal are the ground's own fan's, between the corners and the centre of the quad (`FUN_140387000`). With
flag `0x2` its up axis is that normal, its x axis kept as level as it can be.

## 4. Its colour

What `ClutterVS` gets is a colour to multiply by (× 4 with the vertex colour's half grey: half is neutral) and one to
add (× 2). With `cm` the cell's colour map (field 13) at the place:

- without flag `0x4`: multiply by `cm`, add nothing;
- with it: `ground = (Σ w × AverageColor + 0.5 × (1 − Σ w)) × cm`; where a channel of it is under the average of the
  layer it grows on, multiply by the two's ratio; where it is over, multiply by 1 and add the difference. So grass at
  the edge of a road takes on the road's colour.

## 5. Drawing it (`FUN_1403621e0`, `FUN_140384690`)

The client writes all of a cell's clutter into one mesh (56 bytes a vertex) and draws it in the renderer's state 10, the
**translucent G-buffer**, after the opaque scene is lit and fogged, for every cell whose box is within the distance of
the eye. State 12 lights it, 13 fogs it, 14 lays it over the scene by its opacity (`ARCHITECTURE.md`, *Deferred
translucency*). It is not drawn into the shadow map, but takes shadows as everything else does.

Variants (both shaders alike): `2 × (lod.landLod > 0)`, which adds the normal map (the table at `0x140b657f8`), and 1
for the wind (`ClutterVS`) or a housing plot's and an editor's overlays (`ClutterPS`, scene flags `0x1809023`).
`FUN_1403621e0` fills `ClutterVS` cb0: `[0..2]` world to view, `[3..6]` the projection, `[7]` = (fade scale, fade
offset, 1 / wind map size), `[8]` the wind map's corner. `ClutterPS` cb0[0] = (id 0, id 1, 0.5), cb1[6] places the colour map.

    opacity  = saturate(|p| × −1 / (D − 0.75 D) + D / (D − 0.75 D)) × vertex alpha      D = lod.clutterDistance
    discard where the colour texture's alpha < 0.5
    colour   = texture × 4 × (multiply × vertex colour) + 2 × add
    glows    = mask.r × glow.a
    albedo   = colour × (1 − glows),   emissive = colour × glows × 2 × glow.rgb
    gloss    = mask.r × (1 − glow.a),  mix of the lighting ids = mask.b
    normal   = (2 mask.a − 1) × tangent + (2 mask.g − 1) × bitangent + z × the GROUND's normal
    baked sunlight = the colour map's alpha at the clutter's place

The two lighting ids are the map's, from its `.map` file's `ClutterPresetId` (`ID0`, `ID1`); no shipped map gives one, and
the default (`0x140af074a`) is **2 and 3**, the terrain's own default (`TerrainPresetId`; 62 and 63 in Arcterra and the Hall of
the Hundred).

## 6. The wind

`ClutterVS` bends a vertex by the wind map at its place, a displacement `b`, keeping its distance `r` from the clutter's origin
`o`: `p = o + (1 − s)(p − o) + s × r × normalize((p − o) / r + b)`, `s` the vertex's slot 10 / 255.

**The map** (`FUN_140357300`) is a square of side 2 D around the eye with 2 texels a metre, wrapped so that a texel keeps
standing for the same ground. Three textures make a damped spring of it each frame (`FUN_14035dbe0`), `dt` at most 0.05 s:

    force  = −30 × bend + Σ sources          (WindPhysicsPS, then WindSine2dPS and WindLocalPS added on)
    speed  = force × dt + 0.92 × speed       (30: 0x140c44450; 0.92 = 1 − 0x140c444b0)
    bend   = speed × dt + 0.92 × bend

The 0.92 is lost each frame, however long that was.

**A source** (`FUN_140391a50`, `FUN_140391c30`) lasts `duration` ms at one place, at full strength but for `blendIn` and
`blendOut`, parts of its time, and falls off to nothing at `radiusEnd`. It blows toward
`direction + directionDelta × age` (x = cos, z = sin). `Wind.tbl`:

- `type` 0: `max(sin u × sin v × (max − min) / 2 + (max + min) / 2, 0)` that way, with `sine2DMagnitudeMin` / `Max`. `u` and
  `v` run along and across it (turned by `sine2DOffsetAngle`) at π / `sine2DFrequency` for the map's width, and the
  waves travel at `speed` map widths a second: both follow `lod.clutterDistance`.
- `type` 1: `localMagnitude`, outward with `localRadial` and else that way.

**What makes them:**

- The sky. A `.sky`'s header has a list of tracks at `0x4A0` (count, offset); a key's value is a `WindSpawn.tbl` id and a
  `Wind.tbl` id (`FUN_1407d27cb`). A gust starts at the point the camera looks at, toward a random angle of
  `directionMin..Max`, scaled by the sky's weight and the key's (`FUN_1407d3e5d`). Every sky in effect blows, those of the
  neighbouring cells among them: the weight is the instance's `+0x5C`, its raw weight in each group × that group's share
  ([weather.md](weather.md) §4), whether or not the other skies have winds (`0x1407d35ac..0x1407d3623`). The next comes after a
  random time between max(`intervalMin`, half its duration) and max(`intervalMax`, its duration) (`FUN_1403693b0`).
  `[data]` Of 140 skies looked at 110 have one or two, mostly wind 2.
- A unit on the move (`FUN_1405b82a0`): every 125 ms running and 250 walking, near the ground, a radial push of 50 for 250 ms
  over 1.2 × ∛(the wider side of its stand's box) m.

`[unproven]`: what else calls the scene's wind functions (vtable `+0x100`, `+0x108`, `+0x110`), such as spells.

## 7. The settings (`FUN_14043ddb0`)

| Variable | Default | Range | |
|---|---|---|---|
| `lod.clutterDistance` | 64 | 32..128 | slot 5, scene `+0x94`: D above |
| `lod.clutterDensity` | 1 | 0..2 | slot 6, scene `+0x98`: a quarter, half or all of the tries. A cell keeps the one it was made with (`+0x368`) |

The Options addon's presets, best first, set 128 and 2, 96 and 2, 64 and 1, 48 and 0, 32 and 0.

Both are held to at most 64 and 1 unless enough virtual memory is free (`mem.conserveUnlimitClutterDistanceInMegs`,
`mem.conserveUnlimitClutterDensityInMegs`). Scene flag `0x4000` of the first word turns clutter on; the world has it.

A residence can hide its own (`IsGroundClutterHidden` / `SetGroundClutterHidden`, `FUN_1406ad370`, `FUN_1406ad3e0`: bit 0 of the
residence's flags, sent with 0x050E). `[unproven]`: where the scene reads it.

## 8. Compared with the real client

By eye, captures of the plain of world 1346 match Openstar's at 128 m, density 2 and a field of view of 110°: the same grass,
the same two sorts of plants standing out of it, as dense and as high against the figure, reaching as far and in the
same colour. What settings those captures were taken with is not known. An attempt to find the same plants at the same
places in them came to nothing, as where the players stood is not known either: that each piece stands exactly where the
client puts it is `[code]`, not checked against a picture. The wind was not compared.

## 9. In Openstar

`crates/client/src/clutter.rs` has §1 to §4 and the thread that places the cells, `wind.rs` the sources, `scene/clutter_pass.rs`
draws with `clutter.wgsl` and works the wind out with `wind.wgsl`. Departures:

- The pieces are instances of their models. They are drawn twice, their depths and then the nearest one's colour blended by its
  opacity, which gives what the G-buffer gives.
- The wind's three textures are one buffer that a compute shader steps, and the 0.92 is made a sixtieth of a second's.
- **PROVISIONAL**: the units' speed says whether they walk or run, and each is taken to be a metre wide; the mip
  levels are box-filtered, not the files' own.
- The clouds shade it as they do the ground ([clouds.md](clouds.md) §4).
- Our terrain is not lit by the lighting tables the clutter uses, so the two differ a little where the client's match.
- Not built: the housing overlays, a residence's switch (there is no residence object yet), the limits by memory.
