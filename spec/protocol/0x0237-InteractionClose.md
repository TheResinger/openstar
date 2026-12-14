---
opcode: 0x0237
name: InteractionClose
direction: S2C
client_functions:
  read: FUN_14007ab50
  dispatcher: 0x1403ed77d (inline)
  handler: FUN_1403a71f0
status: verified
date: 2026-11-19
---

# 0x0237 InteractionClose (S2C)

Closes the client's currently open unit interaction window when `unit_id` matches the active interaction unit (`world + 0x6640`) `[code]`.

**Where in the flow:** in world — server-initiated close of an open vendor, taxi, dialog, bank, trainer, or registrar window `[code]`.

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 32 | u32 | `unit_id` | active interaction unit ID (`+0x00`; ignored unless equal to `world + 0x6640`) `[code]` |

Types: `bits` = unsigned value of that many bits, LSB first in the stream; `bool` = 1 bit; `f32` = 32 bits read with the
32-bit primitive and used as an IEEE float; nested `struct`s are in `_STRUCTS.md`. Offsets in the `unknown_<hex>` names are
the field's offset in the client's in-memory struct, which is how the codec addresses it.

## Behaviour

- Calls `FUN_1403a71f0(world, 0, 0x65, 0)`, firing the close event for the open interaction type (`CloseVendorWindow`, `TaxiWindowClose`, `ShuttlePromptClose`, `Dialog_Close`, `HideBank`, etc.) and resetting `(world + 0x6640, world + 0x6644)` to `(0, 0x65)` `[code]`.
- Because `notify == 0`, the client does **not** echo C2S [0x07EA](0x07EA-SetInteraction.md) back to the server `[code]`.

## Evidence

- Registry entry: opcode 567 (`struct_size = 4`, `read = FUN_14007ab50`), from `FUN_14006c290` `[code]`.

## Second-reading verification

Independent binary re-derivation (`FUN_14006c290`, `FUN_14007ab50`, `FUN_1403ec6a0` at `0x1403ed77d`, `FUN_1403a71f0`) matched the 32-bit `unit_id` layout and `FUN_1403a71f0(world, 0, 0x65, 0)` close behaviour field-for-field. Promoted `status` from `derived` to `verified`.
