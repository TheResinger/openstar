---
opcode: 0x0356
name: DialogOpened
direction: C2S
client_functions:
  write: FUN_140001ba0
  size: FUN_140001b70
  sender: FUN_1405546b0 (called from [0x0357](0x0357-DialogStart.md) handler `FUN_140554510`)
status: verified
date: 2026-11-19
---

# 0x0356 DialogOpened (C2S)

Notifies the server that an NPC unit dialog initiated by [0x0357 DialogStart](0x0357-DialogStart.md) found at least one non-Goodbye topic and opened on the client `[code]`. Sent through `FUN_1403f4900`: `0x0244{0x038C{frame}}` with `0x038C` selector `3` `[code]`.

**Where in the flow:** in world — immediately after S2C `0x0357` when `DAT_140c7dc64 != 0` (unit dialog; not sent for communicator or item dialogs) `[code]`.

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| - | 0 | - | (empty) | no payload: `FUN_140001ba0` writes nothing `[code]` |

Types: `bits` = unsigned value of that many bits, LSB first in the stream; `bool` = 1 bit; `f32` = 32 bits read with the
32-bit primitive and used as an IEEE float; nested `struct`s are in `_STRUCTS.md`. Offsets in the `unknown_<hex>` names are
the field's offset in the client's in-memory struct, which is how the codec addresses it.

## Behaviour

- If `FUN_1405546b0` builds only `Goodbye` (no valid quest or service topics), the client closes the dialog locally without sending `0x0356` `[code]`.

## Evidence

- Registry entry: opcode 854 (`struct_size = 1`, `size = FUN_140001b70`, `write = FUN_140001ba0`), from `FUN_14006c290` `[code]`.

## Second-reading verification

Independent binary re-derivation (`FUN_14006c290`, `FUN_140001b70`, `FUN_140001ba0`, `FUN_1405546b0`, `FUN_1403f4900`) matched the empty 0-bit payload and unit-dialog open trigger field-for-field. Promoted `status` from `derived` to `verified`.
