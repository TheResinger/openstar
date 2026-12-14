---
opcode: 0x0810
name: SpellTargetStacks
direction: S2C
client_functions:
  read: FUN_140095da0 (nested FUN_140080bf0)
  handler: FUN_1405a5980 (world dispatcher case 0x1403ee32b) -> FUN_1407188d0 -> FUN_140717df0
status: verified
date: 2026-11-19
---

# 0x0810 SpellTargetStacks (S2C)

Sets the stack count of each listed `(casting_id, target_unit_id)` target node and restarts its buff duration timer `[code]`.

**Where in the flow:** in world: buffs are refreshed or change stack count `[code]`.

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 32 | u32 | `entry_count` | number of `SpellTargetValue` entries (`+0x00`) `[code]` |
| 1 | entry_count x struct | SpellTargetValue[entry_count] | `entries` | `(casting_id, target_unit_id, value)` where `(u16)value` is the new stack count (`+0x08`; see [SpellTargetValue](_STRUCTS.md#spelltargetvalue)) `[code]` |

Types: `bits` = unsigned value of that many bits, LSB first in the stream; nested `struct`s are in `_STRUCTS.md`.

## Behaviour

- `FUN_1407188d0(node, (u16)value)` restarts the buff entry's timer (`+0x20 = now`, `+0x24 = node+0x48`), then `FUN_140717df0` sets `node+0x50` and adjusts the buff entry's stack count (`+0x1c`), firing `BuffUpdated` (`FUN_1405bc0d0`) or removing the buff when its count reaches `0` `[code][lua]`.

## Evidence

- Registry entry: opcode 2064 (`struct_size = 16`, `read = FUN_140095da0`), from `FUN_14006c290` `[code]`.

## Second-reading verification

Independent binary re-derivation (`FUN_14006c290`, `FUN_140095da0`, `FUN_140080bf0`, `FUN_1405a5980`, `FUN_1407188d0`, `FUN_140717df0`) matched `entry_count` and all three `SpellTargetValue` fields (`casting_id`, `target_unit_id`, `value` stack count) field-for-field. Promoted to `status: verified`.
