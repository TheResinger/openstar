---
opcode: 0x03E7
name: RequestCREDDHistory
direction: C2S
client_functions:
  write: FUN_140001ba0
  size: FUN_140001b70
  sender: FUN_140712490 (CREDDExchangeLib.GetCREDDHistory)
status: derived
date: 2026-12-17
---

# 0x03E7 RequestCREDDHistory (C2S)

Asks for the C.R.E.D.D. exchange's price history. Sent through `FUN_1400161d0`: `0x0244{0x038C{frame}}` with `0x038C` selector `19` (`0x13`).

**Where in the flow:** in world, from the Marketplace's C.R.E.D.D. pane: `CREDDExchangeLib.GetCREDDHistory()` (`FUN_140712490`, `MarketplaceCREDD.lua`, whose comment says it "Leads to OnCREDDExchangeInfoResults"). The reply is not traced.

The native sends nothing unless the game mode (`*(int *)(DAT_140c635f0 + 0x1708)`, from `-gmode`) is 0, and only when the exchange manager's send limit (`*(DAT_140c635f0 + 0x15d0) + 0x16c`) allows it. That limit is the inline form of `FUN_1400a7fd0`: start `+0x16c`, count `+0x170`, reset `+0x174`, most sends `+0x178`, window `+0x17c`. The manager's constructor (`FUN_140003970`) sets the reset to 5000 ms, the most sends to 5, the window to 1000 ms and the start to the clock less 5000 ms. So up to 5 requests go out in a burst. A window that starts less than the reset time after the last one moves the start on by the window and keeps the count, so after a burst one request goes out per second until 5000 ms pass without a new window. The native returns nothing.

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| - | 0 | - | (empty) | 0-bit payload (`size FUN_140001b70`, `write FUN_140001ba0`); the sender passes a one-byte struct that the writer does not read |

Types: `bits` = unsigned value of that many bits, LSB first in the stream; `bool` = 1 bit; `f32` = 32-bit IEEE 754 float; `s32` = 32-bit signed integer; `wstring` = length-prefixed UTF-16LE string (`FUN_140336040` / `FUN_140336a40`); nested `struct`s are defined in [_STRUCTS.md](_STRUCTS.md).

## Confidence and open questions

- The 0-bit layout (`FUN_140001b70` / `FUN_140001ba0` both empty), the sender (`FUN_140712490` -> `FUN_1400161d0`, selector `0x13`) and the send limit's constructor values are `[code][lua]`-proven.
- The reply that `OnCREDDExchangeInfoResults` handles is not traced.
