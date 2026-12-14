---
opcode: 0x0190
name: P2PTradeCommitToggle
direction: C2S
client_functions:
  write: FUN_140001ba0
  size: FUN_140001b70
  sender: FUN_1403a6e00 (ConfirmButton CommitTrade), FUN_14074b160 (P2PTrading.UnCommit)
status: derived
date: 2026-11-18
---

# 0x0190 P2PTradeCommitToggle (C2S)

Empty C2S request that commits (locks in) or uncommits the local player's side of an active P2P trade. Sent through `FUN_1403f4900`: `0x0244{0x038C{frame}}` with `0x038C` selector `3`.

**Where in the flow:** in world (active P2P trade): sent by the `CommitTrade` confirm-button action (`FUN_1403a6e00`, which also fires local UI event `P2PTradeCommit`) and by `P2PTrading.UnCommit()` (`FUN_14074b160`). Server broadcasts [0x0196 P2PTradeResult](0x0196-P2PTradeResult.md) (`InitiatorCommitted = 6`..`TargetUnCommitted = 9`, or `FinishedSuccess = 11` when both commit).

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| - | 0 | - | (empty) | 0-bit payload (`size FUN_140001b70`, `write FUN_140001ba0`) |

Types: `bits` = unsigned value of that many bits, LSB first in the stream; `bool` = 1 bit; `f32` = 32-bit IEEE 754 float; `s32` = 32-bit signed integer; `wstring` = length-prefixed UTF-16LE string (`FUN_140336040` / `FUN_140336a40`); nested `struct`s are defined in [_STRUCTS.md](_STRUCTS.md).

## Confidence and open questions

- Wire layout (0 bits) and both senders (`FUN_1403a6e00` `CommitTrade` and `FUN_14074b160` `P2PTrading.UnCommit`) sending `0x0190` (`400`) are `[code][lua]`-proven.
