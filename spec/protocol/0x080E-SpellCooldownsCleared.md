---
opcode: 0x080E
name: SpellCooldownsCleared
direction: S2C
client_functions:
  read: FUN_1400807f0
  handler: world dispatcher case 0x1403ee4c9 (FUN_14046b440(player); world+0x7180 = unknown_0)
status: derived
date: 2026-11-19
---

# 0x080E SpellCooldownsCleared (S2C)

Clears every entry in the local player's cooldown list (`FUN_14046b440`, running end callbacks) and stores the 1-bit flag at `world+0x7180` `[code]`.

**Where in the flow:** in world: the server wipes the local player's active cooldowns `[code]`.

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 1 | bool | `unknown_0` | 1-bit flag (`+0x00`, `FUN_1400807f0`) stored as `u32` at `world+0x7180`; downstream meaning `[unproven]` `[code][unproven]` |

Types: `bits` = unsigned value of that many bits, LSB first in the stream; `bool` = 1 bit; nested `struct`s are in `_STRUCTS.md`. Offsets in the `unknown_<hex>` names are the field's offset in the client's in-memory struct.

## Evidence

- Registry entry: opcode 2062 (`struct_size = 4`, `read = FUN_1400807f0`), from `FUN_14006c290` `[code]`.

## Second-reading verification

Independent binary re-derivation (`FUN_14006c290`, `FUN_1400807f0`, world dispatcher case `0x1403ee4c9`, `FUN_14046b440`) matched the 1-bit `unknown_0` field and cooldown-clear behaviour field-for-field. Kept `status: derived` because the meaning of `world+0x7180` (`unknown_0`) remains `[unproven]`.
