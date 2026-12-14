---
opcode: 0x056A
name: ItemOperationError
direction: S2C
client_functions:
  read: FUN_14008de20
  handler: FUN_1403b7770 (world dispatcher case 0x1403eeee0)
  uses: FUN_1403a6770 (item error text + `GenericError`)
status: derived
date: 2026-11-19
---

# 0x056A ItemOperationError (S2C)

Result of an item operation the client is waiting on (use, move, equip): a non-zero `error` fires `GenericError`, and the player's pending item action is released either way `[code]`.

**Where in the flow:** in world: reply to an item request of this player `[code]`.

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 64 | u64 | `item_guid` | subject item GUID (`+0x00`), read by `FUN_14008de20` (`FUN_14006c120`) but unread by `FUN_1403b7770` `[code][unproven]` |
| 1 | 32 | u32 | `error` | `0` = success (`+0x08`); non-zero = `GameLib.CodeEnumGenericError` code mapped to localized text by `FUN_1403a6770` (`27` -> `525407` `Inventory full.`, explicit strings for `31, 35, 39, 40, 42, 63, 72, 132, 156`, fallback `4000` `You can't use that`) `[code][table]` |

Types: `bits` = unsigned value of that many bits, LSB first in the stream; `bool` = 1 bit; `f32` = 32 bits read with the
32-bit primitive and used as an IEEE float; nested `struct`s are in `_STRUCTS.md`. Offsets in the `unknown_<hex>` names are
the field's offset in the client's in-memory struct, which is how the codec addresses it.

## Behaviour

- When `error != 0`, `FUN_1403b7770` calls `FUN_1403a6770` to fire `GenericError(eError, strMessage)` (`"iS"`) `[code]`.
- Unconditionally ends any pending player action of `(type == 3, id == 0x309)` in `player + 0x1608` via `FUN_1407a0390` `[code]`.

## Evidence

- Registry entry: opcode 1386 (`struct_size = 16`, `read = FUN_14008de20`), from `FUN_14006c290` `[code]`.

## Second-reading verification

Independent binary re-derivation (`FUN_14006c290`, `FUN_14008de20`, `FUN_1403ec6a0` at `0x1403eeee0`, `FUN_1403b7770`, `FUN_1403a6770`) matched `u64 item_guid` + `u32 error` (`96` bits) and all 10 explicit error-code branches in `FUN_1403a6770` field-for-field. Kept `status: derived` because `item_guid` (`+0x00`) is unread by `FUN_1403b7770` `[unproven]`.
