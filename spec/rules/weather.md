---
title: Weather: the sky files' particulate models
status: derived
date: 2026-12-22
client_functions:
  - FUN_1407d24d0
  - FUN_1407d6820
  - FUN_1407d5df0
  - FUN_1407cec10
  - FUN_1407d3510
  - FUN_140356560
  - FUN_140388a30
---

# Weather: the sky files' particulate models

The client has no weather system of its own. Falling snow, rain, mist, dust, embers and fireflies are particle
models that a `.sky` file lists, played around the viewer while that sky is in effect.

## 1. In the file `[data]`

The `.sky` header (`YKSX`, version 16, 0x4C0 bytes) holds at `+0x340` a count (u64) and at `+0x348` an offset
(u64, from the end of the header) to a list of strings. The list is `count` entries of 16 bytes, `{u64 length in
UTF-16 units including the terminator, u64 offset}`, followed by the strings; an entry's offset counts from the end
of the entries. Each string is the archive path of an `.m3`, for example
`Art\FX\Model\Particulates\Snow_LightDown_WTE\Snow_LightDown_WTE.m3`. An empty string (length 1) is an unused slot.

Checked against all 1289 `.sky` files of build 16042: 575 name at least one model and none names more than four.
The commonest are `FireFlies_Light_YLW`, `Dust_Dirt_BRN`, `Dust_LightDirt_BRN`, `FireEmbers_Medium_ORG`,
`Rain_LightDown_BLU`, `Mist_Light_BLU` and `Snow_HeavyDirectional_WTE`; 82 skies name
`Art\FX\Model\Particulates\None\None.m3`.

## 2. Loading (`FUN_1407d24d0`)

When a sky instance loads its models it takes the first `min(count, 4)` entries. Each path that is not empty is
loaded as a model into the instance's four slots at `+0x148..+0x160` and set playing its sequence 150 (0x96) at
rate 1; an empty path or a failed load leaves the slot empty `[code]`. `FUN_1407d5df0` tells whether a sky has any
(count not 0 and the first length not 0).

## 3. Each frame (`FUN_1407d6820(instance, position)`)

The sky manager's draw (`FUN_1407cec10`, slot `0x60` of the vtable at `0x140b79930`) walks its active sky instances (`manager + 0x530`, linked by `+0x88`) and calls this on
each with the same position. For an instance whose weight (`+0x100`) is above 0, each loaded particulate model is
given the transform at `0x140c78410` (three rows, taken to be the identity) with the position as its translation
and a scale of 1, an opacity equal to the instance's weight (`vtable + 0x70`), and two switches set to 1
(`vtable + 0x128`, `+0x140`) `[code]`.

So the weather follows the viewer rather than sitting in the world, and while one sky blends into another both
skies' particulates draw, each as strong as its sky's weight. The opacity multiplies the particles' alpha
(`spec/rules/particles.md` §9), not their colour.

**PROVISIONAL**: the position is the fifth argument of the sky manager's draw; its caller was not found, so that it
is the camera's position is assumed. What the two switches do was not read.

## 4. The weights

**Which skies.** `FUN_140356560` asks the world object (vtable `+0x1B8`, `FUN_14036d040`) for the skies at a place: up
to four `WorldSky.tbl` ids and weights, which the `.area` object fills from the position as a fraction of its tile
(`FUN_140388a30`, vtable `+0xC0`). Each loaded one is given to the sky manager as its weight over the sum of the loaded
ones; with a sum of 1e-5 or less the world's default sky (world `+0xA10`) gets a weight of 1. `[code]`

**The cells' skies** `[data]`. A terrain cell's 16 sky ids and 16 weights are four groups of four, one group per corner
of the cell: corner `x + 2z`, so 0 is the low x, low z one, 1 the +x, 2 the +z and 3 the far one. A corner's weights are
out of 255 (4,315,078 corners of the shipped `.area` files add up to 255; 259,122 do not). Every pair of neighbouring
cells whose skies vary agrees on the corners they share (15,929 pairs along x and 15,809 along z). Most cells
(963,382) name one sky; 158,739 name two, 21,192 three to six.

**PROVISIONAL**: the function that reduces a cell's 16 to four was not found. The corners' weights are taken to blend
bilinearly over the cell, summed per id, with the four heaviest kept.

**The place** is the point the camera looks at (scene `+0x360`). **PROVISIONAL**: in the last function read, `FUN_140388a30`, the
cell object's vtable `+0xC0` gets the place as fractions of the cell of 32 units it is in, and gives four ids and weights at
once, which fits the bilinear reading; the method itself was looked for by its flags and its writes and not found.

**Groups.** An instance holds a raw weight in each of three groups (`+0x50`, `+0x54`, `+0x58`; `FUN_1407d3510(group,
weight)` adds to one). The terrain's skies are group 0; groups 1 and 2 are the overriding skies, which cross-fade over it
(world `+0xA40`, `+0xA60`, `FUN_1403726d0`). `[code]`

**An overriding sky comes and goes** (`FUN_1403724f0` each frame) `[code]`. Each of the two holds the sky that is coming in or
there (`+0x08`), the one it takes the place of (`+0x10`) and how far it has (`t`, `+0x18`).

- Another sky wanted: the one there becomes the old one and `t` starts at 0. The old one wanted again: the two change places
  and `t` becomes `1 − t`. None wanted: the one there becomes the old one, with nothing coming in.
- `t` grows by the blend rate of the sky coming in (the float at `+0x10` of its file, `FUN_1407d2f00`), or by a rate set with it;
  with nothing coming in by that of all the skies in effect together (sky manager `+0x1660`). At 1 the old one is let go.
- The coming sky weighs `t` in the group and the old one `1 − t`. The group's most is 1 with both, `t` with only a new one,
  `1 − t` with only an old one.
- **An event's group** (`+0x3B8`): `min(that, last frame's + the rate of all the skies × dt)`.
- **A room's** (`+0x3B4`): that, while the camera is in a room; outside it falls by the rate of all the skies, its sky staying until
  it is 0.

**Shares** (`FUN_1407c4fc0`, `FUN_1407c8af0`, `0x1407c9ad0`) `[code]`. Each of 29 properties of a sky is blended with shares of
its own: summed over the groups, a sky's raw weight × the inverse of the group's total × the group's own share, where the
total counts only the skies that set the property and its inverse is 0 at 1e-5 or less. A group none of whose skies sets it
has no share, and leaves the property whole to the groups under it. With `w1`, `w2` how far the overriding groups are in, the
groups' shares are `(1 − w1)(1 − w2)`, `w1 (1 − w2)` and `w2`. What is left where no group has any goes to the client's
defaults.

| Property | Set when the header has | |
|---|---|---|
| each lighting block's SH and gradient | a light in the block or its gradient (`FUN_1407d5c50` and the next three) | the base SH alone does not count; raw SH counts in the first only |
| the sun | `+0x2A0` | its two angles are added up in degrees |
| the sunlight | `+0x288` | |
| the fog's distances | `+0x2D0` | |
| the horizon | `+0x3C8` | |
| the sky's models | `+0x2E8` | the share (`+0xF8`) multiplies each model's opacity; forward, even an opaque model is blended |
| the baked environment cube | `+0x358` a string | `+0xFC` |
| the weather | `+0x340`, and its first string (`FUN_1407d5df0`) | `+0x100` |
| bloom and grade | `+0x2F8` | |
| the colour correction | `+0x4B0` a string (`FUN_1407d5eb0`) | `+0x110`; [post-process.md](post-process.md) §4 |
| the clouds' opacity | `+0x328` | |
| each of the eight liquids' colours | `+0x3E0 + 0x18 i` (`FUN_1407d5e70`) | no default: 0 where no sky has one; [water.md](water.md) §6 |

The winds and the clouds go by the sky's plain weight (`+0x5C`: its raw weight in each group × the group's share, whoever
else has any; [clutter.md](clutter.md) §6, [clouds.md](clouds.md) §2).

So a sky without a list does not thin its neighbours' weather, and one that clears it lists `None.m3`, as 82 do.

## 5. The models `[data]`

The skies name 65 different models. Their 111 emitters are 80 of kind 2, the environment particles that fill a box
around the emitter (`spec/rules/particles.md` §7.4), and 31 of kind 0. All of them are fogged, none follows its emitter
or inherits its motion, and 41 feel the wind (snow 2, rain 0.1, fireflies 0.04). Four models have meshes of their own.
Four emitters, `Dust_Dirt_BRN`'s and `Mist_Light_BLU`'s among them, have an "on" switch that is always 0, so they never
spawn as the simulation reads.

## 6. What is not built

Openstar (`vfs::sky::blend`, `world_sky.rs`, `scene/skies.rs`) blends all three groups: 1 is the sky of the building's room the
camera is in (`structure-i3.md` §4) and 2 the one a client event sets (`phasing.md` §6.3), without a fade between two of a group. Where a cell names no sky the last ones stay; the client takes
the world's default, whose source was not read. The skies' models are drawn sky by sky, the heaviest first, where the client
sorts them all together. The place is the player's position. The particles feel no wind (`spec/rules/particles.md` §10).

## 7. Compared with the client

The Landing Site of Northern Wilds (world 426 at 4126.6, −721.5, −5408.0; sky 135, `Snow_HeavyDirectional_WTE.m3`), 12
screenshots of the client against 6 captures of Openstar, both 3440 × 1417 with `camera.fovY` 120, over the same snowbank
(1500 × 420 pixels). Flakes are the spots brighter than the median of the frames. Openstar had no fog then. `[measured]`

| | Client | Openstar, flakes unlit | Openstar, flakes lit |
|---|---:|---:|---:|
| spots a frame | 29 (15 to 51) | 21 (5 to 40) | 22 (6 to 37) |
| length, median and 90 % (pixels) | 9.9, 23.8 | 9.2, 21.3 | 8.3, 20.8 |
| width, median (pixels) | 3.7 | 2.7 | 2.8 |
| peak over the ground, median and 90 % (of 255) | 37, 110 | 64, 146 | 58, 110 |

So the client has no fewer or smaller flakes than the emitters say, and it draws some right before the camera, which the box
being about the camera (§3) explains. What it does is light them (`particles.md` §9.3): of the 108 emitters in the
models' `Particulates` folders 47 have lighting 2 with a normal map, and 33 lighting 1.

The field of view matters more than anything else when comparing. The flakes lie within 10 units of the camera and their
size on the screen goes with `1 / tan(fovY / 2)`: at the default `camera.fovY` of 50 they are 3.7 times as long and wide as at 120.

The clumps of dots (the model's first emitter, unlit) were still brighter than the client's, (196, 208, 250) against (156,
174, 190) at their brightest. Both emitters are fogged in the client, and in Openstar now too (`fog.md` §4); whether that
closes the gap has not been measured.
