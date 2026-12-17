---
opcode: 0x0193
name: P2PTradeInvite
direction: S2C
client_functions:
  read: FUN_14007ab50
  handler: FUN_1403a6e60 (world dispatcher case 0x1403eca5e)
status: derived
date: 2026-11-18
---

# 0x0193 P2PTradeInvite (S2C)

Notifies the player of an incoming peer-to-peer trade request from `initiator_unit_id`, creating `world + 0x6718` and firing `P2PTradeInvite(unitInviter)`. `FUN_1403a6e60` zeroes the new 0x40-byte trade, then stores the inviter at `+0x00` and the local player's unit id (`*(world + 0x78) + 8`) as the target at `+0x08`; with either id 0 it returns `0x80004005` with the zeroed trade already in place and fires nothing.

**Where in the flow:** in world: delivered to target of [0x0192 P2PTradeInitiate](0x0192-P2PTradeInitiate.md); player answers with [0x018C P2PTradeAcceptInvite](0x018C-P2PTradeAcceptInvite.md) or [0x0191 P2PTradeDeclineInvite](0x0191-P2PTradeDeclineInvite.md).

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 32 | u32 | `initiator_unit_id` | inviting player's world unit ID (`+0x00`, resolved via `FUN_1403d90d0` and passed as `unitInviter` to `P2PTradeInvite`) |

Types: `bits` = unsigned value of that many bits, LSB first in the stream; `bool` = 1 bit; `f32` = 32-bit IEEE 754 float; `s32` = 32-bit signed integer; `wstring` = length-prefixed UTF-16LE string (`FUN_140336040` / `FUN_140336a40`); nested `struct`s are defined in [_STRUCTS.md](_STRUCTS.md).

## Confidence and open questions

- Wire layout (`u32` via `FUN_14007ab50`) and `FUN_1403a6e60` (`P2PTradeInvite`, format `"U"`, auto-declining via `0x0191` if unit missing or already trading) are `[code][lua]`-proven.
