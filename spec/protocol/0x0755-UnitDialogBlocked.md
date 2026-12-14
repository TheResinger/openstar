---
opcode: 0x0755
name: UnitDialogBlocked
direction: S2C
client_functions:
  read: FUN_14007c340
  handler: FUN_140641640 (world dispatcher case 0x1403ee6ac)
status: derived
date: 2026-11-19
---

# 0x0755 UnitDialogBlocked (S2C)

Updates a per-unit boolean state (`unit + 0x1E4`) and closes an active NPC dialog (`Dialog_Close`) when set on the current dialog speaker `[code]`.

**Where in the flow:** in world: updates whether `unit_id` can hold an open dialog `[code]`.

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 32 | u32 | `unit_id` | target world unit ID (`+0x00`) `[code]` |
| 1 | 1 | bool | `blocked` | stored at `unit + 0x1E4` (`+0x04`; `[inferred]` unit busy / dialog blocked; other readers of `unit + 0x1E4` not traced) `[code][unproven]` |

Types: `bits` = unsigned value of that many bits, LSB first in the stream; `bool` = 1 bit; `f32` = 32 bits read with the
32-bit primitive and used as an IEEE float; nested `struct`s are in `_STRUCTS.md`. Offsets in the `unknown_<hex>` names are
the field's offset in the client's in-memory struct, which is how the codec addresses it.

## Behaviour

- When `unit + 0x1E4` changes, marks `unit + 0x18A8` dirty (and `world + 0x6F98` if `unit` is the local player); when `blocked == 1` and `unit_id` is the unit of an open dialog, closes the dialog (`Dialog_Close`) `[code]`.

## Evidence

- Registry entry: opcode 1877 (`struct_size = 8`, `read = FUN_14007c340`), from `FUN_14006c290` `[code]`.

## Second-reading verification

Independent binary re-derivation (`FUN_14006c290`, `FUN_14007c340`, `FUN_1403ec6a0` at `0x1403ee6ac`, `FUN_140641640`) matched `32 + 1 = 33` bits (`unit_id`, `blocked`), `unit + 0x1E4` update, and `Dialog_Close` behaviour field-for-field. Kept `status: derived` because other client readers of `unit + 0x1E4` were not traced `[unproven]`.
