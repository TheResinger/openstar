---
opcode: 0x0195
name: P2PTradeItemRemoved
direction: S2C
client_functions:
  read: FUN_1400806f0
  handler: FUN_1403a6f10 (world dispatcher case 0x1403ecac2)
status: derived
date: 2026-11-18
---

# 0x0195 P2PTradeItemRemoved (S2C)

Removes an offered item (`item_unique_id`) from the active P2P trade session (`trade + 0x18`), clears both commit flags, and fires `P2PTradeChange()`.

**Where in the flow:** in world (active P2P trade): sent to both trade partners after [0x0194 P2PTradeRemoveItem](0x0194-P2PTradeRemoveItem.md).

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 64 | u64 | `item_unique_id` | 64-bit unique item instance ID to remove from `trade + 0x18` (`+0x00`, `FUN_14006c120`) |

Types: `bits` = unsigned value of that many bits, LSB first in the stream; `bool` = 1 bit; `f32` = 32-bit IEEE 754 float; `s32` = 32-bit signed integer; `wstring` = length-prefixed UTF-16LE string (`FUN_140336040` / `FUN_140336a40`); nested `struct`s are defined in [_STRUCTS.md](_STRUCTS.md).

## Confidence and open questions

- Wire layout (`u64` via `FUN_1400806f0`) and `FUN_1403a6f10` (`P2PTradeChange`) are `[code][lua]`-proven.
