---
opcode: 0x018D
name: P2PTradeAddItem
direction: C2S
client_functions:
  write: FUN_14007d840
  size: FUN_14007d830
  sender: FUN_14074af70 (P2PTrading.AddItem) -> FUN_1403a6b50
status: derived
date: 2026-11-18
---

# 0x018D P2PTradeAddItem (C2S)

Offers an inventory item (`item_unique_id`) into the active peer-to-peer trade session. Sent through `FUN_1403f4900`: `0x0244{0x038C{frame}}` with `0x038C` selector `3`.

**Where in the flow:** in world (active P2P trade): sent by `P2PTrading.AddItem(nInventoryItemId)` (`FUN_14074af70 -> FUN_1403a6b50`, `trading.lua`). Server broadcasts [0x018E P2PTradeItemAdded](0x018E-P2PTradeItemAdded.md) to both trade partners or [0x0196 P2PTradeResult](0x0196-P2PTradeResult.md) (`ErrorAddingItem = 14`).

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 64 | u64 | `item_unique_id` | 64-bit unique item instance ID (`+0x00`, returned by item vtable `+0x30` in `FUN_1403a6b50`) |

Types: `bits` = unsigned value of that many bits, LSB first in the stream; `bool` = 1 bit; `f32` = 32-bit IEEE 754 float; `s32` = 32-bit signed integer; `wstring` = length-prefixed UTF-16LE string (`FUN_140336040` / `FUN_140336a40`); nested `struct`s are defined in [_STRUCTS.md](_STRUCTS.md).

## Confidence and open questions

- Wire layout (`64`-bit `u64` via `FUN_14007d830` / `FUN_14007d840`) and `P2PTrading.AddItem` (`FUN_14074af70 -> FUN_1403a6b50`) are `[code][lua]`-proven.
