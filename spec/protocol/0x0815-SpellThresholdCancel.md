---
opcode: 0x0815
name: SpellThresholdCancel
direction: S2C
client_functions:
  read: FUN_140080d30
  handler: FUN_1403bed60 (world dispatcher case 0x1403ef372) -> FUN_1403bef30(world, spell4_id, 0)
status: verified
date: 2026-11-19
---

# 0x0815 SpellThresholdCancel (S2C)

Aborts the threshold bookkeeping for `spell4_id` (`FUN_1403bef30(world, spell4_id, 0)` -> `FUN_1403bf2c0`, without sending C2S [0x0801](0x0801-CancelCast.md)) `[code]`.

**Where in the flow:** in world: a threshold ability is cancelled by the server `[code]`.

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 18 | bits | `spell4_id` | threshold `Spell4.tbl` row ID (`+0x00`; `0` is ignored) `[code][table]` |

Types: `bits` = unsigned value of that many bits, LSB first in the stream; nested `struct`s are in `_STRUCTS.md`.

## Evidence

- Registry entry: opcode 2069 (`struct_size = 4`, `read = FUN_140080d30`), from `FUN_14006c290` `[code]`.

## Second-reading verification

Independent binary re-derivation (`FUN_14006c290`, `FUN_140080d30`, `FUN_1403bed60`, `FUN_1403bef30`) matched the 18-bit `spell4_id` field and threshold-cancel path field-for-field. Promoted to `status: verified`.
