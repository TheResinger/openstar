---
opcode: 0x080F
name: SpellTargetDurationReset
direction: S2C
client_functions:
  read: FUN_140095da0 (nested FUN_140080bf0)
  handler: FUN_1405a5a10 (world dispatcher case 0x1403ee33a) -> FUN_140718980
status: derived
date: 2026-11-19
---

# 0x080F SpellTargetDurationReset (S2C)

Rebuilds the `SpellEffect` instances and recomputes the remaining duration of each listed `(casting_id, target_unit_id)` target node via `FUN_140718980(node)` (`SpellTargetValue.value` is unread here) `[code]`.

**Where in the flow:** in world: active target-node buffs have their remaining effect timers refreshed/recomputed `[code]`.

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 32 | u32 | `entry_count` | number of `SpellTargetValue` entries (`+0x00`) `[code]` |
| 1 | entry_count x struct | SpellTargetValue[entry_count] | `entries` | target nodes to reset (`+0x08`; `value` at `entry+0x08` is unread by `FUN_1405a5a10` / `FUN_140718980`; see [SpellTargetValue](_STRUCTS.md#spelltargetvalue)) `[code][unproven]` |

Types: `bits` = unsigned value of that many bits, LSB first in the stream; nested `struct`s are in `_STRUCTS.md`.

## Behaviour

- `FUN_1405a5a10` returns early (`0x80004005`) at the first entry whose `casting_id` is absent from `DAT_140c65b70+0x7a0` `[code]`.
- `FUN_140718980(node)` snapshots remaining effect times (`FUN_140195f70`), recreates `SpellEffect` objects (`FUN_140718120`) for each stack, updates `node+0x48` and buff timer `+0x20`/`+0x24`, and drops all stacks if `node+0x48 == 0` `[code]`.

## Evidence

- Registry entry: opcode 2063 (`struct_size = 16`, `read = FUN_140095da0`), from `FUN_14006c290` `[code]`.

## Second-reading verification

Independent binary re-derivation (`FUN_14006c290`, `FUN_140095da0`, `FUN_140080bf0`, `FUN_1405a5a10`, `FUN_140718980`) matched the layout and confirmed `FUN_140718980` takes only `node` (leaving `SpellTargetValue.value` unread). Kept `status: derived` because server-side population of `SpellTargetValue.value` in `0x080F` remains `[unproven]`.
