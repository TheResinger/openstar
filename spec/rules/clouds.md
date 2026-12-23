---
title: Clouds: the drifting cloud models, how they are shaded, and the shadows they cast
status: derived
date: 2026-12-23
client_functions:
  - FUN_1407c3b60
  - FUN_1407c4fc0
  - FUN_1407c9d80
  - FUN_1407cbe00
  - FUN_1407cd580
  - FUN_1407d5a60
  - FUN_1407d5ad0
  - FUN_1407d5f20
  - FUN_140310f70
  - FUN_1403283c0
  - FUN_14025e420
  - FUN_14025e8c0
---

# Clouds

The skies' own models carry painted clouds that do not move. Over them drift others: flat models a sky's cloud set
names, let go at one side of a square field 4000 units wide around the viewer and carried across it at 15 units a second.
They alone shade the ground.

Values given with an address are console variables' (one for each quality level, all the same) `[code]`.

## 1. In the sky file and the tables

| Header | What |
|---|---|
| `+0x310` | which set drifts over the day: a count, then the offsets of the keys (`u32` seconds) and of the values, a `SkyCloudSet.tbl` id (0 for none). It wraps across midnight (`FUN_1407d5f20`) |
| `+0x328` | how opaque the clouds are, one `f32` a key; 1 without the track (`0x140c56100`) |
| `+0x1F0` | the clouds' lighting block, the fourth: its lights' SH |
| `+0x270` | that block's gradient, 272 bytes as the others' (`fog.md` §1): its 16 colours are the clouds' ramp |

`SkyCloudSet.tbl` (7 rows): `density`, and `skyTrackCloudSetId00..05`, one list for each band across the field, 0 for none.
`SkyTrackCloudSet.tbl` (22 rows): `count`, and up to 12 of `modelNN`, `minSizeNN`, `maxSizeNN`. The sets are of wispy (1, 4,
5), stormy (2, 6) and cirrus (3) clouds; 7 names an asteroid that did not ship. `[data]` 565 of the 1289 skies have the
first track, 314 of them naming a set, and one the second.

A cloud's model has one material, of **type 1** (record `+0x08`), up to a dozen patches of one texture, each on a bone,
and sequence 150, 16.7 s long, in which the patches move and scale. The vertices are within half a unit; the bones scale them
to several hundred.

## 2. The field (`FUN_1407c4fc0`, `FUN_1407c9d80`)

- X runs along the drift and Z across it, −2000 to 2000 each, the viewer at the middle and the clouds at y = 200. The field is
  turned by 45° about Y (`0x140c54d10`, sky manager `+0x1820`), so they drift toward (+X, −Z).
- The bands across it end at −1200, −200, 0, 200, 1200 and 2000 (`0x140c3ad70`).
- Between two keys of the set track the density is the two sets' mixed by how far the time is (nothing if either row is
  missing), and each cloud is of the later set with that probability.
- **As the world comes in** each sky in effect fills the field: `N = floor(weight × density)`, of which a band gets
  `floor(its width × N / 4000)`, at even random places.
- **After that**, each frame one sky, picked with its weight as the probability, is due `density × 15 × t / 4000` clouds, `t`
  seconds since any were let go. Once that is a whole one or more they start at x = −2000, evenly spread across.
- The model is an even pick from the band's list, but not the one the band let go last if the list has another: that gives
  the next one, or the one before the last. The size is even between the model's two.
- A cloud moves by 15 units a second (`0x140c54e60`) and is gone past x = 2000. Its sequence runs once over the whole way.
- Its opacity goes toward its target by 0.0003 a millisecond (`0x140c55760`), from 0. The target is
  `clamp((2000 − |x|) / (2000 − 1600)) ×` the skies' cloud opacity (`0x140c54e00`, `0x140c54da0`), or 0 while the sky it came
  from has a weight under 0.3 (`0x140c557c0`).

## 3. Drawing (`FUN_1407cbe00`, `M3CloudVS` / `M3CloudPS`)

The clouds are a model scene of their own (sky manager `+0xBB0`), drawn after the skies' models and before the fog over the
sky, in the view and in each face of the environment cube. A type 1 material takes the cloud shaders (`FUN_140310f70`,
`FUN_1403283c0` at `0x140329de7`); its frame lighting is the sky's with the clouds' SH in the models' place.

With `d` the direction from the viewer, `t` the texture's sample, `SH` with the irradiance weights of `FUN_140262d50`:

    through = saturate(sun·d − 0.866025) × 7.464102 × t.g        within 30° of the sun
    rgb     = ramp(t.r × 15/16 + 1/32) × tint × 2 SH(d) + through × the sunlight's colour (cb0[8])
    rgb     = lerp(rgb, fog map at the pixel, f × CloudFog)
    alpha   = t.a × opacity

`f` is the fog's amount as for the forward materials (`fog.md` §4), by the squared distance in the sky's space. Its far fade
is zero: nothing writes the view distance into the sky manager's copy of the lighting. So **`CloudFog` is the share of the
fog that the clouds take** (`M3CloudVS` cb0[7].x). The ramp is a 16-texel texture (t5) refilled each frame with the skies'
blended gradient, 8 bits a channel.

Blend 0 in the forward pass is `SRC_ALPHA`, `INV_SRC_ALPHA` for the colour and `INV_DST_ALPHA`, `ONE` for the alpha. The skies'
models are drawn with the write mask RGB, the clouds with RGBA (renderer flag `0x40`). A second target gets the texture's
alpha; what reads it was not looked for `[unproven]`.

## 4. The shadows

`FUN_1407cd580` clears each face of the cube to 0, alpha too. The dome writes alpha 0, the skies' models none, and the baked
cube laid over them (§5) keeps what is there, so **mip 0's alpha is how much cloud covers each direction**.

`LightSunSkyPS` reads it in all its 96 variants, with the shadow map or without:

    q      = p − focus                          p the pixel, focus the point the camera looks at (cb1[10].xyz)
    toward = q + L × (500 − q.y) / L.y          L = (−0.5, 0.70710677, −0.5)  (cb0[13], cb0[14], `FUN_14025e420`)
    shadow = shadow × (1 − 0.6 × cube(toward, mip 0).a)

So the light goes the way the other shadows' does (`sun-shadows.md` §2), not the sky's sun's, up to a plane 500 units over the
focus (`0x140c403c0`), and the cube is looked up from the focus. The clouds are 200 up and the plane 500, so the shadows are
2.5 times as large as the clouds and move as much faster, 37.5 units a second; and as the clouds stand around the viewer, the
shadows go along with the player. 0.6 is `0x140c56280`.

## 5. The rest of the cube

The header's `+0x350` names one baked cube a sky (`EnvMap\...tex`; 1289 skies, 152 different). Up to four, of the skies in
effect, are laid over each face with `CompositeEnvMapPS`: each tinted by the sunlight's colour (white with bit 4 of the
header's `+0x08`) and by the sky's share, factors `ONE`, `INV_SRC_ALPHA` for the colour and `ZERO`, `ONE` for the alpha. It is
`lod.envMapSize` texels a side (128 to 512, 256 by default), with all its mips (`FUN_1407c4c00`).

`LightShaftVS` / `LightShaftPS` have nothing to do with the sky: `FUN_14034dc80` loads them with the water's shaders. Their use
was not read `[unproven]`.

## 6. In Openstar

`vfs::sky::clouds` reads the tracks, `crates/client/src/clouds.rs` runs the field, `scene/skies.rs` draws it and `scene.wgsl`
`cloud` and `cloud_shadow` are §3 and §4. Departures:

- The fog's colour on a cloud is worked out by direction (`fog.md` §7).
- The baked cubes of §5 are not drawn, and `lod.envMapSize` is not applied.
- The random numbers are our own.
- **PROVISIONAL**: the clouds' order. The client sorts them by a key it sets to where they are across the field
  (vtable `+0xE0`); ours are drawn in the order they came.
- Not compared with the real client.
