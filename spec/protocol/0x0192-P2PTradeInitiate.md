---
opcode: 0x0192
name: P2PTradeInitiate
direction: C2S
client_functions:
  write: FUN_14007d010
  size: FUN_14007d000
  sender: FUN_14074ad70 (P2PTrading.InitiateTrade) -> FUN_1403a6a40
status: derived
date: 2026-11-18
---

# 0x0192 P2PTradeInitiate (C2S)

Initiates a peer-to-peer trade request with another player unit (`target_unit_id`). Sent through `FUN_1403f4900`: `0x0244{0x038C{frame}}` with `0x038C` selector `3`.

**Where in the flow:** in world (Level 1+, or Level 15 on Hybrid realms per `GameFormula` `1330`): sent by `P2PTrading.InitiateTrade(unitTarget)` (`FUN_14074ad70 -> FUN_1403a6a40`, `trading.lua`), allocating `world + 0x6718` locally. Target receives [0x0193 P2PTradeInvite](0x0193-P2PTradeInvite.md), or initiator receives [0x0196 P2PTradeResult](0x0196-P2PTradeResult.md) on failure.

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 32 | u32 | `target_unit_id` | target player's world unit ID (`+0x00`; verified `unit->kind == 0x14` Player in `FUN_1403a6a40`) |

Types: `bits` = unsigned value of that many bits, LSB first in the stream; `bool` = 1 bit; `f32` = 32-bit IEEE 754 float; `s32` = 32-bit signed integer; `wstring` = length-prefixed UTF-16LE string (`FUN_140336040` / `FUN_140336a40`); nested `struct`s are defined in [_STRUCTS.md](_STRUCTS.md).

## Confidence and open questions

- Wire layout (`32`-bit `u32` via `FUN_14007d000` / `FUN_14007d010`) and `P2PTrading.InitiateTrade` (`FUN_14074ad70 -> FUN_1403a6a40`) are `[code][lua][table]`-proven.
