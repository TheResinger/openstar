---
opcode: 0x014E
name: CorpseLootInteractRequest
direction: C2S
client_functions:
  write: FUN_14007aea0
  size: FUN_14007c010
  sender: FUN_1403a0f80
status: derived
date: 2026-11-18
---

# 0x014E CorpseLootInteractRequest (C2S)

Requests looting a lootable corpse/unit (`unit_id`) when right-clicking or interacting with a corpse in world (counterpart to vacuum loot [0x0185 VacuumLoot](0x0185-TargetUnitChanged.md) and individual item take [0x014F LootTakeItem](0x014F-LootRequest.md)). Sent through `FUN_1403f4900`: `0x0244{0x038C{frame}}` with `0x038C` selector `3`.

**Where in the flow:** in world (Level 1+): sent by `FUN_1403a0f80` when interacting with a corpse whose vtable `+0x350(0xc1)` lootable check succeeds (after standing up if seated).

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 32 | u32 | `unit_id` | corpse/lootable unit ID (`*(param_2 + 8)`) |
| 1 | 1 | bool | `flag` | 1-bit flag (`+0x04`, always `0` in `FUN_1403a0f80` because `local_res8 = (ulonglong)*(uint*)(param_2 + 8)`) |

Types: `bits` = unsigned value of that many bits, LSB first in the stream; `bool` = 1 bit; `f32` = 32-bit IEEE 754 float; `s32` = 32-bit signed integer; `wstring` = length-prefixed UTF-16LE string (`FUN_140336040` / `FUN_140336a40`); nested `struct`s are defined in [_STRUCTS.md](_STRUCTS.md).

## Confidence and open questions

- Wire layout (`32`b `unit_id` + `1`b `bool` = 33 bits `0x21`, shared writer `FUN_14007aea0`) and corpse loot check `vtable+0x350(0xc1)` in `FUN_1403a0f80` are `[code]`-proven.
