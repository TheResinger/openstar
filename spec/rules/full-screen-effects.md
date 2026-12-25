---
title: Full Screen Effects (low health, blindness and other overlays)
status: derived
date: 2026-12-23
client_functions:
  - FUN_1403eb430
  - FUN_1403eb690
  - FUN_1403eb750
  - FUN_1403ead20
  - FUN_1403eb3c0
  - FUN_1403e59a0
  - FUN_1403e5de0
  - FUN_1403e9aa0
  - FUN_1403ebc30
  - FUN_14036e3a0
  - FUN_140258cc0
  - FUN_14045de60
  - FUN_1405da280
  - FUN_1405da300
  - FUN_1405da220
tables:
  - FullScreenEffect.tbl
  - GameFormula.tbl
  - CCStateAdditionalData.tbl
  - Spell4Effects.tbl
---

# Full Screen Effects (`WildStar64.exe` Build 16042)

Overlays over the finished frame, under the UI, that also take colour from the world. They are not what the dead see (§5).

Openstar: `openstar-rules`' `screen_effect.rs` (the list and its numbers), `openstar-lua`'s `combat_state.rs`
(`wanted_screen_effects`), `openstar-client`'s `screen_fx.rs` (the pictures) and `scene/screen_pass.rs` (the drawing).

## 1. The table `[table]`

`FullScreenEffect.tbl`, read by `FUN_1401ffde0`: `texturePath` (`+0x10`), `modelPath` (`+0x18`), `priority` (`+0x20`),
`fullScreenEffectTypeEnum` (`+0x24`), then four `Start` / `End` pairs of floats from `+0x28`: `alphaMin`, `alpha`, `hz`,
`saturation`. 16 rows:

| Rows | What | Type | Priority |
|---|---|---|---|
| 1 *Low Health effect* | the texture `UI\LowHPFX\LowHPFX.tex` | 0 | 1 |
| 12 *Low Health Effect 2* | the model `FS_Snare_01_BLU.m3` | 2 | 1 |
| 2, 7 *CC - Blind* | `FS_Blind_Shutter_01_BLK.m3`, `..._WTE.m3` | 1 | 5 |
| 3, 4, 5 *CC - Snare, Root, Hold* | models, blue, green and red | 1 | 1 |
| 6, 17 *Dmg - Wind*, 16 *Swarm*, 13 *Fatigue*, 14 *Hologram* | models | 1 | 1 |
| 8, 15, 19 *Cinema*, 10 *Text - LevelUp* | models | 1 | 5, 1, 1, 5 |

Rows 1 and 12 share their ranges: `alphaMin` 0.25 to 0.75, `alpha` 0.5 to 1, `hz` 0.75 to 2, `saturation` 1 to 0.6. In
every other row all of them are 1 throughout, so nothing of it pulses, fades or takes colour.

## 2. The list (`world + 0x73c0`) `[code]`

Entries of 0x78 bytes: id `+0x00`, type `+0x04`, priority `+0x08`, duration `+0x0c`, the cast and the unit that started it
`+0x10` / `+0x14`, the eight floats `+0x18..+0x34`, the model `+0x38` or the texture `+0x40`, the state `+0x48` and the
numbers of §3 from `+0x4c`.

- **Start** (`FUN_1403eb430(world, id, duration, cast, unit)`). An entry with the same id, whoever started it, makes it do
  nothing, unless that entry is ending (state 3), which is then freed for the new one. The model is loaded if the row
  names one, else the texture. The entry goes before the first with a priority as high as its own or higher: the list is
  drawn from its head, so a higher priority covers a lower one, and of two equal ones the older covers the newer.
- **Stop** (`FUN_1403eb690(id, cast, unit)`). The entry must have all three. If it is on screen and its model carries
  sequence 165 (`Default_Death`), it plays that and is ending (state 3); any other is freed at once.
- **The model's sequences.** 1334 (`Default_Birth`) each time the effect comes on screen (`FUN_1403eb750`); at a
  sequence's end (`FUN_1403eb3c0`) 150 (`Default_Stand`) while it is on screen, or its end if it is ending.

Who starts them (every caller of `FUN_1403eb430`):

| Caller | Effect | Duration, cast, unit | Stopped by |
|---|---|---|---|
| the world's start, `FUN_1403e5de0` | `GameFormula[605].dataint0` (1), then `GameFormula[1062].dataint0` (12); 1 without the row | 0, 0, 0 | never |
| Blind (state 15) on the controlled unit, `FUN_14045de60` | `CCStateAdditionalData.dataInt00` of the effect's `dataBits07` row, else `GameFormula[615].dataint0` (2); 0 is none; kept at `unit + 0x500` | the state's, 0, 0 | the state's end (`0x14045e2d1`) |
| spell effect 95 on the player or the unit they control, `FUN_1405da300` (after its delay) | `dataBits00` (`FUN_1405da280`) | the effect's `+0xbc`, the cast, the unit | the effect's end (`FUN_1405da220`) |
| a cinematic's command 0x0d, `FUN_1405cd200` ([0x021A](../protocol/0x021A-CinematicMessage021A.md)) | the message's | the command's time, 0, 0 | command 0x0e ([0x0223](../protocol/0x0223-CinematicMessage0223.md)) |

The level-up text (row 10) is effect 95 of the level-up spells, `Spell4` 77398 and its tiers (77407 for level 3) `[table]`.
The server casts one as the level rises and again for the client's 0x07A5 two seconds later. The second cast's 0x07F4 comes
before the 0x0811 that takes the first away, so its start finds the text in the list and does nothing, and the 0x0811 then
ends it: **it shows once** `[code][capture]`. The order of the messages decides this, so Openstar keeps the starts and stops
in that order (`Units::screen_changes`).

## 3. Each frame (`FUN_1403eb750`) `[code]`

`world + 0x73c8`, the colour left to the world, starts at 1. Then for each entry whose picture is loaded, how far it is
along its range, `p`:

| Type | `p` | Not shown (state 1) when |
|---|---|---|
| 0 | `(t - h) / t`, `h` = the player's health over their maximum, `t` = `GameFormula[605].datafloat0` (0.4) | `h > t`; there is no player; **the player is dead** (`unit + 0x250`) |
| 1 | the time since it came on screen over its duration | never |
| 2 | as 0 with `t` = `GameFormula[1062].datafloat0` (0.2) | as 0 |
| other | 0 | never |

`p` is held to 0..1. In types 0 and 2 the divisor is `t` less a tunable without a name that is 0 (`0x140c45d00`), and a
field that is only ever set to 0 (`world + 0x7380`, by the constructor) would show them to the dead as well.

Every value is `(end - start) * p + start`. With `s` the seconds since the effect came on screen:

- opacity (`+0x5c`) = `(sin(2 pi hz s + phase) + 1) / 2 * (alpha - alphaMin) + alphaMin`: it pulses between the two, `hz`
  times a second;
- `phase` (`+0x54`) starts at 0 and, when `p` changes, takes up the difference (`2 pi s (hz before - hz now)`), so that the
  pulse does not jump;
- `world + 0x73c8` becomes the least of itself and the effect's `saturation`.

So from 40 % of health down red edges pulse, faster and stronger the less there is, and from 20 % down the second effect
joins them. The least colour a living player is left is 0.6.

## 4. Drawing (`FUN_1403ead20`) `[code]`

The scene calls `FUN_1403ebc30` (parameters `+0x1e8` / `+0x1f0`) once the frame is rendered and graded
(`FUN_14036e3a0`, its last call), and that calls this; the UI is drawn after it. Entries on screen or ending whose
opacity is at least 1/255 are drawn from the head of the list:

- **A texture** by `SimplePS` variant 1 (texture times vertex colour) over the whole frame, stretched to it, in white at
  the effect's opacity; blend 4 and 5 of `DAT_140ae8040`, SRC_ALPHA and INV_SRC_ALPHA.
- **A model** in a scene of its own (`world + 0x73b8`), at its opacity (the instance's vtable `+0x70`), seen from (0, 0, 1)
  toward the origin with Y up, by a projection that maps x and y from -1 to 1 to the frame's edges, whatever its shape,
  and z from -100 to 100. The models are quads of just that size.

**PROVISIONAL**

- That scene's light is not read. It is taken to have none: the models' materials are all glow, and row 2 (*BLK*) has a
  white texture and a black glow, so only without light is it black.
- `UI\LowHPFX\LowHPFX.tex` and the models look as Openstar draws them; no capture of the real client was compared.

## 5. The colour they take, and the dead `[code]`

`FUN_1403e9aa0` fills the scene's parameters, 0x230 bytes that it first sets to zero. At `+0x128` it writes
`world + 0x73c8`, but only when there is no player or the player is not dead (`0x1403e9db3..0x1403e9dd1`). The scene
(`FUN_14036e3a0` copies the parameters to `+0x120`) multiplies the sky's saturation by it right before the grade
(`0x140360c2c..0x140360c63`, the post-processing block's `+0x18`, which `WorldPS` uses in `FUN_140258cc0` as
`lerp(luminance * tint, colour, saturation)`), **unless it is 0**, which stands for "not given".

So the effects of low health and what they take from the colour are for the living alone: a dead player's health is 0,
but neither shows (§3), and the parameter is left out besides. What a dead player sees is not a full screen effect. It
is the sky `Sky\Death.sky`, which the client's own event 16 sets over the world ([phasing.md](phasing.md) §6.3).
