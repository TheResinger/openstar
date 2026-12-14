---
opcode: 0x0194
name: P2PTradeRemoveItem
direction: C2S
client_functions:
  write: FUN_14007d840
  size: FUN_14007d830
  sender: FUN_14074b020 (P2PTrading.RemoveItem) -> FUN_1403a6c50
status: derived
date: 2026-11-18
---

# 0x0194 P2PTradeRemoveItem (C2S)

Requests removing one of the local player's offered items (`item_unique_id`) from the active P2P trade. Sent through `FUN_1403f4900`: `0x0244{0x038C{frame}}` with `0x038C` selector `3`.

**Where in the flow:** in world (active P2P trade): sent by `P2PTrading.RemoveItem(nTradeSlotId)` (`FUN_14074b020 -> FUN_1403a6c50`, `trading.lua`). Server broadcasts [0x0195 P2PTradeItemRemoved](0x0195-P2PTradeItemRemoved.md) to both partners.

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 64 | u64 | `item_unique_id` | 64-bit unique item instance ID (`+0x00`, looked up from `entry + 0x10` of the matching `trade_slot_id` in `trade + 0x18`) |

Types: `bits` = unsigned value of that many bits, LSB first in the stream; `bool` = 1 bit; `f32` = 32-bit IEEE 754 float; `s32` = 32-bit signed integer; `wstring` = length-prefixed UTF-16LE string (`FUN_140336040` / `FUN_140336a40`); nested `struct`s are defined in [_STRUCTS.md](_STRUCTS.md).

## Confidence and open questions

- Wire layout (`64`-bit `u64` via `FUN_14007d830` / `FUN_14007d840`) and `P2PTrading.RemoveItem` (`FUN_14074b020 -> FUN_1403a6c50`) are `[code][lua]`-proven.
