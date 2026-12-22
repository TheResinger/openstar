---
title: Weather: the sky files' particulate models
status: derived
date: 2026-12-22
client_functions:
  - FUN_1407d24d0
  - FUN_1407d6820
  - FUN_1407d5df0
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

The sky manager's draw walks its active sky instances (`manager + 0x530`, linked by `+0x88`) and calls this on
each with the same position. For an instance whose weight (`+0x100`) is above 0, each loaded particulate model is
given the transform at `0x140c78410` (three rows, taken to be the identity) with the position as its translation
and a scale of 1, an opacity equal to the instance's weight (`vtable + 0x70`), and two switches set to 1
(`vtable + 0x128`, `+0x140`) `[code]`.

So the weather follows the viewer rather than sitting in the world, and while one sky blends into another both
skies' particulates draw, each as strong as its sky's weight.

**PROVISIONAL**: the position is the fifth argument of the sky manager's draw (around `0x1407cec00`); its caller
was not read, so that it is the camera's position is assumed. What the two switches do was not read. That the
model's own emitters need nothing beyond playing sequence 150 is not checked against a capture.
