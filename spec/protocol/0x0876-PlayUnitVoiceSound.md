---
opcode: 0x0876
name: PlayUnitVoiceSound
direction: S2C
client_functions:
  read: FUN_14007a040
  handler: FUN_1403dc950 (world dispatcher case 0x1403edacb)
  uses: FUN_140483d20 (populates CCreatureDef +0x110 from Creature2.soundEventIdAggro)
status: derived
date: 2026-11-20
---

# 0x0876 PlayUnitVoiceSound (S2C)

Plays `source_unit_id`'s aggro sting (`Creature2.soundEventIdAggro` at `*(unit+0x18)+0x110`, falling back to `UnitRace.soundEventIdAggro` at `*(unit+0xd0)+0x10`, typically `SoundEvent 44598` `Play_GlobalAggro`) from `source_unit_id`'s audio emitter (`unit+0x1588`) when `listener_unit_id` matches the local player (`*(world+0x78) + 8`) `[code][table]`.

**Where in the flow:** in world (Level 1+): creature aggro audio cue directed at the player who pulled or received aggro `[code][table]`.

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 32 | u32 | `source_unit_id` | creature unit ID acquiring aggro (`+0x00`, resolved via `FUN_1403d90d0`) `[code]` |
| 1 | 32 | u32 | `listener_unit_id` | aggroed player unit ID (`+0x04`; `FUN_1403dc950` plays the sound only when equal to `*(int *)(*(world+0x78) + 8)`) `[code]` |

Types: `bits` = unsigned value of that many bits, LSB first in the stream; `bool` = 1 bit; `f32` = 32-bit IEEE 754 float; `s32` = 32-bit signed integer; `wstring` = length-prefixed UTF-16LE string (`FUN_140336040` / `FUN_140336a40`); nested `struct`s are defined in [_STRUCTS.md](_STRUCTS.md).

## Confidence and open questions

- Wire layout (`2 x u32`) and local-player listener filter + emitter playback in `FUN_1403dc950` are `[code]`-proven.
