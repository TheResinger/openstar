---
opcode: 0x0813
name: SpellTargetStackRemoved
direction: S2C
client_functions:
  read: FUN_14007a040
  handler: world dispatcher case 0x1403ee349 (FUN_140717df0(node, node+0x50 - 1))
status: verified
date: 2026-11-19
---

# 0x0813 SpellTargetStackRemoved (S2C)

Decrements the stack count of one cast's target node by `1` (`FUN_140717df0`, removing the buff entry when its count reaches `0`) `[code]`.

**Where in the flow:** in world: a buff on a unit loses a single stack `[code]`.

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 32 | u32 | `casting_id` | active cast ID (`+0x00`, looked up via `FUN_140561c30`) `[code]` |
| 1 | 32 | u32 | `target_unit_id` | target node unit ID (`+0x04`, matched against `node+0x40`) `[code]` |

Types: `bits` = unsigned value of that many bits, LSB first in the stream; nested `struct`s are in `_STRUCTS.md`.

## Evidence

- Registry entry: opcode 2067 (`struct_size = 8`, `read = FUN_14007a040`), from `FUN_14006c290` `[code]`.

## Second-reading verification

Independent binary re-derivation (`FUN_14006c290`, `FUN_14007a040`, world dispatcher case `0x1403ee349`, `FUN_140717df0`) matched both 32-bit fields (`casting_id`, `target_unit_id`) and single-stack decrement behaviour field-for-field. Promoted to `status: verified`.
