---
opcode: 0x0811
name: SpellTargetsRemoved
direction: S2C
client_functions:
  read: FUN_14007a550
  handler: FUN_1405a5aa0 (world dispatcher case 0x1403ee3a0) -> FUN_1407177b0
status: verified
date: 2026-11-19
---

# 0x0811 SpellTargetsRemoved (S2C)

Removes the target nodes for the listed `unit_ids` from an active cast, removing each unit's corresponding buff entry `[code]`.

**Where in the flow:** in world: a cast stops affecting one or more units (buff expires or is dispelled on them) `[code]`.

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 32 | u32 | `casting_id` | active cast ID (`+0x00`, looked up via `FUN_140561c30`); unknown IDs are ignored `[code]` |
| 1 | 32 | u32 | `unit_count` | number of unit IDs (`+0x04`) `[code]` |
| 2 | unit_count x 32 | u32[unit_count] | `unit_ids` | target unit IDs to remove (`+0x08`, read as one raw block of `4 * unit_count` bytes via `FUN_140337160`) `[code]` |

Types: `bits` = unsigned value of that many bits, LSB first in the stream; nested `struct`s are in `_STRUCTS.md`.

## Behaviour

- When the last target node is removed and `Spell4.castMethod` is not `1`, `3`, `8`, or `10`, `FUN_1405a5aa0` also erases the cast itself (`FUN_140561ad0`) `[code]`.
- The erased cast's destructor (vtable slot 0, `FUN_14053c8a0` -> `FUN_14053c8e0`) ends what it kept going, as 0x07FE does:
  its effects, sounds and telegraphs (`FUN_14053ff40`) and its missiles (list `cast+0x1c8`, `FUN_140624200`). When an aura
  replaces another the 0x07FE of the old one comes seconds later (4 to 17 s seen live), so its visuals must go here `[code]`.
- That erase fires `SprintStateUpdated` for a sprint spell like [0x07FE](0x07FE-SpellFinish.md) does
  ([`key-bindings.md`](../rules/key-bindings.md) §6.7); the test server ends its sprint spell this way.

## Evidence

- Registry entry: opcode 2065 (`struct_size = 16`, `read = FUN_14007a550`), from `FUN_14006c290` `[code]`.

## Second-reading verification

Independent binary re-derivation (`FUN_14006c290`, `FUN_14007a550`, `FUN_140337160`, `FUN_1405a5aa0`, `FUN_1407177b0`) matched `casting_id`, `unit_count`, and raw `unit_ids` array plus cast cleanup rules field-for-field. Promoted to `status: verified`.
