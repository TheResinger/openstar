---
opcode: 0x042F
name: GroupLootRulesChanged
direction: S2C
client_functions:
  read: FUN_140083bb0
  dispatcher: 0x1403f070d
  handler: FUN_140603560
status: derived
date: 2026-11-19
---

# 0x042F GroupLootRulesChanged (S2C)

Updates the loot distribution and harvest rules on `group_id` and fires `Group_LootRulesChanged()` ([_GROUPS.md](_GROUPS.md)) `[code]`.

**Where in the flow:** in world — broadcast after C2S `0x042E GroupSetLootRules` `[code]`.

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 64 | u64 | `group_id` | target 64-bit group ID (`+0x00`, matched against primary `mgr + 0x40` or secondary `mgr + 0x48`) `[code]` |
| 1 | 32 | u32 | `unknown_8` | 32-bit field (`+0x08`), read by `FUN_140083bb0` (`FUN_14006c090(..., 0x20)`) but unread by `FUN_140603560` `[code][unproven]` |
| 2 | 3 | bits | `loot_rule` | `GroupLib.LootRule` below threshold (`+0x10` -> `group + 0x28`, Lua `eNormalRule`) `[code]` |
| 3 | 3 | bits | `threshold_rule` | `GroupLib.LootRule` at/above threshold (`+0x14` -> `group + 0x2C`, Lua `eThresholdRule`) `[code]` |
| 4 | 4 | bits | `threshold_quality` | `GroupLib.LootThreshold` (`+0x18` -> `group + 0x30`, Lua `eThresholdQuality`) `[code]` |
| 5 | 2 | bits | `harvest_rule` | `GroupLib.HarvestLootRule` (`+0x1C` -> `group + 0x34`, Lua `eHarvestRule`) `[code]` |

Types: `bits` = unsigned value of that many bits, LSB first in the stream; nested `struct`s are in `_STRUCTS.md`. Offsets in the `unknown_<hex>` names are the field's offset in the client's in-memory struct.

## Behaviour

- `FUN_140603560` updates `group + 0x28..+0x34` on either the primary or secondary group, and fires Apollo event `Group_LootRulesChanged()` (no arguments) only when `group_id` is the primary group (`mgr + 0x40`) `[code]`.

## Evidence

- Registry entry: opcode 1071 (`struct_size = 32`, `read = FUN_140083bb0`), from `FUN_14006c290` `[code]`.

## Second-reading verification

Independent binary re-derivation (`FUN_14006c290`, `FUN_140083bb0`, `FUN_1403ec6a0` at `0x1403f070d`, `FUN_140603560`) matched all 6 wire fields (`64 + 32 + 3 + 3 + 4 + 2` bits) and `Group_LootRulesChanged()` field-for-field and expanded the compact stub into the standard table format with `evidence/0x042F/notes.md`. Kept `status: derived` because `unknown_8` (`+0x08`) is unread by `FUN_140603560` `[unproven]`.
