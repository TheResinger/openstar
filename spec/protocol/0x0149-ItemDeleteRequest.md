---
opcode: 0x0149
name: ItemDeleteRequest
direction: C2S
client_functions:
  write: FUN_140088d70 (thunk of ItemLocation writer FUN_1400a8c80)
  size: FUN_140088d60
  sender: FUN_1403c1360
  caller: FUN_140516160 (confirm button, Lua event DeleteItemRequested)
  send: FUN_1403f4900
status: verified
date: 2026-11-19
---

# 0x0149 ItemDeleteRequest (C2S)

Requests destroying the item at an `ItemLocation` `[code]`. Sent through `FUN_1403f4900`: `0x0244{0x038C{frame}}` with `0x038C` selector `3` `[code]`.

**Where in the flow:** in world — dragging an item out of the bag and confirming the delete prompt (`DeleteItemRequested` -> `FUN_140516160`) `[code][lua]`.

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 9 | bits | `location` | container type (`+0x00`, `ItemLocation` `location`: `0` equipped `GameLib.CodeEnumEquippedItems`, `1` inventory bag, `2` / `5` / `8` / `9` / `10` other item containers, `4` ability list, `300` none) `[code][lua]` |
| 1 | 32 | u32 | `slot` | slot index inside `location` (`+0x04`) `[code]` |

Types: `bits` = unsigned value of that many bits, LSB first in the stream; `bool` = 1 bit; `f32` = 32 bits read with the
32-bit primitive and used as an IEEE float; nested `struct`s are in `_STRUCTS.md`. Offsets in the `unknown_<hex>` names are
the field's offset in the client's in-memory struct, which is how the codec addresses it.

## Behaviour

- Blocked locally (`FUN_1403c1360`) if the item has the no-delete flag (`GenericError` `0x9C`), is a non-empty bag, or a player trade is open `[code]`.
- Expected server reply: [0x0148 ItemRemove](0x0148-ItemRemove.md) with `reason = 21` (`PlayerRequested`) `[code]`.

## Evidence

- Registry entry: opcode 329 (`struct_size = 8`, `size = FUN_140088d60`, `write = FUN_140088d70`), from `FUN_14006c290` at `0x140070471` `[code]`.

## Second-reading verification

Independent binary re-derivation (`FUN_14006c290` at `0x140070471`, `FUN_140088d60`, `FUN_140088d70`, `FUN_1400a8c80`, `FUN_1403c1360`, `FUN_140516160`) matched the 41-bit (`9 + 32`) `ItemLocation` layout and local delete guards field-for-field. Promoted `status` from `derived` to `verified`.
