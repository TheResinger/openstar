---
title: Sun shadows: the shadow map, what casts into it, how the light pass reads it, and the shadows baked into the map
status: derived
date: 2026-12-23
client_functions:
  - FUN_14036f190
  - FUN_14036e3a0
  - FUN_14025e8c0
  - FUN_14025ec20
  - FUN_140357140
  - FUN_140361170
  - FUN_140361a10
  - FUN_140310f70
  - FUN_1403640d0
  - FUN_1403613f0
  - FUN_14043ddb0
---

# Sun shadows

The world's sun shadows have two sources, both read by the deferred sun-and-sky light:

- a **shadow map** drawn every frame, for what is within 32 units of the camera (§2 to §4);
- shadows **baked into the map's data**, for everything further, and alone when `draw.shadows` is off (§5).

Neither follows the sky. The sun that lights the ground moves with the time of day, its shadows do not: they always
fall toward +X, +Z, at 45°.

## 1. Settings

`FUN_14043ddb0` packs them into the land renderer's settings (renderer `+0x80`) each frame `[code]`:

| Variable | Default | Effect |
|----------|---------|--------|
| `draw.shadows` | on | flag `0x20000` of the first word (`0x0B79FFFD` without, `0x0B7BFFFD` with) |
| `lod.shadowMapSize` | 2048 (1024..4096) | the thirteenth word (renderer `+0xB0`): the map's side in texels; lowered only while virtual memory runs short |

`FUN_140354c20` compares the settings with the last ones and makes a new map when the size changes
(`FUN_140357140`): a depth texture (format `0x15`, renderer `+0x1578`) and a colour texture beside it (`0x18`,
`+0x1570`), whose reader was not found. Format `0x15` is **16-bit** depth: a bias unit of it is 1/65536
(`DAT_140ae5228 + 0x2C · 0x15`).

The Options addon's presets set 4096 (ultra), 2048 (high and medium), 1024 (low), and 1024 with shadows off
(ultra low).

## 2. Where the map lies (`FUN_14036f190`)

`FUN_14036e3a0`, which sets the renderer up for a camera, draws the map when the flag is set. There is one map: no
cascades. Its light direction is a constant, `L = (−0.5, 0.70710677, −0.5)`, toward the light (`DAT_140c7ac50`, whose
only writer is the static initialiser at `0x14093d470`) `[code]`.

With `n` the camera's near distance, `k = 1/P00² + 1/P11²` from its projection, `N` the map's side and `V` the view
distance:

1. The view between depths `n` and 32 is held by a sphere on the view axis, at depth
   `c = (k·32² + 32² − k·n² − n²) / (2·(32 − n))`, kept within `n` and 32, with radius `r` to the furthest corners.
   For the usual fields of view `c` is 32 and `r = 32·√k`.
2. The map is `W = 2r / L.y · N / 2048` units wide. Its **texels are the same size whatever `N` is**; a larger map
   covers more.
3. The centre `C` is moved along the ground to keep the texels in place: its projection along `L` onto `y = 0` is
   floored to a multiple of `W / N` in X and Z.
4. A point's place on the map is `p = C + a·(1,0,0) + b·(0,0,−1) + d·L`: an oblique projection, with the texels lying
   level in the world. `a` and `b` are scaled by `2/W`.
5. Depth is `(top − C.y − d) / (top − bottom)`, 0 toward the light, with `bottom = C.y − r` and
   `top = max(min(√2·r + V, 32768), C.y + r)`. `top` is a height in the world, not above `C`: at the ground's −900 the
   range is about 1,650 units.

The map is cleared to the far depth and drawn by `FUN_140361040`, which marks the pass as 2 (renderer `+0x1818`; the
main view is 1).

## 3. What casts

- **Terrain** (`FUN_140361a10`): every cell in range, with `LandDepthVS` / `LandDepthPS`.
- **Map props** (`FUN_1403640d0`): not one with flag `0x80` in its `.area` record (`+0x44`), nor one whose baked
  sunlight (`+0x54`, §5) is 0, which something larger shades already.
- **Units** and everything else with a model, as they are posed for the frame.

Of a model (`FUN_140310f70`, called with flag 4) the pass draws list 0 alone (`FUN_140361170`):

| | In the shadow map | In the colour pass |
|---|---|---|
| submesh flag `0x02` | drawn | left out |
| submesh flag `0x08` | left out | drawn |
| material blend | 0, 1 and 7 | all |
| material flag `0x2` (forward) | left out | drawn |
| opacity below 0.99608 | left out | drawn translucent |

The two submesh flags go together: large buildings have simple stand-ins with `0x02` that cast for the detailed
submeshes, which have `0x08` `[data: PRP_Illium_Layout_ComerceandGovernment_001.m3 and others]`.

The pixel shader is `ModelPS` key 0 (shader 0, depth only) for blends 0 and 7, and key `0x1200` (shaders 9 to 30) for
blend 1, which discards below the cutoff of 0.5 (`cb2[1].y`). It tests layer 0's opacity channel, or for the
height-blended families (6 and up) the four layers' opacities weighted by the vertex weights as they stand, without
the heights; times the vertex alpha.

Both models and terrain are drawn with a depth bias of 8 units and a slope bias of 1 (`FUN_1403283c0`,
`FUN_140361a10`: device `+0x188`), and culled as in the colour pass. Over the depth range above, 8 units are 0.2 units
along the light, so a shadow starts a little away from the feet that cast it. The real client's does
(§7).

## 4. How the light pass reads it (`LightSunSkyPS`)

`FUN_14025ec20` picks the variant; its bit 1 (value 2) is set when the frame has a map (frame lighting `+0x308`), and
those variants have t9 and the comparison sampler s9. `FUN_14025e8c0` binds them and fills:

| Constant | Value |
|----------|-------|
| cb1[8].w | frame `+0x2b4`, a lerp of the whole term toward 1: 0 in the open air, 1 for the rooms of buildings (`FUN_140372af0`, `0x140372ce0`; `structure-i3.md` §4), whose sun nothing shades |
| cb1[10].w | frame `+0x2e8`, the clouds' strength: 0.6 (`DAT_140c56280`) |
| cb1[11..13] | view position to the map's texture coordinates and depth, with half a texel added |
| cb1[14] | (−1/N, 0, 1/N, 2/N) |

For a pixel at view position `p`, with `baked` the G-buffer's o2.z (§5):

```
near = |p|² · cb1[14].w ;  fade = near²            // 1 at √(N/2): 32 units for 2048, 22.6 for 1024, 45.3 for 4096
if fade < 1:
    lit    = mean of 3 × 3 comparisons, one texel apart
    shadow = lerp(lit, baked, fade)
else shadow = baked
shadow = lerp(shadow, 1, cb1[8].w) · (1 − cloud · cb1[10].w)
```

The sampler compares with LESS_EQUAL through `MIN_MAG_LINEAR_MIP_POINT`, clamped to the edge (`FUN_1402a7490`: the
filter table at `DAT_140ae7e40`, the comparison flag of format `0x15` in `DAT_140ae64c0`), so each of the nine blends
four texels.

`cloud` is the alpha of the sky's environment cube (t7), the clouds' opacity, looked up from the point the camera looks at
toward where the shadows' light passes a plane 500 units over it: `clouds.md` §4.

`shadow` multiplies the diffuse ramp's sunlight; the specular and the rim take `0.2 + 0.8 · shadow` of it. The sky's
ambient light is not shadowed. Forward materials take no sunlight, and no shadow.

After drawing the map the client also asks the GPU whether the camera itself is in the sun (an occlusion query,
`FUN_140364cc0`), and moves a value (renderer `+0x10c0`) toward the answer. **PROVISIONAL**: where that shows was not
read.

## 5. Baked shadows (the G-buffer's o2.z)

- **Terrain**: the alpha of the cell's colour map (`.area` cell field 13). `LandPS` samples it as t10 and scales it by
  cb0[4], (2, 1, 0, 0): the colour doubled, the alpha as it is (`FUN_1403613f0`) `[code]`.
- **Props**: a 16-bit fraction in the record, `+0x54` (`FUN_1402e3b50`), one for the whole prop: 65535 in full sun. It
  goes to the model's `+0xd4` and with each submesh instance's `+0x2C` to `ModelVS` o6.y, which `ModelPS` writes out
  `[code]`. Of 6,696 props in 40 tiles, 1,313 have 0 and 860 have 65535 `[data]`.
- **Units**: 1. Nothing sets another value.

They were made with the same light: the baked shadows of trees and crates lie where the shadow map puts them.

## 6. The blob shadow

The land renderer loads `Art\Dev\Default_Shadow_Blob.tex` and `FUN_140364970` draws it as a decal under each object of
its dynamic list whose switch (`+0xBC`, vtable `+0x160`) is on. It is a multiply onto the blue and alpha channels of
the G-buffer's o2 (decal kind 13): the texture's alpha takes from the baked sunlight and its red from the ambient
light, over the box of the model's stand (sequence 150), half a unit larger each way.

The world's units never have it: every call that creates one passes 0 for the switch, and no call that turns it on
for a unit was found. The only ones that set it to 1 are a UI model's (`FUN_140726ec0`) and the fortune chest's
(`FUN_1407893a0`). **PROVISIONAL**: found by scanning the calls, not by a capture.

## 7. Checked against the real client

Captures of world 1346 (flat grass) show the shadow at the screen angle the fixed direction gives for the heading on
the minimap, under a blue night sky and under an orange one: behind and to the right of a character seen toward the
north-north-west, and straight to the right of one seen toward the north-east. It starts away from the feet, and its
edges are as soft. The server's time of day in those captures is not known.

## 8. In Openstar

`crates/client/src/shadow.rs` has §2, the fade and the rules of §3; `scene/shadow_pass.rs` draws the map; `scene.wgsl`
`sun_shadow` reads it, and `cloud_shadow` takes the clouds' part off (`clouds.md`). Departures:

- The map's coordinates have no half texel added: it makes up for the client's render targets' pixel centres.
- What is drawn into the map is only what can shadow something read back (the receivers' sphere drawn out toward the
  light); the client draws all the map holds. The picture is the same.
- Props are drawn without back-face culling, as in our colour pass.
- Not built: the blob, the camera's own occlusion query. Spell effects' models do not cast.
- The PreGame scenes have no shadow map. **PROVISIONAL**: not read whether the client's do.
