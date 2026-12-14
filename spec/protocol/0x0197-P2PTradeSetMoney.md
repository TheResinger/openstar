---
opcode: 0x0197
name: P2PTradeSetMoney
direction: C2S
client_functions:
  write: FUN_14007d840
  size: FUN_14007d830
  sender: FUN_14074b0c0 (P2PTrading.SetMoney) -> FUN_1403a6ce0
status: derived
date: 2026-11-18
---

# 0x0197 P2PTradeSetMoney (C2S)

Sets the local player's offered cash amount (in copper) for the active P2P trade session. Sent through `FUN_1403f4900`: `0x0244{0x038C{frame}}` with `0x038C` selector `3`.

**Where in the flow:** in world (active P2P trade): sent by `P2PTrading.SetMoney(nAmount)` (`FUN_14074b0c0 -> FUN_1403a6ce0`, `trading.lua`). Server broadcasts [0x0198 P2PTradeMoneyChange](0x0198-P2PTradeMoneyChange.md) to both trade partners.

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 64 | u64 | `amount_copper` | offered cash amount in copper (`+0x00`; `FUN_1403a6ce0` masks to `32`-bit unsigned and checks player balance `world + 0x15f8` and trade limit `world + 0x1670`) |

Types: `bits` = unsigned value of that many bits, LSB first in the stream; `bool` = 1 bit; `f32` = 32-bit IEEE 754 float; `s32` = 32-bit signed integer; `wstring` = length-prefixed UTF-16LE string (`FUN_140336040` / `FUN_140336a40`); nested `struct`s are defined in [_STRUCTS.md](_STRUCTS.md).

## Confidence and open questions

- Wire layout (`64`-bit `u64` via `FUN_14007d830` / `FUN_14007d840`) and `P2PTrading.SetMoney` (`FUN_14074b0c0 -> FUN_1403a6ce0`) are `[code][lua]`-proven.
