---
title: Post Processing (bloom, grade, colour correction, gamma, FXAA)
status: derived
date: 2026-12-23
client_functions:
  - FUN_1403608a1
  - FUN_140262400
  - FUN_140258740
  - FUN_140258cc0
  - FUN_14025a590
  - FUN_140253a90
  - FUN_14025485b
  - FUN_1407c3beb
  - FUN_1407c53a1
  - FUN_1407c8cd4
  - FUN_1407ce760
  - FUN_1407cdd20
  - FUN_1407d2465
  - FUN_1407d3595
  - FUN_1407d5eb0
tables: []
---

# Post Processing (`WildStar64.exe` Build 16042)

What becomes of the drawn scene before the full screen effects and the UI go over it. The bloom's passes are in
`ARCHITECTURE.md` (*Post chain*); this has the order, the options and what they switch.

Openstar: `crates/vfs/src/sky.rs` (`PostProcess`) and `sky/color_lut.rs`, `crates/client/src/post.rs` with `post.wgsl` and
`fxaa.wgsl`, `graphics.rs` (the options), `sky/blend.rs` and `scene/world_view.rs` `relight` (the skies' blend).

## 1. The options `[code]`

A console variable's values are read as `values[min(*DAT_140c63750, count)]`, so a change shows in the next frame.

| Variable | Name string, values | Type, range, default | Effect |
|---|---|---|---|
| `ppp.gamma` | `0x140ae3d50`, `0x140c40120` | float, 0.01 to 2, 1 | the grade's last exponent (§3); the exponent of a sky without a post track (§2) |
| `ppp.cc` | `0x140ae3d40`, `0x140c400e0` | bool, on | `WorldPS` variant 1 for 0 (`0x140258db7`), and whether the skies' cubes are added up at all (`0x1407c8a69`) |
| `fxaa.enable` | `0x140ae3d10`, `0x140c40520` | bool, on | `FxaaPS`, or a plain copy (`0x14025a6b9`) |
| `fxaa.preset` | `0x140ae3d28`, `0x140c404c0` | integer, 0 to 5, 3 | which variant of `FxaaPS` (§5) |

## 2. The order `[code]`

The deferred renderer (vtable `0x140b60750`) keeps two targets of the scene's size, `+0x670` and `+0x678`, made by
`FUN_14025485b` in format 0 of the table at `0x140ae8120`: `B8G8R8A8_UNORM`, read with linear filtering and clamped
edges, one mip level. The scene lies in `+0x670`.

1. `FUN_140262400` (vtable `+0xb8`), called by the scene (`0x140360c66`) after everything it draws in the world, with the
   skies' blended post block, whose saturation the full screen effects have scaled
   ([full-screen-effects.md](full-screen-effects.md) §5):
   1. the bloom (`FUN_140258740`) into `+0x800`;
   2. the grade (`FUN_140258cc0`) from `+0x670` into `+0x678`. The two are then exchanged.
2. Whatever the scene draws in its state `0x16`. **PROVISIONAL**: not read.
3. `FUN_14025a590` (vtable `+0x40`), as the scene ends (`0x140361004`): `+0x670` to the back buffer (§5).
4. The full screen effects, then the UI. Neither is smoothed.

**The post block** (24 floats, one track a sky, `.sky` header 760) is what `ARCHITECTURE.md` lists. The skies' blocks are added
up by weight; floats 4, 5 and 10 to 14 are not (`0x1407c6e92..0x1407c702c`), so nothing can use them, and the volume of §4
is at `+0x60`. A sky without the track (40 of 1290, tests for the most part), and any weight left without one
(`0x1407c7e0e..0x1407c8016`), has: tint 1, 1, 1, pivot 1, saturation 1, contrast 1, brightness 1, **exponent `ppp.gamma`**,
bloom threshold 1.3, intensity 1, power 1 (`0x1407d3b51..0x1407d3cc0`; the values of variables that have no name).

## 3. The grade: `WorldPS.sho` `[shader]`

`c0` = (gamma, saturation, contrast, brightness), `c1` = tint, `c2` = (tint x pivot, exponent); `t0` the scene, `t1` the bloom.

```
x = |scene|^exponent + bloom
x = lerp(dot(x, (0.2125, 0.7154, 0.0721)) * tint, x, saturation)
x = lerp(tint * pivot, x, contrast)
x = x * brightness
x = sample(t2, x * 0.9375 + 0.03125)        variant 1 only
x = |x|^gamma
```

So the gamma is a plain exponent on the finished colour: over 1 darkens, under 1 lightens. Alpha is the scene's.

## 4. The colour correction

**The files** `[data]`. It is **not a track**: a `.sky` names one volume texture for the whole day, or none. The path is a UTF-16
string at header `0x4b0` (length with its terminator, u64) and `0x4b8` (offset from the header's end, u64), read by
`FUN_1407d5eb0` (vtable `+0x1c0`, "has one") and loaded to the sky's `+0x1e8` (`0x1407d2e70`). 79 of the 1290 skies name one, all
under `Art\Sky\Lut`: Northern Wilds, Crimson Isle, Levian Bay, Arcterra, the Destiny's rooms and some housing. Every
file there is `.tex` version 3, 16 x 16 x 16, one mip, format 0 (raw BGRA), 16,384 bytes after the 112 of the header: x is
red, y green, z blue. One that is not 16 deep is refused (`0x1407d248f`).

**The weights** `[code]`. A sky's (`+0x110`, `0x1407c75be..0x1407c760c`) is worked out as its share of the weather is
([weather.md](weather.md) §4), over the skies that have a cube: a group's total counts those alone (`0x1407c98da`), and a
group without any has no share and takes none from the groups under it (`0x1407c99b0..0x1407c9aac`). So `Sky\Death.sky`, which
has none, leaves the place's cube whole under it.

**The sum** `[code] [shader]`. Each frame, with `ppp.cc` on, `FUN_1407ce760` draws the volume at the sky manager's
`+0x19b8` (16 a side, `B8G8R8A8_UNORM`) by `CompositeCUBEMapPS.sho`, the variant being how many skies take part, at most
4 (the first in the manager's list), four slices a draw:

```
colour(r, g, b) = (r, g, b) / 15 * (1 - sum of the weights) + sum of weight * the sky's cube there
```

Without D3D10, `FUN_1407cdd20` does it on the processor. The grade reads the result with linear filtering between the
outer texels' centres, which also holds the colour to 0..1 before the gamma.

## 5. The smoothing: `FxaaPS.sho` `[code] [shader]`

`FUN_14025a590`, over `+0x670` once graded, so after the gamma:

- `fxaa.enable` off: `SimplePS` variant 1 copies it to the back buffer, stretched.
- on, and the scene's size (`+0x920`, `+0x924`) is the back buffer's (`+0x908`, `+0x90c`): `FxaaPS` straight to the back buffer.
- on, and it is not: `FxaaPS` into `+0x678` at the scene's size, then `SimplePS` stretches that.

`c0` = (1 / width, 1 / height, 0, 0) of the target (`+0x6c8`, `+0x6cc`). The variant is `fxaa.preset + 6 x` a variable without a
name (`0x140c40420`), which is 0 and which nothing can set, so 6 to 35 are never used.

The six differ in constants alone:

| Preset | Contrast, share of the brightest | Least contrast | Most blur | Blur over | First step | How many steps | Each later step |
|---:|---:|---:|---:|---|---:|---:|---:|
| 0 | 1/4 | 1/12 | 2/3 | 5 texels | 2.5 | 2 | 4 |
| 1 | 1/8 | 1/16 | 3/4 | 9 | 2 | 4 | 3 |
| 2 | 1/8 | 1/24 | 3/4 | 9 | 1.5 | 8 | 2 |
| 3 | 1/8 | 1/24 | 3/4 | 9 | 1 | 16 | 1 |
| 4 | 1/8 | 1/24 | 3/4 | 9 | 1 | 24 | 1 |
| 5 | 1/8 | 1/24 | 3/4 | 9 | 1 | 32 | 1 |

What it does, `L = 1.963211 g + r` being the brightness compared (blue has no part) and `M` the texel's own:

1. `range` = the brightest less the darkest of the texel and its four neighbours. Under
   max(brightest x the share, the least contrast) the texel stays as it is.
2. `blur = min(max(|mean of the four - M| / range - 1/4, 0) x 4/3, most blur)`.
3. The edge runs across if `|(UL + DL)/4 - L/2| + |(U + D)/2 - M| + |(UR + DR)/4 - R/2|` is at least the same with rows and
   columns exchanged, `|(UL + UR)/4 - U/2| + |(L + R)/2 - M| + |(DL + DR)/4 - D/2|`.
4. Of the two neighbours across the edge, the one with the larger step from `M` (the upper or left one if equal) gives
   the side, `between` = the mean of the two brightnesses, and `enough` = a quarter of the step.
5. From half a texel toward that side, both ways along the edge by the preset's steps, until the brightness is `enough`
   away from `between`.
6. The nearer end decides: if the texel and that end are on the same side of `between`, nothing is shifted; else the texel
   is read again `(1/2 - near / (near + far))` texels toward that side.
7. The result is `lerp(that, the mean of the 5 or 9 texels, blur)`; alpha is the texel's own.

Presets 0 to 2 sample with gradients as long as their steps. The target has one mip level and a filter without
anisotropy, so those change nothing.

## 6. Openstar's departures

- The scene target is `R16G16B16A16_SFLOAT`, so colours over 1 reach the bloom and the grade. The client's is 8-bit and cuts
  them off (§2). What the light passes add up to is cut off at 1 here too (`scene.wgsl` `light_target`); what is drawn
  after them is not.
- The exponent of a sky without a post track is 1, not `ppp.gamma`.
- The cubes are added up on the processor, when the skies or their shares change. All the skies in effect
  take part ([weather.md](weather.md) §4), which can be five: the place's four and the one over them.
- The outline of the unit under the mouse is drawn before the grade; when the client draws it is not read
  ([unit-highlight.md](unit-highlight.md)).

## 7. Compared with the client `[measured]`

Northern Wilds (world 426 at 4126.6, -721.5, -5408.0; `Sky\NorthernWilds_Tower_002.sky`, cube
`LUT_NW_Exterior_Main.tex`), a screenshot of the client with `fxaa.enable` on, `fxaa.preset` 5, `ppp.gamma` 1 and `ppp.cc` at its
default, against Openstar, which faced another way. The mean colour of a patch of the same snow:

| | In the light | In the shade |
|---|---|---|
| Client | 73, 172, 214 | 10, 54, 165 |
| Openstar with the cube | 69, 150, 210 | 8, 56, 168 |
| Openstar without | 64, 136, 255 | 18, 52, 169 |

The smoothing was compared with the shader's code only, not with a frame of the client.
