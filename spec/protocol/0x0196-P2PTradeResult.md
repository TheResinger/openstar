---
opcode: 0x0196
name: P2PTradeResult
direction: S2C
client_functions:
  read: FUN_14008e730
  handler: FUN_1403a6fa0 (world dispatcher case 0x1403ecb16)
status: derived
date: 2026-11-18
---

# 0x0196 P2PTradeResult (S2C)

Reports state transitions, commit changes, completion, or errors for a P2P trade (`P2PTrading.P2PTradeResultCode_*`) and optionally tears down `world + 0x6718`.

**Where in the flow:** in world (P2P trade lifecycle): sent in response to `0x0192`, `0x018C`, `0x0191`, `0x018D`, `0x0194`, `0x0197`, `0x0190`, and [0x018F P2PTradeCancel](0x018F-P2PTradeCancel.md); fires `P2PTradeResult(eResult)` and, when `cancel_trade = 1`, `P2PCancelTrade(eResult)`.

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 5 | bits | `result_code` | `P2PTrading.P2PTradeResultCode_*` (`+0x00`: `0` ErrorInitiating, `1` PlayerLogOut, `2` PlayerCanceled, `3` PlayerAcceptedInvite, `4` PlayerDeclinedInvite, `5` MissingPlayer, `6` InitiatorCommitted, `7` InitiatorUnCommitted, `8` TargetCommitted, `9` TargetUnCommitted, `10` NothingToTrade, `11` FinishedSuccess, `12` DbFailedToInit, `13` DbFailed, `14` ErrorAddingItem, `15` ErrorRemovingItem, `16` TargetBusy, `17` TargetNotAllowedToTrade, `18` InviteFailedNoTrading) |
| 1 | 1 | bool | `cancel_trade` | when `1`, fires `P2PCancelTrade(eResult)` and destroys `world + 0x6718` (`+0x04`) |

Types: `bits` = unsigned value of that many bits, LSB first in the stream; `bool` = 1 bit; `f32` = 32-bit IEEE 754 float; `s32` = 32-bit signed integer; `wstring` = length-prefixed UTF-16LE string (`FUN_140336040` / `FUN_140336a40`); nested `struct`s are defined in [_STRUCTS.md](_STRUCTS.md).

## Confidence and open questions

- Wire layout (`5` bits + `1` bit via `FUN_14008e730`), all 19 `P2PTradeResultCode_*` constants (`0..18` in `FUN_14074be90` and jump table `0x1403a71a0`), chat strings `0x54ecb`/`0x54ed5`, suggested-friend recording (`FUN_1405e2530` on `11` `FinishedSuccess`), and `P2PTradeResult`/`P2PCancelTrade` events are `[code][lua][table]`-proven.
