---
opcode: 0x0931
name: UnitIdListUpdate
direction: S2C
client_functions:
  read: FUN_14007a550
  handler: FUN_1403da5c0 (world dispatcher case 0x1403ed96d)
status: derived
date: 2026-11-18
---

# 0x0931 UnitIdListUpdate (S2C)

Replaces the `ModelBone` customization slider float array stored on a unit at `unit + 0xd28` and sets actor-rebuild dirty flag `unit + 0xf4 = 1` `[code]`.

**Where in the flow:** in world (Level 1+): barber / character customization update of a player or humanoid unit's `ModelBone` slider weights (`unit + 0xd28`, read by `FUN_140466ec0` into `ActorDesc + 0xb0..0xb8` when `unit + 0xd08 == NULL` and `unit + 0xf0 == 0`) `[code]`.

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 32 | u32 | `unit_id` | target unit ID (`+0x00`) `[code]` |
| 1 | 32 | u32 | `count` | number of 32-bit `ModelBone` slider floats (`+0x04`) `[code]` |
| 2 | count x 32 | f32[count] | `bones` | raw block of `count x 4` bytes (`*(+0x08)`, `FUN_140337160`), copied into `unit + 0xd28` (same array initialized from `0x0262` player `bones` and `CharacterEntry.bones`) `[code]`. What each value is: [character-customization.md](../rules/character-customization.md) §4.1, §4.4 |

Types: `bits` = unsigned value of that many bits, LSB first in the stream; `bool` = 1 bit; `f32` = 32-bit IEEE 754 float; `s32` = 32-bit signed integer; `wstring` = length-prefixed UTF-16LE string (`FUN_140336040` / `FUN_140336a40`); nested `struct`s are defined in [_STRUCTS.md](_STRUCTS.md).

## Confidence and open questions

- Wire layout (`u32 unit_id`, `u32 count`, `f32[count]`), copy into `unit + 0xd28` + `unit + 0xf4 = 1` in `FUN_1403da5c0`, and `ActorDesc` consumption in `FUN_140466ec0` are `[code]`-proven.
