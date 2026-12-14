---
opcode: 0x0106
name: GenericError
direction: S2C
client_functions:
  read: FUN_14008d560
  dispatcher: 0x1403ef16f
  handler: FUN_1403cc530
status: verified
date: 2026-11-19
---

# 0x0106 GenericError (S2C)

Displays one of the client's localized `EGenericError` messages by 8-bit code — used for refused vendor, inventory, mail, auction, instance, and general world requests `[code][lua]`.

**Where in the flow:** in world — server refusal of a player request `[code]`.

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 8 | bits | `error` | `GameLib.CodeEnumGenericError` (`+0x00`, mapped to localized text IDs in `FUN_1403cc530`, e.g. `11` `Vendor_StackSize`, `13` `Vendor_SoldOut`, `14..25` `Vendor_*`, `26..30` `Item_*`, `55..59` `Vendor_*`, `76` `Faction_NotEnoughRep`, `84` `Item_NeedsRepair`; full switch table in `evidence/0x0106/notes.md`) `[code][lua]` |

Types: `bits` = unsigned value of that many bits, LSB first in the stream; `bool` = 1 bit; `f32` = 32 bits read with the
32-bit primitive and used as an IEEE float; nested `struct`s are in `_STRUCTS.md`. Offsets in the `unknown_<hex>` names are
the field's offset in the client's in-memory struct, which is how the codec addresses it.

## Behaviour

- `FUN_1403cc530` resolves `error` to its localized string (falling back to `"(Unlocalized) Unhandled EGenericError Code (n)"` for unmapped codes) and fires Apollo event `GenericError(eError, strMessage)` (`"iS"`) `[code]`.
- `FloatText` shows `strMessage` as a center-screen error floater except for vendor error codes (`5, 6, 11, 13..25, 55, 56, 58..62`), which the `Vendor` addon displays in its alert bar `[lua]`.

## Evidence

- Registry entry: opcode 262 (`struct_size = 4`, `read = FUN_14008d560`), from `FUN_14006c290` at `0x1400718d3` `[code]`.

## Second-reading verification

Independent binary re-derivation (`FUN_14006c290` at `0x1400718d3`, `FUN_14008d560`, `FUN_1403ec6a0` at `0x1403ef16f`, `FUN_1403cc530`) matched the 8-bit `error` layout and `GenericError(eError, strMessage)` dispatch field-for-field. Promoted `status` from `derived` to `verified`.
