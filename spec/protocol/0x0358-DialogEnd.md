---
opcode: 0x0358
name: DialogEnd
direction: S2C
client_functions:
  read: FUN_14007ab50
  dispatcher: 0x1403eecd1
  handler: FUN_14050f770 (`DialogSys.End`)
status: derived
date: 2026-11-19
---

# 0x0358 DialogEnd (S2C)

Closes the active NPC dialog from the server side (`DialogSys.End`) `[code]`.

**Where in the flow:** in world — when an open NPC conversation ends from the server side `[code]`.

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 32 | u32 | `unknown_0` | 32-bit value (`+0x00`), read by `FUN_14007ab50` but unread by `0x1403eecd1` / `FUN_14050f770()` (candidate: dialog `unit_id` `[inferred]`) `[code][unproven]` |

Types: `bits` = unsigned value of that many bits, LSB first in the stream; `bool` = 1 bit; `f32` = 32 bits read with the
32-bit primitive and used as an IEEE float; nested `struct`s are in `_STRUCTS.md`. Offsets in the `unknown_<hex>` names are
the field's offset in the client's in-memory struct, which is how the codec addresses it.

## Behaviour

- Invokes `FUN_14050f770()` (`DialogSys.End`): resets dialog state to `0` (`Inactive`), fires `Dialog_Close`, clears NPC facing, and deselects the dialog unit if targeted `[code]`.

## Evidence

- Registry entry: opcode 856 (`struct_size = 4`, `read = FUN_14007ab50`), from `FUN_14006c290` `[code]`.

## Second-reading verification

Independent binary re-derivation (`FUN_14006c290`, `FUN_14007ab50`, `FUN_1403ec6a0` at `0x1403eecd1`, `FUN_14050f770`) matched the 32-bit wire read and `DialogSys.End` handling field-for-field. Kept `status: derived` because `unknown_0` (`+0x00`) is unread by the client `[unproven]`.
