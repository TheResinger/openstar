---
opcode: 0x077F
name: PetDespawned
direction: S2C
client_functions:
  read: FUN_14007ab50
  handler: FUN_1403c09b0 (world dispatcher case 0x1403f0b62)
  uses: FUN_1403d60d0
status: derived
date: 2026-11-18
---

# 0x077F PetDespawned (S2C)

Removes a despawned pet from the local player's active pet map (`world + 0x6fa0`) and fires Apollo event `PetDespawned(pet_unit_id)` if the pet was present.

**Where in the flow:** in world (Level 1+ Engineer bots & class/summoned pets): sent when a pet previously registered by [0x0068 PetSpawned](0x0068-PetSpawned.md) despawns or is dismissed.

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 32 | u32 | `pet_unit_id` | world unit ID of the despawned pet (`+0x00`, erased from `world + 0x6fa0`) |

Types: `bits` = unsigned value of that many bits, LSB first in the stream; `bool` = 1 bit; `f32` = 32-bit IEEE 754 float; `s32` = 32-bit signed integer; `wstring` = length-prefixed UTF-16LE string (`FUN_140336040` / `FUN_140336a40`); nested `struct`s are defined in [_STRUCTS.md](_STRUCTS.md).

## Confidence and open questions

- Wire layout (`32` bits via `FUN_14007ab50`), `world + 0x6fa0` lookup/erase (`FUN_1403c09b0` -> `FUN_1403d60d0`), and conditional `PetDespawned` emission are `[code]`-proven.
