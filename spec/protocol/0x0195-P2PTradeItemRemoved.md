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

Removes an offered item (`item_unique_id`) from the active P2P trade session (`trade + 0x18`) and clears both commit flags, but only while the trade has been accepted (`trade + 0x10`) and the two sides are not both committed (`trade + 0x04` and `+0x0c`). Whenever a trade exists, it then fires `P2PTradeChange()`, applied or not.

**Where in the flow:** in world (active P2P trade): sent to both trade partners after [0x0194 P2PTradeRemoveItem](0x0194-P2PTradeRemoveItem.md).

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 64 | u64 | `item_unique_id` | 64-bit unique item instance ID to remove from `trade + 0x18` (`+0x00`, `FUN_14006c120`) |

Types: `bits` = unsigned value of that many bits, LSB first in the stream; `bool` = 1 bit; `f32` = 32-bit IEEE 754 float; `s32` = 32-bit signed integer; `wstring` = length-prefixed UTF-16LE string (`FUN_140336040` / `FUN_140336a40`); nested `struct`s are defined in [_STRUCTS.md](_STRUCTS.md).

## Confidence and open questions

- `FUN_1403a6f10`: with the guard above (the same as [0x018E](0x018E-P2PTradeItemAdded.md)'s), it clears both commit flags, finds the first entry whose `item_unique_id` (`+0x10`) matches and erases it (`FUN_14079ad50`), stopping at that match (`[code]`, 2026-12-16). **PROVISIONAL:** that the erase keeps the other entries' order.
- Wire layout (`u64` via `FUN_1400806f0`) and `FUN_1403a6f10` (`P2PTradeChange`) are `[code][lua]`-proven.
