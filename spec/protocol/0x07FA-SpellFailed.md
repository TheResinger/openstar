---
opcode: 0x07FA
name: SpellFailed
direction: S2C
client_functions:
  read: FUN_1400950a0
  handler: FUN_1405a56b0 (world dispatcher case 0x1403ee193)
  uses: FUN_14053df40
status: derived
date: 2026-11-19
---

# 0x07FA SpellFailed (S2C)

Ends an active cast with a `Spell4CastResult.tbl` reason via `FUN_14053df40`: tears down cast and target area visuals, clears the caster's cast bar, and runs cast-failed listeners `[code][table]`.

**Where in the flow:** in world: an already-started cast (`casting_id` in `DAT_140c65b70+0x7a0`) fails before completing `[code]`.

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 32 | u32 | `casting_id` | active cast ID (`+0x00`, looked up via `FUN_140561c30`); unknown IDs are ignored `[code]` |
| 1 | 9 | bits | `reason` | `Spell4CastResult.tbl` row ID (`+0x04`, `< 0x14C` via `FUN_140237240`): `0` `Ok`, `6` `SpellCancelled`, `8` `SpellRemoved`, `9` `SpellCountered`, `11` `SpellInterrupted`, `34` `CasterMovement`, ... `[code][table]` |
| 2 | 32 | u32 | `unknown_8` | 32-bit word (`+0x08`, `FUN_14006c090(..., 0x20)`); unread by `FUN_1405a56b0` (`[inferred]` interrupter/source `unit_id` matching [0x07F9](0x07F9-SpellFinishWithReason.md)) `[code][unproven]` |

Types: `bits` = unsigned value of that many bits, LSB first in the stream; nested `struct`s are in `_STRUCTS.md`. Offsets in the `unknown_<hex>` names are the field's offset in the client's in-memory struct.

## Behaviour

- Removes the local player's predicted global cooldown (`FUN_14046aa00`) if the cast had not executed (`FUN_14053fca0`), and fires `CraftingInterrupted` if the cast matches `GameFormula.tbl` `0x1A1` `[code][table][lua]`.
- `FUN_14053df40` stores `cast+0x34c = reason` and `cast+0x150 = 5`, stops visuals, clears the caster's cast bar, invokes `world+0x6cd0` cast-failed listeners, and resets `unit+0x1620` on the controlled unit `[code]`.
- Leaves the cast object in `DAT_140c65b70+0x7a0` until [0x07FE](0x07FE-SpellFinish.md) `[code]`.

## Evidence

- Registry entry: opcode 2042 (`struct_size = 12`, `read = FUN_1400950a0`), from `FUN_14006c290` `[code]`.

## Second-reading verification

Independent binary re-derivation (`FUN_14006c290`, `FUN_1400950a0`, `FUN_1405a56b0`, `FUN_14053df40`, `Spell4CastResult.tbl`) matched all three fields (`casting_id`, `reason`, unread `unknown_8`) and handler behaviour field-for-field. Kept `status: derived` because `unknown_8` is unread by the client (`[unproven]`).
