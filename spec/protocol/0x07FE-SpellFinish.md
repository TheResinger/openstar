---
opcode: 0x07FE
name: SpellFinish
direction: S2C
client_functions:
  read: FUN_14007ab50
  handler: world dispatcher case 0x1403ee438 (FUN_14053e1b0(cast, 8, 0, 0), then FUN_140561ad0(mgr, cast))
status: verified
date: 2026-11-19
---

# 0x07FE SpellFinish (S2C)

Ends the active cast `casting_id` with result `8` (`SpellRemoved` in `Spell4CastResult.tbl`) and erases it from `DAT_140c65b70+0x7a0`. Normal final message of every cast after its last [0x07F4](0x07F4-SpellGo.md) `[code][table]`.

**Where in the flow:** in world: a cast and all target-node buffs it owns are finished `[code]`.

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 32 | u32 | `casting_id` | active cast ID to finish and erase (`+0x00`, looked up via `FUN_140561c30`); unknown IDs are ignored `[code]` |

Types: `bits` = unsigned value of that many bits, LSB first in the stream; nested `struct`s are in `_STRUCTS.md`.

## Behaviour

- `FUN_14053e1b0(cast, 8, 0, 0)` sets `cast+0x34c = 8` and `cast+0x150 = 5`, starts the spell cooldown if not yet started, removes every target node (`FUN_1407177b0`, removing any buff entries owned by those nodes), and clears the caster's cast bar (`FUN_1404698a0`) while allowing cast visuals to finish naturally; telegraphs with an end time of their own run on to it ([telegraphs.md](../rules/telegraphs.md) §1) `[code]`.
- `FUN_140561ad0` erases the map entry, releases the cast object, and fires `SprintStateUpdated` if the cast was the local player's sprint/dash spell `[code][lua]`.

## Evidence

- Registry entry: opcode 2046 (`struct_size = 4`, `read = FUN_14007ab50`), from `FUN_14006c290` `[code]`.

## Second-reading verification

Independent binary re-derivation (`FUN_14006c290`, `FUN_14007ab50`, world dispatcher case `0x1403ee438`, `FUN_140561c30`, `FUN_14053e1b0`, `FUN_140561ad0`) matched the 32-bit `casting_id` field and cast teardown behaviour field-for-field. Promoted to `status: verified`.
