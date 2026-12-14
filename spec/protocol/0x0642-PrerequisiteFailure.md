---
opcode: 0x0642
name: PrerequisiteFailure
direction: S2C
client_functions:
  read: FUN_1400a3f00
  handler: FUN_14049c1a0 (world dispatcher case 0x1403ef2e4)
status: verified
date: 2026-11-19
---

# 0x0642 PrerequisiteFailure (S2C)

Displays why a prerequisite check failed using `Prerequisite.tbl` (`localizedTextIdFailure`) or `PrerequisiteType.tbl` (`localizedTextIdError`), optionally wrapped in `wrapper_text_id`, and fires `PrereqFailureMessage(strMessage)` `[code][table]`.

**Where in the flow:** in world: the player attempted an action blocked by a server-evaluated prerequisite `[code]`.

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 17 | bits | `prerequisite_id` | `Prerequisite.tbl` row ID (`+0x00`; uses `localizedTextIdFailure` at `+0x38`; `0` or missing row shows nothing) `[code][table]` |
| 1 | 9 | bits | `prerequisite_type_id` | `PrerequisiteType.tbl` row ID (`+0x04`; fallback `localizedTextIdError` at `+0x04` when the `Prerequisite.tbl` row has `localizedTextIdFailure == 0`) `[code][table]` |
| 2 | 21 | bits | `wrapper_text_id` | `LocalizedText.tbl` format string ID (`+0x08`) receiving the failure text as argument; `0` uses client default format `0x1409f06e4` `[code][table]` |

Types: `bits` = unsigned value of that many bits, LSB first in the stream; `bool` = 1 bit; `f32` = 32 bits read with the
32-bit primitive and used as an IEEE float; nested `struct`s are in `_STRUCTS.md`. Offsets in the `unknown_<hex>` names are
the field's offset in the client's in-memory struct, which is how the codec addresses it.

## Behaviour

- Fires Apollo event `PrereqFailureMessage(strMessage)` (`"S"`), displayed by `FloatText` `[code][lua]`.

## Evidence

- Registry entry: opcode 1602 (`struct_size = 12`, `read = FUN_1400a3f00`), from `FUN_14006c290` `[code]`.

## Second-reading verification

Independent binary re-derivation (`FUN_14006c290`, `FUN_1400a3f00`, `FUN_1403ec6a0` at `0x1403ef2e4`, `FUN_14049c1a0`, `Prerequisite.tbl`, `PrerequisiteType.tbl`) matched `17 + 9 + 21 = 47` bits and `PrereqFailureMessage(strMessage)` field-for-field. Promoted to `status: verified`.
