---
opcode: 0x014A
name: AbilityItemRemove
direction: S2C
client_functions:
  read: FUN_14008da10 (ItemLocation reader)
  dispatcher: 0x1403ef00e
  handler: FUN_1403b7e80
status: verified
date: 2026-11-19
---

# 0x014A AbilityItemRemove (S2C)

Removes the ability entry at index `slot` of the active ability list `world + 0xA90` (added as `location == 4` records by [0x0111 ItemAdd](0x0111-ItemAdd.md) or [0x025E](0x025E-CharacterInitialize.md)) `[code]`.

**Where in the flow:** in world — removing an entry from `world + 0xA90` `[code]`.

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 9 | bits | `location` | `ItemLocation` container (`+0x00`; read by `FUN_14008da10` and not checked by `FUN_1403b7e80`, `4` by construction) `[code]` |
| 1 | 32 | u32 | `slot` | index in `world + 0xA90` (`+0x04`) `[code]` |

Types: `bits` = unsigned value of that many bits, LSB first in the stream; `bool` = 1 bit; `f32` = 32 bits read with the
32-bit primitive and used as an IEEE float; nested `struct`s are in `_STRUCTS.md`. Offsets in the `unknown_<hex>` names are
the field's offset in the client's in-memory struct, which is how the codec addresses it.

## Behaviour

- `FUN_1403b7e80` drops the ability entry and its spell binding at `world + 0xA90[slot]`, then emits the inventory-changed signal (`events + 0xE88`) `[code]`.

## Evidence

- Registry entry: opcode 330 (`struct_size = 8`, `read = FUN_14008da10`), from `FUN_14006c290` at `0x14007180e` `[code]`.

## Second-reading verification

Independent binary re-derivation (`FUN_14006c290` at `0x14007180e`, `FUN_14008da10`, `FUN_1403ec6a0` at `0x1403ef00e`, `FUN_1403b7e80`) matched the 41-bit (`9 + 32`) `ItemLocation` layout and `world + 0xA90` removal field-for-field. Promoted `status` from `derived` to `verified`.
